// Windows のリリースの組み立てでは、窓のほかにコマンドプロンプトの窓を出さない。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod look;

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
        .invoke_handler(tauri::generate_handler![look, open_source])
        .run(tauri::generate_context!())
        .expect("error while running Livenest");
}
