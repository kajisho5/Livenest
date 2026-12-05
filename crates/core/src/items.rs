//! 項目の定義（`items/` の JSON）の読み込みと検査（設計書 5.1、イシュー #5）。
//!
//! - 定義はソースの中に書き込まない。呼ぶ側がファイルの名前と中身を渡す
//! - 決まりに合わない定義が1つでもあれば、組（[`ItemSet`]）ごと読み込まない。警告だけで読み込むことはしない
//! - OS とバージョンの範囲で、当てはまる項目を選ぶ。範囲の外の項目は「分からない」と出すために残す（設計書 10 章）

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{self, Deserializer};
use serde::Deserialize;
use serde_json::{Map, Value};

/// 英語と日本語の文。どちらも空ではない。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub en: String,
    pub ja: String,
}

/// 項目の定義1つ。欄は設計書 5.1 のとおり。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub os: OsRange,
    pub title: Text,
    pub why: Text,
    pub source: Vec<Source>,
    pub read: Read,
    pub want: Want,
    pub apply: Apply,
    #[serde(deserialize_with = "present")]
    pub revert: Option<Revert>,
    pub needs: Needs,
    pub risk: Text,
    #[serde(default)]
    pub each: Option<Each>,
}

/// 当てはまる OS と、バージョンの範囲。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "family", rename_all = "lowercase", deny_unknown_fields)]
pub enum OsRange {
    /// Windows。ビルド番号の範囲。上限なしは `null`
    Windows {
        min_build: u32,
        #[serde(deserialize_with = "present")]
        max_build: Option<u32>,
        #[serde(default)]
        note: Option<Text>,
    },
    /// macOS。バージョンの範囲。「15」は 15 で始まるすべてのバージョンを指す。上限なしは `null`
    Macos {
        min_version: MacVersion,
        #[serde(deserialize_with = "present")]
        max_version: Option<MacVersion>,
        #[serde(default)]
        note: Option<Text>,
    },
}

/// macOS のバージョン（「15」「15.6」「15.6.1」）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacVersion(Vec<u32>);

/// 根拠1件。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub url: String,
    /// 確認日（YYYY-MM-DD）
    pub checked: String,
    /// OS や機材の作り手の公式の説明か
    pub official: bool,
    /// そのページが言っていること
    pub says: Text,
}

/// いまの値の読み方。種類ごとの細かい欄は OS の口（`livenest-os-*`）が読む。
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Read {
    pub kind: ReadKind,
    /// 手順だけの項目（`kind` が `none`）で、確かめられない理由
    #[serde(default)]
    pub cannot_check: Option<Text>,
    /// 種類ごとの欄
    #[serde(flatten)]
    pub details: Map<String, Value>,
}

/// 読み方の種類。ここにない種類の定義は読み込まない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadKind {
    PowerSetting,
    PowerActiveScheme,
    PowerCapability,
    Registry,
    SystemParameter,
    AudioEndpointProperty,
    NetworkAdapterPower,
    DisplayScale,
    PmsetCustom,
    /// Windows のサービスの開始の種類（`automatic`・`automatic-delayed`・`manual`・`disabled`）
    Service,
    /// 値を読めない（手順だけの項目）
    None,
}

/// 配信向けの値。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Want {
    /// 配信向けの値。手順だけの項目は `null`
    pub value: Value,
    /// 用途の組ごとの値。`null` は「最初は選ばない」
    pub profiles: Profiles,
    /// 手順だけの項目の「こうなっていればよい」という文
    #[serde(default)]
    pub text: Option<Text>,
}

/// 用途の組（設計書 5.4）。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profiles {
    /// 配信機
    pub streamer: Value,
    /// 映像送出機
    #[serde(rename = "video-playout")]
    pub video_playout: Value,
    /// 音響送出機
    #[serde(rename = "audio-playout")]
    pub audio_playout: Value,
}

/// 変え方。
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Apply {
    pub kind: ApplyKind,
    /// 手で行う項目の手順
    #[serde(default)]
    pub steps: Option<Text>,
    /// 種類ごとの欄
    #[serde(flatten)]
    pub details: Map<String, Value>,
}

/// 変え方の種類。`Manual` は「手で行う項目」で、Livenest は変えない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ApplyKind {
    Manual,
    PowerSetting,
    PowerActiveScheme,
    Registry,
    SystemParameter,
    /// Windows のサービスの開始の種類。サービス コントロール マネージャーの関数で変える
    Service,
}

