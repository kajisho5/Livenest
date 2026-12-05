//! 変える・記録・元に戻す（設計書 6.2〜6.4、イシュー #11）。
//!
//! 判断は中核の `flow` が行う。ここは、OS の口と記録の場所を用意して中核を呼び、結果を窓に渡せる形にするだけ。
//!
//! 窓に渡す形を作る部分は OS に依らないが、いまそれを呼ぶのは Windows の口だけ（macOS で変えるのは #13）。
//! macOS では呼ばれないので、使われていないという警告はここでだけ止める。
#![cfg_attr(not(windows), allow(dead_code, unused_imports))]

use std::path::PathBuf;

use livenest_core::compare::{check, Checked, Reader};
use livenest_core::display::value_text;
use livenest_core::flow::{self, Chosen, Fate, Failure, Place, RunResult, Skip};
use livenest_core::items::{Item, ItemSet, Restart, Text};
use livenest_core::plan::{make_plan, Refusal, Selection};
use livenest_core::record::{Action, History, ResultKind};
use livenest_core::revert::RevertState;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::look::items;

// ---- 窓に渡す形 ----

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum RestartView {
    None,
    SignOut,
    Restart,
}

fn restart_view(r: Restart) -> RestartView {
    match r {
        Restart::None => RestartView::None,
        Restart::SignOut => RestartView::SignOut,
        Restart::Restart => RestartView::Restart,
    }
}

