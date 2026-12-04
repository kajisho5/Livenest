//! 報告（設計書 6.6、イシュー #14）。
//!
//! いまの値と状態、変えた履歴を、人が読む HTML と機械が読む JSON にする。
//! ここでは文を作るだけで、ファイルには書かない。書き出す場所はアプリが利用者に選ばせる。
//! 「分からない」は「分からない（理由）」のまま書く。推測で埋めない。

use std::fmt::Write as _;

use serde::Serialize;
use serde_json::Value;

use crate::compare::{summarize, Checked, ReadResult, State, Summary, Unread};
use crate::display::{value_text, want_text};
use crate::flow::{merged, Place};
use crate::items::{Item, ItemSet, Text};
use crate::record::{utc_time, Action, History, ResultKind};

/// 報告の形の番号。形を変えたら上げる。
pub const SCHEMA: u32 = 1;

/// 報告の言葉。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ja,
}

/// 書き出す種類。ファイルの拡張子で決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Html,
    Json,
}

impl Format {
    /// 拡張子（大文字と小文字は区別しない）から種類を決める。ほかの拡張子なら `None`。
    pub fn from_extension(extension: &str) -> Option<Format> {
        match extension.to_ascii_lowercase().as_str() {
            "html" | "htm" => Some(Format::Html),
            "json" => Some(Format::Json),
            _ => None,
        }
    }
}

/// OS から読んだ、この PC のこと。読めなかったものは理由を持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct Facts {
    pub pc: Result<String, String>,
    pub model: Result<String, String>,
    pub os: Result<String, String>,
}

/// 書き出した日時。`offset_minutes` は、その PC の時刻と協定世界時の差（東へ進むほど正）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct When {
    pub utc_seconds: u64,
    pub offset_minutes: i32,
}

/// 記録の1か所。その OS に記録の場所がないときは `None` を渡す。
pub type RecordPart<'a> = Option<Result<&'a History, String>>;

/// 報告。そのまま JSON にする（キーは英語で固定）。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub format: &'static str,
    pub schema: u32,
    pub written: Written,
    pub livenest: String,
    pub pc: PcFacts,
    pub summary: SummaryFacts,
    pub items: Vec<ItemFacts>,
    pub history: HistoryFacts,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Written {
    /// 協定世界時（RFC 3339）
    pub utc: String,
    /// その PC の時刻（RFC 3339、差つき）
    pub local: String,
}

/// 読めた値か、読めなかった理由か。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fact {
    Value(String),
    Unread(String),
}

