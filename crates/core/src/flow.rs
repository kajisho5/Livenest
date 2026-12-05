//! 変える流れと、元に戻す流れ（設計書 6.2・6.4・6.5、イシュー #11）。
//!
//! アプリの窓から呼ばれる。どの項目を誰が変えるか、権限つきの部分の結果をどう読むかは、すべてここで決める。
//! OS に触るのは、渡された口（読む口、書く口、記録、権限つきの部分を起動する口）だけ。
//!
//! 変える順（イシュー #11 で決めた）
//!
//! 1. 利用者が確かめたときの値と、いまの値を比べる。違う項目は変えない
//! 2. 管理者の権限が要る項目（定義の `needs.admin.apply`）を、権限つきの部分で先に変える。
//!    権限つきの部分を起動できなかったとき（権限の確認で「いいえ」、禁止されている）や、
//!    計画を拒まれたときは、ほかの項目も変えずに止める
//! 3. 権限が要らない項目を、アプリが権限なしで変える。記録は利用者ごとの場所に書く
//! 4. 3 で Windows に断られた PC 全体の項目は、権限つきの部分で変え直す（定義の `needs.note`）。
//!    このとき起動できなければ、その項目だけを「変えられなかった」とする
//!
//! 電源プランと、ほかの電源の項目を一緒に変えるとき（ほかの電源の項目は、有効なプランの中の値を変える）
//!
//! - 3・4 を、プランを変える項目だけで先に行う。断られて権限つきの部分で変え直すのも、ほかの項目より先
//! - プランが変わったら、ほかの電源の項目の値を新しいプランから読み直し、その値を前の値として変える。
//!   確かめの画面の値は前のプランの値なので、「確かめたあとで変わった」とはしない
//! - プランが変わらなかったら、ほかの電源の項目は、確かめの画面で見たいまのプランの中で変える

use serde_json::Value;

use crate::compare::{check, same, target, Checked, Reader, Role};
use crate::helper::{
    helper_may_change, ChangeRequest, HelperExit, HelperPlan, RevertRequest, SCHEMA,
};
use crate::items::{ApplyKind, Item, ItemSet, OsVersion, Restart};
use crate::plan::{
    execute, make_plan, read_value, Outcome, Plan, PlannedChange, ReadProblem, Refusal, Selection,
    Session, Writer,
};
use crate::record::{Action, History, RecordStore, ResultKind};
use crate::revert::{execute_revert, plan_revert, RevertPlan, RevertState, RevertTarget};

/// 権限の確認で「いいえ」が押された（`ERROR_CANCELLED`）。
pub const ERROR_CANCELLED: u32 = 1223;
/// 決まり（グループ ポリシーなど）で止められた（`ERROR_ACCESS_DISABLED_BY_POLICY`）。
pub const ERROR_BLOCKED_BY_POLICY: u32 = 1260;

/// 権限つきの部分を起動した結果（OS の部品の `Launch` と同じ形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelperLaunch {
    /// 起動できなかった。権限つきの部分は動いていないので、何も変わっていない
    NotStarted { error: u32 },
    /// 終わった
    Exited { code: u32 },
    /// 待つ時間を過ぎても終わらなかった
    StillRunning,
    /// 終了コードを得られなかった
    NoExitCode { error: u32 },
}

/// 権限つきの部分に計画を渡して起動する口。計画ファイルを書くのも、この口の仕事。
pub trait Elevator {
    fn run(&mut self, plan: &HelperPlan) -> HelperLaunch;
}

/// 変える・戻すのに使う口と記録。
pub struct Tools<'a> {
    pub reader: &'a mut dyn Reader,
    pub writer: &'a mut dyn Writer,
    /// 利用者ごとの記録（アプリが書く）
    pub user: &'a mut dyn RecordStore,
    /// PC全体の記録（権限つきの部分が書く。アプリは読むだけ）
    pub machine: &'a mut dyn RecordStore,
    pub elevator: &'a mut dyn Elevator,
    /// 新しいまとまりの名前と日時。`kind` は "change" か "revert"
    pub session: &'a mut dyn FnMut(&str) -> Session,
}

