//! いまの値との比べ方と、状態（設計書 6.1、イシュー #6）。
//!
//! - 値を読むのは OS の口（[`Reader`]）。中核は OS に触らない
//! - 読めなかったものは「分からない」。「設定済み」にはしない
//! - 手順だけの項目は読まずに「手で行う」にする
//! - 範囲の外の OS では読まずに「分からない」にする（設計書 10 章）

use serde_json::Value;

use crate::items::{Fit, Item, ItemSet, OsVersion};

/// 値を読む口。OS ごとの部品（`livenest-os-*`）が作る。
pub trait Reader {
    /// 項目のいまの値を読む。手順だけの項目と範囲の外の項目では呼ばれない。
    fn read(&mut self, item: &Item) -> Reading;

    /// OS が値に付けている名前（電源プランの名前など）。なければ `None`。
    fn value_name(&mut self, _item: &Item, _value: &Value) -> Option<String> {
        None
    }

    /// 値の入れ物（設計書 6.3 の `container`）。Windows の電源プランの中の設定なら、いま有効な電源プランの GUID。
    /// 入れ物で書く先が変わらない項目では `Ok(None)`。入れ物を読めなかったら `Err`
    fn container(&mut self, _item: &Item) -> Result<Option<String>, Unread> {
        Ok(None)
    }

    /// 入れ物に OS が付けている名前（電源プランの名前）。分からなければ `None`
    fn container_name(&mut self, _item: &Item, _container: &str) -> Option<String> {
        None
    }
}

/// 1項目を読んだ結果。
#[derive(Debug, Clone, PartialEq)]
pub enum Reading {
    /// 1つの値の項目
    Single(ReadResult),
    /// 機材ごとの項目（`each` のある項目）。機材が1つもなければ空。
    /// 機材の一覧そのものを読めなかったとき（権限がないなど）は、`Single(ReadResult::Failed(..))` で返す
    Devices(Vec<DeviceReading>),
}

/// 機材1つを読んだ結果。
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceReading {
    /// 記録に書く変わらない名前（定義の `each.key` で選んだもの）
    pub key: String,
    /// 画面に出す名前（定義の `each.label` で選んだもの）
    pub label: String,
    pub result: ReadResult,
}

/// 読んだ結果の3つ。
#[derive(Debug, Clone, PartialEq)]
pub enum ReadResult {
    /// 読めた（値）
    Value(Value),
    /// 読めた。ただし会社の管理（グループポリシーなど）で決められていて、変えても戻される（設計書 10 章）。値はポリシーで決まったもの
    Managed(Value),
    /// 読めなかった（理由）
    Failed(Unread),
    /// このPC・このOSには当てはまらない
    NotApplicable,
}

/// 読めなかった理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unread {
    /// 管理者の権限が要る（設計書 6.5）
    NeedsAdmin,
    /// 値が入っていない。推測で埋めない
    NoValue,
    /// 項目を確かめた OS のバージョンの範囲の外（設計書 10 章）
    OutOfRange,
    /// そのほか。OS の口が返した理由
    Error(String),
}

/// 用途の組（設計書 5.4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// 配信機
    Streamer,
    /// 映像送出機
    VideoPlayout,
    /// 音響送出機
    AudioPlayout,
}

/// 比べる相手の値と、その用途の組で最初から選ぶか。
#[derive(Debug, Clone, PartialEq)]
pub struct Target<'a> {
    /// 配信向けの値。手順だけの項目は `None`
    pub value: Option<&'a Value>,
    /// 用途の組で最初から選ぶか。組を選んでいないときは `false`
    pub preselected: bool,
}

/// 項目の状態（設計書 6.1）。
#[derive(Debug, Clone, PartialEq)]
pub enum State {
    /// 読めて、配信向けの値と同じ
    Set,
    /// 読めて、配信向けの値と違う
    ShouldChange,
    /// 読めなかった
    Unknown(Unread),
    /// 手順だけの項目。自動では変えず、読みもしない
    ByHand,
    /// このPC・このOSには当てはまらない（設計書 5.1。機材が1つもないときなど）
    NotApplicable,
}

