//! Windows で、いまの値を読む（イシュー #7）。
//!
//! - 定義の `read` に書かれた読み方だけを行う。読み方の種類は M0 で決まったもの（`docs/verification/windows-items.md`）
//! - ふつうの権限で動く。`needs.admin.read` の項目は、権限がなければ読まずに「管理者の権限が要る」を返す
//! - 会社の管理で決められた設定は `read.policy` の見分け方で「管理されている」を返す（M0 の 7 章）
//! - 書き込みは1つもしない。失敗は理由つきで返し、既定の値で埋めない

use std::ffi::c_void;

use livenest_core::compare::{DeviceReading, ReadResult, Reader, Reading, Unread};
use livenest_core::items::{Item, OsVersion, ReadKind};
use serde_json::{json, Value};
use windows::core::{BSTR, GUID, HSTRING, PCWSTR, PWSTR};
use windows::Wdk::System::SystemServices::RtlGetVersion;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{
    CloseHandle, LocalFree, ERROR_ACCESS_DENIED, ERROR_ACCESS_DISABLED_BY_POLICY,
    ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_ITEMS, ERROR_SERVICE_DOES_NOT_EXIST, ERROR_SUCCESS, HANDLE, HLOCAL, LPARAM, PROPERTYKEY,
    RECT, WIN32_ERROR,
};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW,
};
use windows::Win32::Media::Audio::{
    eAll, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Com::StructuredStorage::{
    PropVariantClear, PropVariantToStringAlloc, PROPVARIANT,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoSetProxyBlanket, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
    RPC_C_IMP_LEVEL_IMPERSONATE, STGM_READ,
};
use windows::Win32::System::Power::{
    GetPwrCapabilities, PowerEnumerate, PowerGetActiveScheme, PowerReadACValueIndex,
    PowerReadFriendlyName, PowerSettingAccessCheck, ACCESS_ACTIVE_SCHEME,
    ACCESS_AC_POWER_SETTING_INDEX, ACCESS_SCHEME, SYSTEM_POWER_CAPABILITIES,
};
use windows::Win32::System::Registry::{
    RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_ROUTINE_FLAGS, RRF_RT_ANY,
    RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
};
use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
use windows::Win32::System::Services::{
    CloseServiceHandle, OpenSCManagerW, OpenServiceW, QueryServiceConfig2W, QueryServiceConfigW,
    QUERY_SERVICE_CONFIGW, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_AUTO_START,
    SERVICE_CONFIG_DELAYED_AUTO_START_INFO, SERVICE_DELAYED_AUTO_START_INFO, SERVICE_QUERY_CONFIG,
};
use windows::Win32::System::SystemInformation::{
    ComputerNameDnsHostname, GetComputerNameExW, OSVERSIONINFOW,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::System::Variant::{
    VariantClear, VariantToUInt32, VARIANT, VT_EMPTY, VT_NULL, VT_UI4,
};
use windows::Win32::System::Wmi::{
    IWbemClassObject, IWbemLocator, IWbemServices, WbemLocator, WBEM_FLAG_FORWARD_ONLY,
    WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_INFINITE,
};
use windows::Win32::UI::HiDpi::{
    GetDpiForMonitor, SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    MDT_EFFECTIVE_DPI,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETSCREENSAVEACTIVE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

use crate::parse::{guid, guid_text, property_key, read_str, scale_percent, service_start_name};

/// 機種（製造元と型番）。WMI の `Win32_ComputerSystem` の `Manufacturer` と `Model`（報告、設計書 6.6）。
/// 根拠：https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/win32-computersystem
/// どちらも空なら読めなかったとする。推測で埋めない。
pub fn pc_model() -> Result<String, String> {
    let why = |u: Unread| match u {
        Unread::Error(text) => text,
        other => format!("{other:?}"),
    };
    let _com = Com::start().map_err(why)?;
    let services = wmi_connect("root\\cimv2").map_err(why)?;
    let rows = unsafe {
        services.ExecQuery(
            &BSTR::from("WQL"),
            &BSTR::from("SELECT Manufacturer, Model FROM Win32_ComputerSystem"),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
        )
    }
    .map_err(|e| format!("the query for Win32_ComputerSystem failed: {e}"))?;
    let mut row: [Option<IWbemClassObject>; 1] = [None];
    let mut returned = 0u32;
    let hr = unsafe { rows.Next(WBEM_INFINITE, &mut row, &mut returned) };
    if hr.is_err() {
        return Err(format!(
            "reading Win32_ComputerSystem failed: {}",
            windows::core::Error::from(hr)
        ));
    }
    let row = row[0]
        .take()
        .filter(|_| returned == 1)
        .ok_or("Win32_ComputerSystem returned nothing")?;
    let maker = wmi_text(&row, "Manufacturer").map_err(why)?.unwrap_or_default();
    let model = wmi_text(&row, "Model").map_err(why)?.unwrap_or_default();
    let text = format!("{} {}", maker.trim(), model.trim()).trim().to_string();
    if text.is_empty() {
        Err("Win32_ComputerSystem has no Manufacturer or Model".into())
    } else {
        Ok(text)
    }
}

/// 動いている Windows のビルド番号。読めなければ理由を返す。
pub fn os_version() -> Result<OsVersion, String> {
    let mut info = OSVERSIONINFOW {
        dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    // RtlGetVersion はアプリのマニフェストに関わらず本当のバージョンを返す
    let status = unsafe { RtlGetVersion(&mut info) };
    if status.is_ok() {
        Ok(OsVersion::Windows {
            build: info.dwBuildNumber,
        })
    } else {
        Err(format!("RtlGetVersion failed: 0x{:08X}", status.0))
    }
}

/// PC の名前（ホスト名）。読めなければ理由を返す。
pub fn pc_name() -> Result<String, String> {
    let mut size = 0u32;
    // 1回目は要る大きさを知るためだけに呼ぶ（失敗するのが決まり）
    let _ = unsafe { GetComputerNameExW(ComputerNameDnsHostname, None, &mut size) };
    let mut buffer = vec![0u16; size as usize + 1];
    unsafe {
        GetComputerNameExW(
            ComputerNameDnsHostname,
            Some(PWSTR(buffer.as_mut_ptr())),
            &mut size,
        )
    }
    .map_err(|e| format!("GetComputerNameExW failed: {e}"))?;
    String::from_utf16(&buffer[..size as usize])
        .map_err(|_| "the PC name is not valid UTF-16".into())
}

/// 画面に出す OS の名前。クライアントの Windows はビルド番号で 10 と 11 を分ける（11 は 22000 から）。
/// サーバーなどはレジストリの製品名をそのまま出す。読めなければ理由を返す。
pub fn os_label() -> Result<String, String> {
    let build = match os_version()? {
        OsVersion::Windows { build } => build,
        OsVersion::Macos { .. } => return Err("not Windows".into()),
    };
    let key = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    let text = |name: &str| match registry_value("HKLM", key, name, "REG_SZ") {
        Ok(Some(Value::String(text))) => Ok(text),
        Ok(_) => Err(format!("{name} is not there")),
        Err(why) => Err(format!("{name}: {why:?}")),
    };
    if text("InstallationType")? == "Client" {
        Ok(if build >= 22000 {
            "Windows 11"
        } else {
            "Windows 10"
        }
        .to_string())
    } else {
        text("ProductName")
    }
}

/// いまのプロセスが管理者の権限で動いているか。分からなければ理由を返す。
pub fn is_elevated() -> Result<bool, String> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)
            .map_err(|e| format!("OpenProcessToken failed: {e}"))?;
        let mut elevation = TOKEN_ELEVATION::default();
        let mut size = 0u32;
        let result = GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut c_void),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        );
        let _ = CloseHandle(token);
        result.map_err(|e| format!("GetTokenInformation failed: {e}"))?;
        Ok(elevation.TokenIsElevated != 0)
    }
}