/// 利用者が確かめた1項目と、確かめたときに見た値。
#[derive(Debug, Clone, PartialEq)]
pub struct Chosen {
    pub item: String,
    pub seen: Value,
}

/// 1項目の結果。
#[derive(Debug, Clone, PartialEq)]
pub struct ItemResult {
    pub item: String,
    pub fate: Fate,
    /// 終わったあとに読み直した値。読めなければ `None`
    pub now: Option<Value>,
}

/// 1項目がどうなったか。
#[derive(Debug, Clone, PartialEq)]
pub enum Fate {
    /// 変えた（戻した）
    Done,
    /// もともと狙った値だった。何も書いていない
    AlreadyThere,
    /// 戻すことがなかった（戻すときだけ）
    Skipped(Skip),
    /// 変えられなかった（戻せなかった）
    Failed(Failure),
    /// どうなったか分からない（権限つきの部分が終わらなかった、記録を読めない）。記録を見る
    Unknown(String),
}

/// 戻すことがなかった理由。
#[derive(Debug, Clone, PartialEq)]
pub enum Skip {
    /// 変えたときに、変わらなかった
    NothingChanged,
    /// すでに別のまとまりで戻した
    AlreadyReverted,
    /// 食い違いがあり、利用者が「これも戻す」を選ばなかった
    ConflictKept,
    /// 戻せる項目だが、利用者が戻す項目に選ばなかった（1項目ずつ戻す。設計書 6.4）
    NotChosen,
}

/// 変えられなかった理由。
#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    /// Windows が管理者の権限を与えなかった（確認で「いいえ」、または禁止されている）。`error` は OS の番号
    PermissionNotGiven { error: u32 },
    /// 権限つきの部分を起動できなかった（権限のほかの理由）
    HelperNotStarted { error: u32 },
    /// 権限つきの部分が計画を拒んだ、または記録を使えなかった
    HelperRefused(HelperExit),
    /// 前の項目が止まったので、行わなかった
    Stopped,
    /// 計画に入れられなかった
    NotPlanned(Refusal),
    /// 確かめたときの値から変わっていた
    MovedSinceShown { now: Value },
    /// いまの値を読めなかった
    CannotRead(String),
    /// 記録に前の値を書けなかった
    NotRecorded(String),
    /// 書いても前の値のままだった（Windows が断った、など）
    NotChanged(Option<String>),
    /// 狙った値にならなかったので、前の値に戻した
    RolledBack(Option<String>),
    /// 狙った値にも前の値にもならなかった
    LeftDifferent(Option<String>),
    /// 権限つきの部分は行ったが、この項目は記録になかった（行わなかった）
    NotTouched,
    /// 記録が壊れている・読めない
    RecordUnusable(String),
    /// 機材が見つからない
    DeviceMissing,
    /// いまの定義にない項目
    NoDefinition,
    /// 食い違いを確かめたあとで、値がまた変わっていた
    ConflictMoved,
    /// 値の入れ物（電源プラン）が、変えたときと違うので戻さなかった（設計書 6.4）。`now` は、いまの入れ物（読めた範囲）
    OtherContainer {
        recorded: Container,
        now: Option<Container>,
    },
}

/// 値の入れ物（電源プランなど）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Container {
    /// 記録に書く名前（電源プランの GUID）
    pub id: String,
    /// OS が付けている名前。分からなければ `None`
    pub name: Option<String>,
}

impl Container {
    fn unnamed(id: &str) -> Self {
        Container {
            id: id.to_string(),
            name: None,
        }
    }
}

/// 変える・戻すの結果。
#[derive(Debug, Clone, PartialEq)]
pub struct RunResult {
    /// 項目ごと。計画の順
    pub items: Vec<ItemResult>,
    /// 権限つきの部分を起動できず（拒まれ）、何も変えずに止めたとき、その理由
    pub stopped: Option<Failure>,
    /// 変えた項目のあとに要ること（いちばん重いもの）
    pub restart: Restart,
}

