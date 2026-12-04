//! 権限つきの部分に渡す計画と、その検査（設計書 6.5、イシュー #10）。
//!
//! - アプリは計画ファイルを書き、その場所と指紋（SHA-256）だけを権限つきの部分に渡す
//! - 計画に書けるのは、項目の `id`、変えるか戻すか、定義にある値だけ。場所・コマンド・戻す値は書けない
//! - 権限つきの部分は、実行ファイルの中に持つ定義と計画を照らす。1つでも外れたら計画ごと拒み、何も変えない
//! - 戻す値は計画からではなく、記録から読む
//! - 権限つきの部分が変えるのは、PC全体の設定だけ。利用者ごとの設定は変えない（別の利用者の設定を変えてしまうため）
//!
//! アプリと権限つきの部分は、この同じ検査を使う。

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::compare::{check, same, Reader};
use crate::items::{ApplyKind, Fit, Item, ItemSet, OsVersion, RevertKind};
use crate::plan::{
    execute, make_plan, Outcome, Refusal, Refused, Report, Selection, Session, Writer,
};
use crate::record::{History, RecordStore};
use crate::revert::{execute_revert, plan_revert, RevertState, RevertTarget};

/// 計画の形の番号。
pub const SCHEMA: u32 = 1;
/// 計画ファイルの大きさの上限。項目は数十なので、これを超えるのは計画ではない。
pub const MAX_PLAN_BYTES: usize = 64 * 1024;
/// まとまりの名前の長さの上限。
const MAX_SESSION_LEN: usize = 64;

/// 権限つきの部分に渡す計画。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "kebab-case", deny_unknown_fields)]
pub enum HelperPlan {
    /// 配信向けの値に変える
    Change {
        schema: u32,
        /// このまとまりの名前。アプリが決めて、記録から結果を探すのに使う
        session: String,
        items: Vec<ChangeRequest>,
    },
    /// 記録にある前の値に戻す
    Revert {
        schema: u32,
        session: String,
        /// 戻すまとまりの名前
        reverts: String,
        items: Vec<RevertRequest>,
    },
}

/// 変える1項目。`value` は定義の配信向けの値と同じでなければならない。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeRequest {
    pub item: String,
    pub value: Value,
    /// 利用者が確かめたときに見た値。権限つきの部分が読んだ値がこれと違えば、その項目は変えない
    /// （権限の確認が出ているあいだに、ほかの人が変えた）。書く値には使わない
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<Value>,
}

/// 戻す1項目。戻す値は書けない（記録から読む）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevertRequest {
    pub item: String,
    /// 食い違いを利用者が確かめたときだけ、そのとき見せたいまの値。
    /// 権限つきの部分が読んだ値がこれと同じときだけ戻す（書く値には使わない）
    #[serde(default)]
    pub seen: Option<Value>,
}

/// 設定が誰のものか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// PC全体の設定
    Machine,
    /// サインインしている利用者ごとの設定
    User,
}

/// 項目の設定が誰のものか。定義の読み方から決める。
/// 画面の設定（`system-parameter`）と、`HKCU` のレジストリは利用者ごと。それ以外の自動で変える項目は PC 全体。
pub fn scope(item: &Item) -> Scope {
    let detail = |name: &str| item.read.details.get(name).and_then(Value::as_str);
    if detail("scope") == Some("current-user") || detail("hive") == Some("HKCU") {
        return Scope::User;
    }
    match item.apply.kind {
        ApplyKind::SystemParameter => Scope::User,
        _ => Scope::Machine,
    }
}

