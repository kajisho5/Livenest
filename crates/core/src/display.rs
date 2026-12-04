//! 値を画面に出すときの名前（イシュー #8）。
//!
//! 名前は定義の `read.labels`（値ごとの短い名前）と `read.unit`（数の単位）から作る。
//! OS が名前を持っている値（電源プランの名前など）は、読む口が読んだ名前を使う。
//! どれもなければ、値をそのまま出す。推測で名前を付けない。

use serde_json::Value;

use crate::items::{Item, Text};

/// 値の名前。`os_name` は、読む口が OS から読んだ名前。
pub fn value_text(item: &Item, value: &Value, os_name: Option<&str>) -> Text {
    if let Some(name) = os_name {
        return Text {
            en: name.to_string(),
            ja: name.to_string(),
        };
    }
    let key = key_of(value);
    if let Some(label) = item
        .read
        .details
        .get("labels")
        .and_then(|labels| labels.get(&key))
        .and_then(text_of)
    {
        return label;
    }
    if value.is_number() {
        if let Some(unit) = item.read.details.get("unit").and_then(text_of) {
            return Text {
                en: format!("{key}{}", unit.en),
                ja: format!("{key}{}", unit.ja),
            };
        }
    }
    Text {
        en: key.clone(),
        ja: key,
    }
}

/// 配信向けの値の名前。どれか1つでよい値（`any_of`）は1つの名前にできないので `None`。
pub fn want_text(item: &Item, want: &Value, os_name: Option<&str>) -> Option<Text> {
    if want.get("any_of").is_some() || want.is_null() {
        return None;
    }
    Some(value_text(item, want, os_name))
}

/// `labels` を引くときの鍵。文字はそのまま、数と真偽は JSON の書き方。
fn key_of(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn text_of(value: &Value) -> Option<Text> {
    serde_json::from_value(value.clone()).ok()
}
