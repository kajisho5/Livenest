//! 変える計画と、変える順（設計書 6.2、イシュー #9）。
//!
//! - 計画は、利用者が選んだ項目からだけ作る。選ばれていない項目は入らない
//! - 変えるのは1項目ずつ、次の順だけ：もう一度読む → 記録に前の値を書く → 変える → 読み直して確かめる
//! - この順は型で縛る。OS の書く口（[`Writer`]）は [`WritePermit`] がないと呼べず、
//!   [`WritePermit`] は記録に前の値を書けたあとにしか作れない（この中でだけ作る）
//! - 記録に書けなかった項目は変えない。1項目が失敗しても、ほかの項目は続ける

use serde_json::Value;

use crate::compare::{same, Checked, ReadResult, Reader, Reading, State, Unread};
use crate::items::{ApplyKind, Item, Restart, Text};
use crate::record::{Action, DeviceRef, Entry, History, RecordStore, ResultKind};

/// 利用者が選んだもの。機材ごとの項目では機材の `key` も選ぶ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    pub item: String,
    pub device: Option<String>,
}

/// 変える計画（設計書 6.2 の 2：項目、いまの値、変えたあとの値、副作用、再起動が要るか）。
#[derive(Debug, Clone, PartialEq)]
pub struct Plan<'a> {
    /// 変える順に並ぶ
    pub changes: Vec<PlannedChange<'a>>,
    /// 選ばれたが計画に入れなかったもの。理由つき
    pub refused: Vec<Refused>,
}

/// 計画の1項目。
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedChange<'a> {
    pub item: &'a Item,
    pub device: Option<DeviceRef>,
    /// 計画を作ったときに読めた値
    pub now: Value,
    /// 変えたあとの値（定義の配信向けの値）
    pub after: Value,
}

impl PlannedChange<'_> {
    /// 変えたときの副作用
    pub fn risk(&self) -> &Text {
        &self.item.risk
    }
    /// 変えたあとに要ること
    pub fn restart(&self) -> Restart {
        self.item.needs.restart
    }
    /// 変えるのに管理者の権限が要るか（要るものは PC 全体の記録に、要らないものは利用者ごとの記録に書く。設計書 6.3・6.5）
    pub fn needs_admin(&self) -> bool {
        self.item.needs.admin.apply
    }
}

/// 計画に入れなかったもの。
#[derive(Debug, Clone, PartialEq)]
pub struct Refused {
    pub item: String,
    pub device: Option<String>,
    pub why: Refusal,
}

/// 計画に入れなかった理由。
#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    /// 動いている OS の項目にない
    NoSuchItem,
    /// 手で行う項目。Livenest は変えない
    ByHand,
    /// 会社の管理で決められている。変えても戻されるので変えない（設計書 10 章）
    Managed,
    /// いまの値を読めなかった。前の値を記録できないので変えない
    NotRead(Unread),
    /// このPCには当てはまらない
    NotApplicable,
    /// すでに配信向けの値になっている
    AlreadySet,
    /// 機材ごとの項目なのに機材が選ばれていない、または機材ごとでない項目に機材が選ばれた
    DeviceChoice,
    /// 選ばれた機材が見つからない
    NoSuchDevice,
    /// 配信向けの値が1つに決まっていない（どれか1つでよい値）。何に変えるか決められない
    NoSingleValue,
    /// 同じものが2回選ばれた
    Duplicate,
}

/// 選ばれた項目から計画を作る。`checked` は、いま読んで比べた結果（[`crate::compare::check`]）。
///
/// 並びは選ばれた順。ただし電源プランを変える項目は先にする（ほかの電源の項目は、有効なプランの中の値を変えるため。
/// `win.power.plan-high-performance` の定義の `needs.note`）。
pub fn make_plan<'a>(checked: &[Checked<'a>], selected: &[Selection]) -> Plan<'a> {
    let mut plan = Plan {
        changes: Vec::new(),
        refused: Vec::new(),
    };
    let mut seen: Vec<&Selection> = Vec::new();
    for selection in selected {
        let refuse = |why: Refusal| Refused {
            item: selection.item.clone(),
            device: selection.device.clone(),
            why,
        };
        if seen.contains(&selection) {
            plan.refused.push(refuse(Refusal::Duplicate));
            continue;
        }
        seen.push(selection);
        match plan_one(checked, selection) {
            Ok(change) => plan.changes.push(change),
            Err(why) => plan.refused.push(refuse(why)),
        }
    }
    // 安定な並べ替え：プランを変える項目だけを前へ
    plan.changes
        .sort_by_key(|c| c.item.apply.kind != ApplyKind::PowerActiveScheme);
    plan
}

