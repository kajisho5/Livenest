//! Windows に触る部分（検証用の試作）。

use std::ffi::{c_void, OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, LocalFree, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HANDLE,
    WAIT_OBJECT_0,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW, SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TokenElevation,
    TokenIntegrityLevel, DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_ELEVATION, TOKEN_MANDATORY_LABEL,
    TOKEN_QUERY,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateDirectoryW, GetFileAttributesW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
    INVALID_FILE_ATTRIBUTES,
};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
    RegSetValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_QUERY_VALUE, KEY_SET_VALUE, KEY_WOW64_64KEY,
    REG_DWORD, REG_OPTION_NON_VOLATILE,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetExitCodeProcess, OpenProcessToken, WaitForSingleObject,
};
use windows_sys::Win32::UI::Shell::{
    FOLDERID_ProgramData, SHGetKnownFolderPath, ShellExecuteExW, SEE_MASK_FLAG_NO_UI,
    SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

/// 記録の入れ物の持ち主とアクセスの決まり。
/// 持ち主は Administrators。継承は切る。SYSTEM と Administrators は全部、Users は読むだけ。
pub const RECORD_DIR_SDDL: &str = "O:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)";
pub const RECORD_DIR_NAME: &str = "Livenest";
pub const RECORD_FILE_NAME: &str = "changes.jsonl";
const SDDL_REVISION_1: u32 = 1;

pub fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

unsafe fn from_wide_ptr(p: *const u16) -> OsString {
    let mut len = 0;
    while *p.add(len) != 0 {
        len += 1;
    }
    OsString::from_wide(std::slice::from_raw_parts(p, len))
}

fn current_token() -> Result<HANDLE, u32> {
    let mut token: HANDLE = null_mut();
    let ok = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) };
    if ok == 0 {
        return Err(unsafe { GetLastError() });
    }
    Ok(token)
}

/// いまの処理が、管理者の権限つきで動いているか。
pub fn is_elevated() -> Result<bool, u32> {
    let token = current_token()?;
    let mut info = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let mut len = 0u32;
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            &mut info as *mut _ as *mut c_void,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        )
    };
    let err = unsafe { GetLastError() };
    unsafe { CloseHandle(token) };
    if ok == 0 {
        return Err(err);
    }
    Ok(info.TokenIsElevated != 0)
}

/// 整合性レベル（0x2000 = 中、0x3000 = 高、0x4000 = システム）。
pub fn integrity_rid() -> Result<u32, u32> {
    let token = current_token()?;
    let mut buf = vec![0u8; 256];
    let mut len = 0u32;
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenIntegrityLevel,
            buf.as_mut_ptr() as *mut c_void,
            buf.len() as u32,
            &mut len,
        )
    };
    let err = unsafe { GetLastError() };
    unsafe { CloseHandle(token) };
    if ok == 0 {
        return Err(err);
    }
    let label = buf.as_ptr() as *const TOKEN_MANDATORY_LABEL;
    unsafe {
        let sid = (*label).Label.Sid;
        let count = *GetSidSubAuthorityCount(sid);
        Ok(*GetSidSubAuthority(sid, (count - 1) as u32))
    }
}

/// `%ProgramData%` の場所。環境変数ではなく、OSに聞く（環境変数は呼んだ側が変えられるため）。
pub fn program_data_dir() -> Result<PathBuf, i32> {
    let mut p: *mut u16 = null_mut();
    let hr = unsafe { SHGetKnownFolderPath(&FOLDERID_ProgramData, 0, null_mut(), &mut p) };
    if hr != 0 {
        return Err(hr);
    }
    let path = PathBuf::from(unsafe { from_wide_ptr(p) });
    unsafe { CoTaskMemFree(p as *const c_void) };
    Ok(path)
}

pub fn record_dir() -> Result<PathBuf, i32> {
    Ok(program_data_dir()?.join(RECORD_DIR_NAME))
}

/// 持ち主とアクセスの決まりを、SDDL の文字列で読む。
pub fn read_owner_and_dacl(path: &Path) -> Result<String, u32> {
    let w = wide(path.as_os_str());
    let mut sd: PSECURITY_DESCRIPTOR = null_mut();
    let info = OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION;
    let rc = unsafe {
        GetNamedSecurityInfoW(
            w.as_ptr(),
            SE_FILE_OBJECT,
            info,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            &mut sd,
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(rc);
    }
    let mut s: *mut u16 = null_mut();
    let ok = unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            sd,
            SDDL_REVISION_1,
            info,
            &mut s,
            null_mut(),
        )
    };
    let err = unsafe { GetLastError() };
    let out = if ok != 0 {
        Ok(unsafe { from_wide_ptr(s) }.to_string_lossy().into_owned())
    } else {
        Err(err)
    };
    unsafe {
        if !s.is_null() {
            LocalFree(s as *mut c_void);
        }
        LocalFree(sd);
    }
    out
}

/// 読んだ SDDL が決まりどおりか。
/// 「AI」（自動継承の印）は、あってもなくても与える権利は変わらないので、どちらも通す。
pub fn record_dir_sddl_is_expected(actual: &str) -> bool {
    actual == RECORD_DIR_SDDL || actual == RECORD_DIR_SDDL.replacen("D:P(", "D:PAI(", 1)
}