impl From<&Result<String, String>> for Fact {
    fn from(r: &Result<String, String>) -> Fact {
        match r {
            Ok(v) => Fact::Value(v.clone()),
            Err(why) => Fact::Unread(why.clone()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PcFacts {
    pub name: Fact,
    pub model: Fact,
    pub os: Fact,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SummaryFacts {
    pub total: usize,
    pub should_change: usize,
    pub unknown: usize,
    pub by_hand: usize,
    pub not_applicable: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StateFact {
    Set,
    ShouldChange,
    Unknown,
    ByHand,
    NotApplicable,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind", content = "detail")]
pub enum ReasonFact {
    NeedsAdmin,
    NoValue,
    OutOfRange,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ItemFacts {
    pub id: String,
    pub state: StateFact,
    /// 「分からない」ときの理由
    pub reason: Option<ReasonFact>,
    /// 読めた値（読んだまま）。読めなかった、読まない項目は `null`
    pub value: Option<Value>,
    /// 読めた値に OS が付けている名前
    pub value_name: Option<String>,
    /// 配信向けの値。手順だけの項目は `null`
    pub want: Option<Value>,
    pub want_name: Option<String>,
    /// 会社の管理で決められている
    pub managed: bool,
    pub devices: Vec<DeviceFacts>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DeviceFacts {
    pub key: String,
    pub label: String,
    pub state: StateFact,
    pub reason: Option<ReasonFact>,
    pub value: Option<Value>,
    pub managed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PlaceFact {
    Machine,
    User,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HistoryFacts {
    /// 読めなかった記録と、その理由
    pub problems: Vec<RecordProblem>,
    /// 新しい順
    pub sessions: Vec<SessionFacts>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RecordProblem {
    pub place: PlaceFact,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SessionFacts {
    pub place: PlaceFact,
    pub id: String,
    /// 協定世界時（RFC 3339）
    pub time: String,
    /// 記録を書いた Livenest のバージョン
    pub version: String,
    pub action: Action,
    pub changes: Vec<ChangeFacts>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChangeFacts {
    pub item: String,
    pub device: Option<String>,
    pub before: Value,
    pub after: Value,
    /// 結果。前の値を書いたあとで止まったときは `null`
    pub result: Option<ResultKind>,
    /// 読み直した値
    pub now: Option<Value>,
    pub reason: Option<String>,
}

fn state_fact(state: &State) -> (StateFact, Option<ReasonFact>) {
    match state {
        State::Set => (StateFact::Set, None),
        State::ShouldChange => (StateFact::ShouldChange, None),
        State::Unknown(why) => (StateFact::Unknown, Some(reason_fact(why))),
        State::ByHand => (StateFact::ByHand, None),
        State::NotApplicable => (StateFact::NotApplicable, None),
    }
}

fn reason_fact(why: &Unread) -> ReasonFact {
    match why {
        Unread::NeedsAdmin => ReasonFact::NeedsAdmin,
        Unread::NoValue => ReasonFact::NoValue,
        Unread::OutOfRange => ReasonFact::OutOfRange,
        Unread::Error(text) => ReasonFact::Error(text.clone()),
    }
}

/// 並び：値を読む項目 → 当てはまらない → 手で行う。その中は `id` の順（画面と同じ）。
fn group(state: StateFact) -> u8 {
    match state {
        StateFact::Set | StateFact::ShouldChange | StateFact::Unknown => 0,
        StateFact::NotApplicable => 1,
        StateFact::ByHand => 2,
    }
}

fn item_facts(c: &Checked<'_>) -> ItemFacts {
    let (state, reason) = state_fact(&c.state);
    ItemFacts {
        id: c.item.id.clone(),
        state,
        reason,
        value: c.value.clone(),
        value_name: c.value_name.clone(),
        want: c.target.value.cloned(),
        want_name: c.want_name.clone(),
        managed: c.managed,
        devices: c
            .devices
            .iter()
            .map(|d| {
                let (state, reason) = state_fact(&d.state);
                let (value, managed) = match &d.result {
                    ReadResult::Value(v) => (Some(v.clone()), false),
                    ReadResult::Managed(v) => (Some(v.clone()), true),
                    ReadResult::Failed(_) | ReadResult::NotApplicable => (None, false),
                };
                DeviceFacts {
                    key: d.key.clone(),
                    label: d.label.clone(),
                    state,
                    reason,
                    value,
                    managed,
                }
            })
            .collect(),
    }
}

/// 報告を作る。何も読まず、何も変えない（読んだ結果と記録を受け取るだけ）。
pub fn make_report(
    facts: &Facts,
    when: When,
    version: &str,
    checked: &[Checked<'_>],
    machine: RecordPart<'_>,
    user: RecordPart<'_>,
) -> Report {
    let s: Summary = summarize(checked);
    let mut items: Vec<ItemFacts> = checked.iter().map(item_facts).collect();
    items.sort_by(|a, b| {
        group(a.state)
            .cmp(&group(b.state))
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut problems = Vec::new();
    let mut readable = |part: RecordPart<'_>, place: PlaceFact| match part {
        Some(Ok(history)) => Some(history.clone()),
        Some(Err(detail)) => {
            problems.push(RecordProblem { place, detail });
            None
        }
        None => None,
    };
    let machine = readable(machine, PlaceFact::Machine);
    let user = readable(user, PlaceFact::User);
    let sessions = merged(machine.as_ref(), user.as_ref())
        .into_iter()
        .map(|e| SessionFacts {
            place: match e.place {
                Place::Machine => PlaceFact::Machine,
                Place::User => PlaceFact::User,
            },
            id: e.session.id.clone(),
            time: e.session.time.clone(),
            version: e.session.version.clone(),
            action: e.session.action,
            changes: e
                .session
                .changes
                .iter()
                .map(|c| ChangeFacts {
                    item: c.item.clone(),
                    device: c.device.as_ref().map(|d| d.label.clone()),
                    before: c.before.clone(),
                    after: c.after.clone(),
                    result: c.result.as_ref().map(|r| r.kind),
                    now: c.result.as_ref().and_then(|r| r.now.clone()),
                    reason: c.result.as_ref().and_then(|r| r.reason.clone()),
                })
                .collect(),
        })
        .collect();
    Report {
        format: "livenest-report",
        schema: SCHEMA,
        written: Written {
            utc: utc_time(when.utc_seconds),
            local: local_time(when.utc_seconds, when.offset_minutes),
        },
        livenest: version.to_string(),
        pc: PcFacts {
            name: Fact::from(&facts.pc),
            model: Fact::from(&facts.model),
            os: Fact::from(&facts.os),
        },
        summary: SummaryFacts {
            total: s.total,
            should_change: s.should_change,
            unknown: s.unknown,
            by_hand: s.by_hand,
            not_applicable: s.not_applicable,
        },
        items,
        history: HistoryFacts { problems, sessions },
    }
}

/// 機械が読む報告。
pub fn to_json(report: &Report) -> String {
    // 型から作るので、JSON にできないことはない
    let mut text = serde_json::to_string_pretty(report).expect("a report is always valid JSON");
    text.push('\n');
    text
}

/// その PC の時刻（RFC 3339、差つき）。
fn local_time(utc_seconds: u64, offset_minutes: i32) -> String {
    let shifted = (utc_seconds as i64 + i64::from(offset_minutes) * 60).max(0) as u64;
    let text = utc_time(shifted);
    let sign = if offset_minutes < 0 { '-' } else { '+' };
    let off = offset_minutes.unsigned_abs();
    format!(
        "{}{sign}{:02}:{:02}",
        text.trim_end_matches('Z'),
        off / 60,
        off % 60
    )
}

/// 記録の日時（`YYYY-MM-DDTHH:MM:SSZ`）を 1970-01-01 からの秒に。形が違えば `None`。
fn parse_utc(text: &str) -> Option<u64> {
    let b = text.as_bytes();
    if b.len() != 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' || b[19] != b'Z' {
        return None;
    }
    let num = |from: usize, to: usize| text.get(from..to)?.parse::<i64>().ok();
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (h, mi, s) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 59 {
        return None;
    }
    let days = days_from_civil(y, mo, d);
    u64::try_from(days * 86_400 + h * 3600 + mi * 60 + s).ok()
}

/// 年月日から日数（グレゴリオ暦）。Howard Hinnant の `days_from_civil`
/// （https://howardhinnant.github.io/date_algorithms.html#days_from_civil ）。
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// 人が読む日時（`2026-12-04 19:30`）。記録の日時が読めない形なら、書いてあるまま。
fn shown_time(utc: &str, offset_minutes: i32) -> String {
    match parse_utc(utc) {
        Some(seconds) => {
            let local = local_time(seconds, offset_minutes);
            format!("{} {}", &local[..10], &local[11..16])
        }
        None => utc.to_string(),
    }
}

// ---- 人が読む報告（HTML） ----

/// HTML の文字を逃がす。`<` などがタグにならないようにする。
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

fn pick(text: &Text, lang: Lang) -> &str {
    match lang {
        Lang::En => &text.en,
        Lang::Ja => &text.ja,
    }
}

fn say(lang: Lang, en: &str, ja: &str) -> String {
    match lang {
        Lang::En => en.to_string(),
        Lang::Ja => ja.to_string(),
    }
}

fn state_words(state: StateFact, lang: Lang) -> String {
    match state {
        StateFact::Set => say(lang, "Set for streaming", "設定済み"),
        StateFact::ShouldChange => say(lang, "Not set for streaming", "変えたほうがよい"),
        StateFact::Unknown => say(lang, "Could not read", "分からない"),
        StateFact::ByHand => say(lang, "By hand", "手で行う"),
        StateFact::NotApplicable => say(lang, "Does not apply to this PC", "このPCには当てはまらない"),
    }
}

/// 読めなかった理由（画面の言葉と同じ）。
fn reason_words(reason: &ReasonFact, lang: Lang) -> String {
    match (reason, lang) {
        (ReasonFact::NeedsAdmin, Lang::En) => "needs administrator rights".into(),
        (ReasonFact::NeedsAdmin, Lang::Ja) => "管理者の権限が要る".into(),
        (ReasonFact::NoValue, Lang::En) => "the value is not there".into(),
        (ReasonFact::NoValue, Lang::Ja) => "値が入っていない".into(),
        (ReasonFact::OutOfRange, Lang::En) => "not checked on this OS version".into(),
        (ReasonFact::OutOfRange, Lang::Ja) => "このバージョンの OS では確かめていない".into(),
        (ReasonFact::Error(detail), _) => detail.clone(),
    }
}

fn result_words(kind: Option<ResultKind>, action: Action, lang: Lang) -> String {
    match (kind, action) {
        (Some(ResultKind::Changed), Action::Change) => say(lang, "Changed", "変えた"),
        (Some(ResultKind::Changed), Action::Revert) => say(lang, "Put back", "元に戻した"),
        (Some(ResultKind::NotChanged), _) => say(lang, "Not changed", "変わらなかった"),
        (Some(ResultKind::RolledBack), _) => {
            say(lang, "Put back to the earlier value", "前の値に戻した")
        }
        (Some(ResultKind::LeftDifferent), _) => say(lang, "Neither value", "どちらの値でもない"),
        (None, _) => say(lang, "No result written", "結果が書かれていない"),
    }
}

fn fact_words(fact: &Fact, lang: Lang) -> String {
    match fact {
        Fact::Value(v) => escape(v),
        Fact::Unread(why) => format!(
            "<span class=\"mute\">{}</span>",
            escape(&match lang {
                Lang::En => format!("Could not read: {why}"),
                Lang::Ja => format!("読めなかった（{why}）"),
            })
        ),
    }
}

fn headline(s: &SummaryFacts, lang: Lang) -> String {
    let set = s.total - s.should_change - s.unknown;
    let are = |n: usize| if n == 1 { "is" } else { "are" };
    match lang {
        Lang::Ja if s.should_change > 0 => {
            format!("{} のうち {} つが配信向けになっていない", s.total, s.should_change)
        }
        Lang::Ja if s.unknown == 0 => format!("{} すべてが配信向けになっている", s.total),
        Lang::Ja => format!("{} のうち {set} つが配信向けになっている", s.total),
        Lang::En if s.should_change > 0 => format!(
            "{} of {} {} not set for streaming",
            s.should_change,
            s.total,
            are(s.should_change)
        ),
        Lang::En if s.unknown == 0 => format!("All {} are set for streaming", s.total),
        Lang::En => format!("{set} of {} {} set for streaming", s.total, are(set)),
    }
}

fn subline(s: &SummaryFacts, lang: Lang) -> String {
    let mut parts = Vec::new();
    match lang {
        Lang::Ja => {
            if s.unknown > 0 {
                parts.push(format!("{} つは読めなかった。", s.unknown));
            }
            if s.not_applicable > 0 {
                parts.push(format!("{} つはこのPCには当てはまらない。", s.not_applicable));
            }
            if s.by_hand > 0 {
                parts.push(format!(
                    "ほかに {} つは手で行う項目で、Livenest では確かめられない。",
                    s.by_hand
                ));
            }
            parts.concat()
        }
        Lang::En => {
            let plural = |n: usize, one: &'static str, many: &'static str| if n == 1 { one } else { many };
            if s.unknown > 0 {
                parts.push(format!("{} could not be read.", s.unknown));
            }
            if s.not_applicable > 0 {
                parts.push(format!(
                    "{} {} not apply to this PC.",
                    s.not_applicable,
                    plural(s.not_applicable, "does", "do")
                ));
            }
            if s.by_hand > 0 {
                parts.push(format!(
                    "{} more {} set by hand, and Livenest cannot check {}.",
                    s.by_hand,
                    plural(s.by_hand, "is", "are"),
                    plural(s.by_hand, "it", "them")
                ));
            }
            parts.join(" ")
        }
    }
}

/// 値の名前。OS が付けた名前を、報告の中から探して使う（画面と同じ名前にする）。
struct Names<'a> {
    report: &'a Report,
}

impl Names<'_> {
    fn text(&self, item: Option<&Item>, value: &Value) -> Text {
        let Some(item) = item else {
            let raw = match value {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            return Text {
                en: raw.clone(),
                ja: raw,
            };
        };
        let name = self
            .report
            .items
            .iter()
            .filter(|f| f.id == item.id)
            .find_map(|f| {
                if f.value.as_ref() == Some(value) {
                    f.value_name.as_deref()
                } else if f.want.as_ref() == Some(value) {
                    f.want_name.as_deref()
                } else {
                    None
                }
            });
        value_text(item, value, name)
    }
}

const STYLE: &str = "\
:root{color-scheme:light}\
*{box-sizing:border-box}\
body{margin:0;padding:40px 48px;font-family:system-ui,-apple-system,'Segoe UI','Hiragino Sans','Yu Gothic UI',sans-serif;color:#1d2025;background:#fff;font-size:14px;line-height:1.55}\
h1{font-size:24px;margin:0 0 6px;font-weight:600}\
h2{font-size:17px;margin:36px 0 10px;font-weight:600}\
p{margin:0 0 6px}\
.mute{color:#5d636c}\
.facts{border-collapse:collapse;margin:18px 0 4px}\
.facts th{text-align:left;font-weight:500;color:#5d636c;padding:3px 24px 3px 0;vertical-align:top}\
.facts td{padding:3px 0}\
table.list{border-collapse:collapse;width:100%}\
.list th{text-align:left;font-weight:500;color:#5d636c;border-bottom:1px solid #c9ccd1;padding:6px 10px 6px 0}\
.list td{border-bottom:1px solid #e4e6e9;padding:7px 10px 7px 0;vertical-align:top}\
.list td:first-child{width:40%}\
.list td:nth-child(2){width:22%}\
.list td:nth-child(3),.list td:nth-child(4){width:19%;overflow-wrap:anywhere}\
.id{display:block;color:#5d636c;font-size:12px;font-family:ui-monospace,'SF Mono',Consolas,monospace}\
.should-change{color:#9a5b00;font-weight:600}\
.unknown,.by-hand,.not-applicable{color:#5d636c}\
.device{display:block;font-size:13px;color:#3a3f46}\
.session{margin:0 0 18px}\
.session h3{font-size:14px;margin:0 0 4px;font-weight:600}\
footer{margin-top:40px;color:#5d636c;font-size:12.5px}\
@media print{body{padding:0}}";

/// 人が読む報告。外の書体・画像・スクリプトを読まない1つのファイル。
pub fn to_html(report: &Report, set: &ItemSet, lang: Lang) -> String {
    let find = |id: &str| set.items().iter().find(|i| i.id == id);
    let names = Names { report };
    let offset = offset_of(&report.written.local);
    let mut h = String::new();
    let title = say(lang, "Livenest report", "Livenest の報告");
    let html_lang = match lang {
        Lang::En => "en",
        Lang::Ja => "ja",
    };
    // 書き込み先は String なので失敗しない
    let _ = write!(
        h,
        "<!DOCTYPE html>\n<html lang=\"{html_lang}\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\n\
         <title>{} — {}</title>\n<style>{STYLE}</style>\n</head>\n<body>\n",
        escape(&title),
        match &report.pc.name {
            Fact::Value(v) => escape(v),
            Fact::Unread(_) => escape(&say(lang, "this PC", "このPC")),
        }
    );
    let _ = write!(
        h,
        "<header>\n<p class=\"mute\">{}</p>\n<h1>{}</h1>\n<p class=\"mute\">{}</p>\n",
        escape(&title),
        escape(&headline(&report.summary, lang)),
        escape(&subline(&report.summary, lang))
    );
    let rows: [(String, String); 5] = [
        (say(lang, "PC name", "PCの名前"), fact_words(&report.pc.name, lang)),
        (say(lang, "Model", "機種"), fact_words(&report.pc.model, lang)),
        (say(lang, "OS", "OS"), fact_words(&report.pc.os, lang)),
        (say(lang, "Livenest version", "Livenest のバージョン"), escape(&report.livenest)),
        (
            say(lang, "Written", "書き出した日時"),
            escape(&format!(
                "{}{}",
                shown_time(&report.written.utc, offset),
                aside(&utc_offset_words(offset), lang)
            )),
        ),
    ];
    h.push_str("<table class=\"facts\">\n");
    for (head, value) in rows {
        let _ = writeln!(h, "<tr><th>{}</th><td>{value}</td></tr>", escape(&head));
    }
    h.push_str("</table>\n</header>\n");

    // 項目
    let _ = write!(
        h,
        "<h2>{}</h2>\n<table class=\"list\">\n<thead><tr><th>{}</th><th>{}</th><th>{}</th><th>{}</th></tr></thead>\n<tbody>\n",
        escape(&say(lang, "Settings", "設定")),
        escape(&say(lang, "Item", "項目")),
        escape(&say(lang, "State", "状態")),
        escape(&say(lang, "Now", "いまの値")),
        escape(&say(lang, "For streaming", "配信向けの値")),
    );
    for f in &report.items {
        let item = find(&f.id);
        let title = item.map_or_else(|| f.id.clone(), |i| pick(&i.title, lang).to_string());
        let mut state = state_words(f.state, lang);
        if let Some(reason) = &f.reason {
            state = match lang {
                Lang::En => format!("{state}: {}", reason_words(reason, lang)),
                Lang::Ja => format!("{state}（{}）", reason_words(reason, lang)),
            };
        }
        if f.managed {
            state.push_str(&match lang {
                Lang::En => "; set by your organization".to_string(),
                Lang::Ja => "。会社の管理で決められている".to_string(),
            });
        }
        let now = match (&f.value, item) {
            (Some(v), Some(i)) => escape(pick(&value_text(i, v, f.value_name.as_deref()), lang)),
            (Some(v), None) => escape(&v.to_string()),
            (None, _) => String::new(),
        };
        let want = match (&f.want, item) {
            (Some(w), Some(i)) => want_text(i, w, f.want_name.as_deref())
                .map(|t| escape(pick(&t, lang)))
                .unwrap_or_default(),
            _ => String::new(),
        };
        let mut devices = String::new();
        for d in &f.devices {
            let mut text = format!("{} — {}", d.label, state_words(d.state, lang));
            if let Some(reason) = &d.reason {
                text.push_str(&aside(&reason_words(reason, lang), lang));
            }
            if let (Some(v), Some(i)) = (&d.value, item) {
                let value = pick(&value_text(i, v, None), lang).to_string();
                text.push_str(&match lang {
                    Lang::En => format!(": {value}"),
                    Lang::Ja => format!("：{value}"),
                });
            }
            let _ = write!(devices, "<span class=\"device\">{}</span>", escape(&text));
        }
        let class = match f.state {
            StateFact::Set => "set",
            StateFact::ShouldChange => "should-change",
            StateFact::Unknown => "unknown",
            StateFact::ByHand => "by-hand",
            StateFact::NotApplicable => "not-applicable",
        };
        let _ = writeln!(
            h,
            "<tr><td>{}<span class=\"id\">{}</span>{devices}</td><td class=\"state {class}\">{}</td><td>{now}</td><td>{want}</td></tr>",
            escape(&title),
            escape(&f.id),
            escape(&state),
        );
    }
    h.push_str("</tbody>\n</table>\n");

    // 変えた履歴
    let _ = writeln!(
        h,
        "<h2>{}</h2>",
        escape(&say(lang, "What Livenest changed on this PC", "Livenest がこのPCで変えたこと"))
    );
    for p in &report.history.problems {
        let place = match (p.place, lang) {
            (PlaceFact::Machine, Lang::En) => "The record of settings for the whole PC",
            (PlaceFact::Machine, Lang::Ja) => "PC全体の設定の記録",
            (PlaceFact::User, Lang::En) => "Your record of settings",
            (PlaceFact::User, Lang::Ja) => "利用者ごとの設定の記録",
        };
        let text = match lang {
            Lang::En => format!("{place} cannot be read ({}). It is not in this report.", p.detail),
            Lang::Ja => format!("{place}を読めない（{}）。この報告には入っていない。", p.detail),
        };
        let _ = writeln!(h, "<p class=\"should-change\">{}</p>", escape(&text));
    }
    if report.history.sessions.is_empty() {
        let _ = writeln!(
            h,
            "<p class=\"mute\">{}</p>",
            escape(&say(
                lang,
                "Livenest has not changed anything on this PC yet",
                "Livenest はこのPCをまだ何も変えていない"
            ))
        );
    }
    for s in &report.history.sessions {
        let what = match (s.action, lang) {
            (Action::Change, Lang::En) => "Change",
            (Action::Change, Lang::Ja) => "変えた",
            (Action::Revert, Lang::En) => "Put back",
            (Action::Revert, Lang::Ja) => "元に戻した",
        };
        let _ = write!(
            h,
            "<section class=\"session\">\n<h3>{} · {}</h3>\n<table class=\"list\">\n<thead><tr><th>{}</th><th>{}</th><th>{}</th><th>{}</th></tr></thead>\n<tbody>\n",
            // 夏時間のある所では、そのときの時差が書き出したときと違うことがある。時差を添えて、どの時刻かを分かるようにする
            escape(&format!("{}{}", shown_time(&s.time, offset), aside(&utc_offset_words(offset), lang))),
            escape(what),
            escape(&say(lang, "Item", "項目")),
            escape(&say(lang, "Result", "結果")),
            escape(&say(lang, "Before", "前の値")),
            escape(&say(lang, "After", "あとの値")),
        );
        for c in &s.changes {
            let item = find(&c.item);
            let mut title = item.map_or_else(|| c.item.clone(), |i| pick(&i.title, lang).to_string());
            if let Some(device) = &c.device {
                title.push_str(&format!(" — {device}"));
            }
            let mut result = result_words(c.result, s.action, lang);
            if let Some(reason) = &c.reason {
                result.push_str(&aside(reason, lang));
            }
            let _ = writeln!(
                h,
                "<tr><td>{}<span class=\"id\">{}</span></td><td>{}</td><td>{}</td><td>{}</td></tr>",
                escape(&title),
                escape(&c.item),
                escape(&result),
                escape(pick(&names.text(item, &c.before), lang)),
                escape(pick(&names.text(item, &c.after), lang)),
            );
        }
        h.push_str("</tbody>\n</table>\n</section>\n");
    }
    let _ = write!(
        h,
        "<footer>{}</footer>\n</body>\n</html>\n",
        escape(&say(
            lang,
            "Written by Livenest on this PC. Livenest does not send this report anywhere.",
            "このPCで Livenest が書き出した。Livenest はこの報告をどこにも送らない。"
        ))
    );
    h
}

/// `local`（`...+09:00`）から差（分）を取り出す。
fn offset_of(local: &str) -> i32 {
    let tail = local.get(local.len().saturating_sub(6)..).unwrap_or("");
    let sign = match tail.as_bytes().first() {
        Some(b'-') => -1,
        _ => 1,
    };
    let h: i32 = tail.get(1..3).and_then(|t| t.parse().ok()).unwrap_or(0);
    let m: i32 = tail.get(4..6).and_then(|t| t.parse().ok()).unwrap_or(0);
    sign * (h * 60 + m)
}

/// 括弧で添える。日本語は全角の括弧。
fn aside(text: &str, lang: Lang) -> String {
    match lang {
        Lang::En => format!(" ({text})"),
        Lang::Ja => format!("（{text}）"),
    }
}

fn utc_offset_words(offset_minutes: i32) -> String {
    let sign = if offset_minutes < 0 { '-' } else { '+' };
    let off = offset_minutes.unsigned_abs();
    format!("UTC{sign}{:02}:{:02}", off / 60, off % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_go_both_ways() {
        assert_eq!(parse_utc("1970-01-01T00:00:00Z"), Some(0));
        let t = parse_utc("2026-12-04T10:30:05Z").unwrap();
        assert_eq!(utc_time(t), "2026-12-04T10:30:05Z");
        assert_eq!(local_time(t, 540), "2026-12-04T19:30:05+09:00");
        assert_eq!(local_time(t, -300), "2026-12-04T05:30:05-05:00");
        assert_eq!(shown_time("2026-12-04T10:30:05Z", 540), "2026-12-04 19:30");
        assert_eq!(shown_time("not a time", 540), "not a time");
        assert_eq!(parse_utc("2026-13-04T10:30:05Z"), None);
        assert_eq!(offset_of("2026-12-04T19:30:05+09:00"), 540);
        assert_eq!(offset_of("2026-12-04T05:30:05-05:00"), -300);
    }

    #[test]
    fn extensions_decide_the_format() {
        assert_eq!(Format::from_extension("HTML"), Some(Format::Html));
        assert_eq!(Format::from_extension("json"), Some(Format::Json));
        assert_eq!(Format::from_extension("txt"), None);
    }
}