fn plan_one<'a>(
    checked: &[Checked<'a>],
    selection: &Selection,
) -> Result<PlannedChange<'a>, Refusal> {
    let found = checked
        .iter()
        .find(|c| c.item.id == selection.item)
        .ok_or(Refusal::NoSuchItem)?;
    let item = found.item;
    if item.is_manual() {
        return Err(Refusal::ByHand);
    }
    let after = found.target.value.ok_or(Refusal::ByHand)?.clone();
    if after.is_object() || after.is_array() || after.is_null() {
        return Err(Refusal::NoSingleValue);
    }
    match (item.each.is_some(), &selection.device) {
        (false, None) => {
            let now = match (&found.state, &found.value) {
                (_, _) if found.managed => return Err(Refusal::Managed),
                (State::ShouldChange, Some(now)) => now.clone(),
                (State::Set, _) => return Err(Refusal::AlreadySet),
                (State::Unknown(why), _) => return Err(Refusal::NotRead(why.clone())),
                (State::NotApplicable, _) => return Err(Refusal::NotApplicable),
                (State::ByHand, _) => return Err(Refusal::ByHand),
                (State::ShouldChange, None) => {
                    return Err(Refusal::NotRead(Unread::NoValue));
                }
            };
            Ok(PlannedChange {
                item,
                device: None,
                now,
                after,
            })
        }
        (true, Some(key)) => {
            let device = found
                .devices
                .iter()
                .find(|d| &d.key == key)
                .ok_or(Refusal::NoSuchDevice)?;
            let now = match (&device.result, &device.state) {
                (ReadResult::Managed(_), _) => return Err(Refusal::Managed),
                (ReadResult::Value(now), State::ShouldChange) => now.clone(),
                (ReadResult::Value(_), _) => return Err(Refusal::AlreadySet),
                (ReadResult::Failed(why), _) => return Err(Refusal::NotRead(why.clone())),
                (ReadResult::NotApplicable, _) => return Err(Refusal::NotApplicable),
            };
            Ok(PlannedChange {
                item,
                device: Some(DeviceRef {
                    key: device.key.clone(),
                    label: device.label.clone(),
                }),
                now,
                after,
            })
        }
        (true, None) | (false, Some(_)) => Err(Refusal::DeviceChoice),
    }
}

/// OS の書く口。OS の部品（`livenest-os-*`）が作る。
pub trait Writer {
    /// 許可された1つの値を書く。書けたと OS が返したら `Ok`。本当に変わったかは、中核が読み直して確かめる。
    fn write(&mut self, permit: &WritePermit<'_>) -> Result<(), String>;
}

/// 書いてよいという許可。記録に前の値を書けたあとに、この中でだけ作る。
#[derive(Debug)]
pub struct WritePermit<'a> {
    item: &'a Item,
    device: Option<&'a DeviceRef>,
    value: &'a Value,
    container: Option<&'a str>,
}

impl<'a> WritePermit<'a> {
    pub fn item(&self) -> &'a Item {
        self.item
    }
    pub fn device(&self) -> Option<&'a DeviceRef> {
        self.device
    }
    pub fn value(&self) -> &'a Value {
        self.value
    }
    /// 書く先の入れ物（電源プランの GUID など）。記録に書いたのと同じもの。入れ物のない項目では `None`
    pub fn container(&self) -> Option<&'a str> {
        self.container
    }
}

/// まとまりの名前と、記録に書く日時とバージョン。日時は呼ぶ側が決める（中核は時計を読まない）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: String,
    pub time: String,
    pub version: String,
}

/// 実行の結果。
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// まとまりを始められなかった理由。始められなかったときは、何も変えていない
    pub not_started: Option<NotStarted>,
    /// 項目ごとの結果。行った順
    pub items: Vec<ItemReport>,
}

/// まとまりを始められなかった理由。
#[derive(Debug, Clone, PartialEq)]
pub enum NotStarted {
    /// 記録を読めなかった
    CannotRead(String),
    /// いまの記録が壊れている。壊れた記録のままでは変えても戻せないので変えない
    Broken(crate::record::Broken),
    /// 同じ名前のまとまりが、もう記録にある
    DuplicateSession,
    /// まとまりの始まりを記録に書けなかった
    CannotRecord(String),
    /// 計画が空
    Empty,
}

/// 1項目の結果。
#[derive(Debug, Clone, PartialEq)]
pub struct ItemReport {
    pub item: String,
    pub device: Option<DeviceRef>,
    pub outcome: Outcome,
    /// 結果を記録に書けたか。書けなくても、前の値は記録にあるので戻せる
    pub result_recorded: bool,
}