/// 1項目の比べた結果。
#[derive(Debug, Clone, PartialEq)]
pub struct Checked<'a> {
    pub item: &'a Item,
    pub target: Target<'a>,
    /// 1つの値の項目で読めた値
    pub value: Option<Value>,
    /// 会社の管理で決められている（変えない）
    pub managed: bool,
    /// 読めた値に OS が付けている名前
    pub value_name: Option<String>,
    /// 配信向けの値に OS が付けている名前
    pub want_name: Option<String>,
    /// 機材ごとの項目の、機材ごとの結果
    pub devices: Vec<CheckedDevice>,
    /// 項目の状態。機材ごとの項目は機材の中でいちばん悪いもの
    pub state: State,
}

/// 機材1つの比べた結果。
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedDevice {
    pub key: String,
    pub label: String,
    pub result: ReadResult,
    pub state: State,
}

/// いちばん上の1文に使う数。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Summary {
    /// 全体の数。値を読む項目（設定済み・変えたほうがよい・分からない）の数で、手で行う項目と当てはまらない項目は入れない
    pub total: usize,
    /// 変えたほうがよい数
    pub should_change: usize,
    /// 分からない数
    pub unknown: usize,
    /// 手で行う数
    pub by_hand: usize,
    /// 当てはまらない数
    pub not_applicable: usize,
}

/// 項目の比べる相手を選ぶ。組の値が `null`（最初は選ばない）なら、定義の配信向けの値と比べる。
pub fn target(item: &Item, role: Option<Role>) -> Target<'_> {
    let profile = role.map(|role| {
        let profiles = &item.want.profiles;
        match role {
            Role::Streamer => &profiles.streamer,
            Role::VideoPlayout => &profiles.video_playout,
            Role::AudioPlayout => &profiles.audio_playout,
        }
    });
    let preselected = profile.is_some_and(|value| !value.is_null());
    let value = if item.is_steps_only() {
        None
    } else {
        Some(
            profile
                .filter(|value| !value.is_null())
                .unwrap_or(&item.want.value),
        )
    };
    Target { value, preselected }
}

/// 動いている OS に当てはまる項目を読み、状態を決める。ほかの OS の項目は入れない。
pub fn check<'a>(
    items: &'a ItemSet,
    os: &OsVersion,
    role: Option<Role>,
    reader: &mut dyn Reader,
) -> Vec<Checked<'a>> {
    items
        .for_os(os)
        .into_iter()
        .map(|(item, fit)| check_item(item, fit, role, reader))
        .collect()
}

/// 1項目を読み、状態を決める。
pub fn check_item<'a>(
    item: &'a Item,
    fit: Fit,
    role: Option<Role>,
    reader: &mut dyn Reader,
) -> Checked<'a> {
    let target = target(item, role);
    let mut checked = Checked {
        item,
        target,
        value: None,
        managed: false,
        value_name: None,
        want_name: None,
        devices: Vec::new(),
        state: State::ByHand,
    };
    // 確かめた OS のバージョンの範囲の外では、手順だけの項目も「分からない」にする（設計書 10 章）。
    // その OS では、手順の画面やその設定がないことがあるため（macOS 26 のスクリーンセーバなど）
    if fit == Fit::OutOfRange {
        checked.state = State::Unknown(Unread::OutOfRange);
        return checked;
    }
    if item.is_steps_only() {
        return checked;
    }
    let want = checked.target.value.unwrap_or(&Value::Null);
    match (reader.read(item), item.each.is_some()) {
        (Reading::Single(result), false) => {
            checked.state = state_of(&result, want);
            if let ReadResult::Value(value) | ReadResult::Managed(value) = &result {
                checked.value_name = reader.value_name(item, value);
                if !want.is_null() {
                    checked.want_name = reader.value_name(item, want);
                }
            }
            match result {
                ReadResult::Value(value) => checked.value = Some(value),
                ReadResult::Managed(value) => {
                    checked.value = Some(value);
                    checked.managed = true;
                }
                ReadResult::Failed(_) | ReadResult::NotApplicable => {}
            }
        }
        (Reading::Devices(devices), true) => {
            checked.devices = devices
                .into_iter()
                .map(|device| CheckedDevice {
                    state: state_of(&device.result, want),
                    key: device.key,
                    label: device.label,
                    result: device.result,
                })
                .collect();
            checked.state = worst(checked.devices.iter().map(|d| &d.state));
        }
        // 機材の一覧そのものを読めなかった。理由をそのまま「分からない」にする
        (Reading::Single(ReadResult::Failed(why)), true) => {
            checked.state = State::Unknown(why);
        }
        // OS の口が定義と合わない形で返した。値を推測せず「分からない」にする
        (Reading::Single(_), true) => {
            checked.state = State::Unknown(Unread::Error(
                "one value was read for an item that is read for each device".to_string(),
            ));
        }
        (Reading::Devices(_), false) => {
            checked.state = State::Unknown(Unread::Error(
                "values for devices were read for an item that has one value".to_string(),
            ));
        }
    }
    checked
}