/// Windows の読む口。
pub struct WindowsReader {
    /// 管理者の権限で動いているか。分からなければ、その理由
    elevated: Result<bool, String>,
}

impl WindowsReader {
    pub fn new() -> Self {
        WindowsReader {
            elevated: is_elevated(),
        }
    }
}

impl Default for WindowsReader {
    fn default() -> Self {
        Self::new()
    }
}

impl Reader for WindowsReader {
    fn read(&mut self, item: &Item) -> Reading {
        if item.needs.admin.read {
            // 権限がないときは読まない。欠けた一覧を「読めた」と出さないため（M0 の記録）。
            // 機材ごとの項目でも、機材の一覧を作らずに1つの「分からない」で返す
            let failed = match &self.elevated {
                Ok(true) => None,
                Ok(false) => Some(Unread::NeedsAdmin),
                Err(why) => Some(Unread::Error(why.clone())),
            };
            if let Some(why) = failed {
                return Reading::Single(ReadResult::Failed(why));
            }
        }
        match item.read.kind {
            ReadKind::PowerSetting => Reading::Single(single(read_power_setting(item))),
            ReadKind::PowerActiveScheme => Reading::Single(single(read_active_scheme(item))),
            ReadKind::PowerCapability => Reading::Single(single(read_power_capability(item))),
            ReadKind::Registry => Reading::Single(single(read_registry_item(item))),
            ReadKind::SystemParameter => Reading::Single(single(read_system_parameter(item))),
            ReadKind::Service => Reading::Single(read_service(item)),
            ReadKind::DisplayScale => devices(read_display_scales()),
            ReadKind::AudioEndpointProperty => devices(read_audio_endpoints(item)),
            ReadKind::NetworkAdapterPower => devices(read_network_adapters()),
            ReadKind::PmsetCustom | ReadKind::None => Reading::Single(ReadResult::Failed(
                Unread::Error(format!("Windows cannot read {:?}", item.read.kind)),
            )),
        }
    }