/// 戻し方。
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Revert {
    pub kind: RevertKind,
    /// 種類ごとの欄
    #[serde(flatten)]
    pub details: Map<String, Value>,
}

/// 戻し方の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RevertKind {
    /// 記録した前の値を、同じ口で書く
    RestorePrevious,
}

/// 管理者の権限と、再起動・サインアウト。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Needs {
    pub admin: Admin,
    pub restart: Restart,
    #[serde(default)]
    pub note: Option<Text>,
}

/// 管理者の権限が要るか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Admin {
    pub read: bool,
    pub apply: bool,
}

/// 変えたあとに要ること。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Restart {
    None,
    SignOut,
    Restart,
}

/// 機材ごとの項目（設計書 5.1）。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Each {
    pub kind: EachKind,
    pub filter: Map<String, Value>,
    pub key: String,
    pub label: String,
}

/// 何を並べるか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EachKind {
    AudioEndpoint,
    NetworkAdapter,
    UsbHub,
    Display,
}

/// 動いている OS。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OsVersion {
    Windows { build: u32 },
    Macos { version: MacVersion },
}

/// 項目が動いている OS に当てはまるか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// 範囲の中
    InRange,
    /// 同じ OS だが、確かめた範囲の外。値は「分からない」と出す（設計書 10 章）
    OutOfRange,
}

/// 決まりに合わないところ1つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// どのファイルか
    pub file: String,
    pub kind: ProblemKind,
}

/// 決まりに合わないところの種類。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProblemKind {
    /// JSON として読めない
    NotJson(String),
    /// 根拠がない、または根拠に URL・確認日・公式の説明が欠けている
    Source(String),
    /// 自動の変え方があるのに、戻し方がない
    ApplyWithoutRevert,
    /// 同じ `id` が別のファイルにもある
    DuplicateId { id: String, other_file: String },
    /// 英語か日本語の文が欠けている（場所）
    MissingLanguage(String),
    /// そのほかの形の誤り
    Invalid(String),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ProblemKind::NotJson(why) => write!(f, "{}: cannot read as JSON: {why}", self.file),
            ProblemKind::Source(why) => write!(f, "{}: source: {why}", self.file),
            ProblemKind::ApplyWithoutRevert => {
                write!(f, "{}: an item with apply must have revert", self.file)
            }
            ProblemKind::DuplicateId { id, other_file } => {
                write!(f, "{}: id '{id}' is also used in {other_file}", self.file)
            }
            ProblemKind::MissingLanguage(path) => {
                write!(
                    f,
                    "{}: {path} needs both 'en' and 'ja' as non-empty text",
                    self.file
                )
            }
            ProblemKind::Invalid(why) => write!(f, "{}: {why}", self.file),
        }
    }
}

/// 検査を通った項目の組。
#[derive(Debug, Clone, PartialEq)]
pub struct ItemSet {
    items: Vec<Item>,
}

/// 手順だけの項目の名前に入れる言葉（画面で「確かめられない」と分かるように）。
const CANNOT_CHECK_EN: &str = "cannot check";
const CANNOT_CHECK_JA: &str = "確かめられない";
/// 文書の決まりで使わない字（「バージョン」と書く）。
const BANNED_JA: char = '\u{7248}';

impl ItemSet {
    /// ファイルの名前と中身の組から読み込む。決まりに合わないところが1つでもあれば、すべてを返して読み込まない。
    pub fn load<'a, I>(files: I) -> Result<ItemSet, Vec<Problem>>
    where
        I: IntoIterator<Item = (&'a str, &'a str)>,
    {
        let mut problems = Vec::new();
        let mut items: Vec<Item> = Vec::new();
        let mut seen: BTreeMap<String, String> = BTreeMap::new();
        for (file, text) in files {
            let mut found = Vec::new();
            let item = check_file(file, text, &mut found);
            if let Some(item) = item {
                if let Some(other) = seen.get(&item.id) {
                    found.push(ProblemKind::DuplicateId {
                        id: item.id.clone(),
                        other_file: other.clone(),
                    });
                } else {
                    seen.insert(item.id.clone(), file.to_string());
                }
                if found.is_empty() {
                    items.push(item);
                }
            }
            problems.extend(found.into_iter().map(|kind| Problem {
                file: file.to_string(),
                kind,
            }));
        }
        if problems.is_empty() {
            Ok(ItemSet { items })
        } else {
            Err(problems)
        }
    }

