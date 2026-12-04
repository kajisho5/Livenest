// Windows のリリースの組み立てでは、窓のほかにコマンドプロンプトの窓を出さない。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod change;
mod look;

use tauri::Manager;

#[cfg(target_os = "macos")]
use livenest_os_macos as _;

/// いまの PC を見る。読むだけで、何も変えない（設計書 6.1）。
#[tauri::command]
async fn look() -> Result<look::Look, String> {
    // 読むのに時間がかかる項目（WMI など）があるので、窓を止めないよう別のスレッドで読む
    tauri::async_runtime::spawn_blocking(look::look_now)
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

/// 記録の1回分を元に戻す（設計書 6.4）。食い違いの項目は、利用者が選んだものだけ。
#[tauri::command]
async fn put_back(
    app: tauri::AppHandle,
    place: change::PlaceView,
    session: String,
    confirmed: Vec<change::ChosenIn>,
) -> Result<change::ResultView, String> {
    let places = places(&app)?;
    off_window(move || change::put_back(&places, place, &session, confirmed)).await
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
        .invoke_handler(tauri::generate_handler![
            look,
            open_source,
            prepare_change,
            change,
            record,
            prepare_put_back,
            put_back
        ])
        .run(tauri::generate_context!())
        .expect("error while running Livenest");
}
