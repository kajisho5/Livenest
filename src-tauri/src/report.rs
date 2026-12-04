//! 報告を書き出す（設計書 6.6、イシュー #14）。
//! 中身と形は中核（`livenest_core::report`）が作る。ここは読んで、利用者が選んだ場所に書くだけ。
//! 外へは送らない。何も変えない。

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use livenest_core::compare::{check, Reader};
use livenest_core::items::OsVersion;
use livenest_core::flow::read_history;
use livenest_core::record::{FileRecord, History};
use livenest_core::report::{make_report, to_html, to_json, Facts, Format, Lang, When};

use crate::look::items;

/// 既定のファイルの名前（`Livenest-report-<PCの名前>-<年月日>.html`）。PC の名前は、ファイルの名前に使える字だけ残す。
pub fn default_name(pc: Option<&str>, utc_seconds: u64, offset_minutes: i32) -> String {
    let pc: String = pc
        .unwrap_or("")
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    let pc = pc.trim_matches('-');
    let local = (utc_seconds as i64 + i64::from(offset_minutes) * 60).max(0) as u64;
    let day: String = livenest_core::record::utc_time(local)
        .chars()
        .take(10)
        .filter(|c| *c != '-')
        .collect();
    if pc.is_empty() {
        format!("Livenest-report-{day}.html")
    } else {
        format!("Livenest-report-{pc}-{day}.html")
    }
}

/// 記録を読む。ファイルがまだなければ、空の記録（何も変えていない）。
fn read_record(path: &Path) -> Result<History, String> {
    read_history(&mut FileRecord::new(path))
}

/// 読んで報告を作り、`path` に書く。種類は拡張子で決める。
pub fn write_report(path: &Path, lang: Lang, when: When, user_record: &Path) -> Result<(), String> {
    let format = path
        .extension()
        .and_then(|e| e.to_str())
        .and_then(Format::from_extension)
        .ok_or("the file name must end with .html or .json")?;
    let set = items()?;
    let user = read_record(user_record);
    let (os, facts, mut reader) = read_now()?;
    let checked = check(&set, &os, None, reader.as_mut());
    // PC全体の記録は Windows にだけある（macOS では権限つきで変えない。設計書 6.3）
    #[cfg(windows)]
    let machine = Some(
        livenest_os_windows::machine_record_file()
            .map_err(|e| format!("{e:?}"))
            .and_then(|p| read_record(&p)),
    );
    #[cfg(not(windows))]
    let machine: Option<Result<History, String>> = None;
    let report = make_report(
        &facts,
        when,
        env!("CARGO_PKG_VERSION"),
        &checked,
        machine.as_ref().map(|r| r.as_ref().map_err(Clone::clone)),
        Some(user.as_ref().map_err(Clone::clone)),
    );
    let text = match format {
        Format::Html => to_html(&report, &set, lang),
        Format::Json => to_json(&report),
    };
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// OS のバージョン、PC のこと、値を読む口。
#[cfg(windows)]
fn read_now() -> Result<(OsVersion, Facts, Box<dyn Reader>), String> {
    use livenest_os_windows::{os_label, os_version, pc_model, pc_name, WindowsReader};
    let facts = Facts { pc: pc_name(), model: pc_model(), os: os_label() };
    Ok((os_version()?, facts, Box::new(WindowsReader::new())))
}

#[cfg(target_os = "macos")]
fn read_now() -> Result<(OsVersion, Facts, Box<dyn Reader>), String> {
    use livenest_os_macos::{os_label, os_version, pc_model, pc_name, MacReader};
    let facts = Facts { pc: pc_name(), model: pc_model(), os: os_label() };
    Ok((os_version()?, facts, Box::new(MacReader::new())))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn read_now() -> Result<(OsVersion, Facts, Box<dyn Reader>), String> {
    Err("Livenest does not read settings on this OS yet".into())
}

/// いまの時刻（協定世界時の秒）。
pub fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_name_uses_safe_characters() {
        // 2026-12-04T20:00:00Z は、日本の時刻では 12 月 5 日
        let t = 1_796_414_400;
        assert_eq!(default_name(Some("Streaming PC 01"), t, 540), "Livenest-report-Streaming-PC-01-20261205.html");
        assert_eq!(default_name(Some("a/b\\c:d"), t, 0), "Livenest-report-a-b-c-d-20261204.html");
        assert_eq!(default_name(None, t, 0), "Livenest-report-20261204.html");
    }
}
