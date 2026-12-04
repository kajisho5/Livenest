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
        .run(tauri::generate_context!())
        .expect("error while running Livenest");
}
