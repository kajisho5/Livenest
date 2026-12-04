//! `pmset -g cap` と `pmset -g custom` の出力を読む。OS に依らないので、どこでもテストできる。
//!
//! 読み方は、M0 で確かめたもの（`docs/verification/macos-items.md` の 3 章・4 章、
//! `scripts/verify/macos-items/verify_items.py`）と同じにしてある。

use std::collections::BTreeMap;

use livenest_core::compare::{ReadResult, Unread};
use livenest_core::items::Item;
use serde_json::Value;

/// 定義に書いてよい読むコマンド。これ以外のコマンドは動かさない。
pub const CUSTOM_COMMAND: &str = "pmset -g custom";
pub const CAPABILITY_COMMAND: &str = "pmset -g cap";

/// 出力を、見出し（`AC Power:` など）ごとの行に分ける。見出しは行頭に空白がなく、`:` で終わる行。
pub fn sections(text: &str) -> BTreeMap<String, Vec<String>> {
    let mut result: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let trimmed = line.trim_end();
        if !line.starts_with([' ', '\t']) && trimmed.ends_with(':') {
            let name = trimmed[..trimmed.len() - 1].to_string();
            result.entry(name.clone()).or_default();
            current = Some(name);
        } else if let Some(name) = &current {
            if let Some(lines) = result.get_mut(name) {
                lines.push(line.trim().to_string());
            }
        }
    }
    result
}

/// 定義の `read` の欄（`power_source`・`setting`・`command`・`capability_command`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    pub power_source: String,
    pub setting: String,
}

/// 定義から読み方を取り出す。コマンドが決めたものと違えば、読まない。
pub fn spec(item: &Item) -> Result<Spec, String> {
    let text = |name: &str| {
        item.read
            .details
            .get(name)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("the definition has no read.{name}"))
    };
    if text("command")? != CUSTOM_COMMAND {
        return Err(format!("read.command must be '{CUSTOM_COMMAND}'"));
    }
    if text("capability_command")? != CAPABILITY_COMMAND {
        return Err(format!("read.capability_command must be '{CAPABILITY_COMMAND}'"));
    }
    Ok(Spec {
        power_source: text("power_source")?.to_string(),
        setting: text("setting")?.to_string(),
    })
}

/// 2 つの出力から、1 つの設定の値を読む。
///
/// - `pmset -g cap` に、その電源のまとまりがないか、設定の名前がない：当てはまらない
/// - `pmset -g custom` の、その電源のまとまりに「名前 値」の行があり、値が数：その値
/// - それ以外：読めない（理由つき）。推測で埋めない
pub fn read_setting(spec: &Spec, cap: &str, custom: &str) -> ReadResult {
    let source = &spec.power_source;
    let setting = &spec.setting;
    let capabilities = sections(cap);
    let Some(names) = capabilities.get(&format!("Capabilities for {source}")) else {
        return ReadResult::NotApplicable;
    };
    if !names.iter().any(|name| name == setting) {
        return ReadResult::NotApplicable;
    }
    for line in sections(custom).get(source.as_str()).into_iter().flatten() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() == 2 && parts[0] == setting {
            return match parts[1].parse::<i64>() {
                Ok(number) => ReadResult::Value(Value::from(number)),
                Err(_) => ReadResult::Failed(Unread::Error(format!(
                    "'{setting}' has a value that is not a number: {}",
                    parts[1]
                ))),
            };
        }
    }
    ReadResult::Failed(Unread::Error(format!(
        "'{setting}' is a capability of this Mac but is not shown under '{source}:' in pmset -g custom"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `macos-15`（Apple シリコン）の実際の出力（`docs/verification/macos-items.md` の 4 章）。
    const CAP_ARM: &str = "Capabilities for AC Power:\n displaysleep\n disksleep\n sleep\n standby\n powernap\n ttyskeepawake\n tcpkeepalive\n";
    const CUSTOM_ARM: &str = "AC Power:\n Sleep On Power Button 1\n standby              0\n powernap             1\n ttyskeepawake        1\n displaysleep         0\n sleep                0\n tcpkeepalive         1\n disksleep            0\n";

    fn spec(setting: &str) -> Spec {
        Spec {
            power_source: "AC Power".into(),
            setting: setting.into(),
        }
    }

    #[test]
    fn a_listed_setting_is_read_as_a_number() {
        assert_eq!(
            read_setting(&spec("powernap"), CAP_ARM, CUSTOM_ARM),
            ReadResult::Value(Value::from(1))
        );
        assert_eq!(
            read_setting(&spec("sleep"), CAP_ARM, CUSTOM_ARM),
            ReadResult::Value(Value::from(0))
        );
    }

    #[test]
    fn a_setting_this_mac_does_not_have_does_not_apply() {
        assert_eq!(
            read_setting(&spec("autorestart"), CAP_ARM, CUSTOM_ARM),
            ReadResult::NotApplicable
        );
        assert_eq!(
            read_setting(&spec("sleep"), "Capabilities for Battery Power:\n sleep\n", CUSTOM_ARM),
            ReadResult::NotApplicable
        );
    }

    #[test]
    fn a_setting_missing_from_the_values_is_not_guessed() {
        let custom = "AC Power:\n sleep 0\nBattery Power:\n powernap 1\n";
        assert!(matches!(
            read_setting(&spec("powernap"), CAP_ARM, custom),
            ReadResult::Failed(Unread::Error(_))
        ));
        let custom = "AC Power:\n powernap on\n";
        assert!(matches!(
            read_setting(&spec("powernap"), CAP_ARM, custom),
            ReadResult::Failed(Unread::Error(_))
        ));
    }

    #[test]
    fn the_value_is_read_from_the_ac_power_section_only() {
        let custom = "Battery Power:\n sleep 1\nAC Power:\n sleep 0\n";
        assert_eq!(
            read_setting(&spec("sleep"), CAP_ARM, custom),
            ReadResult::Value(Value::from(0))
        );
    }

    #[test]
    fn a_name_with_spaces_does_not_match_a_shorter_name() {
        let custom = "AC Power:\n Sleep On Power Button 1\n";
        assert!(matches!(
            read_setting(&spec("Sleep"), "Capabilities for AC Power:\n Sleep\n", custom),
            ReadResult::Failed(_)
        ));
    }
}