    fn value_name(&mut self, item: &Item, value: &Value) -> Option<String> {
        // 電源プランは、Windows が持っているプランの名前で出す（GUID を出さない）
        if item.read.kind != ReadKind::PowerActiveScheme {
            return None;
        }
        let scheme = GUID::from_u128(guid(value.as_str()?).ok()?);
        scheme_name(&scheme)
    }

    /// 電源プランの中の設定は、いま有効な電源プランに入っている（設計書 6.3 の `container`）
    fn container(&mut self, item: &Item) -> Result<Option<String>, Unread> {
        if item.read.kind != ReadKind::PowerSetting {
            return Ok(None);
        }
        Ok(Some(to_text(&active_scheme()?)))
    }

    fn container_name(&mut self, item: &Item, container: &str) -> Option<String> {
        if item.read.kind != ReadKind::PowerSetting {
            return None;
        }
        let scheme = GUID::from_u128(guid(container).ok()?);
        scheme_name(&scheme)
    }
}

/// 電源プランの名前。この PC にないプランなら `None`。
fn scheme_name(scheme: &GUID) -> Option<String> {
    let mut size = 0u32;
    let code = unsafe { PowerReadFriendlyName(None, Some(scheme), None, None, None, &mut size) };
    if code != ERROR_SUCCESS || size < 2 {
        return None;
    }
    let mut buffer = vec![0u8; size as usize];
    let code = unsafe {
        PowerReadFriendlyName(
            None,
            Some(scheme),
            None,
            None,
            Some(buffer.as_mut_ptr()),
            &mut size,
        )
    };
    if code != ERROR_SUCCESS {
        return None;
    }
    let wide: Vec<u16> = buffer
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| u16::from_le_bytes(pair))
        .take_while(|&c| c != 0)
        .collect();
    String::from_utf16(&wide)
        .ok()
        .filter(|name| !name.is_empty())
}

/// 1つの値の項目の結果。定義の誤りなど、読む前に分かった失敗も理由つきで返す。
fn single(result: Result<ReadResult, Unread>) -> ReadResult {
    result.unwrap_or_else(ReadResult::Failed)
}

/// 機材ごとの項目の結果。一覧そのものを作れなかったときは、1つの「分からない」で返す。
fn devices(result: Result<Vec<DeviceReading>, Unread>) -> Reading {
    match result {
        Ok(list) => Reading::Devices(list),
        Err(why) => Reading::Single(ReadResult::Failed(why)),
    }
}

fn error(text: impl Into<String>) -> Unread {
    Unread::Error(text.into())
}

fn win32(what: &str, code: WIN32_ERROR) -> Unread {
    if code == ERROR_ACCESS_DENIED {
        Unread::NeedsAdmin
    } else {
        error(format!("{what} returned error {}", code.0))
    }
}

fn definition(text: String) -> Unread {
    error(text)
}

// ---- 電源 ----

pub(crate) fn active_scheme() -> Result<GUID, Unread> {
    unsafe {
        let mut pointer: *mut GUID = std::ptr::null_mut();
        let code = PowerGetActiveScheme(None, &mut pointer);
        if code != ERROR_SUCCESS {
            return Err(win32("PowerGetActiveScheme", code));
        }
        let scheme = *pointer;
        LocalFree(Some(HLOCAL(pointer as *mut c_void)));
        Ok(scheme)
    }
}

fn to_text(value: &GUID) -> String {
    guid_text(value.to_u128())
}