/// 変える前の確かめ（見本 N6）。
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmView {
    rows: Vec<ConfirmRow>,
    /// 選ばれたが変えられないもの
    refused: Vec<RefusedRow>,
    /// 変えたあとに要ること（いちばん重いもの）
    restart: RestartView,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ConfirmRow {
    id: String,
    title: Text,
    now: Text,
    after: Text,
    risk: Text,
    restart: RestartView,
    /// 権限つきの部分で変える（Windows が管理者の権限を確かめる）
    needs_admin: bool,
    /// いま見せている値。「変える」のときにそのまま返してもらい、変わっていたら変えない
    seen: Value,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RefusedRow {
    id: String,
    title: Text,
    why: String,
}

/// 結果（見本 N7・N8）。
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultView {
    /// "change" か "putBack"
    action: &'static str,
    rows: Vec<ResultRow>,
    stopped: Option<FailureView>,
    restart: RestartView,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ResultRow {
    id: String,
    title: Text,
    fate: FateView,
    /// 変える前（戻す前）に見せた値
    before: Option<Text>,
    /// 終わったあとに読み直した値
    now: Option<Text>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
enum FateView {
    Done,
    AlreadyThere,
    Skipped { why: &'static str },
    Failed { failure: FailureView },
    Unknown { detail: String },
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase", tag = "kind")]
enum FailureView {
    PermissionNotGiven { code: u32 },
    HelperNotStarted { code: u32 },
    HelperRefused { code: i32 },
    Stopped,
    NotPlanned { why: String },
    MovedSinceShown { now: Text },
    CannotRead { detail: String },
    NotRecorded { detail: String },
    NotChanged { detail: Option<String> },
    RolledBack { detail: Option<String> },
    LeftDifferent { detail: Option<String> },
    NotTouched,
    RecordUnusable { detail: String },
    DeviceMissing,
    NoDefinition,
    ConflictMoved,
    /// 変えたときの電源プランが、いまは有効でない（設計書 6.4）。名前が分からなければ GUID
    OtherPlan { recorded: String, now: Option<String> },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlanPair {
    recorded: String,
    now: Option<String>,
}

/// 変えた記録（見本 N3）。
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordView {
    /// 読めなかった記録と、その理由。壊れた記録からは戻さない（設計書 6.3）
    problems: Vec<RecordProblem>,
    sessions: Vec<SessionRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RecordProblem {
    place: PlaceView,
    detail: String,
}

#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum PlaceView {
    Machine,
    User,
}

impl From<PlaceView> for Place {
    fn from(p: PlaceView) -> Place {
        match p {
            PlaceView::Machine => Place::Machine,
            PlaceView::User => Place::User,
        }
    }
}

fn place_view(p: Place) -> PlaceView {
    match p {
        Place::Machine => PlaceView::Machine,
        Place::User => PlaceView::User,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionRow {
    place: PlaceView,
    id: String,
    /// 協定世界時（RFC 3339）。窓がその PC の時刻に直して見せる
    time: String,
    /// "change" か "revert"
    action: &'static str,
    can_put_back: bool,
    items: Vec<SessionItem>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionItem {
    id: String,
    title: Text,
    before: Text,
    after: Text,
    /// "changed"・"notChanged"・"rolledBack"・"leftDifferent"。結果がなければ `None`
    result: Option<&'static str>,
}

/// 元に戻す前の確かめ（見本 N9）。
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PutBackView {
    place: PlaceView,
    session: String,
    time: String,
    rows: Vec<PutBackRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PutBackRow {
    id: String,
    title: Text,
    /// "ready"・"conflict"・"alreadyBack"・"alreadyReverted"・"nothingChanged"・"cannotRead"・"deviceMissing"・"noDefinition"・"otherPlan"
    state: &'static str,
    /// "otherPlan" のときだけ：変えたときの電源プランと、いま有効なプラン（名前。分からなければ GUID）
    plan: Option<PlanPair>,
    /// Livenest が変えた値
    after: Text,
    /// 変える前に記録した値（戻す値）
    before: Text,
    /// いまの値
    now: Option<Text>,
    /// いまの値そのもの。食い違いを「これも戻す」としたときに返してもらう
    seen: Option<Value>,
}

/// 窓から届く「変える」1項目。
#[derive(Deserialize)]
pub struct ChosenIn {
    item: String,
    seen: Value,
}

// ---- 値の名前 ----

/// 読んだときに OS が付けた名前（電源プランの名前など）。記録の値にも、同じ値なら同じ名前を使う。
struct Names(Vec<(String, Value, String)>);

impl Names {
    fn from(checked: &[Checked<'_>]) -> Names {
        let mut list = Vec::new();
        for c in checked {
            if let (Some(v), Some(n)) = (&c.value, &c.value_name) {
                list.push((c.item.id.clone(), v.clone(), n.clone()));
            }
            if let (Some(v), Some(n)) = (c.target.value, &c.want_name) {
                list.push((c.item.id.clone(), v.clone(), n.clone()));
            }
        }
        Names(list)
    }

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
            .0
            .iter()
            .find(|(id, v, _)| id == &item.id && v == value)
            .map(|(_, _, n)| n.as_str());
        value_text(item, value, name)
    }
}

fn find<'a>(set: &'a ItemSet, id: &str) -> Option<&'a Item> {
    set.items().iter().find(|i| i.id == id)
}

fn title(set: &ItemSet, id: &str) -> Text {
    find(set, id).map_or_else(
        || Text {
            en: id.to_string(),
            ja: id.to_string(),
        },
        |i| i.title.clone(),
    )
}

fn refusal_text(why: &Refusal) -> String {
    match why {
        Refusal::NoSuchItem => "noSuchItem",
        Refusal::ByHand => "byHand",
        Refusal::Managed => "managed",
        Refusal::NotRead(_) => "notRead",
        Refusal::NotApplicable => "notApplicable",
        Refusal::AlreadySet => "alreadySet",
        Refusal::DeviceChoice | Refusal::NoSuchDevice => "device",
        Refusal::NoSingleValue => "noSingleValue",
        Refusal::Duplicate => "duplicate",
    }
    .to_string()
}

fn failure_view(f: &Failure, set: &ItemSet, id: &str, names: &Names) -> FailureView {
    match f {
        Failure::PermissionNotGiven { error } => FailureView::PermissionNotGiven { code: *error },
        Failure::HelperNotStarted { error } => FailureView::HelperNotStarted { code: *error },
        Failure::HelperRefused(exit) => FailureView::HelperRefused { code: exit.code() },
        Failure::Stopped => FailureView::Stopped,
        Failure::NotPlanned(why) => FailureView::NotPlanned {
            why: refusal_text(why),
        },
        Failure::MovedSinceShown { now } => FailureView::MovedSinceShown {
            now: names.text(find(set, id), now),
        },
        Failure::CannotRead(d) => FailureView::CannotRead { detail: d.clone() },
        Failure::NotRecorded(d) => FailureView::NotRecorded { detail: d.clone() },
        Failure::NotChanged(d) => FailureView::NotChanged { detail: d.clone() },
        Failure::RolledBack(d) => FailureView::RolledBack { detail: d.clone() },
        Failure::LeftDifferent(d) => FailureView::LeftDifferent { detail: d.clone() },
        Failure::NotTouched => FailureView::NotTouched,
        Failure::RecordUnusable(d) => FailureView::RecordUnusable { detail: d.clone() },
        Failure::DeviceMissing => FailureView::DeviceMissing,
        Failure::NoDefinition => FailureView::NoDefinition,
        Failure::ConflictMoved => FailureView::ConflictMoved,
        Failure::OtherContainer { recorded, now } => FailureView::OtherPlan {
            recorded: container_label(recorded),
            now: now.as_ref().map(container_label),
        },
    }
}

/// 入れ物（電源プラン）を、名前で。分からなければ GUID のまま。
fn container_label(c: &flow::Container) -> String {
    c.name.clone().unwrap_or_else(|| c.id.clone())
}

fn result_view(
    action: &'static str,
    run: &RunResult,
    set: &ItemSet,
    names: &Names,
    before: &dyn Fn(&str) -> Option<Value>,
) -> ResultView {
    let rows = run
        .items
        .iter()
        .map(|r| {
            let item = find(set, &r.item);
            let fate = match &r.fate {
                Fate::Done => FateView::Done,
                Fate::AlreadyThere => FateView::AlreadyThere,
                Fate::Skipped(skip) => FateView::Skipped {
                    why: match skip {
                        Skip::NothingChanged => "nothingChanged",
                        Skip::AlreadyReverted => "alreadyReverted",
                        Skip::ConflictKept => "conflictKept",
                        Skip::NotChosen => "notChosen",
                    },
                },
                Fate::Failed(f) => FateView::Failed {
                    failure: failure_view(f, set, &r.item, names),
                },
                Fate::Unknown(d) => FateView::Unknown { detail: d.clone() },
            };
            ResultRow {
                id: r.item.clone(),
                title: title(set, &r.item),
                fate,
                before: before(&r.item).map(|v| names.text(item, &v)),
                now: r.now.as_ref().map(|v| names.text(item, v)),
            }
        })
        .collect();
    ResultView {
        action,
        rows,
        stopped: run
            .stopped
            .as_ref()
            .map(|f| failure_view(f, set, "", names)),
        restart: restart_view(run.restart),
    }
}

// ---- 窓から呼ばれる仕事（OS に依らない部分） ----

/// 確かめの画面を作る。いまの値を読むだけで、何も変えない。
pub fn confirm_with(
    set: &ItemSet,
    os: &livenest_core::items::OsVersion,
    ids: &[String],
    reader: &mut dyn Reader,
) -> ConfirmView {
    let checked = check(set, os, None, reader);
    let names = Names::from(&checked);
    let selection: Vec<Selection> = ids
        .iter()
        .map(|id| Selection {
            item: id.clone(),
            device: None,
        })
        .collect();
    let plan = make_plan(&checked, &selection);
    let mut restart = Restart::None;
    let rows = plan
        .changes
        .iter()
        .map(|c| {
            restart = flow::heavier(restart, c.restart());
            ConfirmRow {
                id: c.item.id.clone(),
                title: c.item.title.clone(),
                now: names.text(Some(c.item), &c.now),
                after: names.text(Some(c.item), &c.after),
                risk: c.risk().clone(),
                restart: restart_view(c.restart()),
                needs_admin: flow::needs_helper(c.item),
                seen: c.now.clone(),
            }
        })
        .collect();
    let refused = plan
        .refused
        .iter()
        .map(|r| RefusedRow {
            id: r.item.clone(),
            title: title(set, &r.item),
            why: refusal_text(&r.why),
        })
        .collect();
    ConfirmView {
        rows,
        refused,
        restart: restart_view(restart),
    }
}

/// 記録の画面を作る。
pub fn record_with(
    set: &ItemSet,
    os: &livenest_core::items::OsVersion,
    machine: Result<History, String>,
    user: Result<History, String>,
    reader: &mut dyn Reader,
) -> RecordView {
    let names = Names::from(&check(set, os, None, reader));
    let mut problems = Vec::new();
    let machine = machine
        .map_err(|d| problems.push(RecordProblem {
            place: PlaceView::Machine,
            detail: d,
        }))
        .ok();
    let user = user
        .map_err(|d| problems.push(RecordProblem {
            place: PlaceView::User,
            detail: d,
        }))
        .ok();
    let sessions = flow::merged(machine.as_ref(), user.as_ref())
        .into_iter()
        .map(|e| SessionRow {
            place: place_view(e.place),
            id: e.session.id.clone(),
            time: e.session.time.clone(),
            action: match e.session.action {
                Action::Change => "change",
                Action::Revert => "revert",
            },
            can_put_back: e.can_put_back,
            items: e
                .session
                .changes
                .iter()
                .map(|c| {
                    let item = find(set, &c.item);
                    SessionItem {
                        id: c.item.clone(),
                        title: title(set, &c.item),
                        before: names.text(item, &c.before),
                        after: names.text(item, &c.after),
                        result: c.result.as_ref().map(|r| match r.kind {
                            ResultKind::Changed => "changed",
                            ResultKind::NotChanged => "notChanged",
                            ResultKind::RolledBack => "rolledBack",
                            ResultKind::LeftDifferent => "leftDifferent",
                        }),
                    }
                })
                .collect(),
        })
        .collect();
    RecordView { problems, sessions }
}

/// 戻す前の確かめの画面を作る。いまの値を読むだけで、何も変えない。
pub fn put_back_view_with(
    set: &ItemSet,
    os: &livenest_core::items::OsVersion,
    place: PlaceView,
    history: &History,
    session: &str,
    reader: &mut dyn Reader,
) -> Result<PutBackView, String> {
    let names = Names::from(&check(set, os, None, reader));
    let plan = flow::plan_put_back(set, history, session, reader)?;
    let time = history
        .session(session)
        .map(|s| s.time.clone())
        .unwrap_or_default();
    let rows = plan
        .steps
        .iter()
        .map(|s| PutBackRow {
            id: s.item_id.clone(),
            title: title(set, &s.item_id),
            plan: match (&s.state, s.item) {
                (RevertState::OtherContainer { recorded, now }, Some(item)) => {
                    let mut label = |id: &str| reader.container_name(item, id).unwrap_or_else(|| id.to_string());
                    Some(PlanPair {
                        recorded: label(recorded),
                        now: now.as_deref().map(&mut label),
                    })
                }
                _ => None,
            },
            state: match s.state {
                RevertState::Ready => "ready",
                RevertState::Conflict | RevertState::ConflictConfirmed => "conflict",
                RevertState::AlreadyBack => "alreadyBack",
                RevertState::AlreadyReverted { .. } => "alreadyReverted",
                RevertState::NothingChanged => "nothingChanged",
                RevertState::CannotRead(_) => "cannotRead",
                RevertState::DeviceMissing => "deviceMissing",
                RevertState::NoDefinition => "noDefinition",
                RevertState::OtherContainer { .. } => "otherPlan",
            },
            after: names.text(s.item, &s.after),
            before: names.text(s.item, &s.before),
            now: s.now.as_ref().map(|v| names.text(s.item, v)),
            seen: s.now.clone(),
        })
        .collect();
    Ok(PutBackView {
        place,
        session: session.to_string(),
        time,
        rows,
    })
}

fn chosen(list: Vec<ChosenIn>) -> Vec<Chosen> {
    list.into_iter()
        .map(|c| Chosen {
            item: c.item,
            seen: c.seen,
        })
        .collect()
}

// ---- Windows ----

/// 記録の場所と、権限つきの部分の場所。
pub struct Places {
    /// 利用者ごとの記録（設計書 6.3：`app_local_data_dir` の `records`）
    pub user_record: PathBuf,
    /// 計画ファイルを置くところ
    pub plans: PathBuf,
}

#[cfg(windows)]
mod windows_side {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use livenest_core::flow::{self, Elevator, HelperLaunch, Tools};
    use livenest_core::helper::{sha256_hex, HelperPlan};
    use livenest_core::plan::Session;
    use livenest_core::record::{utc_time, FileRecord};
    use livenest_os_windows::{
        launch_helper, machine_record_file, os_version, Launch, WindowsReader, WindowsWriter,
    };

    use super::*;

    /// 権限つきの部分を、アプリと同じフォルダーから起動する（インストーラーが一緒に入れる）。
    struct WindowsElevator {
        plans: PathBuf,
    }

    impl Elevator for WindowsElevator {
        fn run(&mut self, plan: &HelperPlan) -> HelperLaunch {
            let session = match plan {
                HelperPlan::Change { session, .. } | HelperPlan::Revert { session, .. } => session,
            };
            let helper = match std::env::current_exe() {
                Ok(exe) => exe.with_file_name("livenest-helper.exe"),
                Err(e) => {
                    return HelperLaunch::NotStarted {
                        error: e.raw_os_error().map_or(0, |c| c as u32),
                    }
                }
            };
            // 計画は型から作るので、JSON にできないことはない
            let bytes = serde_json::to_vec(plan).expect("a helper plan is JSON");
            let file = self.plans.join(format!("{session}.json"));
            let written = fs::create_dir_all(&self.plans).and_then(|()| fs::write(&file, &bytes));
            if let Err(e) = written {
                return HelperLaunch::NotStarted {
                    error: e.raw_os_error().map_or(0, |c| c as u32),
                };
            }
            let launch = launch_helper(&helper, &file, &sha256_hex(&bytes), 120_000);
            // 権限つきの部分は計画を1回だけ読む。終わったら消す（終わっていなければ残す）。
            // 消せずに残っても害はない：権限つきの部分は、渡された指紋と中身が合う計画しか行わず、
            // 起動のたびに Windows が管理者の権限を確かめる。結果は記録から読むので、ここでは失敗を結果に混ぜない
            if !matches!(launch, Launch::StillRunning) {
                if let Err(e) = fs::remove_file(&file) {
                    eprintln!("the plan file {} was not removed: {e}", file.display());
                }
            }
            match launch {
                Launch::NotStarted { error } => HelperLaunch::NotStarted { error },
                Launch::Exited { code } => HelperLaunch::Exited { code },
                Launch::StillRunning => HelperLaunch::StillRunning,
                Launch::NoExitCode { error } => HelperLaunch::NoExitCode { error },
            }
        }
    }

    fn new_session(kind: &str) -> Session {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        Session {
            id: format!("{kind}-{}-{:06}", since.as_secs(), since.subsec_micros()),
            time: utc_time(since.as_secs()),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }

    fn machine_record() -> Result<FileRecord, String> {
        machine_record_file()
            .map(FileRecord::new)
            .map_err(|e| format!("{e:?}"))
    }

    fn user_record(places: &Places) -> Result<FileRecord, String> {
        if let Some(dir) = places.user_record.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        Ok(FileRecord::new(&places.user_record))
    }

    pub fn confirm(ids: &[String]) -> Result<ConfirmView, String> {
        let set = items()?;
        let os = os_version()?;
        Ok(confirm_with(&set, &os, ids, &mut WindowsReader::new()))
    }

    fn run_with<T>(
        places: &Places,
        work: impl FnOnce(&ItemSet, &livenest_core::items::OsVersion, &mut Tools<'_>) -> T,
    ) -> Result<T, String> {
        let set = items()?;
        let os = os_version()?;
        let mut reader = WindowsReader::new();
        let mut writer = WindowsWriter::new();
        let mut user = user_record(places)?;
        let mut machine = machine_record()?;
        let mut elevator = WindowsElevator {
            plans: places.plans.clone(),
        };
        let mut session = new_session;
        let mut tools = Tools {
            reader: &mut reader,
            writer: &mut writer,
            user: &mut user,
            machine: &mut machine,
            elevator: &mut elevator,
            session: &mut session,
        };
        Ok(work(&set, &os, &mut tools))
    }

    pub fn change(places: &Places, list: Vec<ChosenIn>) -> Result<ResultView, String> {
        let chosen = chosen(list);
        run_with(places, |set, os, tools| {
            let run = flow::change(set, os, &chosen, tools);
            let names = Names::from(&check(set, os, None, tools.reader));
            let before = |id: &str| chosen.iter().find(|c| c.item == id).map(|c| c.seen.clone());
            result_view("change", &run, set, &names, &before)
        })
    }

    /// 一覧の「Livenest が変えたあとで戻った」に使う記録（設計書 6.1）。読むだけで、フォルダーも作らない。
    /// 読めなかった記録は使わない（その理由は記録の画面で出す）。
    pub fn histories(places: &Places) -> Vec<(Place, History)> {
        let mut list = Vec::new();
        if let Ok(history) = machine_record().and_then(|mut m| flow::read_history(&mut m)) {
            list.push((Place::Machine, history));
        }
        if let Ok(history) = flow::read_history(&mut FileRecord::new(&places.user_record)) {
            list.push((Place::User, history));
        }
        list
    }

    pub fn record(places: &Places) -> Result<RecordView, String> {
        let set = items()?;
        let os = os_version()?;
        let machine = machine_record().and_then(|mut m| flow::read_history(&mut m));
        let user = user_record(places).and_then(|mut u| flow::read_history(&mut u));
        Ok(record_with(&set, &os, machine, user, &mut WindowsReader::new()))
    }

    pub fn put_back_view(
        places: &Places,
        place: PlaceView,
        session: &str,
    ) -> Result<PutBackView, String> {
        let set = items()?;
        let os = os_version()?;
        let history = match place {
            PlaceView::Machine => machine_record().and_then(|mut m| flow::read_history(&mut m)),
            PlaceView::User => user_record(places).and_then(|mut u| flow::read_history(&mut u)),
        }?;
        put_back_view_with(&set, &os, place, &history, session, &mut WindowsReader::new())
    }

    pub fn put_back(
        places: &Places,
        place: PlaceView,
        session: &str,
        picked: Vec<String>,
        confirmed: Vec<ChosenIn>,
    ) -> Result<ResultView, String> {
        let confirmed = chosen(confirmed);
        // 戻す前の値（いまの値）を、戻す前に読んでおく。読むのは、そのまとまりの項目だけ
        run_with(places, |set, os, tools| {
            let history = match place {
                PlaceView::Machine => flow::read_history(tools.machine),
                PlaceView::User => flow::read_history(tools.user),
            };
            let ids: Vec<String> = history
                .ok()
                .and_then(|h| h.session(session).map(|s| s.changes.iter().map(|c| c.item.clone()).collect()))
                .unwrap_or_default();
            let before_values: Vec<(String, Value)> = ids
                .iter()
                .filter_map(|id| {
                    let item = find(set, id)?;
                    livenest_core::plan::read_value(tools.reader, item, None)
                        .ok()
                        .map(|v| (id.clone(), v))
                })
                .collect();
            let run = flow::put_back(set, place.into(), session, &picked, &confirmed, tools);
            let names = Names::from(&check(set, os, None, tools.reader));
            let before = |id: &str| {
                before_values
                    .iter()
                    .find(|(i, _)| i == id)
                    .map(|(_, v)| v.clone())
            };
            result_view("putBack", &run, set, &names, &before)
        })
    }
}

#[cfg(windows)]
pub use windows_side::{change, confirm, histories, put_back, put_back_view, record};

#[cfg(not(windows))]
mod other_side {
    use super::*;

    const NOT_YET: &str = "Livenest does not change settings on this OS yet";

    /// この OS では変えないので、変えた記録もない
    pub fn histories(_places: &Places) -> Vec<(Place, History)> {
        Vec::new()
    }

    pub fn confirm(_ids: &[String]) -> Result<ConfirmView, String> {
        Err(NOT_YET.into())
    }
    pub fn change(_places: &Places, _list: Vec<ChosenIn>) -> Result<ResultView, String> {
        Err(NOT_YET.into())
    }
    pub fn record(_places: &Places) -> Result<RecordView, String> {
        Err(NOT_YET.into())
    }
    pub fn put_back_view(
        _places: &Places,
        _place: PlaceView,
        _session: &str,
    ) -> Result<PutBackView, String> {
        Err(NOT_YET.into())
    }
    pub fn put_back(
        _places: &Places,
        _place: PlaceView,
        _session: &str,
        _picked: Vec<String>,
        _confirmed: Vec<ChosenIn>,
    ) -> Result<ResultView, String> {
        Err(NOT_YET.into())
    }
}

#[cfg(not(windows))]
pub use other_side::{change, confirm, histories, put_back, put_back_view, record};
