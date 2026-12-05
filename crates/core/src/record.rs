//! 記録（設計書 6.3、イシュー #9）。
//!
//! - 記録は追記だけ。1行に1つの出来事（JSON）を書く。あとから書き換えない・消さない
//! - 1回の「変える」（または「元に戻す」）が1つのまとまり（[`Entry::Session`]）。日時とソフトのバージョンを持つ
//! - 項目ごとに、変える前に [`Entry::Before`]（前の値と、あとの値）を書き、変えたあとに [`Entry::Result`] を書く
//! - 読めない行が1つでもあれば、記録は壊れているとして扱う（[`Broken`]）。壊れた記録からは戻す計画を作らない
//!
//! 記録の置き場所を作るのは OS の部品の仕事（設計書 6.3・6.5）。中核はどこに書くかを知らない。

use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 機材ごとの項目の、機材1つ（設計書 5.1：記録には `key` と `label` を書く）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeviceRef {
    pub key: String,
    pub label: String,
}

/// まとまりの種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    /// 変える
    Change,
    /// 元に戻す
    Revert,
}

/// 1項目の結果。変えたあとに読み直した値で決める（設計書 6.2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResultKind {
    /// 読み直して、狙った値になっていた
    Changed,
    /// 読み直して、前の値のままだった（変わらなかった）
    NotChanged,
    /// 狙った値にも前の値にもなっていなかったので、前の値に戻した
    RolledBack,
    /// 狙った値にならず、前の値にも戻せなかった（または読み直せなかった）
    LeftDifferent,
}

/// 記録の1行。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Entry {
    /// まとまりの始まり
    Session {
        session: String,
        /// 日時（呼ぶ側が決める。RFC 3339）
        time: String,
        /// Livenest のバージョン
        version: String,
        action: Action,
    },
    /// 変える前に書く。ここに書けなかった項目は変えない
    Before {
        session: String,
        item: String,
        device: Option<DeviceRef>,
        /// 変える前の値
        before: Value,
        /// 変えたあとの値（狙った値）
        after: Value,
        /// 元に戻すまとまりで、どのまとまりを戻すか
        reverts: Option<String>,
        /// 値の入れ物（電源プランの GUID など。設計書 6.3）。入れ物で書く先が変わる項目だけ。
        /// バージョン 0.4.3 から。それより前の記録にはないので、なくても読める
        #[serde(default, skip_serializing_if = "Option::is_none")]
        container: Option<String>,
    },
    /// 変えたあとに書く
    Result {
        session: String,
        item: String,
        device: Option<DeviceRef>,
        result: ResultKind,
        /// 読み直した値。読めなかったら `null`
        now: Option<Value>,
        /// 書く口が返した理由など
        reason: Option<String>,
    },
}

impl Entry {
    /// 記録に書く1行（改行は含まない）。
    pub fn to_line(&self) -> String {
        // 型が決まっているので、JSON にできないことはない
        serde_json::to_string(self).expect("a record entry is always valid JSON")
    }
}

/// 記録を書く場所。追記だけができる。
pub trait RecordStore {
    /// いまの記録をすべて読む。まだ何もなければ空の文。
    fn read_all(&mut self) -> Result<String, String>;
    /// 1行を書き足す。改行は書く側が足す。書けたと確かめられたときだけ `Ok`。
    fn append(&mut self, line: &str) -> Result<(), String>;
}

/// ファイル1つの記録。入れ物（フォルダー）とその権限は、OS の部品が先に作っておく（設計書 6.5）。
#[derive(Debug, Clone)]
pub struct FileRecord {
    path: PathBuf,
}

impl FileRecord {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        FileRecord { path: path.into() }
    }
}

impl RecordStore for FileRecord {
    fn read_all(&mut self) -> Result<String, String> {
        match fs::read_to_string(&self.path) {
            Ok(text) => Ok(text),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
            Err(error) => Err(format!("{}: {error}", self.path.display())),
        }
    }

    fn append(&mut self, line: &str) -> Result<(), String> {
        let at = |error: std::io::Error| format!("{}: {error}", self.path.display());
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(at)?;
        // 1行を1回で書き、ディスクに書き終わったことを確かめてから返す
        let mut bytes = line.as_bytes().to_vec();
        bytes.push(b'\n');
        let length = file.metadata().map_err(at)?.len();
        let written = file.write_all(&bytes).and_then(|()| file.sync_all());
        if let Err(error) = written {
            // 途中まで書けた行を残さない。残ると、次に書き足す行がそれにつながり、記録全体が読めなくなる
            return Err(match file.set_len(length).and_then(|()| file.sync_all()) {
                Ok(()) => at(error),
                Err(undo) => format!("{}; the half-written line could not be removed: {undo}", at(error)),
            });
        }
        Ok(())
    }
}

/// 記録が壊れている理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Broken {
    /// 何行目か（1から）。行によらないときは `None`
    pub line: Option<usize>,
    pub why: String,
}