/// 数を数える。
pub fn summarize(checked: &[Checked<'_>]) -> Summary {
    let mut summary = Summary::default();
    for item in checked {
        match item.state {
            State::Set => summary.total += 1,
            State::ShouldChange => {
                summary.total += 1;
                summary.should_change += 1;
            }
            State::Unknown(_) => {
                summary.total += 1;
                summary.unknown += 1;
            }
            State::ByHand => summary.by_hand += 1,
            State::NotApplicable => summary.not_applicable += 1,
        }
    }
    summary
}

/// 読んだ結果と配信向けの値から、状態を決める。
fn state_of(result: &ReadResult, want: &Value) -> State {
    match result {
        ReadResult::Value(value) | ReadResult::Managed(value) if matches(want, value) => State::Set,
        ReadResult::Value(_) | ReadResult::Managed(_) => State::ShouldChange,
        ReadResult::Failed(why) => State::Unknown(why.clone()),
        ReadResult::NotApplicable => State::NotApplicable,
    }
}

/// 機材の中でいちばん悪い状態。変えたほうがよい、分からない、設定済みの順に悪い。
/// 当てはまらない機材は数えない。すべて当てはまらない（機材が1つもないときも）なら「当てはまらない」。
fn worst<'s>(states: impl Iterator<Item = &'s State>) -> State {
    let rank = |state: &State| match state {
        State::ShouldChange => 3,
        State::Unknown(_) => 2,
        State::Set => 1,
        State::ByHand | State::NotApplicable => 0,
    };
    states
        .filter(|state| rank(state) > 0)
        .max_by_key(|state| rank(state))
        .cloned()
        .unwrap_or(State::NotApplicable)
}

/// 読めた値が配信向けの値に合うか。`{"any_of": [...]}` は、どれか1つと同じなら合う。
fn matches(want: &Value, value: &Value) -> bool {
    if let Some(choices) = any_of(want) {
        return choices.iter().any(|choice| same(choice, value));
    }
    same(want, value)
}

fn any_of(want: &Value) -> Option<&Vec<Value>> {
    let map = want.as_object()?;
    if map.len() != 1 {
        return None;
    }
    map.get("any_of")?.as_array()
}

/// 同じ値か。数は整数と小数の書き方の違いを見ない（0 と 0.0 は同じ）。
pub(crate) fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => match (x.as_i64(), y.as_i64()) {
            (Some(x), Some(y)) => x == y,
            _ => x.as_f64() == y.as_f64(),
        },
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn values_match() {
        assert!(matches(&json!(0), &json!(0)));
        assert!(matches(&json!(0), &json!(0.0)));
        assert!(!matches(&json!(0), &json!(1800)));
        assert!(!matches(&json!(0), &json!("0")));
        assert!(!matches(&json!(false), &json!(0)));
        assert!(matches(&json!("1"), &json!("1")));
        let sync = json!({ "any_of": ["NTP", "NT5DS", "AllSync"] });
        assert!(matches(&sync, &json!("NT5DS")));
        assert!(!matches(&sync, &json!("NoSync")));
    }

    #[test]
    fn the_worst_device_decides() {
        let unknown = State::Unknown(Unread::NeedsAdmin);
        assert_eq!(worst([State::Set, unknown.clone()].iter()), unknown.clone());
        assert_eq!(
            worst([unknown.clone(), State::ShouldChange, State::Set].iter()),
            State::ShouldChange
        );
        assert_eq!(worst([State::NotApplicable, State::Set].iter()), State::Set);
        assert_eq!(worst([State::NotApplicable].iter()), State::NotApplicable);
        assert_eq!(worst([].iter()), State::NotApplicable);
    }
}
