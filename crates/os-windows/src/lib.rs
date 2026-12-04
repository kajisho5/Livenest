//! Windows で値を読む・書く。
//!
//! 中核（`livenest-core`）が決めたことを実行するだけで、自分では判断しない（設計書 8 章）。
//! 読む口は #7、書く口と権限つきの部分の起動は #10 で足した。

pub mod parse;

#[cfg(windows)]
mod elevate;
#[cfg(windows)]
mod read;
#[cfg(windows)]
mod record_folder;
#[cfg(windows)]
mod write;

#[cfg(windows)]
pub use elevate::{launch_helper, Launch, ERROR_CANCELLED};
#[cfg(windows)]
pub use read::{is_elevated, os_label, os_version, pc_model, pc_name, WindowsReader};
#[cfg(windows)]
pub use record_folder::{
    ensure_machine_record_folder, is_expected, machine_record_file, machine_record_folder,
    owner_and_access, FolderProblem, RECORD_FILE_NAME, RECORD_FOLDER_NAME, RECORD_FOLDER_SDDL,
};
#[cfg(windows)]
pub use write::WindowsWriter;