/// 電源の設定が会社の管理で決められているか（`PowerSettingAccessCheck` が 1260）。
fn power_managed(item: &Item, setting: Option<&GUID>) -> Result<bool, Unread> {
    let Some(policy) = item.read.details.get("policy").filter(|p| !p.is_null()) else {
        return Ok(false);
    };
    if policy.get("kind").and_then(Value::as_str) != Some("power-setting-access-check") {
        return Err(definition(
            "read.policy.kind is not power-setting-access-check".into(),
        ));
    }
    let (flag, target) = match setting {
        Some(setting) => (ACCESS_AC_POWER_SETTING_INDEX, Some(setting as *const GUID)),
        None => (ACCESS_ACTIVE_SCHEME, None),
    };
    let code = unsafe { PowerSettingAccessCheck(flag, target) };
    if code == ERROR_SUCCESS {
        Ok(false)
    } else if code == ERROR_ACCESS_DISABLED_BY_POLICY {
        Ok(true)
    } else {
        // 管理されているか分からないので、値も出さない
        Err(win32("PowerSettingAccessCheck", code))
    }
}

fn read_power_setting(item: &Item) -> Result<ReadResult, Unread> {
    let subgroup =
        GUID::from_u128(guid(read_str(item, "subgroup").map_err(definition)?).map_err(definition)?);
    let setting =
        GUID::from_u128(guid(read_str(item, "setting").map_err(definition)?).map_err(definition)?);
    if read_str(item, "line").map_err(definition)? != "ac" {
        return Err(definition("only read.line 'ac' is supported".into()));
    }
    let managed = power_managed(item, Some(&setting))?;
    let scheme = active_scheme()?;
    let mut value = 0u32;
    let code = unsafe {
        PowerReadACValueIndex(
            None,
            Some(&scheme),
            Some(&subgroup),
            Some(&setting),
            &mut value,
        )
    };
    if code == ERROR_FILE_NOT_FOUND {
        // この PC にない設定（定義の not_applicable_when。M0 で、無い設定には 2 が返ることを確かめた）
        return Ok(ReadResult::NotApplicable);
    }
    if code != ERROR_SUCCESS {
        // ほかの失敗（権限など）は「当てはまらない」にしない。読めなかったとして理由を出す
        return Err(win32("PowerReadACValueIndex", code));
    }
    Ok(wrap(json!(value), managed))
}

fn wrap(value: Value, managed: bool) -> ReadResult {
    if managed {
        ReadResult::Managed(value)
    } else {
        ReadResult::Value(value)
    }
}

/// この PC にある電源プランの一覧。
fn power_schemes() -> Result<Vec<GUID>, Unread> {
    let mut list = Vec::new();
    for index in 0.. {
        let mut buffer = GUID::zeroed();
        let mut size = size_of::<GUID>() as u32;
        let code = unsafe {
            PowerEnumerate(
                None,
                None,
                None,
                ACCESS_SCHEME,
                index,
                Some(&mut buffer as *mut GUID as *mut u8),
                &mut size,
            )
        };
        if code == ERROR_NO_MORE_ITEMS {
            break;
        }
        if code != ERROR_SUCCESS {
            return Err(win32("PowerEnumerate", code));
        }
        list.push(buffer);
    }
    Ok(list)
}

fn read_active_scheme(item: &Item) -> Result<ReadResult, Unread> {
    // 配信向けのプランがこの PC のプランの一覧にない（定義の not_applicable_when）
    let wanted = item
        .want
        .value
        .as_str()
        .ok_or_else(|| definition("want.value of power-active-scheme must be a GUID".into()))?;
    let wanted = guid(wanted).map_err(definition)?;
    if !power_schemes()?.iter().any(|g| g.to_u128() == wanted) {
        return Ok(ReadResult::NotApplicable);
    }
    let managed = power_managed(item, None)?;
    let scheme = active_scheme()?;
    Ok(wrap(json!(to_text(&scheme)), managed))
}

fn read_power_capability(item: &Item) -> Result<ReadResult, Unread> {
    let field = read_str(item, "field").map_err(definition)?;
    let mut caps = SYSTEM_POWER_CAPABILITIES::default();
    if !unsafe { GetPwrCapabilities(&mut caps) } {
        return Err(error(format!(
            "GetPwrCapabilities failed: {}",
            windows::core::Error::from_thread()
        )));
    }
    match field {
        "HiberFilePresent" => Ok(ReadResult::Value(json!(caps.HiberFilePresent))),
        other => Err(definition(format!("read.field '{other}' is not supported"))),
    }
}

// ---- レジストリ ----

