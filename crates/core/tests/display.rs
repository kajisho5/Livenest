//! 値の名前のテスト（イシュー #8）。

use livenest_core::display::{value_text, want_text};
use livenest_core::items::{ItemSet, Text};
use serde_json::{json, Value};

fn item_with_read(read: Value, want: Value) -> ItemSet {
    let item = json!({
        "id": "win.power.sample",
        "os": { "family": "windows", "min_build": 22000, "max_build": null },
        "title": { "en": "Sample", "ja": "見本" },
        "why": { "en": "For the sample.", "ja": "見本のため。" },
        "source": [{ "url": "https://learn.microsoft.com/sample", "checked": "2026-12-04", "official": true,
                     "says": { "en": "It exists.", "ja": "ある。" } }],
        "read": read,
        "want": { "value": want, "profiles": { "streamer": want, "video-playout": want, "audio-playout": want } },
        "apply": { "kind": "manual", "steps": { "en": "Open Settings.", "ja": "設定を開く。" } },
        "revert": null,
        "needs": { "admin": { "read": false, "apply": false }, "restart": "none" },
        "risk": { "en": "None.", "ja": "ない。" }
    });
    let text = item.to_string();
    ItemSet::load([("win.power.sample.json", text.as_str())]).unwrap()
}

fn t(en: &str, ja: &str) -> Text {
    Text {
        en: en.into(),
        ja: ja.into(),
    }
}

#[test]
fn labels_units_and_plain_values() {
    let set = item_with_read(
        json!({ "kind": "power-setting",
                "labels": { "0": { "en": "Never", "ja": "なし（止めない）" } },
                "unit": { "en": " seconds", "ja": " 秒" } }),
        json!(0),
    );
    let item = &set.items()[0];
    assert_eq!(
        value_text(item, &json!(0), None),
        t("Never", "なし（止めない）")
    );
    assert_eq!(
        value_text(item, &json!(1800), None),
        t("1800 seconds", "1800 秒")
    );
    assert_eq!(
        value_text(item, &json!("x"), Some("High performance")),
        t("High performance", "High performance")
    );

    let set = item_with_read(
        json!({ "kind": "system-parameter", "labels": { "false": { "en": "Off", "ja": "無効" } } }),
        json!(false),
    );
    let item = &set.items()[0];
    assert_eq!(value_text(item, &json!(false), None), t("Off", "無効"));
    // 名前のない値は、そのまま出す
    assert_eq!(value_text(item, &json!(true), None), t("true", "true"));
}

#[test]
fn a_choice_of_values_has_no_single_name() {
    let set = item_with_read(
        json!({ "kind": "registry" }),
        json!({ "any_of": ["NTP", "NT5DS"] }),
    );
    let item = &set.items()[0];
    assert_eq!(want_text(item, &item.want.value, None), None);
    assert_eq!(want_text(item, &json!("NTP"), None), Some(t("NTP", "NTP")));
}
