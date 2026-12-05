//! 見る（設計書 6.1、イシュー #8）。項目を読み、中核が決めた状態を、窓に渡せる形にするだけ。
//! 状態の判断はしない（中核の `compare` が決める）。何も変えない。

#[cfg(not(any(windows, target_os = "macos")))]
use livenest_core::compare::Reading;
use livenest_core::compare::{
    check, summarize, target, Checked, ReadResult, Reader, Role, State, Summary, Unread,
};
use livenest_core::display::{value_text, want_text};
use livenest_core::drift::{drifted, Drift};
use livenest_core::flow::{chosen_for_use, Place};
use livenest_core::items::{Item, ItemSet, OsVersion, Text};
use livenest_core::plan::{make_plan, Selection};
use livenest_core::record::History;
use serde::Serialize;

include!(concat!(env!("OUT_DIR"), "/items.rs"));

/// 窓に渡す「見る」の結果。
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    /// PC の名前。読めなければ `None`
    pc: Option<String>,
    /// OS の名前。読めなければ `None`
    os: Option<String>,
    summary: SummaryView,
    rows: Vec<Row>,
    /// 一覧そのものを作れなかったときの理由（定義が読めない、OS のバージョンが読めない）
    problem: Option<String>,
    /// この OS で、Livenest が設定を変えられるか（いまは Windows だけ。イシュー #11）
    changes: bool,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct SummaryView {
    total: usize,
    should_change: usize,
    unknown: usize,
    by_hand: usize,
    not_applicable: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    id: String,
    title: Text,
    why: Text,
    state: StateView,
    reason: Option<ReasonView>,
    value: Option<Text>,
    want: Option<Text>,
    managed: bool,
    /// 選んで変えられるか（中核の計画に入るか）
    can_change: bool,
    devices: Vec<DeviceRow>,
    sources: Vec<SourceView>,
    /// 手で行う項目の手順
    steps: Option<Text>,
    /// Livenest が値を読む項目か（手順だけの項目は読まない）
    can_check: bool,
    /// この項目が入る用途の組（設計書 5.4）
    uses: Vec<RoleView>,
    /// その組を選んだとき、最初からスイッチを入れる組（中核の `chosen_for_use`）
    picks: Vec<RoleView>,
    /// Livenest が変えたあとで、配信向けでなくなった（設計書 6.1）。そうでなければ `None`
    drift: Option<DriftView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DriftView {
    /// Livenest が変えた日時（記録のまま）
    time: String,
    /// Livenest が変えた値
    after: Text,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum RoleView {
    Streamer,
    VideoPlayout,
    AudioPlayout,
}

const ROLES: [(Role, RoleView); 3] = [
    (Role::Streamer, RoleView::Streamer),
    (Role::VideoPlayout, RoleView::VideoPlayout),
    (Role::AudioPlayout, RoleView::AudioPlayout),
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DeviceRow {
    key: String,
    label: String,
    state: StateView,
    reason: Option<ReasonView>,
    value: Option<Text>,
    want: Option<Text>,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
enum StateView {
    Set,
    ShouldChange,
    Unknown,
    NotApplicable,
    ByHand,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "detail")]
enum ReasonView {
    NeedsAdmin,
    NoValue,
    OutOfRange,
    Error(String),
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SourceView {
    url: String,
    checked: String,
    says: Text,
}

fn state_view(state: &State) -> (StateView, Option<ReasonView>) {
    match state {
        State::Set => (StateView::Set, None),
        State::ShouldChange => (StateView::ShouldChange, None),
        State::Unknown(why) => (StateView::Unknown, Some(reason_view(why))),
        State::ByHand => (StateView::ByHand, None),
        State::NotApplicable => (StateView::NotApplicable, None),
    }
}

fn reason_view(why: &Unread) -> ReasonView {
    match why {
        Unread::NeedsAdmin => ReasonView::NeedsAdmin,
        Unread::NoValue => ReasonView::NoValue,
        Unread::OutOfRange => ReasonView::OutOfRange,
        Unread::Error(text) => ReasonView::Error(text.clone()),
    }
}

/// 定義を読み込む。組み立てのときに取り込んだものだけを使う。
pub fn items() -> Result<ItemSet, String> {
    ItemSet::load(ITEM_FILES.iter().copied()).map_err(|problems| {
        let lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
        format!(
            "the item definitions break the rules:\n{}",
            lines.join("\n")
        )
    })
}

/// 根拠の URL が定義にあるものか（窓から渡された URL を、そのまま開かないため）。
pub fn is_source_url(url: &str) -> bool {
    items().is_ok_and(|set| {
        set.items()
            .iter()
            .any(|item| item.source.iter().any(|s| s.url == url))
    })
}

fn row(
    checked: &Checked<'_>,
    all: &[Checked<'_>],
    picks: &[(RoleView, Vec<String>)],
    drifts: &[Drift],
) -> Row {
    let item: &Item = checked.item;
    let (state, reason) = state_view(&checked.state);
    let want_value = checked.target.value;
    let want = want_value.and_then(|w| want_text(item, w, checked.want_name.as_deref()));
    let value = checked
        .value
        .as_ref()
        .map(|v| value_text(item, v, checked.value_name.as_deref()));
    let devices = checked
        .devices
        .iter()
        .map(|d| {
            let (state, reason) = state_view(&d.state);
            let value = match &d.result {
                ReadResult::Value(v) | ReadResult::Managed(v) => Some(value_text(item, v, None)),
                ReadResult::Failed(_) | ReadResult::NotApplicable => None,
            };
            DeviceRow {
                key: d.key.clone(),
                label: d.label.clone(),
                state,
                reason,
                value,
                want: want_value.and_then(|w| want_text(item, w, None)),
            }
        })
        .collect();
    Row {
        id: item.id.clone(),
        title: item.title.clone(),
        why: item.why.clone(),
        state,
        reason,
        value,
        want,
        managed: checked.managed,
        can_change: make_plan(
            all,
            &[Selection {
                item: item.id.clone(),
                device: None,
            }],
        )
        .changes
        .len()
            == 1,
        devices,
        sources: item
            .source
            .iter()
            .map(|s| SourceView {
                url: s.url.clone(),
                checked: s.checked.clone(),
                says: s.says.clone(),
            })
            .collect(),
        // 確かめた OS の範囲の外では、手順も確かめていないので出さない
        steps: if item.is_manual() && checked.state != State::Unknown(Unread::OutOfRange) {
            item.apply.steps.clone()
        } else {
            None
        },
        can_check: !item.is_steps_only(),
        uses: ROLES
            .iter()
            .filter(|(role, _)| target(item, Some(*role)).preselected)
            .map(|(_, view)| *view)
            .collect(),
        picks: picks
            .iter()
            .filter(|(_, ids)| ids.contains(&item.id))
            .map(|(view, _)| *view)
            .collect(),
        drift: drifts.iter().find(|d| d.item == item.id).map(|d| DriftView {
            time: d.time.clone(),
            after: value_text(item, &d.after, None),
        }),
    }
}

fn summary_view(s: Summary) -> SummaryView {
    SummaryView {
        total: s.total,
        should_change: s.should_change,
        unknown: s.unknown,
        by_hand: s.by_hand,
        not_applicable: s.not_applicable,
    }
}

/// 読んで、状態を決めた結果を作る。並びは「値を読む項目 → 当てはまらない → 手で行う」で、その中は `id` の順。
pub fn look_with(
    os: Result<OsVersion, String>,
    pc: Option<String>,
    os_name: Option<String>,
    reader: &mut dyn Reader,
    records: &[(Place, History)],
) -> Look {
    let empty = |problem: String| Look {
        pc: pc.clone(),
        os: os_name.clone(),
        summary: SummaryView::default(),
        rows: Vec::new(),
        problem: Some(problem),
        changes: false,
    };
    let set = match items() {
        Ok(set) => set,
        Err(problem) => return empty(problem),
    };
    let os = match os {
        Ok(os) => os,
        Err(problem) => return empty(format!("the OS version could not be read: {problem}")),
    };
    let checked = check(&set, &os, None, reader);
    let summary = summary_view(summarize(&checked));
    let picks: Vec<(RoleView, Vec<String>)> = ROLES
        .iter()
        .map(|(role, view)| (*view, chosen_for_use(&checked, *role)))
        .collect();
    let histories: Vec<(Place, &History)> = records.iter().map(|(p, h)| (*p, h)).collect();
    let drifts = drifted(&checked, &histories, reader);
    let mut rows: Vec<Row> = checked
        .iter()
        .map(|c| row(c, &checked, &picks, &drifts))
        .collect();
    let group = |s: StateView| match s {
        StateView::Set | StateView::ShouldChange | StateView::Unknown => 0,
        StateView::NotApplicable => 1,
        StateView::ByHand => 2,
    };
    rows.sort_by(|a, b| {
        group(a.state)
            .cmp(&group(b.state))
            .then_with(|| a.id.cmp(&b.id))
    });
    Look {
        pc,
        os: os_name,
        summary,
        rows,
        problem: None,
        changes: cfg!(windows),
    }
}

/// 値を読む口のない OS で使う口。読まずに、理由つきの「分からない」を返す（推測で埋めない）。
#[cfg(not(any(windows, target_os = "macos")))]
struct NotReadYet;

#[cfg(not(any(windows, target_os = "macos")))]
impl Reader for NotReadYet {
    fn read(&mut self, _item: &Item) -> Reading {
        Reading::Single(ReadResult::Failed(Unread::Error(
            "Livenest does not read values on this OS yet".to_string(),
        )))
    }
}

/// いまの PC を見る。`records` は変えた記録（一覧の「変えたあとで戻った」に使う）。
pub fn look_now(records: Vec<(Place, History)>) -> Look {
    #[cfg(windows)]
    {
        use livenest_os_windows::{os_label, os_version, pc_name, WindowsReader};
        look_with(
            os_version(),
            pc_name().ok(),
            os_label().ok(),
            &mut WindowsReader::new(),
            &records,
        )
    }
    #[cfg(target_os = "macos")]
    {
        use livenest_os_macos::{os_label, os_version, pc_name, MacReader};
        look_with(
            os_version(),
            pc_name().ok(),
            os_label().ok(),
            &mut MacReader::new(),
            &records,
        )
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        look_with(
            Err("Livenest does not read the OS version on this OS yet".to_string()),
            None,
            None,
            &mut NotReadYet,
            &records,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_definitions_load() {
        let set = items().expect("the definitions built into the app follow the rules");
        assert!(set.items().len() >= 33);
        assert!(is_source_url(&set.items()[0].source[0].url));
        assert!(!is_source_url("https://example.com/not-a-source"));
    }
}
