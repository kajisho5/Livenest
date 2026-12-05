//! 権限つきの部分に渡す計画の検査と実行のテスト（イシュー #10）。
//!
//! 作り物の PC・書く口・記録はこのテストの中にだけ置く。製品には入れない。

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use livenest_core::compare::{ReadResult, Reader, Reading, Unread};
use livenest_core::helper::{
    check_plan, helper_may_change, parse_plan, run_plan, scope, sha256_hex, ChangeRequest,
    HelperExit, HelperPlan, Rejected, RevertRequest, Scope, MAX_PLAN_BYTES,
};
use livenest_core::items::{Item, ItemSet, OsVersion};
use livenest_core::plan::{WritePermit, Writer};
use livenest_core::record::{utc_time, Action, History, RecordStore, ResultKind};
use serde_json::{json, Value};

const WINDOWS: OsVersion = OsVersion::Windows { build: 26100 };

/// `items/windows/` の定義（権限つきの部分が実行ファイルに取り込むのと同じもの）。
fn windows_items() -> ItemSet {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../items/windows");
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "json") {
            let name = format!("windows/{}", path.file_name().unwrap().to_string_lossy());
            files.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    ItemSet::load(files.iter().map(|(n, t)| (n.as_str(), t.as_str()))).unwrap()
}

// ---- 作り物の PC ----

#[derive(Default)]
struct Pc {
    values: BTreeMap<String, Value>,
    writes: Vec<String>,
    stuck: Vec<String>,
}

impl Reader for Pc {
    fn read(&mut self, item: &Item) -> Reading {
        Reading::Single(match self.values.get(&item.id) {
            Some(v) => ReadResult::Value(v.clone()),
            None => ReadResult::Failed(Unread::NoValue),
        })
    }
}

struct PcWriter<'a>(&'a std::cell::RefCell<Pc>);

impl Writer for PcWriter<'_> {
    fn write(&mut self, permit: &WritePermit<'_>) -> Result<(), String> {
        let mut pc = self.0.borrow_mut();
        let id = permit.item().id.clone();
        pc.writes.push(format!("{id} = {}", permit.value()));
        if !pc.stuck.contains(&id) {
            pc.values.insert(id, permit.value().clone());
        }
        Ok(())
    }
}

struct SharedReader<'a>(&'a std::cell::RefCell<Pc>);

impl Reader for SharedReader<'_> {
    fn read(&mut self, item: &Item) -> Reading {
        self.0.borrow_mut().read(item)
    }
}

#[derive(Default)]
struct Memory {
    text: String,
}

impl RecordStore for Memory {
    fn read_all(&mut self) -> Result<String, String> {
        Ok(self.text.clone())
    }
    fn append(&mut self, line: &str) -> Result<(), String> {
        self.text.push_str(line);
        self.text.push('\n');
        Ok(())
    }
}

const SLEEP: &str = "win.power.sleep-never-ac";
const DISPLAY: &str = "win.power.display-never-off-ac";
const PLAN: &str = "win.power.plan-high-performance";
const FAST: &str = "win.power.fast-startup-off";
const HIGH: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
const BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

fn pc() -> std::cell::RefCell<Pc> {
    let mut pc = Pc::default();
    pc.values.insert(SLEEP.into(), json!(1800));
    pc.values.insert(DISPLAY.into(), json!(600));
    pc.values.insert(PLAN.into(), json!(BALANCED));
    pc.values.insert(FAST.into(), json!(1));
    std::cell::RefCell::new(pc)
}

fn change(session: &str, items: &[(&str, Value)]) -> HelperPlan {
    HelperPlan::Change {
        schema: 1,
        session: session.into(),
        items: items
            .iter()
            .map(|(item, value)| ChangeRequest {
                item: item.to_string(),
                value: value.clone(),
                seen: None,
            })
            .collect(),
    }
}

fn revert(session: &str, reverts: &str, items: &[(&str, Option<Value>)]) -> HelperPlan {
    HelperPlan::Revert {
        schema: 1,
        session: session.into(),
        reverts: reverts.into(),
        items: items
            .iter()
            .map(|(item, seen)| RevertRequest {
                item: item.to_string(),
                seen: seen.clone(),
            })
            .collect(),
    }
}

