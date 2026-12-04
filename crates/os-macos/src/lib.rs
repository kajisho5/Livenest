//! macOS で値を読む。
//!
//! 中核（`livenest-core`）が決めたことを実行するだけで、自分では判断しない（設計書 8 章）。
//! 読む口は #13 で足した。macOS では当面、何も変えない（設計書 6.2・6.5。
//! 管理者の権限が要る項目は手で行う項目にしてあり、いまの定義には自動で変える項目がない）。

pub mod pmset;

#[cfg(target_os = "macos")]
mod read;

#[cfg(target_os = "macos")]
pub use read::{os_label, os_version, pc_model, pc_name, MacReader};