    /// すべての項目（読み込んだ順）。
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// 動いている OS に当てはまる項目。ほかの OS の項目は入れない。同じ OS で範囲の外の項目は [`Fit::OutOfRange`] で入れる。
    pub fn for_os(&self, os: &OsVersion) -> Vec<(&Item, Fit)> {
        self.items
            .iter()
            .filter_map(|item| item.os.fit(os).map(|fit| (item, fit)))
            .collect()
    }
}

impl Item {
    /// 手順だけの項目（Livenest では値を読めない）か。
    pub fn is_steps_only(&self) -> bool {
        self.read.kind == ReadKind::None
    }

    /// 手で行う項目（Livenest は変えない）か。
    pub fn is_manual(&self) -> bool {
        self.apply.kind == ApplyKind::Manual
    }
}

impl OsRange {
    /// 動いている OS に当てはまるか。ほかの OS なら `None`。
    pub fn fit(&self, os: &OsVersion) -> Option<Fit> {
        let inside = match (self, os) {
            (
                OsRange::Windows {
                    min_build,
                    max_build,
                    ..
                },
                OsVersion::Windows { build },
            ) => build >= min_build && max_build.is_none_or(|max| *build <= max),
            (
                OsRange::Macos {
                    min_version,
                    max_version,
                    ..
                },
                OsVersion::Macos { version },
            ) => {
                version.at_least(min_version)
                    && max_version.as_ref().is_none_or(|max| version.at_most(max))
            }
            _ => return None,
        };
        Some(if inside {
            Fit::InRange
        } else {
            Fit::OutOfRange
        })
    }
}

impl MacVersion {
    /// 「15.6.1」の形を読む。
    pub fn parse(text: &str) -> Option<MacVersion> {
        let parts: Option<Vec<u32>> = text
            .split('.')
            .map(|part| {
                if !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()) {
                    part.parse().ok()
                } else {
                    None
                }
            })
            .collect();
        parts.filter(|p| (1..=3).contains(&p.len())).map(MacVersion)
    }

    /// 範囲の端（`bound`）の桁数だけで比べる。「15」は 15 で始まるすべてを指すため。
    fn prefix(&self, bound: &MacVersion) -> Vec<u32> {
        (0..bound.0.len())
            .map(|i| self.0.get(i).copied().unwrap_or(0))
            .collect()
    }

    fn at_least(&self, low: &MacVersion) -> bool {
        self.prefix(low) >= low.0
    }

    fn at_most(&self, high: &MacVersion) -> bool {
        self.prefix(high) <= high.0
    }
}

impl<'de> Deserialize<'de> for MacVersion {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        MacVersion::parse(&text).ok_or_else(|| {
            de::Error::custom(format!(
                "'{text}' is not a macOS version such as '15' or '15.6'"
            ))
        })
    }
}

/// 欄があることを求める（値は `null` でよい）。serde は `Option` の欄がないとき `None` にするので、それを止める。
fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

/// ファイル1つを検査する。形が読めたら項目を返す（決まりに合わないところは `found` に足す）。
fn check_file(file: &str, text: &str, found: &mut Vec<ProblemKind>) -> Option<Item> {
    let raw: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => {
            found.push(ProblemKind::NotJson(error.to_string()));
            return None;
        }
    };
    // 型に読む前に、文の欠けと根拠の欠けを、場所つきで見つける（型の読み込みの誤りより分かりやすくするため）
    walk_text(&raw, "item", found);
    check_sources_raw(&raw, found);
    check_revert_raw(&raw, found);
    check_display_raw(&raw, found);
    if raw.get("each").is_some_and(Value::is_null) {
        // 機材ごとでない項目は、欄そのものを書かない
        found.push(ProblemKind::Invalid(
            "each must be an object; leave it out for an item that is not per device".to_string(),
        ));
    }
    if !found.is_empty() {
        return None;
    }
    let item: Item = match serde_json::from_value(raw) {
        Ok(item) => item,
        Err(error) => {
            found.push(ProblemKind::Invalid(error.to_string()));
            return None;
        }
    };
    check_item(&item, file, found);
    Some(item)
}

