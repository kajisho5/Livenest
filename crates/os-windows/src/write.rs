//! Windows で値を書く（イシュー #10）。
//!
//! - 中核が作った許可（[`WritePermit`]）の値を、定義の `apply` に書かれた口で書くだけ。自分では何も決めない
//! - 書けたかどうかは中核が読み直して確かめる。ここでは、OS が返した失敗を理由つきで返す
//! - 書き込みの口はこのファイルの中にだけ置く（自動確認で確かめる）

use std::ffi::c_void;

use serde_json::Value;
use windows::core::{BOOL, GUID, HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Power::{PowerSetActiveScheme, PowerWriteACValueIndex};
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY, HKEY_LOCAL_MACHINE,
    KEY_QUERY_VALUE, KEY_SET_VALUE, KEY_WOW64_64KEY, REG_DWORD, REG_VALUE_TYPE,
};
use windows::Win32::System::Services::{
    ChangeServiceConfig2W, ChangeServiceConfigW, CloseServiceHandle, OpenSCManagerW, OpenServiceW,
    ENUM_SERVICE_TYPE, SC_MANAGER_CONNECT, SERVICE_CHANGE_CONFIG,
    SERVICE_CONFIG_DELAYED_AUTO_START_INFO, SERVICE_DELAYED_AUTO_START_INFO, SERVICE_ERROR,
    SERVICE_NO_CHANGE, SERVICE_START_TYPE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETSCREENSAVEACTIVE,
};

use livenest_core::items::{ApplyKind, Item, ReadKind};
use livenest_core::plan::{WritePermit, Writer};

use crate::parse::{guid, read_str, service_start_type};
use crate::read::active_scheme;

/// Windows の書く口。
#[derive(Debug, Default)]
pub struct WindowsWriter;

impl WindowsWriter {
    pub fn new() -> Self {
        WindowsWriter
    }
}

impl Writer for WindowsWriter {
    fn write(&mut self, permit: &WritePermit<'_>) -> Result<(), String> {
        let item = permit.item();
        if permit.device().is_some() {
            return Err(format!(
                "{}: writing to one device is not supported",
                item.id
            ));
        }
        let value = permit.value();
        match item.apply.kind {
            ApplyKind::PowerSetting => write_power_setting(item, value, permit.container()),
            ApplyKind::PowerActiveScheme => write_active_scheme(value),
            ApplyKind::Registry => write_registry(item, value),
            ApplyKind::SystemParameter => write_system_parameter(item, value),
            ApplyKind::Service => write_service(item, value),
            ApplyKind::Manual => Err(format!("{} is changed by hand", item.id)),
        }
    }
}

fn win32(what: &str, code: WIN32_ERROR) -> Result<(), String> {
    if code == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(format!(
            "{what} returned error {}: {}",
            code.0,
            windows::core::Error::from(code.to_hresult()).message()
        ))
    }
}

fn number(value: &Value) -> Result<u32, String> {
    value
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| format!("{value} is not a whole number from 0 to 4294967295"))
}

/// 電源プランの中の、電源につないでいるときの値。中核が記録に書いた電源プラン（`container`）に書き、プランを有効にし直して効かせる。
/// そのプランが、いま有効なプランと違えば書かない（ほかのプランを変えず、有効なプランも切り替えない。設計書 6.4）。
fn write_power_setting(item: &Item, value: &Value, container: Option<&str>) -> Result<(), String> {
    if item.read.kind != ReadKind::PowerSetting {
        return Err(format!("{}: read.kind is not power-setting", item.id));
    }
    let subgroup = GUID::from_u128(guid(read_str(item, "subgroup")?)?);
    let setting = GUID::from_u128(guid(read_str(item, "setting")?)?);
    if read_str(item, "line")? != "ac" {
        return Err(format!("{}: only read.line 'ac' is supported", item.id));
    }
    let index = number(value)?;
    let container =
        container.ok_or_else(|| format!("{}: the permit does not name a power plan", item.id))?;
    let scheme = GUID::from_u128(guid(container)?);
    let active =
        active_scheme().map_err(|e| format!("cannot read the active power plan: {e:?}"))?;
    if active != scheme {
        return Err(format!(
            "{}: the active power plan is not the one in the record ({container}); nothing written",
            item.id
        ));
    }
    unsafe {
        win32(
            "PowerWriteACValueIndex",
            PowerWriteACValueIndex(None, &scheme, Some(&subgroup), Some(&setting), index),
        )?;
        win32(
            "PowerSetActiveScheme",
            PowerSetActiveScheme(None, Some(&scheme)),
        )
    }
}

fn write_active_scheme(value: &Value) -> Result<(), String> {
    let text = value
        .as_str()
        .ok_or_else(|| format!("{value} is not a power plan GUID"))?;
    let scheme = GUID::from_u128(guid(text)?);
    unsafe {
        win32(
            "PowerSetActiveScheme",
            PowerSetActiveScheme(None, Some(&scheme)),
        )
    }
}

