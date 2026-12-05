//! 元に戻す計画（設計書 6.4、イシュー #9）。
//!
//! - 戻すのは、記録の1回分（まとまり）か、その中の1項目
//! - 戻す前にいまの値を読む。Livenest が変えたあとの値と違っていたら「食い違い」として返し、勝手に上書きしない。
//!   利用者が確かめたもの（[`RevertPlan::confirm`]）だけを戻す
//! - 戻すときも変えるときと同じ順で行い、戻したことを記録に追記する（[`crate::plan`]）
//! - 壊れた記録からは計画を作れない（[`History`] は読めた記録からしか作れない）

use serde_json::Value;

use crate::compare::{same, Reader};
use crate::items::{Item, ItemSet};
use crate::plan::{read_value, run, ReadProblem, Report, Session, Step, Writer};
use crate::record::{Action, DeviceRef, History, RecordStore, ResultKind};

/// 何を戻すか。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevertTarget {
    /// まとまり1つをまとめて
    Session(String),
    /// まとまりの中の1項目
    Item {
        session: String,
        item: String,
        device: Option<String>,
    },
}

/// 戻す計画。
#[derive(Debug, Clone, PartialEq)]
pub struct RevertPlan<'a> {
    /// 戻すまとまり
    pub session: String,
    /// 戻す順（変えた順の逆）
    pub steps: Vec<RevertStep<'a>>,
}

/// 戻す計画の1項目。
#[derive(Debug, Clone, PartialEq)]
pub struct RevertStep<'a> {
    pub item_id: String,
    /// 項目の定義。いまの定義にない項目は `None`（戻せない）
    pub item: Option<&'a Item>,
    pub device: Option<DeviceRef>,
    /// 戻す値（記録の前の値）
    pub before: Value,
    /// Livenest が変えたあとの値
    pub after: Value,
    /// いま読んだ値。読めなかったら `None`
    pub now: Option<Value>,
    /// 記録にある値の入れ物（電源プランの GUID など）。古い記録と、入れ物のない項目では `None`
    pub container: Option<String>,
    pub state: RevertState,
}

/// 戻す計画の1項目の状態。
#[derive(Debug, Clone, PartialEq)]
pub enum RevertState {
    /// いまの値が Livenest が変えたあとの値のまま。戻せる
    Ready,
    /// いまの値が、Livenest が変えたあとの値と違う（誰かが手で変えた）。利用者が確かめるまで戻さない
    Conflict,
    /// 食い違いを、利用者が確かめて「戻す」とした
    ConflictConfirmed,
    /// いまの値が、すでに前の値になっている。書くことはない
    AlreadyBack,
    /// すでに別のまとまりで戻した
    AlreadyReverted { by: String },
    /// 変えたときに、変わらなかった・戻した。戻すことはない
    NothingChanged,
    /// いまの値を読めなかった
    CannotRead(ReadProblem),
    /// 機材が見つからないので戻せない。記録は残す（設計書 5.1）
    DeviceMissing,
    /// いまの定義にない項目なので戻せない
    NoDefinition,
    /// 値の入れ物（電源プランなど）が、変えたときと違う。別の入れ物に書かないので戻さない（設計書 6.4）。
    /// `recorded` は記録の入れ物、`now` は、いまの入れ物（読めた範囲）
    OtherContainer {
        recorded: String,
        now: Option<String>,
    },
}

/// 戻す計画を作れなかった理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevertError {
    /// そのまとまりが記録にない
    NoSuchSession,
    /// そのまとまりは「元に戻す」のまとまり。戻したことは戻さない
    NotAChange,
    /// そのまとまりに、その項目がない
    NoSuchItem,
}