/// レジストリの値。値もキーもなければ `None`。
fn registry_value(hive: &str, key: &str, name: &str, kind: &str) -> Result<Option<Value>, Unread> {
    let root: HKEY = match hive {
        "HKLM" => HKEY_LOCAL_MACHINE,
        "HKCU" => HKEY_CURRENT_USER,
        other => return Err(definition(format!("hive '{other}' is not supported"))),
    };
    let flags: REG_ROUTINE_FLAGS = match kind {
        "REG_DWORD" => RRF_RT_REG_DWORD,
        "REG_SZ" => RRF_RT_REG_SZ,
        "any" => RRF_RT_ANY,
        other => {
            return Err(definition(format!(
                "registry type '{other}' is not supported"
            )))
        }
    };
    let key = HSTRING::from(key);
    let name = HSTRING::from(name);
    let mut size = 0u32;
    let code = unsafe { RegGetValueW(root, &key, &name, flags, None, None, Some(&mut size)) };
    if code == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if code != ERROR_SUCCESS {
        return Err(win32("RegGetValueW", code));
    }
    if kind == "any" {
        // ポリシーの置き場所に値があるかだけを見る
        return Ok(Some(Value::Null));
    }
    let mut data = vec![0u8; size as usize];
    let code = unsafe {
        RegGetValueW(
            root,
            &key,
            &name,
            flags,
            None,
            Some(data.as_mut_ptr() as *mut c_void),
            Some(&mut size),
        )
    };
    if code == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if code != ERROR_SUCCESS {
        return Err(win32("RegGetValueW", code));
    }
    data.truncate(size as usize);
    if kind == "REG_DWORD" {
        let bytes: [u8; 4] = data
            .get(..4)
            .and_then(|b| b.try_into().ok())
            .ok_or_else(|| error("RegGetValueW returned less than 4 bytes for a REG_DWORD"))?;
        return Ok(Some(json!(u32::from_le_bytes(bytes))));
    }
    let wide: Vec<u16> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| u16::from_le_bytes(pair))
        .take_while(|&c| c != 0)
        .collect();
    String::from_utf16(&wide)
        .map(|text| Some(json!(text)))
        .map_err(|_| error("the registry value is not valid UTF-16"))
}

/// レジストリの項目が会社の管理で決められているか（`read.policy` の置き場所に値がある）。
fn registry_managed(item: &Item) -> Result<bool, Unread> {
    let Some(policy) = item.read.details.get("policy").filter(|p| !p.is_null()) else {
        return Ok(false);
    };
    if policy.get("kind").and_then(Value::as_str) != Some("registry") {
        return Err(definition("read.policy.kind is not registry".into()));
    }
    let place = policy
        .get("registry")
        .ok_or_else(|| definition("read.policy has no registry".into()))?;
    let field = |name: &str| {
        place
            .get(name)
            .and_then(Value::as_str)
            .ok_or_else(|| definition(format!("read.policy.registry has no {name}")))
    };
    Ok(registry_value(field("hive")?, field("key")?, field("name")?, "any")?.is_some())
}

fn read_registry_item(item: &Item) -> Result<ReadResult, Unread> {
    let managed = registry_managed(item)?;
    let value = registry_value(
        read_str(item, "hive").map_err(definition)?,
        read_str(item, "key").map_err(definition)?,
        read_str(item, "name").map_err(definition)?,
        read_str(item, "type").map_err(definition)?,
    )?;
    match value {
        Some(value) => Ok(wrap(value, managed)),
        // 値がない。「無効」などと推測しない
        None => Err(Unread::NoValue),
    }
}

// ---- サービス ----

/// サービスの開始の種類。サービス コントロール マネージャーに、設定を見るだけの権限で聞く（管理者の権限は要らない）。
/// サービスがこのPCになければ「当てはまらない」。
fn read_service(item: &Item) -> ReadResult {
    let name = match read_str(item, "name") {
        Ok(name) => HSTRING::from(name),
        Err(e) => return ReadResult::Failed(definition(e)),
    };
    unsafe {
        let manager = match OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) {
            Ok(h) => h,
            Err(e) => return ReadResult::Failed(service_error("OpenSCManagerW", &e)),
        };
        let result = match OpenServiceW(manager, &name, SERVICE_QUERY_CONFIG) {
            Err(e) if e.code() == ERROR_SERVICE_DOES_NOT_EXIST.to_hresult() => {
                ReadResult::NotApplicable
            }
            Err(e) => ReadResult::Failed(service_error("OpenServiceW", &e)),
            Ok(service) => {
                let read = service_start(service);
                let _ = CloseServiceHandle(service);
                match read {
                    Ok(value) => ReadResult::Value(value),
                    Err(why) => ReadResult::Failed(why),
                }
            }
        };
        let _ = CloseServiceHandle(manager);
        result
    }
}