/// 権限つきの部分の終了コード。アプリはこれと記録だけを見る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelperExit {
    /// 計画のすべての項目が、狙った値になった（もともとなっていたものを含む）
    Done = 0,
    /// 起動の引数が違う
    BadArguments = 10,
    /// 管理者の権限で動いていない
    NotElevated = 11,
    /// 計画ファイルの指紋が、起動のときに渡されたものと違う
    HashMismatch = 12,
    /// 計画の形が違う（JSON でない、知らない欄、形の番号、大きすぎる、名前の形）
    Malformed = 13,
    /// 定義にない項目がある
    UnknownItem = 14,
    /// 定義が許していない値がある
    ValueNotAllowed = 15,
    /// 記録の入れ物の持ち主かアクセスの決まりが違う
    RecordFolderUnsafe = 16,
    /// 記録を読めない、壊れている、戻すまとまりや項目が記録にない
    RecordUnusable = 17,
    /// 権限つきの部分では変えない項目がある（手で行う、利用者ごと、機材ごと、戻し方がない、この OS のものでない）
    ItemNotAllowed = 18,
    /// 実行ファイルの中の定義を読み込めない
    DefinitionsBroken = 19,
    /// 行ったが、狙った値にならなかった項目がある。項目ごとの結果は記録にある
    NotAllDone = 20,
    /// OS のバージョンや記録の場所を、OS から得られなかった
    OsProblem = 21,
}

impl HelperExit {
    pub fn code(self) -> i32 {
        self as i32
    }

    pub fn from_code(code: i32) -> Option<HelperExit> {
        use HelperExit::*;
        [
            Done,
            BadArguments,
            NotElevated,
            HashMismatch,
            Malformed,
            UnknownItem,
            ValueNotAllowed,
            RecordFolderUnsafe,
            RecordUnusable,
            ItemNotAllowed,
            DefinitionsBroken,
            NotAllDone,
            OsProblem,
        ]
        .into_iter()
        .find(|e| e.code() == code)
    }

    /// 何も変えずに終わったか。`Done` と `NotAllDone` 以外は、計画を1つも行っていない。
    pub fn changed_nothing(self) -> bool {
        !matches!(self, HelperExit::Done | HelperExit::NotAllDone)
    }
}

/// 計画を拒んだ理由。拒んだときは何も変えていない。
#[derive(Debug, Clone, PartialEq)]
pub enum Rejected {
    TooLarge,
    HashMismatch,
    Malformed(String),
    WrongSchema(u32),
    BadName(String),
    Empty,
    Duplicate(String),
    UnknownItem(String),
    ItemNotAllowed { item: String, why: &'static str },
    ValueNotAllowed(String),
    RecordUnusable(String),
}

impl Rejected {
    pub fn exit(&self) -> HelperExit {
        match self {
            Rejected::TooLarge
            | Rejected::Malformed(_)
            | Rejected::WrongSchema(_)
            | Rejected::BadName(_)
            | Rejected::Empty
            | Rejected::Duplicate(_) => HelperExit::Malformed,
            Rejected::HashMismatch => HelperExit::HashMismatch,
            Rejected::UnknownItem(_) => HelperExit::UnknownItem,
            Rejected::ItemNotAllowed { .. } => HelperExit::ItemNotAllowed,
            Rejected::ValueNotAllowed(_) => HelperExit::ValueNotAllowed,
            Rejected::RecordUnusable(_) => HelperExit::RecordUnusable,
        }
    }
}

impl std::fmt::Display for Rejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Rejected::TooLarge => write!(f, "the plan is larger than {MAX_PLAN_BYTES} bytes"),
            Rejected::HashMismatch => {
                write!(f, "the plan does not match the SHA-256 given at launch")
            }
            Rejected::Malformed(why) => write!(f, "the plan is malformed: {why}"),
            Rejected::WrongSchema(n) => write!(f, "the plan schema is {n}, expected {SCHEMA}"),
            Rejected::BadName(name) => write!(f, "'{name}' is not a valid session name"),
            Rejected::Empty => write!(f, "the plan has no items"),
            Rejected::Duplicate(item) => write!(f, "'{item}' appears twice in the plan"),
            Rejected::UnknownItem(item) => write!(f, "'{item}' is not in the definitions"),
            Rejected::ItemNotAllowed { item, why } => {
                write!(f, "'{item}' is not changed here: {why}")
            }
            Rejected::ValueNotAllowed(item) => {
                write!(f, "the value for '{item}' is not the one in the definition")
            }
            Rejected::RecordUnusable(why) => write!(f, "the record cannot be used: {why}"),
        }
    }
}