/// 1項目の結果の種類。
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// 狙った値になった
    Changed,
    /// もう一度読んだら、すでに狙った値だった。何も書いていない
    AlreadySet,
    /// 計画を作ったあとで値が変わっていた。何も書いていない
    ChangedSincePlan { now: Value },
    /// 戻すときに、値の入れ物（電源プランなど）が記録と違った。何も書いていない（設計書 6.4）
    OtherContainer {
        recorded: String,
        now: Option<String>,
    },
    /// もう一度読めなかった。何も書いていない
    CannotRead(ReadProblem),
    /// 記録に前の値を書けなかった。何も書いていない
    NotRecorded(String),
    /// 変わらなかった（前の値のまま）
    NotChanged { reason: Option<String> },
    /// 狙った値にならなかったので、前の値に戻した
    RolledBack { reason: Option<String> },
    /// 狙った値にならず、前の値にも戻せなかった。`now` は最後に読めた値
    LeftDifferent {
        now: Option<Value>,
        reason: Option<String>,
    },
}

/// もう一度読んだときに、値を得られなかった理由。
#[derive(Debug, Clone, PartialEq)]
pub enum ReadProblem {
    Unread(Unread),
    /// 会社の管理で決められている
    Managed,
    /// 機材が見つからない
    NoSuchDevice,
    /// このPCには当てはまらない
    NotApplicable,
    /// 読む口が定義と合わない形で返した
    WrongShape,
}

/// 計画どおりに変える。管理者の権限が要る項目と要らない項目は記録の場所が違うので、呼ぶ側が分けて呼ぶ（設計書 6.3）。
pub fn execute(
    plan: &Plan<'_>,
    session: &Session,
    reader: &mut dyn Reader,
    writer: &mut dyn Writer,
    store: &mut dyn RecordStore,
) -> Report {
    let steps: Vec<Step<'_>> = plan
        .changes
        .iter()
        .map(|c| Step {
            item: c.item,
            device: c.device.as_ref(),
            expect: &c.now,
            target: &c.after,
            reverts: None,
            container: None,
        })
        .collect();
    run(&steps, Action::Change, session, reader, writer, store)
}

/// 1項目の仕事。変えるときも戻すときも同じ順で行う。
pub(crate) struct Step<'a> {
    pub item: &'a Item,
    pub device: Option<&'a DeviceRef>,
    /// もう一度読んだときに、こうなっているはずの値（利用者が見て確かめた値）
    pub expect: &'a Value,
    /// 書く値
    pub target: &'a Value,
    /// 戻すときは戻すまとまりの名前
    pub reverts: Option<&'a str>,
    /// 戻すときに、記録にある値の入れ物。いまの入れ物がこれと違えば書かない
    pub container: Option<&'a str>,
}

