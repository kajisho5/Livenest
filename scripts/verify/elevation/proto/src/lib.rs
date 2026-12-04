//! 検証用の使い捨ての試作（イシュー #3）。製品のコードではない。
//!
//! ここにあるのは、OSに依らない「計画の検査」だけ。
//! - 項目の定義は、組み立てのときに実行ファイルへ取り込む（外のファイルから読まない）
//! - 計画に書けるのは「項目の id」「する・戻す」「定義にある値」だけ
//! - 知らない欄が1つでもあれば、計画ごと拒む

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// 実行ファイルに取り込まれた項目の定義。動いているときに外から差し替えられない。
pub const EMBEDDED_DEFINITIONS: &str = include_str!("../definitions/verify-items.json");

pub const SCHEMA: u32 = 1;
pub const MAX_PLAN_BYTES: usize = 64 * 1024;

// 権限つきの部分の終了コード。呼んだ側は、これと記録だけを見る。
pub const EXIT_OK: i32 = 0;
pub const EXIT_BAD_ARGS: i32 = 10;
pub const EXIT_NOT_ELEVATED: i32 = 11;
pub const EXIT_HASH_MISMATCH: i32 = 12;
pub const EXIT_PLAN_MALFORMED: i32 = 13;
pub const EXIT_UNKNOWN_ITEM: i32 = 14;
pub const EXIT_VALUE_NOT_ALLOWED: i32 = 15;
pub const EXIT_RECORD_DIR_UNSAFE: i32 = 16;
pub const EXIT_RECORD_MISSING: i32 = 17;
pub const EXIT_PARTIAL_FAILURE: i32 = 20;

pub fn exit_meaning(code: i32) -> &'static str {
    match code {
        EXIT_OK => "done: every step was applied and recorded",
        EXIT_BAD_ARGS => "refused: bad arguments",
        EXIT_NOT_ELEVATED => "refused: helper is not elevated",
        EXIT_HASH_MISMATCH => "refused: plan file does not match the hash given at launch",
        EXIT_PLAN_MALFORMED => "refused: plan is malformed (unknown field, wrong schema, or not JSON)",
        EXIT_UNKNOWN_ITEM => "refused: plan names an item that is not in the embedded definitions",
        EXIT_VALUE_NOT_ALLOWED => "refused: plan asks for a value the definition does not allow",
        EXIT_RECORD_DIR_UNSAFE => "refused: record folder has an unexpected owner or access list",
        EXIT_RECORD_MISSING => "refused: no record to revert from",
        EXIT_PARTIAL_FAILURE => "finished with failures: see the record",
        _ => "unknown exit code",
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definitions {
    pub schema: u32,
    pub items: Vec<ItemDef>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemDef {
    pub id: String,
    pub target: Target,
    pub allowed: Vec<u32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, tag = "kind", rename_all = "snake_case")]
pub enum Target {
    RegistryDword { key: String, name: String },
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema: u32,
    pub run_id: String,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields, tag = "action", rename_all = "snake_case")]
pub enum Step {
    /// 定義にある値のどれかにする。
    Apply { item: String, value: u32 },
    /// 記録にある「変える前の値」へ戻す。戻す値は計画には書けない。
    Revert { item: String, from_run: String },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Malformed(String),
    UnknownItem(String),
    ValueNotAllowed { item: String, value: u32 },
}

impl Refusal {
    pub fn exit_code(&self) -> i32 {
        match self {
            Refusal::Malformed(_) => EXIT_PLAN_MALFORMED,
            Refusal::UnknownItem(_) => EXIT_UNKNOWN_ITEM,
            Refusal::ValueNotAllowed { .. } => EXIT_VALUE_NOT_ALLOWED,
        }
    }
}