fn run(
    items: &ItemSet,
    pc: &std::cell::RefCell<Pc>,
    store: &mut Memory,
    plan: &HelperPlan,
) -> Result<livenest_core::helper::HelperRun, Rejected> {
    run_plan(
        items,
        &WINDOWS,
        plan,
        "2026-12-04T07:00:00Z",
        "0.2.0",
        &mut SharedReader(pc),
        &mut PcWriter(pc),
        store,
    )
}

fn bytes(plan: &Value) -> (Vec<u8>, String) {
    let bytes = plan.to_string().into_bytes();
    let hash = sha256_hex(&bytes);
    (bytes, hash)
}

// ---- 計画ファイルを読む ----

#[test]
fn a_plan_file_is_read_only_with_its_fingerprint() {
    let good =
        json!({"action":"change","schema":1,"session":"s-1","items":[{"item":SLEEP,"value":0}]});
    let (data, hash) = bytes(&good);
    assert!(parse_plan(&data, &hash).is_ok());
    assert!(parse_plan(&data, &hash.to_uppercase()).is_ok());

    // 指紋を取ったあとで差し替えられた
    let swapped =
        json!({"action":"change","schema":1,"session":"s-1","items":[{"item":SLEEP,"value":7}]});
    let (other, _) = bytes(&swapped);
    assert_eq!(parse_plan(&other, &hash), Err(Rejected::HashMismatch));

    let rejected = |plan: Value| {
        let (data, hash) = bytes(&plan);
        parse_plan(&data, &hash).unwrap_err().exit()
    };
    // 場所やコマンドは書けない
    assert_eq!(
        rejected(
            json!({"action":"change","schema":1,"session":"s-1","items":[{"item":SLEEP,"value":0,"key":"HKLM\\SOFTWARE\\X"}]})
        ),
        HelperExit::Malformed
    );
    assert_eq!(
        rejected(
            json!({"action":"change","schema":1,"session":"s-1","command":"reg add","items":[]})
        ),
        HelperExit::Malformed
    );
    // 戻す値は書けない
    assert_eq!(
        rejected(
            json!({"action":"revert","schema":1,"session":"r-1","reverts":"s-1","items":[{"item":SLEEP,"value":1800}]})
        ),
        HelperExit::Malformed
    );
    assert_eq!(
        rejected(json!({"action":"delete","schema":1,"session":"s-1","items":[]})),
        HelperExit::Malformed
    );
    assert_eq!(
        rejected(json!({"action":"change","schema":2,"session":"s-1","items":[]})),
        HelperExit::Malformed
    );
    assert_eq!(
        rejected(json!({"action":"change","schema":1,"session":"..\\x","items":[]})),
        HelperExit::Malformed
    );
    let (text, hash) = (b"not json".to_vec(), sha256_hex(b"not json"));
    assert_eq!(
        parse_plan(&text, &hash).unwrap_err().exit(),
        HelperExit::Malformed
    );
    let big = vec![b' '; MAX_PLAN_BYTES + 1];
    assert_eq!(parse_plan(&big, &sha256_hex(&big)), Err(Rejected::TooLarge));
}

// ---- 定義と照らす ----

#[test]
fn only_pc_wide_automatic_items_are_changed_with_administrator_rights() {
    let items = windows_items();
    let mut allowed: Vec<&str> = items
        .items()
        .iter()
        .filter(|i| helper_may_change(i, &WINDOWS).is_ok())
        .map(|i| i.id.as_str())
        .collect();
    allowed.sort_unstable();
    assert_eq!(
        allowed,
        vec![
            "win.power.disk-never-off-ac",
            "win.power.display-never-off-ac",
            FAST,
            PLAN,
            SLEEP,
            "win.power.usb-selective-suspend",
            "win.service.print-spooler-off",
            "win.service.search-indexing-off",
            "win.service.telemetry-off",
        ]
    );
    let saver = items
        .items()
        .iter()
        .find(|i| i.id == "win.screen.screen-saver-off")
        .unwrap();
    assert_eq!(scope(saver), Scope::User);
    assert!(helper_may_change(saver, &WINDOWS).is_err());
}