/// まとまりを始め、1項目ずつ行う。
pub(crate) fn run(
    steps: &[Step<'_>],
    action: Action,
    session: &Session,
    reader: &mut dyn Reader,
    writer: &mut dyn Writer,
    store: &mut dyn RecordStore,
) -> Report {
    let not_started = |why: NotStarted| Report {
        not_started: Some(why),
        items: Vec::new(),
    };
    if steps.is_empty() {
        return not_started(NotStarted::Empty);
    }
    let text = match store.read_all() {
        Ok(text) => text,
        Err(why) => return not_started(NotStarted::CannotRead(why)),
    };
    let history = match History::parse(&text) {
        Ok(history) => history,
        Err(broken) => return not_started(NotStarted::Broken(broken)),
    };
    if history.session(&session.id).is_some() {
        return not_started(NotStarted::DuplicateSession);
    }
    let start = Entry::Session {
        session: session.id.clone(),
        time: session.time.clone(),
        version: session.version.clone(),
        action,
    };
    if let Err(why) = store.append(&start.to_line()) {
        return not_started(NotStarted::CannotRecord(why));
    }
    // 記録に書けなかったら、そこで止める。残りの項目も変えない（記録が書けない状態で変え続けない）
    let mut not_recorded: Option<String> = None;
    let items = steps
        .iter()
        .map(|step| match &not_recorded {
            Some(why) => ItemReport {
                item: step.item.id.clone(),
                device: step.device.cloned(),
                outcome: Outcome::NotRecorded(why.clone()),
                result_recorded: false,
            },
            None => {
                let done = run_step(step, &session.id, reader, writer, store);
                if let Outcome::NotRecorded(why) = &done.outcome {
                    not_recorded = Some(why.clone());
                }
                done
            }
        })
        .collect();
    Report {
        not_started: None,
        items,
    }
}

/// 1項目：もう一度読む → 記録に前の値を書く → 変える → 読み直して確かめる（設計書 6.2 の 4）。
fn run_step(
    step: &Step<'_>,
    session: &str,
    reader: &mut dyn Reader,
    writer: &mut dyn Writer,
    store: &mut dyn RecordStore,
) -> ItemReport {
    let report = |outcome: Outcome, result_recorded: bool| ItemReport {
        item: step.item.id.clone(),
        device: step.device.cloned(),
        outcome,
        result_recorded,
    };

    // 1. もう一度読む
    let before = match read_value(reader, step.item, step.device) {
        Ok(value) => value,
        Err(problem) => return report(Outcome::CannotRead(problem), false),
    };
    if same(&before, step.target) {
        return report(Outcome::AlreadySet, false);
    }
    if !same(&before, step.expect) {
        return report(Outcome::ChangedSincePlan { now: before }, false);
    }
    // 値の入れ物（電源プランなど）。戻すときは、記録と同じ入れ物のときだけ書く（設計書 6.4）
    let container = match reader.container(step.item) {
        Ok(container) => container,
        Err(why) => return report(Outcome::CannotRead(ReadProblem::Unread(why)), false),
    };
    if let Some(recorded) = step.container {
        if container.as_deref() != Some(recorded) {
            return report(
                Outcome::OtherContainer {
                    recorded: recorded.to_string(),
                    now: container,
                },
                false,
            );
        }
    }

    // 2. 記録に前の値を書く。書けなければ変えない
    let entry = Entry::Before {
        session: session.to_string(),
        item: step.item.id.clone(),
        device: step.device.cloned(),
        before: before.clone(),
        after: step.target.clone(),
        reverts: step.reverts.map(str::to_string),
        container: container.clone(),
    };
    if let Err(why) = store.append(&entry.to_line()) {
        return report(Outcome::NotRecorded(why), false);
    }

    // 3. 変える（許可は、記録に書けたここでだけ作る）
    let permit = WritePermit {
        item: step.item,
        device: step.device,
        value: step.target,
        container: container.as_deref(),
    };
    let written = writer.write(&permit);

    // 4. 読み直して確かめる。狙った値でなければ、戻せるなら戻す
    let reason = written.err();
    let (kind, now, reason) = match read_value(reader, step.item, step.device) {
        Ok(now) if same(&now, step.target) => (ResultKind::Changed, Some(now), reason),
        Ok(now) if same(&now, &before) => (ResultKind::NotChanged, Some(now), reason),
        Ok(_) => {
            let rollback = WritePermit {
                item: step.item,
                device: step.device,
                value: &before,
                container: container.as_deref(),
            };
            let back = writer.write(&rollback);
            let reason = join(reason, back.err());
            match read_value(reader, step.item, step.device) {
                Ok(now) if same(&now, &before) => (ResultKind::RolledBack, Some(now), reason),
                Ok(now) => (ResultKind::LeftDifferent, Some(now), reason),
                Err(problem) => (
                    ResultKind::LeftDifferent,
                    None,
                    join(reason, Some(format!("{problem:?}"))),
                ),
            }
        }
        Err(problem) => (
            ResultKind::LeftDifferent,
            None,
            join(reason, Some(format!("could not read again: {problem:?}"))),
        ),
    };
    let result = Entry::Result {
        session: session.to_string(),
        item: step.item.id.clone(),
        device: step.device.cloned(),
        result: kind,
        now: now.clone(),
        reason: reason.clone(),
    };
    let recorded = store.append(&result.to_line()).is_ok();
    let outcome = match kind {
        ResultKind::Changed => Outcome::Changed,
        ResultKind::NotChanged => Outcome::NotChanged { reason },
        ResultKind::RolledBack => Outcome::RolledBack { reason },
        ResultKind::LeftDifferent => Outcome::LeftDifferent { now, reason },
    };
    report(outcome, recorded)
}

fn join(a: Option<String>, b: Option<String>) -> Option<String> {
    match (a, b) {
        (Some(a), Some(b)) => Some(format!("{a}; {b}")),
        (a, b) => a.or(b),
    }
}

/// 1つの値を読む。機材ごとの項目ではその機材の値。
pub fn read_value(
    reader: &mut dyn Reader,
    item: &Item,
    device: Option<&DeviceRef>,
) -> Result<Value, ReadProblem> {
    let result = match (reader.read(item), device) {
        (Reading::Single(result), None) => result,
        (Reading::Devices(devices), Some(device)) => {
            devices
                .into_iter()
                .find(|d| d.key == device.key)
                .ok_or(ReadProblem::NoSuchDevice)?
                .result
        }
        (Reading::Single(ReadResult::Failed(why)), Some(_)) => ReadResult::Failed(why),
        _ => return Err(ReadProblem::WrongShape),
    };
    match result {
        ReadResult::Value(value) => Ok(value),
        ReadResult::Managed(_) => Err(ReadProblem::Managed),
        ReadResult::Failed(why) => Err(ReadProblem::Unread(why)),
        ReadResult::NotApplicable => Err(ReadProblem::NotApplicable),
    }
}
