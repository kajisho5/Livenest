// Windows のリリースの組み立てでは、窓のほかにコマンドプロンプトの窓を出さない。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// 窓は中核を呼ぶだけ（設計書 8 章）。いまは空の窓を開くところまで（イシュー #4）。
// 中核と OS の口は、機能を足すイシューから呼ぶ。ここではつながっていることだけを示す。
use livenest_core as _;
#[cfg(target_os = "macos")]
use livenest_os_macos as _;
#[cfg(windows)]
use livenest_os_windows as _;

fn main() {
    tauri::Builder::default()
        .setup(|_app| {
            #[cfg(windows)]
            {
                use tauri::Manager;
                let window = _app
                    .get_webview_window("main")
                    .ok_or("the main window was not created")?;
                windows_icon::set_big_icon(&window)?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Livenest");
}

/// タスクバーと Alt+Tab に出る、窓の大きなアイコン（Windows）。
///
/// Tauri 2.13 は窓に小さなアイコン（題の横）だけを設定し、大きなアイコンは設定しない
/// （tao 0.38 の `set_taskbar_icon(None)`）。そのままだと、タスクバーに Windows の
/// 標準のアイコンが出た（イシュー #4 の撮影）。実行ファイルに入っているアプリの
/// アイコン（`tauri-build` が埋め込む）を、大きなアイコンとして窓に設定する。
#[cfg(windows)]
mod windows_icon {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{HANDLE, LPARAM, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, LoadImageW, SendMessageW, ICON_BIG, IMAGE_ICON, LR_DEFAULTCOLOR,
        SM_CXICON, SM_CYICON, WM_SETICON,
    };

    pub fn set_big_icon(window: &tauri::WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
        let hwnd = window.hwnd()?;
        // 埋め込んだアイコンの番号（tauri-build と同じ値）
        let id = tauri::utils::platform::WINDOWS_APP_ICON_RESOURCE_ID;
        // SAFETY: 自分の実行ファイルのモジュールから、埋め込まれたアイコンを読むだけ。
        // 読んだアイコンは窓が閉じるまで使うので、解放しない（プロセスにつき1つだけ）。
        let icon: HANDLE = unsafe {
            let module = GetModuleHandleW(None)?;
            LoadImageW(
                Some(module.into()),
                PCWSTR(id as usize as *const u16),
                IMAGE_ICON,
                GetSystemMetrics(SM_CXICON),
                GetSystemMetrics(SM_CYICON),
                LR_DEFAULTCOLOR,
            )?
        };
        // SAFETY: hwnd は Tauri が作った、生きている窓。
        unsafe {
            SendMessageW(
                hwnd,
                WM_SETICON,
                Some(WPARAM(ICON_BIG as usize)),
                Some(LPARAM(icon.0 as isize)),
            );
        }
        Ok(())
    }
}