#[test]
fn a_plan_that_strays_from_the_definitions_is_refused_whole() {
    let items = windows_items();
    let refused = |plan: HelperPlan| check_plan(&items, &WINDOWS, &plan).unwrap_err().exit();
    assert!(check_plan(
        &items,
        &WINDOWS,
        &change("s-1", &[(SLEEP, json!(0)), (PLAN, json!(HIGH))])
    )
    .is_ok());

    assert_eq!(
        refused(change(
            "s-1",
            &[(SLEEP, json!(0)), ("win.startup.anything", json!(1))]
        )),
        HelperExit::UnknownItem
    );
    assert_eq!(
        refused(change("s-1", &[(SLEEP, json!(7))])),
        HelperExit::ValueNotAllowed
    );
    assert_eq!(
        refused(change("s-1", &[(SLEEP, json!("0"))])),
        HelperExit::ValueNotAllowed
    );
    assert_eq!(
        refused(change("s-1", &[(PLAN, json!(BALANCED))])),
        HelperExit::ValueNotAllowed
    );
    // 利用者ごとの設定、手で行う項目、機材ごとの項目、どれか1つでよい値の項目
    assert_eq!(
        refused(change(
            "s-1",
            &[("win.screen.screen-saver-off", json!(false))]
        )),
        HelperExit::ItemNotAllowed
    );
    assert_eq!(
        refused(change(
            "s-1",
            &[("win.startup.automatic-sign-in", json!("1"))]
        )),
        HelperExit::ItemNotAllowed
    );
    assert_eq!(
        refused(change("s-1", &[("win.audio.enhancements-off", json!(1))])),
        HelperExit::ItemNotAllowed
    );
    assert_eq!(
        refused(change("s-1", &[("win.time.sync-source", json!("NTP"))])),
        HelperExit::ItemNotAllowed
    );
    assert_eq!(
        refused(change("s-1", &[(SLEEP, json!(0)), (SLEEP, json!(0))])),
        HelperExit::Malformed
    );
    assert_eq!(refused(change("s-1", &[])), HelperExit::Malformed);
    assert_eq!(
        refused(revert(
            "r-1",
            "s-1",
            &[("win.screen.screen-saver-off", None)]
        )),
        HelperExit::ItemNotAllowed
    );
    // 確かめていない古い Windows
    let old = OsVersion::Windows { build: 19045 };
    assert_eq!(
        check_plan(&items, &old, &change("s-1", &[(SLEEP, json!(0))]))
            .unwrap_err()
            .exit(),
        HelperExit::ItemNotAllowed
    );
}

#[test]
fn a_refused_plan_changes_nothing_and_records_nothing() {
    let items = windows_items();
    let pc = pc();
    let mut store = Memory::default();
    let result = run(
        &items,
        &pc,
        &mut store,
        &change("s-1", &[(SLEEP, json!(0)), (DISPLAY, json!(5))]),
    );
    assert_eq!(result.unwrap_err().exit(), HelperExit::ValueNotAllowed);
    assert!(pc.borrow().writes.is_empty());
    assert_eq!(store.text, "");
}

// ---- 行う ----

#[test]
fn only_the_items_in_the_plan_are_changed_and_recorded() {
    let items = windows_items();
    let pc = pc();
    let mut store = Memory::default();
    let done = run(
        &items,
        &pc,
        &mut store,
        &change("s-1", &[(SLEEP, json!(0)), (PLAN, json!(HIGH))]),
    )
    .unwrap();
    assert_eq!(done.exit, HelperExit::Done);
    // プランを先に変える
    assert_eq!(
        pc.borrow().writes,
        vec![format!("{PLAN} = \"{HIGH}\""), format!("{SLEEP} = 0")]
    );
    assert_eq!(pc.borrow().values[DISPLAY], json!(600));
    let history = History::parse(&store.text).unwrap();
    let s = history.session("s-1").unwrap();
    assert_eq!(s.time, "2026-12-04T07:00:00Z");
    assert_eq!(s.changes.len(), 2);

    // すでに配信向けの値なら、書かずに「できた」
    let again = run(
        &items,
        &pc,
        &mut store,
        &change("s-2", &[(SLEEP, json!(0))]),
    )
    .unwrap();
    assert_eq!(again.exit, HelperExit::Done);
    assert_eq!(pc.borrow().writes.len(), 2);

    // 変わらなかった項目があれば、そう返す
    pc.borrow_mut().stuck.push(FAST.into());
    let stuck = run(&items, &pc, &mut store, &change("s-3", &[(FAST, json!(0))])).unwrap();
    assert_eq!(stuck.exit, HelperExit::NotAllDone);
    let kind = History::parse(&store.text)
        .unwrap()
        .session("s-3")
        .unwrap()
        .changes[0]
        .result
        .as_ref()
        .unwrap()
        .kind;
    assert_eq!(kind, ResultKind::NotChanged);
}

