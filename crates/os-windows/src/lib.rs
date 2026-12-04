//! Windows で値を読む・書く。
//!
//! 中核（`livenest-core`）が決めたことを実行するだけで、自分では判断しない（設計書 8 章）。
//! 読む口は #7、書く口は #10 で足す。

pub mod parse;

#[cfg(windows)]
mod read;

#[cfg(windows)]
pub use read::{is_elevated, os_label, os_version, pc_name, WindowsReader};
