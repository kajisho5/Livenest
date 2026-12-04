//! PC全体の設定の記録の入れ物（設計書 6.3・6.5、イシュー #10）。
//!
//! - 場所は `%ProgramData%\Livenest\changes.jsonl`。場所は環境変数ではなく OS に聞く（呼んだ側が環境変数を変えられるため）
//! - 入れ物は権限つきの部分が作る。持ち主は Administrators、継承は切り、SYSTEM と Administrators は全部、Users は読むだけ
//! - すでにあって、持ち主かアクセスの決まりが違うとき（ふつうの利用者が先に作った、など）は使わない。
//!   記録が書けないので、何も変えない（M0 の実験 5。`docs/verification/elevation.md`）

use std::ffi::c_void;
use std::path::{Path, PathBuf};

use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::{LocalFree, ERROR_SUCCESS, HLOCAL};
use windows::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW, SDDL_REVISION_1,
    SE_FILE_OBJECT,
};
use windows::Win32::Security::{
    DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR,
    SECURITY_ATTRIBUTES,
};
use windows::Win32::Storage::FileSystem::{
    CreateDirectoryW, GetFileAttributesW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
    INVALID_FILE_ATTRIBUTES,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{FOLDERID_ProgramData, SHGetKnownFolderPath, KF_FLAG_DEFAULT};

/// 入れ物の持ち主とアクセスの決まり（M0 の実験 6 で作れたもの）。
pub const RECORD_FOLDER_SDDL: &str =
    "O:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)";
/// 入れ物の名前。
pub const RECORD_FOLDER_NAME: &str = "Livenest";
/// 記録のファイルの名前。
pub const RECORD_FILE_NAME: &str = "changes.jsonl";

/// 入れ物を使えない理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderProblem {
    /// すでにあって、持ち主かアクセスの決まりが違う。読めた決まり（SDDL）か、違うものの説明
    Unsafe(String),
    /// OS が失敗を返した
    Os(String),
}

/// `%ProgramData%\Livenest`。
pub fn machine_record_folder() -> Result<PathBuf, FolderProblem> {
    unsafe {
        let pointer = SHGetKnownFolderPath(&FOLDERID_ProgramData, KF_FLAG_DEFAULT, None)
            .map_err(|e| FolderProblem::Os(format!("SHGetKnownFolderPath(ProgramData): {e}")))?;
        let text = pointer.to_string();
        CoTaskMemFree(Some(pointer.0 as *const c_void));
        let text = text.map_err(|e| FolderProblem::Os(format!("ProgramData path: {e}")))?;
        Ok(PathBuf::from(text).join(RECORD_FOLDER_NAME))
    }
}

/// `%ProgramData%\Livenest\changes.jsonl`。
pub fn machine_record_file() -> Result<PathBuf, FolderProblem> {
    Ok(machine_record_folder()?.join(RECORD_FILE_NAME))
}

/// 入れ物の持ち主とアクセスの決まりを SDDL で読む。
pub fn owner_and_access(path: &Path) -> Result<String, FolderProblem> {
    let name = HSTRING::from(path.as_os_str());
    let info = OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION;
    unsafe {
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        let code = GetNamedSecurityInfoW(
            &name,
            SE_FILE_OBJECT,
            info,
            None,
            None,
            None,
            None,
            &mut descriptor,
        );
        if code != ERROR_SUCCESS {
            return Err(FolderProblem::Os(format!(
                "GetNamedSecurityInfoW returned error {}",
                code.0
            )));
        }
        let mut text = PWSTR::null();
        let converted = ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor,
            SDDL_REVISION_1,
            info,
            &mut text,
            None,
        );
        let result = match converted {
            Ok(()) => text
                .to_string()
                .map_err(|e| FolderProblem::Os(format!("SDDL text: {e}"))),
            Err(e) => Err(FolderProblem::Os(format!(
                "ConvertSecurityDescriptorToStringSecurityDescriptorW: {e}"
            ))),
        };
        if !text.is_null() {
            LocalFree(Some(HLOCAL(text.0 as *mut c_void)));
        }
        LocalFree(Some(HLOCAL(descriptor.0)));
        result
    }
}

/// 読んだ決まりが作るときの決まりと同じか。
/// 「AI」（自動で継承した印）は、あってもなくても与える権利は変わらないので、どちらも通す（M0 の記録）。
pub fn is_expected(sddl: &str) -> bool {
    sddl == RECORD_FOLDER_SDDL || sddl == RECORD_FOLDER_SDDL.replacen("D:P(", "D:PAI(", 1)
}

/// 入れ物を用意する。なければ決まりどおりに作る。あれば決まりどおりかを確かめ、違えば使わない。
pub fn ensure_machine_record_folder(folder: &Path) -> Result<(), FolderProblem> {
    let name = HSTRING::from(folder.as_os_str());
    unsafe {
        let attributes = GetFileAttributesW(&name);
        if attributes == INVALID_FILE_ATTRIBUTES {
            let sddl = HSTRING::from(RECORD_FOLDER_SDDL);
            let mut descriptor = PSECURITY_DESCRIPTOR::default();
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                &sddl,
                SDDL_REVISION_1,
                &mut descriptor,
                None,
            )
            .map_err(|e| FolderProblem::Os(format!("SDDL: {e}")))?;
            let attributes = SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: descriptor.0,
                bInheritHandle: false.into(),
            };
            let created = CreateDirectoryW(&name, Some(&attributes));
            LocalFree(Some(HLOCAL(descriptor.0)));
            created.map_err(|e| FolderProblem::Os(format!("CreateDirectoryW: {e}")))?;
        } else if attributes & FILE_ATTRIBUTE_DIRECTORY.0 == 0
            || attributes & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0
        {
            return Err(FolderProblem::Unsafe(
                "it is not a plain folder (a file or a link)".to_string(),
            ));
        }
    }
    // 作った直後も、もとからあったときも、同じ確かめを通す
    let actual = owner_and_access(folder)?;
    if is_expected(&actual) {
        Ok(())
    } else {
        Err(FolderProblem::Unsafe(actual))
    }
}