#[test]
fn values_are_put_back_from_the_record() {
    let items = windows_items();
    let pc = pc();
    let mut store = Memory::default();
    run(
        &items,
        &pc,
        &mut store,
        &change("s-1", &[(SLEEP, json!(0)), (DISPLAY, json!(0))]),
    )
    .unwrap();

    let back = run(
        &items,
        &pc,
        &mut store,
        &revert("r-1", "s-1", &[(SLEEP, None), (DISPLAY, None)]),
    )
    .unwrap();
    assert_eq!(back.exit, HelperExit::Done);
    assert_eq!(pc.borrow().values[SLEEP], json!(1800));
    assert_eq!(pc.borrow().values[DISPLAY], json!(600));
    let history = History::parse(&store.text).unwrap();
    assert_eq!(history.session("r-1").unwrap().action, Action::Revert);

    // 記録にないまとまり・項目、壊れた記録からは戻さない
    let missing = run(
        &items,
        &pc,
        &mut store,
        &revert("r-2", "s-9", &[(SLEEP, None)]),
    );
    assert_eq!(missing.unwrap_err().exit(), HelperExit::RecordUnusable);
    let not_in = run(
        &items,
        &pc,
        &mut store,
        &revert("r-2", "s-1", &[(FAST, None)]),
    );
    assert_eq!(not_in.unwrap_err().exit(), HelperExit::RecordUnusable);
    let mut broken = Memory {
        text: store.text.clone() + "{\"type\":",
    };
    let writes = pc.borrow().writes.len();
    let result = run(
        &items,
        &pc,
        &mut broken,
        &revert("r-2", "s-1", &[(SLEEP, None)]),
    );
    assert_eq!(result.unwrap_err().exit(), HelperExit::RecordUnusable);
    assert_eq!(pc.borrow().writes.len(), writes);
}

#[test]
fn a_conflict_is_put_back_only_when_the_value_is_the_one_the_user_saw() {
    let items = windows_items();
    let pc = pc();
    let mut store = Memory::default();
    run(
        &items,
        &pc,
        &mut store,
        &change("s-1", &[(SLEEP, json!(0))]),
    )
    .unwrap();
    // 誰かが手で変えた
    pc.borrow_mut().values.insert(SLEEP.into(), json!(3600));
    let writes = pc.borrow().writes.len();

    // 確かめていない
    let r = run(
        &items,
        &pc,
        &mut store,
        &revert("r-1", "s-1", &[(SLEEP, None)]),
    )
    .unwrap();
    assert_eq!(r.exit, HelperExit::NotAllDone);
    // 見た値と違う
    let r = run(
        &items,
        &pc,
        &mut store,
        &revert("r-2", "s-1", &[(SLEEP, Some(json!(60)))]),
    )
    .unwrap();
    assert_eq!(r.exit, HelperExit::NotAllDone);
    assert_eq!(pc.borrow().writes.len(), writes);
    assert_eq!(pc.borrow().values[SLEEP], json!(3600));
    // 見た値のまま
    let r = run(
        &items,
        &pc,
        &mut store,
        &revert("r-3", "s-1", &[(SLEEP, Some(json!(3600)))]),
    )
    .unwrap();
    assert_eq!(r.exit, HelperExit::Done);
    assert_eq!(pc.borrow().values[SLEEP], json!(1800));
}

#[test]
fn exit_codes_say_whether_anything_was_done() {
    for code in [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21] {
        assert!(
            HelperExit::from_code(code).unwrap().changed_nothing(),
            "{code}"
        );
    }
    assert!(!HelperExit::Done.changed_nothing());
    assert!(!HelperExit::NotAllDone.changed_nothing());
    assert_eq!(HelperExit::from_code(99), None);
}

#[test]
fn record_times_are_written_in_utc() {
    assert_eq!(utc_time(0), "1970-01-01T00:00:00Z");
    assert_eq!(utc_time(951_782_400), "2000-02-29T00:00:00Z");
    assert_eq!(utc_time(1_796_352_271), "2026-12-04T02:44:31Z");
}