/// 確かめの画面に出す計画を作る。いまの値を読むだけで、何も変えない。
pub fn plan_change<'a>(
    items: &'a ItemSet,
    os: &OsVersion,
    selected: &[String],
    reader: &mut dyn Reader,
) -> Plan<'a> {
    let checked = check(items, os, None, reader);
    let selection: Vec<Selection> = selected
        .iter()
        .map(|id| Selection {
            item: id.clone(),
            device: None,
        })
        .collect();
    make_plan(&checked, &selection)
}

/// 用途の組を選んだとき、最初からスイッチを入れる項目（設計書 5.4、イシュー #12）。
///
/// 組の値が入っていて（`null` でない）、選べば計画に入る項目だけを返す。読み直さず、何も変えない。
/// 選んだあとは、利用者が1つずつ外せる。変えるときは、ほかの選び方と同じく確かめの画面を通る。
pub fn chosen_for_use(checked: &[Checked<'_>], role: Role) -> Vec<String> {
    checked
        .iter()
        .filter(|c| target(c.item, Some(role)).preselected)
        .filter(|c| {
            make_plan(
                checked,
                &[Selection {
                    item: c.item.id.clone(),
                    device: None,
                }],
            )
            .changes
            .len()
                == 1
        })
        .map(|c| c.item.id.clone())
        .collect()
}

/// その項目を、最初に権限つきの部分で変えるか（定義で管理者の権限が要るとされている）。
pub fn needs_helper(item: &Item) -> bool {
    item.needs.admin.apply
}

/// 利用者が確かめた項目を変える（順はこのファイルの始めに書いた）。
pub fn change(items: &ItemSet, os: &OsVersion, chosen: &[Chosen], tools: &mut Tools<'_>) -> RunResult {
    let ids: Vec<String> = chosen.iter().map(|c| c.item.clone()).collect();
    let plan = plan_change(items, os, &ids, tools.reader);
    let mut results: Vec<ItemResult> = Vec::new();
    let mut set = |id: &str, fate: Fate| {
        results.push(ItemResult {
            item: id.to_string(),
            fate,
            now: None,
        })
    };

    // 計画に入らなかったもの
    for refused in &plan.refused {
        let fate = match refused.why {
            Refusal::AlreadySet => Fate::AlreadyThere,
            ref why => Fate::Failed(Failure::NotPlanned(why.clone())),
        };
        set(&refused.item, fate);
    }

    // 1. 確かめたときの値から変わっていないもの
    let mut helper_first = Vec::new();
    let mut by_app = Vec::new();
    for change in &plan.changes {
        let seen = chosen.iter().find(|c| c.item == change.item.id);
        match seen {
            Some(c) if same(&c.seen, &change.now) => {}
            _ => {
                set(
                    &change.item.id,
                    Fate::Failed(Failure::MovedSinceShown {
                        now: change.now.clone(),
                    }),
                );
                continue;
            }
        }
        if needs_helper(change.item) {
            match helper_may_change(change.item, os) {
                Ok(()) => helper_first.push(change.clone()),
                Err(_) => set(
                    &change.item.id,
                    Fate::Failed(Failure::HelperRefused(HelperExit::ItemNotAllowed)),
                ),
            }
        } else {
            by_app.push(change.clone());
        }
    }

    // 2. 権限が要る項目を先に。起動できない・拒まれたら、全部止める
    let mut stopped = None;
    if !helper_first.is_empty() {
        let requests: Vec<ChangeRequest> = helper_first
            .iter()
            .map(|c| ChangeRequest {
                item: c.item.id.clone(),
                value: c.after.clone(),
                seen: Some(c.now.clone()),
            })
            .collect();
        let ids: Vec<&Item> = helper_first.iter().map(|c| c.item).collect();
        let outcome = run_helper_change(requests, &ids, tools);
        match outcome {
            Err(failure) => {
                for c in helper_first.iter().chain(by_app.iter()) {
                    set(&c.item.id, Fate::Failed(failure.clone()));
                }
                stopped = Some(failure);
                by_app.clear();
            }
            Ok(list) => {
                for (id, fate) in list {
                    set(&id, fate);
                }
            }
        }
    }

    // 3・4. 権限が要らない項目を、アプリが変える。電源プランを変える項目があれば、それを先に（このファイルの始め）
    let is_scheme = |c: &PlannedChange<'_>| c.item.apply.kind == ApplyKind::PowerActiveScheme;
    let in_plan = |c: &PlannedChange<'_>| c.item.apply.kind == ApplyKind::PowerSetting;
    let (scheme, mut rest): (Vec<_>, Vec<_>) = by_app.into_iter().partition(is_scheme);
    if !scheme.is_empty() && rest.iter().any(in_plan) {
        let list = change_by_app(&scheme, os, tools);
        let switched = list.iter().any(|(_, fate)| *fate == Fate::Done);
        for (id, fate) in list {
            set(&id, fate);
        }
        if switched {
            let mut fresh = Vec::new();
            for mut c in rest {
                if in_plan(&c) {
                    match read_value(tools.reader, c.item, c.device.as_ref()) {
                        Ok(now) if same(&now, &c.after) => {
                            set(&c.item.id, Fate::AlreadyThere);
                            continue;
                        }
                        Ok(now) => c.now = now,
                        Err(problem) => {
                            set(&c.item.id, Fate::Failed(Failure::CannotRead(problem_text(&problem))));
                            continue;
                        }
                    }
                }
                fresh.push(c);
            }
            rest = fresh;
        }
    } else {
        // 並びは計画の順のまま（プランを変える項目が先）
        let mut all = scheme;
        all.extend(rest);
        rest = all;
    }
    for (id, fate) in change_by_app(&rest, os, tools) {
        set(&id, fate);
    }

    // 計画の順に並べ、読み直した値を添える
    let order: Vec<&str> = plan
        .changes
        .iter()
        .map(|c| c.item.id.as_str())
        .chain(plan.refused.iter().map(|r| r.item.as_str()))
        .collect();
    results.sort_by_key(|r| order.iter().position(|id| *id == r.item));
    let mut restart = Restart::None;
    for result in &mut results {
        let Some(item) = items.items().iter().find(|i| i.id == result.item) else {
            continue;
        };
        result.now = read_value(tools.reader, item, None).ok();
        if result.fate == Fate::Done {
            restart = heavier(restart, item.needs.restart);
        }
    }
    RunResult {
        items: results,
        stopped,
        restart,
    }
}

/// アプリが権限なしで変える（変える順の 3）。Windows に断られた PC 全体の項目は、
/// 権限つきの部分で変え直す（4）。項目ごとの結果を返す。
fn change_by_app(
    changes: &[PlannedChange<'_>],
    os: &OsVersion,
    tools: &mut Tools<'_>,
) -> Vec<(String, Fate)> {
    let mut out = Vec::new();
    if changes.is_empty() {
        return out;
    }
    let subset = Plan {
        changes: changes.to_vec(),
        refused: Vec::new(),
    };
    let session = (tools.session)("change");
    let report = execute(&subset, &session, tools.reader, tools.writer, tools.user);
    if let Some(why) = &report.not_started {
        let failure = Failure::RecordUnusable(format!("{why:?}"));
        for c in changes {
            out.push((c.item.id.clone(), Fate::Failed(failure.clone())));
        }
    }
    let mut retry: Vec<&PlannedChange<'_>> = Vec::new();
    for r in &report.items {
        let change = changes.iter().find(|c| c.item.id == r.item);
        let refused_by_os = matches!(&r.outcome, Outcome::NotChanged { reason: Some(_) });
        if let Some(change) = change {
            if refused_by_os && helper_may_change(change.item, os).is_ok() {
                retry.push(change);
                continue;
            }
        }
        out.push((r.item.clone(), fate_of(&r.outcome)));
    }
    if !retry.is_empty() {
        // Windows が断ったので、値は確かめたときのまま（変わっていれば、権限つきの部分が変えない）
        let requests: Vec<ChangeRequest> = retry
            .iter()
            .map(|c| ChangeRequest {
                item: c.item.id.clone(),
                value: c.after.clone(),
                seen: Some(c.now.clone()),
            })
            .collect();
        let items: Vec<&Item> = retry.iter().map(|c| c.item).collect();
        match run_helper_change(requests, &items, tools) {
            Err(failure) => {
                for item in &items {
                    out.push((item.id.clone(), Fate::Failed(failure.clone())));
                }
            }
            Ok(list) => out.extend(list),
        }
    }
    out
}

/// 2つのうち重いほう（再起動 > サインアウト > なし）。
pub fn heavier(a: Restart, b: Restart) -> Restart {
    let rank = |r: Restart| match r {
        Restart::None => 0,
        Restart::SignOut => 1,
        Restart::Restart => 2,
    };
    if rank(b) > rank(a) {
        b
    } else {
        a
    }
}

fn fate_of(outcome: &Outcome) -> Fate {
    match outcome {
        Outcome::Changed => Fate::Done,
        Outcome::AlreadySet => Fate::AlreadyThere,
        Outcome::ChangedSincePlan { now } => {
            Fate::Failed(Failure::MovedSinceShown { now: now.clone() })
        }
        Outcome::OtherContainer { recorded, now } => Fate::Failed(Failure::OtherContainer {
            recorded: Container::unnamed(recorded),
            now: now.as_deref().map(Container::unnamed),
        }),
        Outcome::CannotRead(problem) => Fate::Failed(Failure::CannotRead(problem_text(problem))),
        Outcome::NotRecorded(why) => Fate::Failed(Failure::NotRecorded(why.clone())),
        Outcome::NotChanged { reason } => Fate::Failed(Failure::NotChanged(reason.clone())),
        Outcome::RolledBack { reason } => Fate::Failed(Failure::RolledBack(reason.clone())),
        Outcome::LeftDifferent { reason, .. } => {
            Fate::Failed(Failure::LeftDifferent(reason.clone()))
        }
    }
}

fn problem_text(problem: &ReadProblem) -> String {
    format!("{problem:?}")
}

/// 起動できなかったときの理由。
fn not_started(error: u32) -> Failure {
    if error == ERROR_CANCELLED || error == ERROR_BLOCKED_BY_POLICY {
        Failure::PermissionNotGiven { error }
    } else {
        Failure::HelperNotStarted { error }
    }
}

/// 権限つきの部分で変える。起動できない・拒まれたら `Err`（何も変わっていない）。
fn run_helper_change(
    requests: Vec<ChangeRequest>,
    items: &[&Item],
    tools: &mut Tools<'_>,
) -> Result<Vec<(String, Fate)>, Failure> {
    let session = (tools.session)("change");
    let plan = HelperPlan::Change {
        schema: SCHEMA,
        session: session.id.clone(),
        items: requests,
    };
    let HelperPlan::Change { items: requests, .. } = &plan else {
        unreachable!("the plan was made as a change just above")
    };
    let requests = requests.clone();
    let launch = tools.elevator.run(&plan);
    let ids: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
    let results = helper_results(launch, &session.id, &ids, tools)?;
    Ok(results
        .into_iter()
        .map(|(id, fate)| {
            // 記録になかった項目は、何も書いていない。いまの値が狙った値ならもともとそうだった。
            // 確かめたときの値から変わっていたら、権限つきの部分は変えていない
            let fate = match fate {
                Fate::Failed(Failure::NotTouched) => {
                    let request = requests.iter().find(|r| r.item == id);
                    let item = items.iter().find(|i| i.id == id);
                    match (request, item.map(|i| read_value(tools.reader, i, None))) {
                        (Some(r), Some(Ok(now))) if same(&now, &r.value) => Fate::AlreadyThere,
                        (Some(r), Some(Ok(now)))
                            if r.seen.as_ref().is_some_and(|seen| !same(&now, seen)) =>
                        {
                            Fate::Failed(Failure::MovedSinceShown { now })
                        }
                        _ => Fate::Failed(Failure::NotTouched),
                    }
                }
                other => other,
            };
            (id, fate)
        })
        .collect())
}

/// 権限つきの部分を起動した結果と PC全体の記録から、項目ごとの結果を読む。
fn helper_results(
    launch: HelperLaunch,
    session: &str,
    ids: &[&str],
    tools: &mut Tools<'_>,
) -> Result<Vec<(String, Fate)>, Failure> {
    let finished = match launch {
        HelperLaunch::NotStarted { error } => return Err(not_started(error)),
        HelperLaunch::Exited { code } => {
            let exit = HelperExit::from_code(code as i32);
            match exit {
                Some(exit) if exit.changed_nothing() => {
                    return Err(Failure::HelperRefused(exit))
                }
                Some(_) => true,
                None => false,
            }
        }
        HelperLaunch::StillRunning | HelperLaunch::NoExitCode { .. } => false,
    };
    let history = tools
        .machine
        .read_all()
        .map_err(|e| e.to_string())
        .and_then(|text| History::parse(&text).map_err(|b| b.to_string()));
    let history = match history {
        Ok(h) => h,
        Err(why) => {
            return Ok(ids
                .iter()
                .map(|id| (id.to_string(), Fate::Unknown(why.clone())))
                .collect())
        }
    };
    let log = history.session(session);
    Ok(ids
        .iter()
        .map(|id| {
            let change = log.and_then(|l| l.changes.iter().find(|c| c.item == *id));
            let fate = match change.and_then(|c| c.result.as_ref()) {
                Some(result) => match result.kind {
                    ResultKind::Changed => Fate::Done,
                    ResultKind::NotChanged => {
                        Fate::Failed(Failure::NotChanged(result.reason.clone()))
                    }
                    ResultKind::RolledBack => {
                        Fate::Failed(Failure::RolledBack(result.reason.clone()))
                    }
                    ResultKind::LeftDifferent => {
                        Fate::Failed(Failure::LeftDifferent(result.reason.clone()))
                    }
                },
                None if change.is_some() => Fate::Unknown(
                    "the previous value is in the record, but the result is not".to_string(),
                ),
                None if finished => Fate::Failed(Failure::NotTouched),
                None => Fate::Unknown("the part with administrator rights did not finish".to_string()),
            };
            (id.to_string(), fate)
        })
        .collect())
}

/// 記録がどちらにあるか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// PC全体の記録（権限つきの部分が書いた）
    Machine,
    /// 利用者ごとの記録（アプリが書いた）
    User,
}

/// 記録を読む。まだないときは空の記録。
pub fn read_history(store: &mut dyn RecordStore) -> Result<History, String> {
    let text = store.read_all()?;
    History::parse(&text).map_err(|b| b.to_string())
}

/// 戻す計画を作る（食い違いの画面に出す）。いまの値を読むだけで、何も変えない。
pub fn plan_put_back<'a>(
    items: &'a ItemSet,
    history: &History,
    session: &str,
    reader: &mut dyn Reader,
) -> Result<RevertPlan<'a>, String> {
    plan_revert(
        items,
        history,
        &RevertTarget::Session(session.to_string()),
        reader,
    )
    .map_err(|e| format!("{e:?}"))
}