/// 戻す計画を作る。いまの値を読むだけで、何も変えない。
pub fn plan_revert<'a>(
    items: &'a ItemSet,
    history: &History,
    target: &RevertTarget,
    reader: &mut dyn Reader,
) -> Result<RevertPlan<'a>, RevertError> {
    let session_id = match target {
        RevertTarget::Session(id) => id,
        RevertTarget::Item { session, .. } => session,
    };
    let session = history
        .session(session_id)
        .ok_or(RevertError::NoSuchSession)?;
    if session.action != Action::Change {
        return Err(RevertError::NotAChange);
    }
    let chosen: Vec<_> = session
        .changes
        .iter()
        .filter(|c| match target {
            RevertTarget::Session(_) => true,
            RevertTarget::Item { item, device, .. } => {
                &c.item == item && c.device.as_ref().map(|d| &d.key) == device.as_ref()
            }
        })
        .collect();
    if chosen.is_empty() {
        return Err(RevertError::NoSuchItem);
    }

    let mut steps = Vec::new();
    for change in chosen.into_iter().rev() {
        let item = items.items().iter().find(|i| i.id == change.item);
        let mut step = RevertStep {
            item_id: change.item.clone(),
            item,
            device: change.device.clone(),
            before: change.before.clone(),
            after: change.after.clone(),
            now: None,
            container: change.container.clone(),
            state: RevertState::Ready,
        };
        step.state = if let Some(by) = reverted_by(history, session_id, change) {
            RevertState::AlreadyReverted { by }
        } else if matches!(
            change.result.as_ref().map(|r| r.kind),
            Some(ResultKind::NotChanged | ResultKind::RolledBack)
        ) {
            RevertState::NothingChanged
        } else if let Some(item) = item {
            // 結果が「変えた」「戻せなかった」、または結果を書く前に止まったもの。
            // 記録に入れ物があれば、まず入れ物を比べる。違えば、いまの値は別の入れ物の値なので比べない
            let elsewhere = match &change.container {
                None => Ok(None),
                Some(recorded) => match reader.container(item) {
                    Ok(now) if now.as_deref() == Some(recorded.as_str()) => Ok(None),
                    Ok(now) => Ok(Some(RevertState::OtherContainer {
                        recorded: recorded.clone(),
                        now,
                    })),
                    Err(why) => Err(why),
                },
            };
            match elsewhere {
                Err(why) => RevertState::CannotRead(ReadProblem::Unread(why)),
                Ok(Some(state)) => state,
                Ok(None) => match read_value(reader, item, change.device.as_ref()) {
                Ok(now) => {
                    let state = if same(&now, &change.after) {
                        RevertState::Ready
                    } else if same(&now, &change.before) {
                        RevertState::AlreadyBack
                    } else {
                        RevertState::Conflict
                    };
                    step.now = Some(now);
                    state
                }
                Err(ReadProblem::NoSuchDevice) => RevertState::DeviceMissing,
                Err(problem) => RevertState::CannotRead(problem),
                },
            }
        } else {
            RevertState::NoDefinition
        };
        steps.push(step);
    }
    Ok(RevertPlan {
        session: session_id.clone(),
        steps,
    })
}

/// 同じ項目を、あとのまとまりで戻し終えたか。戻したまとまりの名前を返す。
pub(crate) fn reverted_by(
    history: &History,
    session: &str,
    change: &crate::record::ChangeLog,
) -> Option<String> {
    history
        .sessions()
        .iter()
        .filter(|s| s.action == Action::Revert)
        .find(|s| {
            s.changes.iter().any(|c| {
                c.reverts.as_deref() == Some(session)
                    && c.item == change.item
                    && c.device == change.device
                    && matches!(c.result.as_ref().map(|r| r.kind), Some(ResultKind::Changed))
            })
        })
        .map(|s| s.id.clone())
}

impl RevertPlan<'_> {
    /// 食い違いの項目を、利用者が確かめて「戻す」とした。食い違いの項目でなければ `false`。
    pub fn confirm(&mut self, item: &str, device: Option<&str>) -> bool {
        let found = self
            .steps
            .iter_mut()
            .find(|s| s.item_id == item && s.device.as_ref().map(|d| d.key.as_str()) == device);
        match found {
            Some(step) if step.state == RevertState::Conflict => {
                step.state = RevertState::ConflictConfirmed;
                true
            }
            _ => false,
        }
    }

    /// 戻せる項目があるか。
    pub fn has_work(&self) -> bool {
        self.steps
            .iter()
            .any(|s| matches!(s.state, RevertState::Ready | RevertState::ConflictConfirmed))
    }
}

/// 戻す計画どおりに戻す。戻すのは「戻せる」と「食い違いを確かめた」項目だけ。
/// 記録は、戻すまとまりを書いたのと同じ場所に書く（呼ぶ側が同じ `store` を渡す）。
pub fn execute_revert(
    plan: &RevertPlan<'_>,
    session: &Session,
    reader: &mut dyn Reader,
    writer: &mut dyn Writer,
    store: &mut dyn RecordStore,
) -> Report {
    let steps: Vec<Step<'_>> = plan
        .steps
        .iter()
        .filter_map(|s| {
            let expect = match s.state {
                RevertState::Ready => &s.after,
                // 利用者が見た「いまの値」のままのときだけ戻す
                RevertState::ConflictConfirmed => s.now.as_ref()?,
                _ => return None,
            };
            Some(Step {
                item: s.item?,
                device: s.device.as_ref(),
                expect,
                target: &s.before,
                reverts: Some(plan.session.as_str()),
                container: s.container.as_deref(),
            })
        })
        .collect();
    run(&steps, Action::Revert, session, reader, writer, store)
}