/// `HKLM` の `REG_DWORD`。値がもとからあるところにだけ書く（キーも値も作らない。定義の `apply.when_absent`）。
/// 値があるかは、書く直前に確かめる（中核の読み直しとの間に消されても、作らない）。
fn write_registry(item: &Item, value: &Value) -> Result<(), String> {
    if read_str(item, "hive")? != "HKLM" {
        return Err(format!("{}: only HKLM is written", item.id));
    }
    if read_str(item, "type")? != "REG_DWORD" {
        return Err(format!("{}: only REG_DWORD is written", item.id));
    }
    let key = HSTRING::from(read_str(item, "key")?);
    let name = HSTRING::from(read_str(item, "name")?);
    let data = number(value)?.to_le_bytes();
    unsafe {
        let mut handle = HKEY::default();
        // キーがなければ開けずに失敗する（作らない）
        win32(
            "RegOpenKeyExW",
            RegOpenKeyExW(
                HKEY_LOCAL_MACHINE,
                &key,
                None,
                KEY_QUERY_VALUE | KEY_SET_VALUE | KEY_WOW64_64KEY,
                &mut handle,
            ),
        )?;
        // RegSetValueExW は、値がなければ作ってしまう。書く直前に、値があって REG_DWORD であることを確かめる
        let mut kind = REG_VALUE_TYPE::default();
        let present = RegQueryValueExW(handle, &name, None, Some(&mut kind), None, None);
        let written = if present == ERROR_FILE_NOT_FOUND {
            Err(format!("{}: the value is not there; Livenest does not create it", item.id))
        } else if present != ERROR_SUCCESS {
            win32("RegQueryValueExW", present)
        } else if kind != REG_DWORD {
            Err(format!("{}: the value is not a REG_DWORD; Livenest does not change its type", item.id))
        } else {
            win32(
                "RegSetValueExW",
                RegSetValueExW(handle, &name, None, REG_DWORD, Some(&data)),
            )
        };
        let _ = RegCloseKey(handle);
        written
    }
}

/// サービスの開始の種類。サービス コントロール マネージャーの関数で変える（レジストリを直に書かない）。
/// 変えるのは開始の種類と、自動のときの遅延開始の印だけ。サービスを止めたり始めたりはしない（次の起動から効く）。
/// サービスがなければ開けずに失敗する（作らない）。
fn write_service(item: &Item, value: &Value) -> Result<(), String> {
    if item.read.kind != ReadKind::Service {
        return Err(format!("{}: read.kind is not service", item.id));
    }
    let name = HSTRING::from(read_str(item, "name")?);
    let wanted = value
        .as_str()
        .ok_or_else(|| format!("{value} is not a service start type"))?;
    let (start_type, delayed) = service_start_type(wanted)
        .ok_or_else(|| format!("'{wanted}' is not a service start type Livenest writes"))?;
    unsafe {
        let manager = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT)
            .map_err(|e| format!("OpenSCManagerW failed: {e}"))?;
        let written = match OpenServiceW(manager, &name, SERVICE_CHANGE_CONFIG) {
            Err(e) => Err(format!("OpenServiceW failed: {e}")),
            Ok(service) => {
                let done = ChangeServiceConfigW(
                    service,
                    ENUM_SERVICE_TYPE(SERVICE_NO_CHANGE),
                    SERVICE_START_TYPE(start_type),
                    SERVICE_ERROR(SERVICE_NO_CHANGE),
                    PCWSTR::null(),
                    PCWSTR::null(),
                    None,
                    PCWSTR::null(),
                    PCWSTR::null(),
                    PCWSTR::null(),
                    PCWSTR::null(),
                )
                .map_err(|e| format!("ChangeServiceConfigW failed: {e}"))
                .and_then(|()| match delayed {
                    None => Ok(()),
                    Some(on) => {
                        let info = SERVICE_DELAYED_AUTO_START_INFO {
                            fDelayedAutostart: BOOL::from(on),
                        };
                        ChangeServiceConfig2W(
                            service,
                            SERVICE_CONFIG_DELAYED_AUTO_START_INFO,
                            Some(&info as *const _ as *const c_void),
                        )
                        .map_err(|e| format!("ChangeServiceConfig2W failed: {e}"))
                    }
                });
                let _ = CloseServiceHandle(service);
                done
            }
        };
        let _ = CloseServiceHandle(manager);
        written
    }
}

/// スクリーン セーバーを使うか。サインインしている利用者の設定に保存し、ほかのアプリに知らせる。
fn write_system_parameter(item: &Item, value: &Value) -> Result<(), String> {
    let action = item
        .apply
        .details
        .get("action")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{}: apply.action is missing", item.id))?;
    if action != "SPI_SETSCREENSAVEACTIVE" {
        return Err(format!(
            "{}: apply.action '{action}' is not supported",
            item.id
        ));
    }
    let on = value
        .as_bool()
        .ok_or_else(|| format!("{value} is not true or false"))?;
    unsafe {
        SystemParametersInfoW(
            SPI_SETSCREENSAVEACTIVE,
            BOOL::from(on).0 as u32,
            None,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .map_err(|e| format!("SystemParametersInfoW(SPI_SETSCREENSAVEACTIVE) failed: {e}"))
}