impl fmt::Display for Broken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "the record is broken at line {line}: {}", self.why),
            None => write!(f, "the record is broken: {}", self.why),
        }
    }
}

/// 読めた記録。[`History::parse`] でしか作れない（壊れた記録からは作れない）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct History {
    sessions: Vec<SessionLog>,
}

/// まとまり1つ。
#[derive(Debug, Clone, PartialEq)]
pub struct SessionLog {
    pub id: String,
    pub time: String,
    pub version: String,
    pub action: Action,
    /// 書いた順
    pub changes: Vec<ChangeLog>,
}

/// まとまりの中の1項目。
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeLog {
    pub item: String,
    pub device: Option<DeviceRef>,
    pub before: Value,
    pub after: Value,
    pub reverts: Option<String>,
    /// 値の入れ物（電源プランの GUID など）。古い記録と、入れ物のない項目では `None`
    pub container: Option<String>,
    /// 結果。前の値を書いたあとで止まった（結果を書けなかった）ときは `None`
    pub result: Option<ResultLog>,
}

/// 結果の行の中身。
#[derive(Debug, Clone, PartialEq)]
pub struct ResultLog {
    pub kind: ResultKind,
    pub now: Option<Value>,
    pub reason: Option<String>,
}

impl History {
    /// 記録の文を読む。1行でも読めなければ、どこが壊れているかを返す。
    pub fn parse(text: &str) -> Result<History, Broken> {
        let mut history = History::default();
        if text.is_empty() {
            return Ok(history);
        }
        if !text.ends_with('\n') {
            // 最後の行を書いている途中で止まった
            return Err(Broken {
                line: Some(text.lines().count()),
                why: "the last line is not complete".to_string(),
            });
        }
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let broken = |why: String| Broken {
                line: Some(number),
                why,
            };
            let entry: Entry =
                serde_json::from_str(line).map_err(|error| broken(error.to_string()))?;
            match entry {
                Entry::Session {
                    session,
                    time,
                    version,
                    action,
                } => {
                    if history.session(&session).is_some() {
                        return Err(broken(format!("session '{session}' appears twice")));
                    }
                    history.sessions.push(SessionLog {
                        id: session,
                        time,
                        version,
                        action,
                        changes: Vec::new(),
                    });
                }
                Entry::Before {
                    session,
                    item,
                    device,
                    before,
                    after,
                    reverts,
                    container,
                } => {
                    let log = history
                        .sessions
                        .iter_mut()
                        .find(|s| s.id == session)
                        .ok_or_else(|| broken(format!("session '{session}' has not started")))?;
                    match (log.action, &reverts) {
                        (Action::Change, None) | (Action::Revert, Some(_)) => {}
                        (Action::Change, Some(_)) => {
                            return Err(broken("a change session cannot revert".to_string()))
                        }
                        (Action::Revert, None) => {
                            return Err(broken(
                                "a revert session must say which session it reverts".to_string(),
                            ))
                        }
                    }
                    if log
                        .changes
                        .iter()
                        .any(|c| c.item == item && c.device == device)
                    {
                        return Err(broken(format!(
                            "'{item}' appears twice in session '{session}'"
                        )));
                    }
                    log.changes.push(ChangeLog {
                        item,
                        device,
                        before,
                        after,
                        reverts,
                        container,
                        result: None,
                    });
                }
                Entry::Result {
                    session,
                    item,
                    device,
                    result,
                    now,
                    reason,
                } => {
                    let change = history
                        .sessions
                        .iter_mut()
                        .find(|s| s.id == session)
                        .and_then(|s| {
                            s.changes
                                .iter_mut()
                                .find(|c| c.item == item && c.device == device)
                        })
                        .ok_or_else(|| {
                            broken(format!(
                                "a result for '{item}' comes before its previous value"
                            ))
                        })?;
                    if change.result.is_some() {
                        return Err(broken(format!("'{item}' has two results")));
                    }
                    change.result = Some(ResultLog {
                        kind: result,
                        now,
                        reason,
                    });
                }
            }
        }
        Ok(history)
    }

    /// まとまりを、書いた順に。
    pub fn sessions(&self) -> &[SessionLog] {
        &self.sessions
    }

    pub fn session(&self, id: &str) -> Option<&SessionLog> {
        self.sessions.iter().find(|s| s.id == id)
    }
}

/// 1970-01-01 からの秒を、記録に書く日時（RFC 3339、協定世界時）にする。
/// 画面ではその PC の時刻に直して見せる。
pub fn utc_time(seconds: u64) -> String {
    let days = seconds / 86_400;
    let rest = seconds % 86_400;
    let (year, month, day) = civil_from_days(days as i64);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// 日数から年月日（グレゴリオ暦）。Howard Hinnant の `civil_from_days`
/// （https://howardhinnant.github.io/date_algorithms.html#civil_from_days ）。
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}