#[derive(Debug)]
pub enum RecordDirError {
    /// すでにあって、持ち主かアクセスの決まりが違う（ふつうの利用者が先に作った、など）。
    Unsafe(String),
    Os { what: &'static str, code: u32 },
}

/// 記録の入れ物を用意する。
/// - 無ければ、決まりの持ち主とアクセスで作る
/// - 有れば、決まりどおりかを確かめる。違えば使わない（＝記録が書けないので、何も変えない）
pub fn ensure_record_dir(dir: &Path) -> Result<String, RecordDirError> {
    let w = wide(dir.as_os_str());
    let attrs = unsafe { GetFileAttributesW(w.as_ptr()) };
    if attrs == INVALID_FILE_ATTRIBUTES {
        let sddl = wide(OsStr::new(RECORD_DIR_SDDL));
        let mut sd: PSECURITY_DESCRIPTOR = null_mut();
        let ok = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut sd,
                null_mut(),
            )
        };
        if ok == 0 {
            return Err(RecordDirError::Os { what: "parse SDDL", code: unsafe { GetLastError() } });
        }
        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        };
        let ok = unsafe { CreateDirectoryW(w.as_ptr(), &sa) };
        let err = unsafe { GetLastError() };
        unsafe { LocalFree(sd) };
        if ok == 0 {
            return Err(RecordDirError::Os { what: "create record folder", code: err });
        }
    } else if attrs & FILE_ATTRIBUTE_DIRECTORY == 0 || attrs & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(RecordDirError::Unsafe("it is not a plain folder".into()));
    }
    // 作った直後も、もとからあった場合も、同じ確かめを通す。
    let actual = read_owner_and_dacl(dir)
        .map_err(|code| RecordDirError::Os { what: "read owner and access list", code })?;
    if !record_dir_sddl_is_expected(&actual) {
        return Err(RecordDirError::Unsafe(actual));
    }
    Ok(actual)
}

fn open_hklm(key: &str, access: u32, create: bool) -> Result<HKEY, u32> {
    let w = wide(OsStr::new(key));
    let mut h: HKEY = null_mut();
    let rc = unsafe {
        if create {
            RegCreateKeyExW(
                HKEY_LOCAL_MACHINE,
                w.as_ptr(),
                0,
                null(),
                REG_OPTION_NON_VOLATILE,
                access | KEY_WOW64_64KEY,
                null(),
                &mut h,
                null_mut(),
            )
        } else {
            RegOpenKeyExW(HKEY_LOCAL_MACHINE, w.as_ptr(), 0, access | KEY_WOW64_64KEY, &mut h)
        }
    };
    if rc != ERROR_SUCCESS {
        return Err(rc);
    }
    Ok(h)
}

/// 値を読む。キーか値が無ければ `None`。
pub fn read_dword(key: &str, name: &str) -> Result<Option<u32>, u32> {
    let h = match open_hklm(key, KEY_QUERY_VALUE, false) {
        Ok(h) => h,
        Err(ERROR_FILE_NOT_FOUND) => return Ok(None),
        Err(e) => return Err(e),
    };
    let wname = wide(OsStr::new(name));
    let mut ty = 0u32;
    let mut data = 0u32;
    let mut len = 4u32;
    let rc = unsafe {
        RegQueryValueExW(
            h,
            wname.as_ptr(),
            null(),
            &mut ty,
            &mut data as *mut u32 as *mut u8,
            &mut len,
        )
    };
    unsafe { RegCloseKey(h) };
    match rc {
        ERROR_SUCCESS if ty == REG_DWORD && len == 4 => Ok(Some(data)),
        ERROR_SUCCESS => Err(13), // ERROR_INVALID_DATA: 型が違う
        ERROR_FILE_NOT_FOUND => Ok(None),
        e => Err(e),
    }
}

pub fn write_dword(key: &str, name: &str, value: u32) -> Result<(), u32> {
    let h = open_hklm(key, KEY_SET_VALUE, true)?;
    let wname = wide(OsStr::new(name));
    let rc = unsafe {
        RegSetValueExW(h, wname.as_ptr(), 0, REG_DWORD, &value as *const u32 as *const u8, 4)
    };
    unsafe { RegCloseKey(h) };
    if rc != ERROR_SUCCESS {
        return Err(rc);
    }
    Ok(())
}

pub fn delete_value(key: &str, name: &str) -> Result<(), u32> {
    let h = open_hklm(key, KEY_SET_VALUE, false)?;
    let wname = wide(OsStr::new(name));
    let rc = unsafe { RegDeleteValueW(h, wname.as_ptr()) };
    unsafe { RegCloseKey(h) };
    match rc {
        ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
        e => Err(e),
    }
}

#[derive(Debug)]
pub enum LaunchOutcome {
    /// 起動できなかった（権限の確認で断られた、禁止されている、など）。権限つきの部分は動いていない。
    NotStarted { last_error: u32 },
    Exited { code: u32 },
    TimedOut,
}

/// 権限つきの部分を、OSの権限の確認（UAC）を通して起動し、終わるまで待つ。
pub fn launch_elevated(helper: &Path, params: &str, timeout_ms: u32) -> LaunchOutcome {
    let verb = wide(OsStr::new("runas"));
    let file = wide(helper.as_os_str());
    let params = wide(OsStr::new(params));
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = params.as_ptr();
    info.nShow = SW_HIDE;
    let ok = unsafe { ShellExecuteExW(&mut info) };
    if ok == 0 {
        return LaunchOutcome::NotStarted { last_error: unsafe { GetLastError() } };
    }
    if info.hProcess.is_null() {
        return LaunchOutcome::NotStarted { last_error: 0 };
    }
    let waited = unsafe { WaitForSingleObject(info.hProcess, timeout_ms) };
    let outcome = if waited == WAIT_OBJECT_0 {
        let mut code = 0u32;
        unsafe { GetExitCodeProcess(info.hProcess, &mut code) };
        LaunchOutcome::Exited { code }
    } else {
        LaunchOutcome::TimedOut
    };
    unsafe { CloseHandle(info.hProcess) };
    outcome
}