/// SHA-256 を 16 進の小文字で。
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// 計画ファイルの中身を読む。指紋が違う、形が違うときは拒む。
pub fn parse_plan(bytes: &[u8], sha256: &str) -> Result<HelperPlan, Rejected> {
    if bytes.len() > MAX_PLAN_BYTES {
        return Err(Rejected::TooLarge);
    }
    if !sha256_hex(bytes).eq_ignore_ascii_case(sha256) {
        return Err(Rejected::HashMismatch);
    }
    let plan: HelperPlan =
        serde_json::from_slice(bytes).map_err(|e| Rejected::Malformed(e.to_string()))?;
    let (schema, session) = match &plan {
        HelperPlan::Change {
            schema, session, ..
        } => (*schema, session),
        HelperPlan::Revert {
            schema,
            session,
            reverts,
            ..
        } => {
            check_name(reverts)?;
            (*schema, session)
        }
    };
    if schema != SCHEMA {
        return Err(Rejected::WrongSchema(schema));
    }
    check_name(session)?;
    Ok(plan)
}

/// まとまりの名前：1〜64 文字の英数字・`-`・`_`。
fn check_name(name: &str) -> Result<(), Rejected> {
    let ok = !name.is_empty()
        && name.len() <= MAX_SESSION_LEN
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if ok {
        Ok(())
    } else {
        Err(Rejected::BadName(name.to_string()))
    }
}

/// 権限つきの部分がその項目を変えてよいか。よくなければ理由。
pub fn helper_may_change(item: &Item, os: &OsVersion) -> Result<(), &'static str> {
    if item.os.fit(os) != Some(Fit::InRange) {
        return Err("it is not for this OS, or this OS version was not checked");
    }
    if item.is_manual() {
        return Err("it is changed by hand");
    }
    if item.each.is_some() {
        return Err("it is set for each device");
    }
    if scope(item) != Scope::Machine {
        return Err("it belongs to each user, so it is changed without administrator rights");
    }
    match &item.revert {
        Some(revert) if revert.kind == RevertKind::RestorePrevious => Ok(()),
        _ => Err("it has no way back"),
    }
}

/// 計画を定義と照らす。1つでも外れたら拒む。
pub fn check_plan(items: &ItemSet, os: &OsVersion, plan: &HelperPlan) -> Result<(), Rejected> {
    let mut seen: Vec<&str> = Vec::new();
    let names: Vec<&str> = match plan {
        HelperPlan::Change { items: list, .. } => list.iter().map(|r| r.item.as_str()).collect(),
        HelperPlan::Revert { items: list, .. } => list.iter().map(|r| r.item.as_str()).collect(),
    };
    if names.is_empty() {
        return Err(Rejected::Empty);
    }
    for name in names {
        if seen.contains(&name) {
            return Err(Rejected::Duplicate(name.to_string()));
        }
        seen.push(name);
        let item = find(items, name)?;
        helper_may_change(item, os).map_err(|why| Rejected::ItemNotAllowed {
            item: name.to_string(),
            why,
        })?;
    }
    if let HelperPlan::Change { items: list, .. } = plan {
        for request in list {
            let item = find(items, &request.item)?;
            let want = &item.want.value;
            // 「どれか1つでよい」値や、値のない項目には変えられない
            let single = !(want.is_object() || want.is_array() || want.is_null());
            if !single || !same(&request.value, want) {
                return Err(Rejected::ValueNotAllowed(request.item.clone()));
            }
        }
    }
    Ok(())
}

fn find<'a>(items: &'a ItemSet, id: &str) -> Result<&'a Item, Rejected> {
    items
        .items()
        .iter()
        .find(|i| i.id == id)
        .ok_or_else(|| Rejected::UnknownItem(id.to_string()))
}

/// 権限つきの部分が計画を行った結果。
#[derive(Debug, Clone, PartialEq)]
pub struct HelperRun {
    pub report: Report,
    /// 変える計画に入れなかった項目（すでに配信向けの値、読めない、など）
    pub refused: Vec<Refused>,
    pub exit: HelperExit,
}