unsafe fn service_start(service: SC_HANDLE) -> Result<Value, Unread> {
    // 1回目で大きさを聞き、2回目で読む
    let mut needed = 0u32;
    let _ = unsafe { QueryServiceConfigW(service, None, 0, &mut needed) };
    if needed == 0 {
        return Err(error("QueryServiceConfigW did not say how much room it needs"));
    }
    // QUERY_SERVICE_CONFIGW の並びに合わせて、8 バイトごとにそろえた入れ物を使う
    let mut buffer = vec![0u64; (needed as usize).div_ceil(8)];
    let config = buffer.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW;
    unsafe { QueryServiceConfigW(service, Some(config), (buffer.len() * 8) as u32, &mut needed) }
        .map_err(|e| service_error("QueryServiceConfigW", &e))?;
    let start_type = unsafe { (*config).dwStartType.0 };
    let delayed = if start_type == SERVICE_AUTO_START.0 {
        let mut info = SERVICE_DELAYED_AUTO_START_INFO::default();
        let bytes = unsafe {
            std::slice::from_raw_parts_mut(
                &mut info as *mut _ as *mut u8,
                std::mem::size_of::<SERVICE_DELAYED_AUTO_START_INFO>(),
            )
        };
        unsafe {
            QueryServiceConfig2W(
                service,
                SERVICE_CONFIG_DELAYED_AUTO_START_INFO,
                Some(bytes),
                &mut needed,
            )
        }
        .map_err(|e| service_error("QueryServiceConfig2W", &e))?;
        info.fDelayedAutostart.as_bool()
    } else {
        false
    };
    service_start_name(start_type, delayed)
        .map(|name| json!(name))
        .ok_or_else(|| error(format!("the service start type {start_type} is not one Livenest knows")))
}

fn service_error(what: &str, e: &windows::core::Error) -> Unread {
    if e.code() == ERROR_ACCESS_DENIED.to_hresult() {
        Unread::NeedsAdmin
    } else {
        error(format!("{what} failed: {e}"))
    }
}

// ---- 画面の設定 ----

fn read_system_parameter(item: &Item) -> Result<ReadResult, Unread> {
    let action = read_str(item, "action").map_err(definition)?;
    if action != "SPI_GETSCREENSAVEACTIVE" {
        return Err(definition(format!(
            "read.action '{action}' is not supported"
        )));
    }
    let managed = registry_managed(item)?;
    let mut active = windows::core::BOOL::default();
    unsafe {
        SystemParametersInfoW(
            SPI_GETSCREENSAVEACTIVE,
            0,
            Some(&mut active as *mut _ as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .map_err(|e| {
        error(format!(
            "SystemParametersInfoW(SPI_GETSCREENSAVEACTIVE) failed: {e}"
        ))
    })?;
    Ok(wrap(json!(active.as_bool()), managed))
}

// ---- 画面ごとの拡大率 ----

unsafe extern "system" fn collect_monitor(
    monitor: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> windows::core::BOOL {
    let list = unsafe { &mut *(data.0 as *mut Vec<HMONITOR>) };
    list.push(monitor);
    true.into()
}

fn read_display_scales() -> Result<Vec<DeviceReading>, Unread> {
    let mut monitors: Vec<HMONITOR> = Vec::new();
    // 画面ごとの値を受け取るために、この間だけスレッドの DPI の扱いを切り替える
    let old = unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let listed = unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(collect_monitor),
            LPARAM(&mut monitors as *mut Vec<HMONITOR> as isize),
        )
    };
    let result = if !listed.as_bool() {
        Err(error("EnumDisplayMonitors failed"))
    } else {
        Ok(monitors.iter().map(|&m| read_monitor(m)).collect())
    };
    if !old.is_invalid() {
        unsafe { SetThreadDpiAwarenessContext(old) };
    }
    result
}

fn read_monitor(monitor: HMONITOR) -> DeviceReading {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    let named = unsafe { GetMonitorInfoW(monitor, &mut info as *mut _ as *mut MONITORINFO) };
    let name = if named.as_bool() {
        let end = info
            .szDevice
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(info.szDevice.len());
        String::from_utf16_lossy(&info.szDevice[..end])
    } else {
        String::new()
    };
    let (mut x, mut y) = (0u32, 0u32);
    let result = if name.is_empty() {
        ReadResult::Failed(error("GetMonitorInfoW failed"))
    } else {
        match unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) } {
            Ok(()) => ReadResult::Value(json!(scale_percent(x))),
            Err(e) => ReadResult::Failed(error(format!("GetDpiForMonitor failed: {e}"))),
        }
    };
    DeviceReading {
        key: name.clone(),
        label: name,
        result,
    }
}