/// `en` か `ja` を持つものは、必ず両方を、空ではない文で持つ。日本語に使わない字がない。
fn walk_text(node: &Value, path: &str, found: &mut Vec<ProblemKind>) {
    match node {
        Value::Object(map) => {
            if map.contains_key("en") || map.contains_key("ja") {
                let both = map.len() == 2
                    && ["en", "ja"].iter().all(|k| {
                        map.get(*k)
                            .and_then(Value::as_str)
                            .is_some_and(|s| !s.trim().is_empty())
                    });
                if !both {
                    found.push(ProblemKind::MissingLanguage(path.to_string()));
                } else if map["ja"].as_str().is_some_and(|ja| ja.contains(BANNED_JA)) {
                    found.push(ProblemKind::Invalid(format!(
                        "{path}.ja uses the banned character U+7248 (write バージョン)"
                    )));
                }
                return;
            }
            for (key, value) in map {
                walk_text(value, &format!("{path}.{key}"), found);
            }
        }
        Value::Array(list) => {
            for (index, value) in list.iter().enumerate() {
                walk_text(value, &format!("{path}[{index}]"), found);
            }
        }
        _ => {}
    }
}

/// 値を画面に出すときの言葉（`read.labels`・`read.unit`）。書くなら、どれも英語と日本語の文。
/// 形が違うものを黙って読み飛ばすと、画面に値がそのまま出てしまうため、読み込みで落とす。
fn check_display_raw(raw: &Value, found: &mut Vec<ProblemKind>) {
    let Some(read) = raw.get("read") else {
        return;
    };
    let is_text = |value: &Value| {
        value
            .as_object()
            .is_some_and(|map| map.contains_key("en") && map.contains_key("ja"))
    };
    if let Some(labels) = read.get("labels") {
        match labels.as_object() {
            Some(map) if !map.is_empty() => {
                for (key, label) in map {
                    if !is_text(label) {
                        found.push(ProblemKind::Invalid(format!(
                            "read.labels.{key} must have en and ja"
                        )));
                    }
                }
            }
            _ => found.push(ProblemKind::Invalid(
                "read.labels must be a non-empty object of names for values".to_string(),
            )),
        }
    }
    if let Some(unit) = read.get("unit") {
        if !is_text(unit) {
            found.push(ProblemKind::Invalid(
                "read.unit must have en and ja".to_string(),
            ));
        }
    }
}

/// 根拠：1件以上。どれも https の URL と確認日がある。公式の説明が1件以上ある。
fn check_sources_raw(raw: &Value, found: &mut Vec<ProblemKind>) {
    let Some(sources) = raw.get("source").and_then(Value::as_array) else {
        found.push(ProblemKind::Source(
            "source must be a non-empty list".to_string(),
        ));
        return;
    };
    if sources.is_empty() {
        found.push(ProblemKind::Source(
            "source must be a non-empty list".to_string(),
        ));
        return;
    }
    for (index, source) in sources.iter().enumerate() {
        let url = source.get("url").and_then(Value::as_str);
        if !url.is_some_and(|u| u.starts_with("https://") && u.len() > "https://".len()) {
            found.push(ProblemKind::Source(format!(
                "source[{index}].url must be an https URL"
            )));
        }
        let checked = source.get("checked").and_then(Value::as_str);
        if !checked.is_some_and(is_date) {
            found.push(ProblemKind::Source(format!(
                "source[{index}].checked must be a date (YYYY-MM-DD)"
            )));
        }
    }
    let official = sources
        .iter()
        .any(|s| s.get("official").and_then(Value::as_bool) == Some(true));
    if !official {
        found.push(ProblemKind::Source(
            "at least one source must be official (official: true)".to_string(),
        ));
    }
}

/// 自動の変え方（`apply.kind` が `manual` 以外）があるなら、戻し方がある。
fn check_revert_raw(raw: &Value, found: &mut Vec<ProblemKind>) {
    let apply_kind = raw
        .get("apply")
        .and_then(|a| a.get("kind"))
        .and_then(Value::as_str);
    let automatic = apply_kind.is_some_and(|k| k != "manual");
    let has_revert = raw.get("revert").is_some_and(|r| !r.is_null());
    if automatic && !has_revert {
        found.push(ProblemKind::ApplyWithoutRevert);
    }
}

