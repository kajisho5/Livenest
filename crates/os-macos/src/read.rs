//! macOS で値を読む口。ふつうの権限で、定義に書かれた読み方だけを動かす（イシュー #13）。

use std::process::Command;

use livenest_core::compare::{ReadResult, Reader, Reading, Unread};
use livenest_core::items::{Item, MacVersion, OsVersion, ReadKind};

use crate::pmset;

/// `pmset` は決まった場所のものだけを使う（`PATH` に左右されない）。
const PMSET: &str = "/usr/bin/pmset";
const SW_VERS: &str = "/usr/bin/sw_vers";
const SCUTIL: &str = "/usr/sbin/scutil";
const SYSCTL: &str = "/usr/sbin/sysctl";

/// コマンドを動かし、標準出力を返す。終了コードが 0 でなければ、理由を返す。
/// 出力の言葉を M0 で確かめたときと同じにするため、`LC_ALL=C` で動かす。
fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let shown = format!("{} {}", program, args.join(" "));
    let output = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .map_err(|e| format!("{shown} could not be started: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!("{shown} exited with {}: {}", output.status, err.trim()));
    }
    String::from_utf8(output.stdout).map_err(|_| format!("{shown} printed text that is not UTF-8"))
}

/// macOS のバージョン（`sw_vers -productVersion`）。
pub fn os_version() -> Result<OsVersion, String> {
    let text = run(SW_VERS, &["-productVersion"])?;
    let version = MacVersion::parse(text.trim())
        .ok_or_else(|| format!("'{}' is not a macOS version", text.trim()))?;
    Ok(OsVersion::Macos { version })
}

/// 画面に出す OS の名前（「macOS 15.8.2」）。
pub fn os_label() -> Result<String, String> {
    let name = run(SW_VERS, &["-productName"])?;
    let version = run(SW_VERS, &["-productVersion"])?;
    Ok(format!("{} {}", name.trim(), version.trim()))
}

/// Mac の名前（「共有」設定のコンピュータ名。`scutil --get ComputerName`）。
pub fn pc_name() -> Result<String, String> {
    let name = run(SCUTIL, &["--get", "ComputerName"])?;
    let name = name.trim();
    if name.is_empty() {
        return Err("the computer name is empty".to_string());
    }
    Ok(name.to_string())
}

/// 機種の識別子（`sysctl -n hw.model`。例：`Mac15,12`）。報告に書く（設計書 6.6）。
/// 根拠：https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man3/sysctl.3.html
/// （`HW_MODEL`：The machine model）
pub fn pc_model() -> Result<String, String> {
    let model = run(SYSCTL, &["-n", "hw.model"])?;
    let model = model.trim();
    if model.is_empty() {
        return Err("hw.model is empty".to_string());
    }
    Ok(model.to_string())
}

/// 読む口。`pmset` の出力は、1 回の「見る」の中で 1 度だけ読む。
#[derive(Default)]
pub struct MacReader {
    cap: Option<Result<String, String>>,
    custom: Option<Result<String, String>>,
}

impl MacReader {
    pub fn new() -> MacReader {
        MacReader::default()
    }

    fn pmset_item(&mut self, item: &Item) -> ReadResult {
        let spec = match pmset::spec(item) {
            Ok(spec) => spec,
            Err(why) => return ReadResult::Failed(Unread::Error(why)),
        };
        let cap = self
            .cap
            .get_or_insert_with(|| run(PMSET, &["-g", "cap"]))
            .clone();
        let custom = self
            .custom
            .get_or_insert_with(|| run(PMSET, &["-g", "custom"]))
            .clone();
        match (cap, custom) {
            (Ok(cap), Ok(custom)) => pmset::read_setting(&spec, &cap, &custom),
            (Err(why), _) | (_, Err(why)) => ReadResult::Failed(Unread::Error(why)),
        }
    }
}

impl Reader for MacReader {
    fn read(&mut self, item: &Item) -> Reading {
        if item.needs.admin.read {
            // macOS では当面、管理者の権限を求めない（設計書 6.5）。権限なしで読んだふりをしない
            return Reading::Single(ReadResult::Failed(Unread::NeedsAdmin));
        }
        Reading::Single(match item.read.kind {
            ReadKind::PmsetCustom => self.pmset_item(item),
            other => ReadResult::Failed(Unread::Error(format!(
                "Livenest does not read {other:?} on macOS"
            ))),
        })
    }
}