// ---- COM ----

/// このスレッドで COM を使う間だけ持つ。自分で始めたときだけ終える。
struct Com {
    started: bool,
}

impl Com {
    fn start() -> Result<Com, Unread> {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if hr.is_ok() {
            Ok(Com { started: true })
        } else if hr == windows::Win32::Foundation::RPC_E_CHANGED_MODE {
            // すでに別の形で始まっている。そのまま使い、終えない
            Ok(Com { started: false })
        } else {
            Err(error(format!(
                "CoInitializeEx failed: {}",
                windows::core::Error::from(hr)
            )))
        }
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.started {
            unsafe { CoUninitialize() };
        }
    }
}

// ---- 音の機材 ----

fn pwstr_text(text: PWSTR) -> Result<String, Unread> {
    let result = unsafe { text.to_string() }.map_err(|_| error("the text is not valid UTF-16"));
    unsafe { CoTaskMemFree(Some(text.0 as *const c_void)) };
    result
}

fn read_audio_endpoints(item: &Item) -> Result<Vec<DeviceReading>, Unread> {
    let (id, pid) =
        property_key(read_str(item, "property_key").map_err(definition)?).map_err(definition)?;
    let key = PROPERTYKEY {
        fmtid: GUID::from_u128(id),
        pid,
    };
    let _com = Com::start()?;
    let enumerator: IMMDeviceEnumerator =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
            .map_err(|e| error(format!("cannot create MMDeviceEnumerator: {e}")))?;
    // 定義の filter：再生と録音（eAll）、使える状態（DEVICE_STATE_ACTIVE）
    let collection = unsafe { enumerator.EnumAudioEndpoints(eAll, DEVICE_STATE_ACTIVE) }
        .map_err(|e| error(format!("EnumAudioEndpoints failed: {e}")))?;
    let count =
        unsafe { collection.GetCount() }.map_err(|e| error(format!("GetCount failed: {e}")))?;
    let mut list = Vec::new();
    for index in 0..count {
        let device =
            unsafe { collection.Item(index) }.map_err(|e| error(format!("Item failed: {e}")))?;
        let id = pwstr_text(
            unsafe { device.GetId() }.map_err(|e| error(format!("GetId failed: {e}")))?,
        )?;
        let (label, result) = match unsafe { device.OpenPropertyStore(STGM_READ) } {
            Ok(store) => (friendly_name(&store), endpoint_value(&store, &key)),
            Err(e) => (
                String::new(),
                ReadResult::Failed(error(format!("OpenPropertyStore failed: {e}"))),
            ),
        };
        let label = if label.is_empty() { id.clone() } else { label };
        list.push(DeviceReading {
            key: id,
            label,
            result,
        });
    }
    Ok(list)
}

fn friendly_name(store: &IPropertyStore) -> String {
    let Ok(mut value) = (unsafe { store.GetValue(&PKEY_Device_FriendlyName) }) else {
        return String::new();
    };
    let text = unsafe { PropVariantToStringAlloc(&value) }
        .ok()
        .and_then(|p| pwstr_text(p).ok())
        .unwrap_or_default();
    unsafe {
        let _ = PropVariantClear(&mut value);
    }
    text
}

fn endpoint_value(store: &IPropertyStore, key: &PROPERTYKEY) -> ReadResult {
    let mut value: PROPVARIANT = match unsafe { store.GetValue(key) } {
        Ok(value) => value,
        Err(e) => {
            return ReadResult::Failed(error(format!("IPropertyStore::GetValue failed: {e}")))
        }
    };
    let result = unsafe {
        let inner = &value.Anonymous.Anonymous;
        if inner.vt == VT_EMPTY {
            // 機材に値が入っていない。「分からない」と出す（定義の values.empty）
            ReadResult::Failed(Unread::NoValue)
        } else if inner.vt == VT_UI4 {
            ReadResult::Value(json!(inner.Anonymous.ulVal))
        } else {
            ReadResult::Failed(error(format!("unexpected value type {}", inner.vt.0)))
        }
    };
    unsafe {
        let _ = PropVariantClear(&mut value);
    }
    result
}

// ---- ネットワーク アダプター ----