/// 計画を検査して行う。`time` と `version` は記録のまとまりに書く。
/// 拒んだときは何も変えず、記録にも何も書かない。
#[allow(clippy::too_many_arguments)]
pub fn run_plan(
    items: &ItemSet,
    os: &OsVersion,
    plan: &HelperPlan,
    time: &str,
    version: &str,
    reader: &mut dyn Reader,
    writer: &mut dyn Writer,
    store: &mut dyn RecordStore,
) -> Result<HelperRun, Rejected> {
    check_plan(items, os, plan)?;
    match plan {
        HelperPlan::Change {
            session,
            items: list,
            ..
        } => {
            let checked = check(items, os, None, reader);
            let selected: Vec<Selection> = list
                .iter()
                .map(|r| Selection {
                    item: r.item.clone(),
                    device: None,
                })
                .collect();
            let mut planned = make_plan(&checked, &selected);
            // 確かめたときの値から変わっていた項目は変えない。記録にも書かない（アプリは値を読み直して知らせる）
            let before = planned.changes.len();
            planned.changes.retain(|c| {
                let seen = list
                    .iter()
                    .find(|r| r.item == c.item.id)
                    .and_then(|r| r.seen.as_ref());
                seen.is_none_or(|seen| same(seen, &c.now))
            });
            let moved = planned.changes.len() != before;
            let session = Session {
                id: session.clone(),
                time: time.to_string(),
                version: version.to_string(),
            };
            let report = if planned.changes.is_empty() {
                Report {
                    not_started: None,
                    items: Vec::new(),
                }
            } else {
                execute(&planned, &session, reader, writer, store)
            };
            let refused_ok = planned.refused.iter().all(|r| r.why == Refusal::AlreadySet);
            let exit = if refused_ok && !moved && report_ok(&report) {
                HelperExit::Done
            } else {
                HelperExit::NotAllDone
            };
            Ok(HelperRun {
                report,
                refused: planned.refused,
                exit,
            })
        }
        HelperPlan::Revert {
            session,
            reverts,
            items: list,
            ..
        } => {
            let text = store.read_all().map_err(Rejected::RecordUnusable)?;
            let history =
                History::parse(&text).map_err(|b| Rejected::RecordUnusable(b.to_string()))?;
            let mut revert = plan_revert(
                items,
                &history,
                &RevertTarget::Session(reverts.clone()),
                reader,
            )
            .map_err(|e| Rejected::RecordUnusable(format!("{e:?} ({reverts})")))?;
            for request in list {
                if !revert.steps.iter().any(|s| s.item_id == request.item) {
                    return Err(Rejected::RecordUnusable(format!(
                        "'{}' is not in session '{reverts}'",
                        request.item
                    )));
                }
            }
            revert
                .steps
                .retain(|s| list.iter().any(|r| r.item == s.item_id));
            for request in list {
                let Some(seen) = &request.seen else { continue };
                // 利用者が見た値と、いま読んだ値が同じときだけ「戻す」とする
                let now_matches = revert
                    .steps
                    .iter()
                    .find(|s| s.item_id == request.item)
                    .and_then(|s| s.now.as_ref())
                    .is_some_and(|now| same(now, seen));
                if now_matches {
                    revert.confirm(&request.item, None);
                }
            }
            let session = Session {
                id: session.clone(),
                time: time.to_string(),
                version: version.to_string(),
            };
            let report = if revert.has_work() {
                execute_revert(&revert, &session, reader, writer, store)
            } else {
                Report {
                    not_started: None,
                    items: Vec::new(),
                }
            };
            let skipped_ok = revert.steps.iter().all(|s| {
                matches!(
                    s.state,
                    RevertState::Ready
                        | RevertState::ConflictConfirmed
                        | RevertState::AlreadyBack
                        | RevertState::AlreadyReverted { .. }
                        | RevertState::NothingChanged
                )
            });
            let exit = if skipped_ok && report_ok(&report) {
                HelperExit::Done
            } else {
                HelperExit::NotAllDone
            };
            Ok(HelperRun {
                report,
                refused: Vec::new(),
                exit,
            })
        }
    }
}

fn report_ok(report: &Report) -> bool {
    report.not_started.is_none()
        && report
            .items
            .iter()
            .all(|r| matches!(r.outcome, Outcome::Changed | Outcome::AlreadySet))
}
