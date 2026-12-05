// Windows のリリースの組み立てでは、窓のほかにコマンドプロンプトの窓を出さない。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod change;
mod look;
mod report;

use tauri::Manager;

/// いまの PC を見る。読むだけで、何も変えない（設計書 6.1）。
#[tauri::command]
async fn look(app: tauri::AppHandle) -> Result<look::Look, String> {
    // 変えた記録（一覧の「変えたあとで戻った」に使う）。場所が分からなければ使わない
    let records = places(&app).ok();
    // 読むのに時間がかかる項目（WMI など）があるので、窓を止めないよう別のスレッドで読む
    tauri::async_runtime::spawn_blocking(move || {
        let records = records.map(|p| change::histories(&p)).unwrap_or_default();
        look::look_now(records)
    })
        .await
        .map_err(|e| format!("reading stopped: {e}"))
}

/// 記録の場所と、計画ファイルを置くところ（設計書 6.3）。
fn places(app: &tauri::AppHandle) -> Result<change::Places, String> {
    let base = app
        .path()
        .app_local_data_dir()
        .map_err(|e| format!("cannot find the app data folder: {e}"))?;
    Ok(change::Places {
        user_record: base.join("records").join("changes.jsonl"),
        plans: base.join("plans"),
    })
}

/// 窓を止めないよう、別のスレッドで行う。
async fn off_window<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| format!("stopped: {e}"))?
}

/// 変える前の確かめ（設計書 6.2 の 2）。いまの値を読むだけで、何も変えない。
#[tauri::command]
async fn prepare_change(ids: Vec<String>) -> Result<change::ConfirmView, String> {
    off_window(move || change::confirm(&ids)).await
}

/// 利用者が確かめた項目を変える（設計書 6.2 の 3〜5）。
#[tauri::command]
async fn change(
    app: tauri::AppHandle,
    items: Vec<change::ChosenIn>,
) -> Result<change::ResultView, String> {
    let places = places(&app)?;
    off_window(move || change::change(&places, items)).await
}

/// 変えた記録（設計書 6.3）。読むだけ。
#[tauri::command]
async fn record(app: tauri::AppHandle) -> Result<change::RecordView, String> {
    let places = places(&app)?;
    off_window(move || change::record(&places)).await
}

/// 元に戻す前の確かめ（設計書 6.4）。いまの値を読むだけで、何も変えない。
#[tauri::command]
async fn prepare_put_back(
    app: tauri::AppHandle,
    place: change::PlaceView,
    session: String,
) -> Result<change::PutBackView, String> {
    let places = places(&app)?;
    off_window(move || change::put_back_view(&places, place, &session)).await
}

/// 記録の1回分のうち、利用者が選んだ項目を元に戻す（設計書 6.4）。
/// `picked` は戻せる項目のうち選んだもの。食い違いの項目は `confirmed` にあるものだけ。
#[tauri::command]
async fn put_back(
    app: tauri::AppHandle,
    place: change::PlaceView,
    session: String,
    picked: Vec<String>,
    confirmed: Vec<change::ChosenIn>,
) -> Result<change::ResultView, String> {
    let places = places(&app)?;
    off_window(move || change::put_back(&places, place, &session, picked, confirmed)).await
}

/// 報告を書き出す（設計書 6.6）。OS の保存の画面で、利用者が場所と名前を決める。
/// やめたときは `None`。書いた場所を返す。外へは送らない。
/// `offset_minutes` は、その PC の時刻と協定世界時の差（窓が `Date` から求める。東へ進むほど正）。
#[tauri::command]
async fn export_report(
    app: tauri::AppHandle,
    lang: String,
    offset_minutes: i32,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let places = places(&app)?;
    let lang = if lang == "ja" {
        livenest_core::report::Lang::Ja
    } else {
        livenest_core::report::Lang::En
    };
    let when = livenest_core::report::When {
        utc_seconds: report::now_seconds(),
        offset_minutes,
    };
    off_window(move || {
        #[cfg(windows)]
        let pc = livenest_os_windows::pc_name().ok();
        #[cfg(target_os = "macos")]
        let pc = livenest_os_macos::pc_name().ok();
        #[cfg(not(any(windows, target_os = "macos")))]
        let pc: Option<String> = None;
        let chosen = app
            .dialog()
            .file()
            .set_file_name(report::default_name(pc.as_deref(), when.utc_seconds, when.offset_minutes))
            .add_filter("HTML", &["html"])
            .add_filter("JSON", &["json"])
            .blocking_save_file();
        let Some(chosen) = chosen else {
            return Ok(None);
        };
        let path = chosen
            .into_path()
            .map_err(|e| format!("the chosen place is not a file on this PC: {e}"))?;
        report::write_report(&path, lang, when, &places.user_record)?;
        Ok(Some(path.display().to_string()))
    })
    .await
}

/// 根拠の URL を OS のブラウザで開く。利用者が押したときだけ呼ばれる。
/// 定義にある根拠の URL だけを開く（窓から渡された文字をそのまま開かない）。
#[tauri::command]
fn open_source(url: String) -> Result<(), String> {
    if !look::is_source_url(&url) {
        return Err("this URL is not a source in the item definitions".into());
    }
    open_in_browser(&url)
}

#[cfg(windows)]
fn open_in_browser(url: &str) -> Result<(), String> {
    use windows::core::{w, HSTRING};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(url),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    // 32 より大きければ成功（ShellExecuteW の決まり）
    if result.0 as isize > 32 {
        Ok(())
    } else {
        Err(format!("ShellExecuteW failed: {}", result.0 as isize))
    }
}

#[cfg(target_os = "macos")]
fn open_in_browser(url: &str) -> Result<(), String> {
    let status = std::process::Command::new("/usr/bin/open")
        .arg(url)
        .status()
        .map_err(|e| format!("cannot run open: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("open failed: {status}"))
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn open_in_browser(_url: &str) -> Result<(), String> {
    Err("opening a browser is not supported on this OS".into())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            look,
            open_source,
            prepare_change,
            change,
            record,
            prepare_put_back,
            put_back,
            export_report
        ])
        .run(tauri::generate_context!())
        .expect("error while running Livenest");
}