/// WMI の名前空間につなぐ。COM は呼ぶ側が始めておく。
fn wmi_connect(namespace: &str) -> Result<IWbemServices, Unread> {
    let locator: IWbemLocator =
        unsafe { CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| error(format!("cannot create WbemLocator: {e}")))?;
    let services = unsafe {
        locator.ConnectServer(
            &BSTR::from(namespace),
            &BSTR::new(),
            &BSTR::new(),
            &BSTR::new(),
            0,
            &BSTR::new(),
            None,
        )
    }
    .map_err(|e| error(format!("cannot connect to {namespace}: {e}")))?;
    unsafe {
        CoSetProxyBlanket(
            &services,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            PCWSTR::null(),
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )
    }
    .map_err(|e| error(format!("CoSetProxyBlanket failed: {e}")))?;
    Ok(services)
}

fn read_network_adapters() -> Result<Vec<DeviceReading>, Unread> {
    let _com = Com::start()?;
    let services = wmi_connect("root\\StandardCimv2")?;
    let rows = unsafe {
        services.ExecQuery(
            &BSTR::from("WQL"),
            &BSTR::from(
                "SELECT InstanceID, Name, InterfaceDescription, AllowComputerToTurnOffDevice FROM MSFT_NetAdapterPowerManagementSettingData",
            ),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
        )
    }
    .map_err(|e| error(format!("the query for MSFT_NetAdapterPowerManagementSettingData failed: {e}")))?;
    let mut list = Vec::new();
    loop {
        let mut row: [Option<IWbemClassObject>; 1] = [None];
        let mut returned = 0u32;
        let hr = unsafe { rows.Next(WBEM_INFINITE, &mut row, &mut returned) };
        if hr.is_err() {
            return Err(error(format!(
                "reading the adapters failed: {}",
                windows::core::Error::from(hr)
            )));
        }
        let Some(row) = row[0].take().filter(|_| returned == 1) else {
            break;
        };
        let key = wmi_text(&row, "InstanceID")?.filter(|id| !id.is_empty());
        let name = wmi_text(&row, "Name")?.unwrap_or_default();
        let label = match wmi_text(&row, "InterfaceDescription")? {
            Some(description) if !description.is_empty() => format!("{name} ({description})"),
            _ => name,
        };
        // 機器を見分ける ID がなければ、どの機器か決められないので、値を出さない（変える対象にもならない）
        let Some(key) = key else {
            list.push(DeviceReading {
                key: format!("(no InstanceID) {}", list.len() + 1),
                label,
                result: ReadResult::Failed(error("this adapter has no InstanceID".to_string())),
            });
            continue;
        };
        // 0 は「対応していない」（当てはまらない）。値なしは「分からない」（M0 の 8 章）
        let result = match wmi_number(&row, "AllowComputerToTurnOffDevice") {
            Ok(Some(0)) => ReadResult::NotApplicable,
            Ok(Some(value)) => ReadResult::Value(json!(value)),
            Ok(None) => ReadResult::Failed(Unread::NoValue),
            Err(why) => ReadResult::Failed(why),
        };
        list.push(DeviceReading { key, label, result });
    }
    Ok(list)
}

fn wmi_get(row: &IWbemClassObject, name: &str) -> Result<VARIANT, Unread> {
    let mut value = VARIANT::default();
    unsafe { row.Get(&HSTRING::from(name), 0, &mut value, None, None) }
        .map_err(|e| error(format!("cannot read {name}: {e}")))?;
    Ok(value)
}

fn is_empty(value: &VARIANT) -> bool {
    let vt = unsafe { value.Anonymous.Anonymous.vt };
    vt == VT_EMPTY || vt == VT_NULL
}

fn wmi_text(row: &IWbemClassObject, name: &str) -> Result<Option<String>, Unread> {
    let mut value = wmi_get(row, name)?;
    let text = if is_empty(&value) {
        Ok(None)
    } else {
        unsafe { windows::Win32::System::Variant::VariantToStringAlloc(&value) }
            .map_err(|e| error(format!("{name} is not text: {e}")))
            .and_then(pwstr_text)
            .map(Some)
    };
    unsafe {
        let _ = VariantClear(&mut value);
    }
    text
}

fn wmi_number(row: &IWbemClassObject, name: &str) -> Result<Option<u32>, Unread> {
    let mut value = wmi_get(row, name)?;
    let number = if is_empty(&value) {
        Ok(None)
    } else {
        unsafe { VariantToUInt32(&value) }
            .map(Some)
            .map_err(|e| error(format!("{name} is not a number: {e}")))
    };
    unsafe {
        let _ = VariantClear(&mut value);
    }
    number
}