/// 検査を通った1手。OSに触る側は、これだけを受け取る。
#[derive(Debug, Clone)]
pub enum Checked {
    Apply { def: ItemDef, value: u32 },
    Revert { def: ItemDef, from_run: String },
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn embedded_definitions() -> Definitions {
    let defs: Definitions =
        serde_json::from_str(EMBEDDED_DEFINITIONS).expect("embedded definitions must parse");
    assert_eq!(defs.schema, SCHEMA, "embedded definitions schema");
    defs
}

fn valid_run_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// 計画をまるごと検査する。1つでもだめなら、計画ごと拒む（途中まで行う、をしない）。
pub fn check_plan(bytes: &[u8], defs: &Definitions) -> Result<(Plan, Vec<Checked>), Refusal> {
    if bytes.len() > MAX_PLAN_BYTES {
        return Err(Refusal::Malformed("plan is too large".into()));
    }
    let plan: Plan =
        serde_json::from_slice(bytes).map_err(|e| Refusal::Malformed(e.to_string()))?;
    if plan.schema != SCHEMA {
        return Err(Refusal::Malformed(format!("schema {} is not {}", plan.schema, SCHEMA)));
    }
    if !valid_run_id(&plan.run_id) {
        return Err(Refusal::Malformed("run_id has characters that are not allowed".into()));
    }
    if plan.steps.is_empty() {
        return Err(Refusal::Malformed("plan has no steps".into()));
    }
    let mut checked = Vec::with_capacity(plan.steps.len());
    for step in &plan.steps {
        let item = match step {
            Step::Apply { item, .. } | Step::Revert { item, .. } => item,
        };
        let def = defs
            .items
            .iter()
            .find(|d| &d.id == item)
            .ok_or_else(|| Refusal::UnknownItem(item.clone()))?
            .clone();
        match step {
            Step::Apply { value, .. } => {
                if !def.allowed.contains(value) {
                    return Err(Refusal::ValueNotAllowed { item: item.clone(), value: *value });
                }
                checked.push(Checked::Apply { def, value: *value });
            }
            Step::Revert { from_run, .. } => {
                if !valid_run_id(from_run) {
                    return Err(Refusal::Malformed("from_run has characters that are not allowed".into()));
                }
                checked.push(Checked::Revert { def, from_run: from_run.clone() });
            }
        }
    }
    Ok((plan, checked))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(json: &str) -> Result<usize, Refusal> {
        check_plan(json.as_bytes(), &embedded_definitions()).map(|(_, c)| c.len())
    }

    #[test]
    fn accepts_a_plan_made_only_of_defined_items_and_values() {
        let n = check(r#"{"schema":1,"run_id":"r-1","steps":[
            {"action":"apply","item":"verify.sample-a","value":1},
            {"action":"revert","item":"verify.sample-b","from_run":"r-0"}]}"#);
        assert_eq!(n, Ok(2));
    }

    #[test]
    fn refuses_an_item_that_is_not_defined() {
        let r = check(r#"{"schema":1,"run_id":"r-1","steps":[{"action":"apply","item":"win.anything","value":1}]}"#);
        assert_eq!(r, Err(Refusal::UnknownItem("win.anything".into())));
    }

    #[test]
    fn refuses_a_value_the_definition_does_not_allow() {
        let r = check(r#"{"schema":1,"run_id":"r-1","steps":[{"action":"apply","item":"verify.sample-a","value":7}]}"#);
        assert_eq!(r, Err(Refusal::ValueNotAllowed { item: "verify.sample-a".into(), value: 7 }));
    }

    #[test]
    fn refuses_extra_fields_such_as_a_path_or_a_command() {
        for extra in [r#""key":"SOFTWARE\\Other""#, r#""command":"cmd /c whoami""#, r#""name":"X""#] {
            let json = format!(
                r#"{{"schema":1,"run_id":"r-1","steps":[{{"action":"apply","item":"verify.sample-a","value":1,{extra}}}]}}"#
            );
            assert!(matches!(check(&json), Err(Refusal::Malformed(_))), "{json}");
        }
        let top = r#"{"schema":1,"run_id":"r-1","record_dir":"C:\\Temp","steps":[{"action":"apply","item":"verify.sample-a","value":1}]}"#;
        assert!(matches!(check(top), Err(Refusal::Malformed(_))));
    }

    #[test]
    fn refuses_an_unknown_action_wrong_schema_empty_plan_and_bad_run_id() {
        assert!(matches!(check(r#"{"schema":1,"run_id":"r-1","steps":[{"action":"run","item":"verify.sample-a"}]}"#), Err(Refusal::Malformed(_))));
        assert!(matches!(check(r#"{"schema":2,"run_id":"r-1","steps":[{"action":"apply","item":"verify.sample-a","value":1}]}"#), Err(Refusal::Malformed(_))));
        assert!(matches!(check(r#"{"schema":1,"run_id":"r-1","steps":[]}"#), Err(Refusal::Malformed(_))));
        assert!(matches!(check(r#"{"schema":1,"run_id":"..\\x","steps":[{"action":"apply","item":"verify.sample-a","value":1}]}"#), Err(Refusal::Malformed(_))));
        assert!(matches!(check("not json"), Err(Refusal::Malformed(_))));
    }

    #[test]
    fn one_bad_step_refuses_the_whole_plan() {
        let r = check(r#"{"schema":1,"run_id":"r-1","steps":[
            {"action":"apply","item":"verify.sample-a","value":1},
            {"action":"apply","item":"verify.nope","value":1}]}"#);
        assert_eq!(r, Err(Refusal::UnknownItem("verify.nope".into())));
    }

    #[test]
    fn hash_is_sha256_hex() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}

#[cfg(windows)]
pub mod win;