/// 利用者が「これも戻す」を選んだ、食い違いの項目と、そのとき見た値。
pub type ConfirmedConflict = Chosen;

/// 記録の1回分のうち、利用者が選んだ項目を元に戻す。
/// - 戻せる項目（いまの値が Livenest が変えたあとの値のまま）は、`picked` にあるものだけを戻す
/// - 食い違いの項目は、`confirmed` にあり、見た値がいまの値と同じものだけを戻す
pub fn put_back(
    items: &ItemSet,
    place: Place,
    session: &str,
    picked: &[String],
    confirmed: &[ConfirmedConflict],
    tools: &mut Tools<'_>,
) -> RunResult {
    let history = match place {
        Place::Machine => read_history(tools.machine),
        Place::User => read_history(tools.user),
    };
    let fail_all = |failure: Failure| RunResult {
        items: Vec::new(),
        stopped: Some(failure),
        restart: Restart::None,
    };
    let history = match history {
        Ok(h) => h,
        Err(why) => return fail_all(Failure::RecordUnusable(why)),
    };
    let mut plan = match plan_put_back(items, &history, session, tools.reader) {
        Ok(plan) => plan,
        Err(why) => return fail_all(Failure::RecordUnusable(why)),
    };
    let mut moved: Vec<String> = Vec::new();
    for c in confirmed {
        let step = plan.steps.iter().find(|s| s.item_id == c.item);
        match step {
            Some(s) if s.state == RevertState::Conflict => {
                if s.now.as_ref().is_some_and(|now| same(now, &c.seen)) {
                    plan.confirm(&c.item, None);
                } else {
                    moved.push(c.item.clone());
                }
            }
            _ => {}
        }
    }

    // 戻せる項目のうち、利用者が選ばなかったもの。戻さない
    let left_out: Vec<String> = plan
        .steps
        .iter()
        .filter(|s| s.state == RevertState::Ready && !picked.contains(&s.item_id))
        .map(|s| s.item_id.clone())
        .collect();

    // 何もしない項目の結果
    let mut results: Vec<ItemResult> = plan
        .steps
        .iter()
        .map(|s| {
            let fate = match &s.state {
                RevertState::Ready if left_out.contains(&s.item_id) => {
                    Fate::Skipped(Skip::NotChosen)
                }
                RevertState::Ready | RevertState::ConflictConfirmed => {
                    Fate::Unknown(String::new())
                }
                RevertState::Conflict if moved.contains(&s.item_id) => {
                    Fate::Failed(Failure::ConflictMoved)
                }
                RevertState::Conflict => Fate::Skipped(Skip::ConflictKept),
                RevertState::AlreadyBack => Fate::AlreadyThere,
                RevertState::AlreadyReverted { .. } => Fate::Skipped(Skip::AlreadyReverted),
                RevertState::NothingChanged => Fate::Skipped(Skip::NothingChanged),
                RevertState::CannotRead(p) => Fate::Failed(Failure::CannotRead(problem_text(p))),
                RevertState::DeviceMissing => Fate::Failed(Failure::DeviceMissing),
                RevertState::NoDefinition => Fate::Failed(Failure::NoDefinition),
                RevertState::OtherContainer { recorded, now } => {
                    Fate::Failed(Failure::OtherContainer {
                        recorded: Container::unnamed(recorded),
                        now: now.as_deref().map(Container::unnamed),
                    })
                }
            };
            ItemResult {
                item: s.item_id.clone(),
                fate,
                now: s.now.clone(),
            }
        })
        .collect();
    plan.steps.retain(|s| !left_out.contains(&s.item_id));
    let work: Vec<&str> = plan
        .steps
        .iter()
        .filter(|s| matches!(s.state, RevertState::Ready | RevertState::ConflictConfirmed))
        .map(|s| s.item_id.as_str())
        .collect();
    let mut stopped = None;
    if !work.is_empty() {
        let done: Result<Vec<(String, Fate)>, Failure> = match place {
            Place::Machine => {
                let session_new = (tools.session)("revert");
                let requests = plan
                    .steps
                    .iter()
                    .filter(|s| work.contains(&s.item_id.as_str()))
                    .map(|s| RevertRequest {
                        item: s.item_id.clone(),
                        seen: (s.state == RevertState::ConflictConfirmed)
                            .then(|| s.now.clone())
                            .flatten(),
                    })
                    .collect();
                let helper_plan = HelperPlan::Revert {
                    schema: SCHEMA,
                    session: session_new.id.clone(),
                    reverts: session.to_string(),
                    items: requests,
                };
                let launch = tools.elevator.run(&helper_plan);
                helper_results(launch, &session_new.id, &work, tools).map(|list| {
                    // 記録になかった項目は、何も書いていない。いまの値が前の値なら、もう戻っている
                    list.into_iter()
                        .map(|(id, fate)| {
                            let fate = match fate {
                                Fate::Failed(Failure::NotTouched) => {
                                    let step = plan.steps.iter().find(|s| s.item_id == id);
                                    let now = step.and_then(|s| {
                                        s.item.map(|i| read_value(tools.reader, i, s.device.as_ref()))
                                    });
                                    match (step, now) {
                                        (Some(s), Some(Ok(now))) if same(&now, &s.before) => {
                                            Fate::AlreadyThere
                                        }
                                        _ => Fate::Failed(Failure::NotTouched),
                                    }
                                }
                                other => other,
                            };
                            (id, fate)
                        })
                        .collect()
                })
            }
            Place::User => {
                let session_new = (tools.session)("revert");
                let report =
                    execute_revert(&plan, &session_new, tools.reader, tools.writer, tools.user);
                match &report.not_started {
                    Some(why) => Err(Failure::RecordUnusable(format!("{why:?}"))),
                    None => Ok(report
                        .items
                        .iter()
                        .map(|r| (r.item.clone(), fate_of(&r.outcome)))
                        .collect()),
                }
            }
        };
        match done {
            Ok(list) => {
                for (id, fate) in list {
                    if let Some(r) = results.iter_mut().find(|r| r.item == id) {
                        r.fate = fate;
                    }
                }
            }
            Err(failure) => {
                for r in results.iter_mut().filter(|r| work.contains(&r.item.as_str())) {
                    r.fate = Fate::Failed(failure.clone());
                }
                stopped = Some(failure);
            }
        }
    }
    let mut restart = Restart::None;
    for result in &mut results {
        let Some(item) = items.items().iter().find(|i| i.id == result.item) else {
            continue;
        };
        if work.contains(&result.item.as_str()) {
            result.now = read_value(tools.reader, item, None).ok();
        }
        // 入れ物（電源プラン）は、利用者が分かる名前で見せる
        if let Fate::Failed(Failure::OtherContainer { recorded, now }) = &mut result.fate {
            for container in std::iter::once(recorded).chain(now.as_mut()) {
                container.name = tools.reader.container_name(item, &container.id);
            }
        }
        if result.fate == Fate::Done {
            restart = heavier(restart, item.needs.restart);
        }
    }
    RunResult {
        items: results,
        stopped,
        restart,
    }
}