/// 型に読めたあとの決まり。
fn check_item(item: &Item, file: &str, found: &mut Vec<ProblemKind>) {
    let invalid = |found: &mut Vec<ProblemKind>, why: String| found.push(ProblemKind::Invalid(why));

    if !is_valid_id(&item.id) {
        invalid(
            found,
            format!("id '{}' does not match <os>.<group>.<name>", item.id),
        );
    } else if file.rsplit(['/', '\\']).next() != Some(&format!("{}.json", item.id)) {
        invalid(found, format!("file name must be '{}.json'", item.id));
    }
    let prefix = match item.os {
        OsRange::Windows { .. } => "win.",
        OsRange::Macos { .. } => "mac.",
    };
    if !item.id.starts_with(prefix) {
        invalid(
            found,
            format!("the id of an item for this OS must start with '{prefix}'"),
        );
    }
    if let OsRange::Macos {
        min_version,
        max_version: Some(max),
        ..
    } = &item.os
    {
        let size = min_version.0.len().min(max.0.len());
        if min_version.0[..size] > max.0[..size] {
            invalid(
                found,
                "os.min_version must not be later than os.max_version".to_string(),
            );
        }
    }
    if let OsRange::Windows {
        min_build,
        max_build: Some(max),
        ..
    } = &item.os
    {
        if min_build > max {
            invalid(
                found,
                "os.min_build must not be larger than os.max_build".to_string(),
            );
        }
    }

    match (item.is_manual(), &item.revert) {
        (true, Some(_)) => invalid(found, "a manual item must not have revert".to_string()),
        (true, None) if item.apply.steps.is_none() => {
            invalid(found, "a manual item needs apply.steps".to_string())
        }
        _ => {}
    }

    if item.is_steps_only() {
        if item.read.cannot_check.is_none() {
            invalid(
                found,
                "a steps-only item needs read.cannot_check".to_string(),
            );
        }
        if !item.title.en.to_lowercase().contains(CANNOT_CHECK_EN)
            || !item.title.ja.contains(CANNOT_CHECK_JA)
        {
            invalid(
                found,
                format!(
                    "the title of a steps-only item must say '{CANNOT_CHECK_EN}' (en) and '{CANNOT_CHECK_JA}' (ja)"
                ),
            );
        }
        if !item.is_manual() {
            invalid(
                found,
                "a steps-only item must have apply.kind 'manual'".to_string(),
            );
        }
        if item.each.is_some() {
            invalid(found, "a steps-only item cannot have 'each'".to_string());
        }
    }

    if let Some(each) = &item.each {
        if each.key.trim().is_empty() || each.label.trim().is_empty() {
            invalid(found, "each.key and each.label are required".to_string());
        }
    }
}

/// `<os>.<まとまり>.<名前>`。小文字の英数字とハイフン。
fn is_valid_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('.').collect();
    let word = |w: &str| {
        !w.is_empty()
            && !w.starts_with('-')
            && !w.ends_with('-')
            && !w.contains("--")
            && w.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    parts.len() == 3 && matches!(parts[0], "win" | "mac") && word(parts[1]) && word(parts[2])
}

/// 実在する日付の `YYYY-MM-DD` か。
fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let number = |range: std::ops::Range<usize>| -> Option<u32> {
        let part = &text[range];
        part.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| part.parse().ok())
            .flatten()
    };
    let (Some(year), Some(month), Some(day)) = (number(0..4), number(5..7), number(8..10)) else {
        return false;
    };
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert!(is_date("2026-12-04"));
        assert!(is_date("2024-02-29"));
        assert!(!is_date("2026-02-29"));
        assert!(!is_date("2026-13-01"));
        assert!(!is_date("2026-1-01"));
        assert!(!is_date("２０２６-12-04"));
    }

    #[test]
    fn ids() {
        assert!(is_valid_id("win.power.sleep-never-ac"));
        assert!(is_valid_id("mac.power.power-nap-off"));
        assert!(!is_valid_id("linux.power.sleep"));
        assert!(!is_valid_id("win.power"));
        assert!(!is_valid_id("win.Power.sleep"));
        assert!(!is_valid_id("win.power.-sleep"));
    }

    #[test]
    fn mac_versions() {
        let v = |s| MacVersion::parse(s).unwrap();
        assert!(v("15.6.1").at_least(&v("15")));
        assert!(v("15.0").at_least(&v("15")));
        assert!(!v("14.7").at_least(&v("15")));
        assert!(v("26.7.2").at_most(&v("26")));
        assert!(!v("27.0").at_most(&v("26")));
        assert!(v("15.5").at_most(&v("15.6")));
        assert!(!v("15.7").at_most(&v("15.6")));
        assert!(MacVersion::parse("15.").is_none());
        assert!(MacVersion::parse("15.a").is_none());
        assert!(MacVersion::parse("1.2.3.4").is_none());
    }
}
