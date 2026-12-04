//! 権限つきの部分を、OS の権限の確認（UAC）を通して起動する（設計書 6.5、イシュー #10）。
//!
//! - 起動は `ShellExecuteExW` の `runas`。渡すのは計画ファイルの場所と、その指紋（SHA-256）だけ
//! - 起動できなかったとき（断られた、禁止されている）は、権限つきの部分は動いていないので、何も変わっていない
//! - 結果は終了コードと記録で返る

use std::path::Path;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, GetLastError, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows::Win32::UI::Shell::{
    ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS,
    SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

use crate::parse::quote_argument;

/// 利用者が権限の確認で「いいえ」を押したときの番号（`ERROR_CANCELLED`）。
pub const ERROR_CANCELLED: u32 = 1223;

/// 起動の結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launch {
    /// 起動できなかった。権限つきの部分は動いていないので、何も変わっていない。`error` は `GetLastError` の番号
    NotStarted { error: u32 },
    /// 終わった。終了コードの意味は `livenest_core::helper::HelperExit`
    Exited { code: u32 },
    /// 待つ時間を過ぎても終わらなかった。何が変わったかは記録を読むまで分からない
    StillRunning,
    /// 起動したが、終了コードを得られなかった。何が変わったかは記録を読むまで分からない
    NoExitCode { error: u32 },
}

impl Launch {
    /// 利用者が権限の確認で断ったか。
    pub fn declined(&self) -> bool {
        matches!(self, Launch::NotStarted { error } if *error == ERROR_CANCELLED)
    }
}

/// 権限つきの部分を `runas` で起動し、終わるまで（最長 `timeout_ms`）待つ。
pub fn launch_helper(helper: &Path, plan: &Path, sha256: &str, timeout_ms: u32) -> Launch {
    let verb = HSTRING::from("runas");
    let file = HSTRING::from(helper.as_os_str());
    let parameters = HSTRING::from(format!(
        "--plan {} --sha256 {}",
        quote_argument(&plan.to_string_lossy()),
        sha256
    ));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(parameters.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        if ShellExecuteExW(&mut info).is_err() {
            return Launch::NotStarted {
                error: GetLastError().0,
            };
        }
        if info.hProcess.is_invalid() {
            return Launch::NotStarted { error: 0 };
        }
        let waited = WaitForSingleObject(info.hProcess, timeout_ms);
        let outcome = if waited == WAIT_OBJECT_0 {
            let mut code = 0u32;
            match GetExitCodeProcess(info.hProcess, &mut code) {
                Ok(()) => Launch::Exited { code },
                Err(_) => Launch::NoExitCode {
                    error: GetLastError().0,
                },
            }
        } else {
            Launch::StillRunning
        };
        let _ = CloseHandle(info.hProcess);
        outcome
    }
}