/// 記録の1回分を、どちらの記録にあるかと合わせて。
#[derive(Debug, Clone, PartialEq)]
pub struct Entry<'a> {
    pub place: Place,
    pub session: &'a crate::record::SessionLog,
    /// 元に戻せる項目があるか（変えたまとまりで、まだ戻していない「変えた」項目がある）
    pub can_put_back: bool,
}

/// 2か所の記録を合わせて、新しい順に並べる（設計書 6.3）。日時が同じときは書いた順の逆。
pub fn merged<'a>(machine: Option<&'a History>, user: Option<&'a History>) -> Vec<Entry<'a>> {
    let mut list: Vec<(usize, Entry<'a>)> = Vec::new();
    for (place, history) in [(Place::Machine, machine), (Place::User, user)] {
        let Some(history) = history else { continue };
        for (index, session) in history.sessions().iter().enumerate() {
            list.push((
                index,
                Entry {
                    place,
                    session,
                    can_put_back: can_put_back(history, session),
                },
            ));
        }
    }
    list.sort_by(|(ia, a), (ib, b)| {
        b.session
            .time
            .cmp(&a.session.time)
            .then_with(|| ib.cmp(ia))
    });
    list.into_iter().map(|(_, e)| e).collect()
}

fn can_put_back(history: &History, session: &crate::record::SessionLog) -> bool {
    if session.action != Action::Change {
        return false;
    }
    session.changes.iter().any(|c| {
        let changed = !matches!(
            c.result.as_ref().map(|r| r.kind),
            Some(ResultKind::NotChanged | ResultKind::RolledBack)
        );
        let reverted = history.sessions().iter().any(|s| {
            s.action == Action::Revert
                && s.changes.iter().any(|r| {
                    r.reverts.as_deref() == Some(session.id.as_str())
                        && r.item == c.item
                        && r.device == c.device
                        && matches!(r.result.as_ref().map(|x| x.kind), Some(ResultKind::Changed))
                })
        });
        changed && !reverted
    })
}
