//! 変える計画・記録・戻す計画のテスト（イシュー #9）。
//!
//! 作り物の PC（`Machine`）・読む口・書く口・記録はこのテストの中にだけ置く。製品には入れない。

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use livenest_core::compare::{check, DeviceReading, ReadResult, Reader, Reading, Unread};
use livenest_core::items::{Item, ItemSet, OsVersion};
use livenest_core::plan::{
    execute, make_plan, NotStarted, Outcome, Plan, ReadProblem, Refusal, Selection, Session,
    WritePermit, Writer,
};
use livenest_core::record::{Action, Entry, FileRecord, History, RecordStore, ResultKind};
use livenest_core::revert::{
    execute_revert, plan_revert, RevertError, RevertPlan, RevertState, RevertTarget,
};
use serde_json::{json, Value};

const WINDOWS: OsVersion = OsVersion::Windows { build: 26100 };

// ---- 架空の項目 ----

fn item(id: &str, want: Value, apply: &str) -> Value {
    let manual = apply == "manual";
    json!({
        "id": id,
        "os": { "family": "windows", "min_build": 22000, "max_build": null },
        "title": { "en": "Sample", "ja": "見本" },
        "why": { "en": "For the sample.", "ja": "見本のため。" },
        "source": [{
            "url": "https://learn.microsoft.com/sample",
            "checked": "2026-12-04",
            "official": true,
            "says": { "en": "It exists.", "ja": "ある。" }
        }],
        "read": { "kind": "power-setting" },
        "want": { "value": want, "profiles": { "streamer": want, "video-playout": want, "audio-playout": want } },
        "apply": if manual {
            json!({ "kind": "manual", "steps": { "en": "Open Settings.", "ja": "設定を開く。" } })
        } else {
            json!({ "kind": apply })
        },
        "revert": if manual { Value::Null } else { json!({ "kind": "restore-previous" }) },
        "needs": { "admin": { "read": false, "apply": false }, "restart": "none" },
        "risk": { "en": "The display stays on.", "ja": "画面が消えなくなる。" }
    })
}

fn per_device(id: &str) -> Value {
    let mut item = item(id, json!(1), "registry");
    item["each"] = json!({ "kind": "audio-endpoint", "filter": {}, "key": "endpoint-id", "label": "friendly-name" });
    item
}

fn set_of(items: &[Value]) -> ItemSet {
    let files: Vec<(String, String)> = items
        .iter()
        .map(|i| (format!("{}.json", i["id"].as_str().unwrap()), i.to_string()))
        .collect();
    ItemSet::load(files.iter().map(|(n, t)| (n.as_str(), t.as_str())))
        .expect("sample items follow the rules")
}

fn samples() -> ItemSet {
    set_of(&[
        item("win.power.sleep", json!(0), "power-setting"),
        item("win.power.display", json!(0), "power-setting"),
        item("win.power.plan", json!("high"), "power-active-scheme"),
        item("win.power.disk", json!(0), "power-setting"),
        item("win.power.policy", json!(0), "power-setting"),
        item("win.power.unread", json!(0), "power-setting"),
        item("win.notify.hand", json!(1), "manual"),
        item(
            "win.time.any",
            json!({ "any_of": ["NTP", "NT5DS"] }),
            "registry",
        ),
        per_device("win.audio.device"),
    ])
}

// ---- 作り物の PC ----

/// 項目ごとの値。書く口が書くと変わる。起きたことを順に `journal` に残す。
#[derive(Default)]
struct Pc {
    values: BTreeMap<String, ReadResult>,
    devices: BTreeMap<String, Vec<DeviceReading>>,
    journal: Vec<String>,
    /// 書いても値が変わらない項目
    stuck: Vec<String>,
    /// 書くと、この値になってしまう項目
    lands_on: BTreeMap<String, Value>,
    /// 書く口が断る項目
    refuse: Vec<String>,
    /// 値の入れ物（電源プランなど）。ない項目は `Ok(None)`
    containers: BTreeMap<String, Result<Option<String>, Unread>>,
}

type Shared = Rc<RefCell<Pc>>;

struct PcReader(Shared);
struct PcWriter(Shared);

/// 作り物の記録。`fail_on` 回目の書き足しから失敗する。
struct MemoryRecord {
    pc: Shared,
    text: String,
    appends: usize,
    fail_from: Option<usize>,
    /// この回だけ書けない（1から）
    fail_once: Option<usize>,
}

impl Reader for PcReader {
    fn read(&mut self, item: &Item) -> Reading {
        let pc = self.0.borrow();
        if let Some(devices) = pc.devices.get(&item.id) {
            return Reading::Devices(devices.clone());
        }
        Reading::Single(
            pc.values
                .get(&item.id)
                .cloned()
                .unwrap_or(ReadResult::Failed(Unread::NoValue)),
        )
    }

    fn container(&mut self, item: &Item) -> Result<Option<String>, Unread> {
        self.0
            .borrow()
            .containers
            .get(&item.id)
            .cloned()
            .unwrap_or(Ok(None))
    }
}

impl Writer for PcWriter {
    fn write(&mut self, permit: &WritePermit<'_>) -> Result<(), String> {
        let mut pc = self.0.borrow_mut();
        let id = permit.item().id.clone();
        match permit.container() {
            Some(c) => pc.journal.push(format!("write {id} {} in {c}", permit.value())),
            None => pc.journal.push(format!("write {id} {}", permit.value())),
        }
        if pc.refuse.contains(&id) {
            return Err("access denied (sample)".to_string());
        }
        if pc.stuck.contains(&id) {
            return Ok(());
        }
        let value = pc
            .lands_on
            .remove(&id)
            .unwrap_or_else(|| permit.value().clone());
        if let Some(device) = permit.device() {
            let devices = pc.devices.get_mut(&id).unwrap();
            let d = devices.iter_mut().find(|d| d.key == device.key).unwrap();
            d.result = ReadResult::Value(value);
        } else {
            pc.values.insert(id, ReadResult::Value(value));
        }
        Ok(())
    }
}

impl RecordStore for MemoryRecord {
    fn read_all(&mut self) -> Result<String, String> {
        Ok(self.text.clone())
    }
    fn append(&mut self, line: &str) -> Result<(), String> {
        self.appends += 1;
        if self.fail_from.is_some_and(|n| self.appends >= n) || self.fail_once == Some(self.appends) {
            self.pc
                .borrow_mut()
                .journal
                .push("record failed".to_string());
            return Err("disk full (sample)".to_string());
        }
        let entry: Entry = serde_json::from_str(line).unwrap();
        let what = match entry {
            Entry::Session { .. } => "session".to_string(),
            Entry::Before { item, .. } => format!("before {item}"),
            Entry::Result { item, .. } => format!("result {item}"),
        };
        self.pc.borrow_mut().journal.push(format!("record {what}"));
        self.text.push_str(line);
        self.text.push('\n');
        Ok(())
    }
}

fn pc() -> Shared {
    let pc = Rc::new(RefCell::new(Pc::default()));
    {
        let mut p = pc.borrow_mut();
        let v = |x: Value| ReadResult::Value(x);
        p.values.insert("win.power.sleep".into(), v(json!(1800)));
        p.values.insert("win.power.display".into(), v(json!(600)));
        p.values
            .insert("win.power.plan".into(), v(json!("balanced")));
        p.values.insert("win.power.disk".into(), v(json!(0)));
        p.values
            .insert("win.power.policy".into(), ReadResult::Managed(json!(900)));
        p.values.insert("win.time.any".into(), v(json!("NoSync")));
        p.devices.insert(
            "win.audio.device".into(),
            vec![
                DeviceReading {
                    key: "dev-1".into(),
                    label: "Delta Capture 4K".into(),
                    result: v(json!(0)),
                },
                DeviceReading {
                    key: "dev-2".into(),
                    label: "Delta Capture 4K (2)".into(),
                    result: v(json!(1)),
                },
            ],
        );
    }
    pc
}

fn record(pc: &Shared) -> MemoryRecord {
    MemoryRecord {
        pc: pc.clone(),
        text: String::new(),
        appends: 0,
        fail_from: None,
        fail_once: None,
    }
}

fn session(id: &str) -> Session {
    Session {
        id: id.to_string(),
        time: "2026-12-04T16:00:00+09:00".to_string(),
        version: "0.1.0".to_string(),
    }
}

fn pick(item: &str) -> Selection {
    Selection {
        item: item.to_string(),
        device: None,
    }
}

fn pick_device(item: &str, device: &str) -> Selection {
    Selection {
        item: item.to_string(),
        device: Some(device.to_string()),
    }
}

fn plan_for<'a>(items: &'a ItemSet, pc: &Shared, selected: &[Selection]) -> Plan<'a> {
    let checked = check(items, &WINDOWS, None, &mut PcReader(pc.clone()));
    make_plan(&checked, selected)
}

fn journal(pc: &Shared) -> Vec<String> {
    pc.borrow().journal.clone()
}

fn value_of(pc: &Shared, id: &str) -> Value {
    match pc.borrow().values.get(id) {
        Some(ReadResult::Value(v)) => v.clone(),
        other => panic!("{id}: {other:?}"),
    }
}

fn change(
    items: &ItemSet,
    pc: &Shared,
    store: &mut MemoryRecord,
    selected: &[Selection],
    id: &str,
) {
    let plan = plan_for(items, pc, selected);
    let report = execute(
        &plan,
        &session(id),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        store,
    );
    assert_eq!(report.not_started, None);
}

// ---- 計画 ----

#[test]
fn only_selected_items_are_planned() {
    let items = samples();
    let pc = pc();
    let plan = plan_for(&items, &pc, &[pick("win.power.display")]);
    let ids: Vec<&str> = plan.changes.iter().map(|c| c.item.id.as_str()).collect();
    assert_eq!(ids, vec!["win.power.display"]);
    let c = &plan.changes[0];
    assert_eq!(c.now, json!(600));
    assert_eq!(c.after, json!(0));
    assert_eq!(c.risk().ja, "画面が消えなくなる。");
    assert!(!c.needs_admin());
    assert!(plan.refused.is_empty());
}

#[test]
fn items_that_must_not_change_are_refused_with_a_reason() {
    let items = samples();
    let pc = pc();
    let plan = plan_for(
        &items,
        &pc,
        &[
            pick("win.power.disk"),
            pick("win.power.policy"),
            pick("win.power.unread"),
            pick("win.notify.hand"),
            pick("win.time.any"),
            pick("win.power.nothing"),
            pick("win.audio.device"),
            pick_device("win.audio.device", "dev-9"),
            pick_device("win.audio.device", "dev-2"),
            pick("win.power.sleep"),
            pick("win.power.sleep"),
        ],
    );
    let refused: Vec<(&str, &Refusal)> = plan
        .refused
        .iter()
        .map(|r| (r.item.as_str(), &r.why))
        .collect();
    assert_eq!(
        refused,
        vec![
            ("win.power.disk", &Refusal::AlreadySet),
            ("win.power.policy", &Refusal::Managed),
            ("win.power.unread", &Refusal::NotRead(Unread::NoValue)),
            ("win.notify.hand", &Refusal::ByHand),
            ("win.time.any", &Refusal::NoSingleValue),
            ("win.power.nothing", &Refusal::NoSuchItem),
            ("win.audio.device", &Refusal::DeviceChoice),
            ("win.audio.device", &Refusal::NoSuchDevice),
            ("win.audio.device", &Refusal::AlreadySet),
            ("win.power.sleep", &Refusal::Duplicate),
        ]
    );
    assert_eq!(plan.changes.len(), 1);
}

#[test]
fn the_power_plan_changes_first() {
    let items = samples();
    let pc = pc();
    let plan = plan_for(
        &items,
        &pc,
        &[
            pick("win.power.sleep"),
            pick("win.power.plan"),
            pick("win.power.display"),
        ],
    );
    let ids: Vec<&str> = plan.changes.iter().map(|c| c.item.id.as_str()).collect();
    assert_eq!(
        ids,
        vec!["win.power.plan", "win.power.sleep", "win.power.display"]
    );
}

// ---- 変える順 ----

#[test]
fn the_record_comes_before_the_change() {
    let items = samples();
    let pc = pc();
    let mut store = record(&pc);
    change(
        &items,
        &pc,
        &mut store,
        &[pick("win.power.sleep"), pick("win.power.display")],
        "s1",
    );
    assert_eq!(
        journal(&pc),
        vec![
            "record session",
            "record before win.power.sleep",
            "write win.power.sleep 0",
            "record result win.power.sleep",
            "record before win.power.display",
            "write win.power.display 0",
            "record result win.power.display",
        ]
    );
    assert_eq!(value_of(&pc, "win.power.sleep"), json!(0));
    let history = History::parse(&store.text).unwrap();
    let s = history.session("s1").unwrap();
    assert_eq!(s.action, Action::Change);
    assert_eq!(s.version, "0.1.0");
    assert_eq!(s.changes[0].before, json!(1800));
    assert_eq!(s.changes[0].after, json!(0));
    assert_eq!(
        s.changes[0].result.as_ref().unwrap().kind,
        ResultKind::Changed
    );
}

#[test]
fn after_one_previous_value_cannot_be_recorded_the_rest_are_not_changed_either() {
    let items = samples();
    let pc = pc();
    let plan = plan_for(
        &items,
        &pc,
        &[pick("win.power.sleep"), pick("win.power.display")],
    );

    // 1つ目の前の値だけが書けない。2つ目は書けるとしても、変えない
    let mut store = record(&pc);
    store.fail_once = Some(2);
    let report = execute(
        &plan,
        &session("s1"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    assert_eq!(report.items.len(), 2);
    assert!(report
        .items
        .iter()
        .all(|r| matches!(r.outcome, Outcome::NotRecorded(_))));
    assert!(journal(&pc).iter().all(|j| !j.starts_with("write")));
    assert_eq!(store.appends, 2);
    assert_eq!(value_of(&pc, "win.power.sleep"), json!(1800));
    assert_eq!(value_of(&pc, "win.power.display"), json!(600));
}

#[test]
fn nothing_changes_when_the_previous_value_cannot_be_recorded() {
    let items = samples();
    let pc = pc();
    let plan = plan_for(
        &items,
        &pc,
        &[pick("win.power.sleep"), pick("win.power.display")],
    );

    // まとまりの始まりは書けたが、前の値が書けない
    let mut store = record(&pc);
    store.fail_from = Some(2);
    let report = execute(
        &plan,
        &session("s1"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    assert!(report
        .items
        .iter()
        .all(|r| matches!(r.outcome, Outcome::NotRecorded(_))));
    assert!(journal(&pc).iter().all(|j| !j.starts_with("write")));
    assert_eq!(value_of(&pc, "win.power.sleep"), json!(1800));
    assert_eq!(value_of(&pc, "win.power.display"), json!(600));

    // まとまりの始まりも書けない
    let mut store = record(&pc);
    store.fail_from = Some(1);
    let report = execute(
        &plan,
        &session("s2"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    assert!(matches!(
        report.not_started,
        Some(NotStarted::CannotRecord(_))
    ));
    assert!(report.items.is_empty());
    assert!(journal(&pc).iter().all(|j| !j.starts_with("write")));
}

#[test]
fn a_value_that_did_not_land_is_not_changed() {
    let items = samples();

    // 書いても変わらない
    let pc1 = pc();
    pc1.borrow_mut().stuck.push("win.power.sleep".into());
    let mut store = record(&pc1);
    let plan = plan_for(&items, &pc1, &[pick("win.power.sleep")]);
    let report = execute(
        &plan,
        &session("s1"),
        &mut PcReader(pc1.clone()),
        &mut PcWriter(pc1.clone()),
        &mut store,
    );
    assert_eq!(
        report.items[0].outcome,
        Outcome::NotChanged { reason: None }
    );
    assert!(report.items[0].result_recorded);

    // 書く口が断った
    let pc2 = pc();
    pc2.borrow_mut().refuse.push("win.power.sleep".into());
    let mut store = record(&pc2);
    let plan = plan_for(&items, &pc2, &[pick("win.power.sleep")]);
    let report = execute(
        &plan,
        &session("s1"),
        &mut PcReader(pc2.clone()),
        &mut PcWriter(pc2.clone()),
        &mut store,
    );
    assert_eq!(
        report.items[0].outcome,
        Outcome::NotChanged {
            reason: Some("access denied (sample)".into())
        }
    );

    // 狙いと違う値になった：前の値に戻す
    let pc3 = pc();
    pc3.borrow_mut()
        .lands_on
        .insert("win.power.sleep".into(), json!(60));
    let mut store = record(&pc3);
    let plan = plan_for(
        &items,
        &pc3,
        &[pick("win.power.sleep"), pick("win.power.display")],
    );
    let report = execute(
        &plan,
        &session("s1"),
        &mut PcReader(pc3.clone()),
        &mut PcWriter(pc3.clone()),
        &mut store,
    );
    assert_eq!(
        report.items[0].outcome,
        Outcome::RolledBack { reason: None }
    );
    assert_eq!(value_of(&pc3, "win.power.sleep"), json!(1800));
    // 1つ失敗しても、ほかは続ける
    assert_eq!(report.items[1].outcome, Outcome::Changed);
    let history = History::parse(&store.text).unwrap();
    let kinds: Vec<ResultKind> = history
        .session("s1")
        .unwrap()
        .changes
        .iter()
        .map(|c| c.result.as_ref().unwrap().kind)
        .collect();
    assert_eq!(kinds, vec![ResultKind::RolledBack, ResultKind::Changed]);
}

#[test]
fn a_value_that_moved_after_the_plan_is_left_alone() {
    let items = samples();
    let pc = pc();
    let plan = plan_for(
        &items,
        &pc,
        &[pick("win.power.sleep"), pick("win.power.display")],
    );
    pc.borrow_mut()
        .values
        .insert("win.power.sleep".into(), ReadResult::Value(json!(300)));
    pc.borrow_mut()
        .values
        .insert("win.power.display".into(), ReadResult::Value(json!(0)));
    let mut store = record(&pc);
    let report = execute(
        &plan,
        &session("s1"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    assert_eq!(
        report.items[0].outcome,
        Outcome::ChangedSincePlan { now: json!(300) }
    );
    assert_eq!(report.items[1].outcome, Outcome::AlreadySet);
    assert!(journal(&pc).iter().all(|j| !j.starts_with("write")));
}

#[test]
fn a_device_is_changed_by_its_key() {
    let items = samples();
    let pc = pc();
    let mut store = record(&pc);
    change(
        &items,
        &pc,
        &mut store,
        &[pick_device("win.audio.device", "dev-1")],
        "s1",
    );
    let history = History::parse(&store.text).unwrap();
    let c = &history.session("s1").unwrap().changes[0];
    assert_eq!(c.device.as_ref().unwrap().label, "Delta Capture 4K");
    let devices = pc.borrow().devices["win.audio.device"].clone();
    assert_eq!(devices[0].result, ReadResult::Value(json!(1)));
}

// ---- 記録 ----

#[test]
fn a_broken_record_stops_changes_and_revert_plans() {
    let items = samples();
    let pc = pc();
    let plan = plan_for(&items, &pc, &[pick("win.power.sleep")]);
    let mut store = record(&pc);
    store.text = "{\"type\":\"session\",\"session\":\"s0\"".to_string();
    let report = execute(
        &plan,
        &session("s1"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    assert!(matches!(report.not_started, Some(NotStarted::Broken(_))));
    assert!(journal(&pc).is_empty());

    let broken = [
        // 最後の行が途中で切れている
        "{\"type\":\"session\",\"session\":\"s0\",\"time\":\"t\",\"version\":\"0.1.0\",\"action\":\"change\"}",
        // 始まっていないまとまり
        "{\"type\":\"before\",\"session\":\"s9\",\"item\":\"a\",\"device\":null,\"before\":1,\"after\":0,\"reverts\":null}\n",
        // 知らない欄
        "{\"type\":\"session\",\"session\":\"s0\",\"time\":\"t\",\"version\":\"0.1.0\",\"action\":\"change\",\"extra\":1}\n",
        // JSON でない
        "not json\n",
    ];
    for text in broken {
        let error = History::parse(text).expect_err(text);
        assert!(!error.why.is_empty());
    }
}

#[test]
fn a_record_file_is_appended_and_read_back() {
    let dir = std::env::temp_dir().join(format!("livenest-record-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("record.jsonl");
    let _ = std::fs::remove_file(&path);
    let mut file = FileRecord::new(&path);
    assert_eq!(file.read_all().unwrap(), "");
    let start = Entry::Session {
        session: "s1".into(),
        time: "2026-12-04T16:00:00+09:00".into(),
        version: "0.1.0".into(),
        action: Action::Change,
    };
    file.append(&start.to_line()).unwrap();
    file.append(&start.to_line()).unwrap();
    let text = file.read_all().unwrap();
    assert_eq!(text.lines().count(), 2);
    // 同じまとまりが2回あるのは壊れた記録
    assert!(History::parse(&text).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}

// ---- 元に戻す ----

fn revert_plan<'a>(
    items: &'a ItemSet,
    pc: &Shared,
    store: &MemoryRecord,
    target: RevertTarget,
) -> Result<RevertPlan<'a>, RevertError> {
    let history = History::parse(&store.text).unwrap();
    plan_revert(items, &history, &target, &mut PcReader(pc.clone()))
}

#[test]
fn a_session_is_put_back_in_reverse_order() {
    let items = samples();
    let pc = pc();
    let mut store = record(&pc);
    change(
        &items,
        &pc,
        &mut store,
        &[pick("win.power.plan"), pick("win.power.sleep")],
        "s1",
    );
    pc.borrow_mut().journal.clear();

    let plan = revert_plan(&items, &pc, &store, RevertTarget::Session("s1".into())).unwrap();
    let order: Vec<(&str, &RevertState)> = plan
        .steps
        .iter()
        .map(|s| (s.item_id.as_str(), &s.state))
        .collect();
    assert_eq!(
        order,
        vec![
            ("win.power.sleep", &RevertState::Ready),
            ("win.power.plan", &RevertState::Ready)
        ]
    );

    let report = execute_revert(
        &plan,
        &session("r1"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    assert!(report.items.iter().all(|r| r.outcome == Outcome::Changed));
    assert_eq!(value_of(&pc, "win.power.sleep"), json!(1800));
    assert_eq!(value_of(&pc, "win.power.plan"), json!("balanced"));
    assert_eq!(
        journal(&pc)[0..3],
        [
            "record session",
            "record before win.power.sleep",
            "write win.power.sleep 1800"
        ]
    );

    // 戻したことも記録にある。もう一度戻そうとしても、戻し終えたと出る
    let history = History::parse(&store.text).unwrap();
    let r = history.session("r1").unwrap();
    assert_eq!(r.action, Action::Revert);
    assert_eq!(r.changes[0].reverts.as_deref(), Some("s1"));
    let again = revert_plan(&items, &pc, &store, RevertTarget::Session("s1".into())).unwrap();
    assert!(again
        .steps
        .iter()
        .all(|s| s.state == RevertState::AlreadyReverted { by: "r1".into() }));
    assert!(!again.has_work());
    // 戻したまとまりは戻さない
    assert_eq!(
        revert_plan(&items, &pc, &store, RevertTarget::Session("r1".into())),
        Err(RevertError::NotAChange)
    );
}

#[test]
fn a_value_changed_by_someone_else_is_a_conflict() {
    let items = samples();
    let pc = pc();
    let mut store = record(&pc);
    change(
        &items,
        &pc,
        &mut store,
        &[pick("win.power.sleep"), pick("win.power.display")],
        "s1",
    );
    // 誰かが手で変えた
    pc.borrow_mut()
        .values
        .insert("win.power.sleep".into(), ReadResult::Value(json!(3600)));
    pc.borrow_mut().journal.clear();

    let mut plan = revert_plan(&items, &pc, &store, RevertTarget::Session("s1".into())).unwrap();
    let sleep = plan
        .steps
        .iter()
        .find(|s| s.item_id == "win.power.sleep")
        .unwrap();
    assert_eq!(sleep.state, RevertState::Conflict);
    assert_eq!(sleep.now, Some(json!(3600)));

    // 確かめるまでは、食い違いの項目は戻さない
    let report = execute_revert(
        &plan,
        &session("r1"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    assert_eq!(report.items.len(), 1);
    assert_eq!(report.items[0].item, "win.power.display");
    assert_eq!(value_of(&pc, "win.power.sleep"), json!(3600));

    // 利用者が確かめたら戻す
    assert!(plan.confirm("win.power.sleep", None));
    assert!(!plan.confirm("win.power.display", None));
    let report = execute_revert(
        &plan,
        &session("r2"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    let sleep = report
        .items
        .iter()
        .find(|r| r.item == "win.power.sleep")
        .unwrap();
    assert_eq!(sleep.outcome, Outcome::Changed);
    assert_eq!(value_of(&pc, "win.power.sleep"), json!(1800));
}

#[test]
fn a_confirmed_conflict_that_moved_again_is_left_alone() {
    let items = samples();
    let pc = pc();
    let mut store = record(&pc);
    change(&items, &pc, &mut store, &[pick("win.power.sleep")], "s1");
    pc.borrow_mut()
        .values
        .insert("win.power.sleep".into(), ReadResult::Value(json!(3600)));
    let mut plan = revert_plan(&items, &pc, &store, RevertTarget::Session("s1".into())).unwrap();
    assert!(plan.confirm("win.power.sleep", None));
    // 確かめたあとで、また変わった
    pc.borrow_mut()
        .values
        .insert("win.power.sleep".into(), ReadResult::Value(json!(60)));
    let report = execute_revert(
        &plan,
        &session("r1"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    assert_eq!(
        report.items[0].outcome,
        Outcome::ChangedSincePlan { now: json!(60) }
    );
    assert_eq!(value_of(&pc, "win.power.sleep"), json!(60));
}

#[test]
fn revert_states_follow_the_record_and_the_pc() {
    let items = samples();
    let pc = pc();
    let mut store = record(&pc);
    pc.borrow_mut().stuck.push("win.power.display".into());
    change(
        &items,
        &pc,
        &mut store,
        &[
            pick("win.power.sleep"),
            pick("win.power.display"),
            pick("win.power.plan"),
            pick_device("win.audio.device", "dev-1"),
        ],
        "s1",
    );
    // 手で前の値に戻した・読めなくなった・機材を外した
    pc.borrow_mut()
        .values
        .insert("win.power.sleep".into(), ReadResult::Value(json!(1800)));
    pc.borrow_mut().values.insert(
        "win.power.plan".into(),
        ReadResult::Failed(Unread::NeedsAdmin),
    );
    pc.borrow_mut()
        .devices
        .get_mut("win.audio.device")
        .unwrap()
        .retain(|d| d.key != "dev-1");

    let plan = revert_plan(&items, &pc, &store, RevertTarget::Session("s1".into())).unwrap();
    let state = |id: &str| {
        plan.steps
            .iter()
            .find(|s| s.item_id == id)
            .unwrap()
            .state
            .clone()
    };
    assert_eq!(state("win.power.sleep"), RevertState::AlreadyBack);
    assert_eq!(state("win.power.display"), RevertState::NothingChanged);
    assert_eq!(
        state("win.power.plan"),
        RevertState::CannotRead(ReadProblem::Unread(Unread::NeedsAdmin))
    );
    assert_eq!(state("win.audio.device"), RevertState::DeviceMissing);
    assert!(!plan.has_work());
    let report = execute_revert(
        &plan,
        &session("r1"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    assert_eq!(report.not_started, Some(NotStarted::Empty));

    // 1項目だけ、と、ないもの
    let one = revert_plan(
        &items,
        &pc,
        &store,
        RevertTarget::Item {
            session: "s1".into(),
            item: "win.power.sleep".into(),
            device: None,
        },
    )
    .unwrap();
    assert_eq!(one.steps.len(), 1);
    assert_eq!(
        revert_plan(
            &items,
            &pc,
            &store,
            RevertTarget::Item {
                session: "s1".into(),
                item: "win.power.disk".into(),
                device: None
            }
        ),
        Err(RevertError::NoSuchItem)
    );
    assert_eq!(
        revert_plan(&items, &pc, &store, RevertTarget::Session("s9".into())),
        Err(RevertError::NoSuchSession)
    );
}

#[test]
fn an_item_removed_from_the_definitions_is_not_put_back() {
    let items = samples();
    let pc = pc();
    let mut store = record(&pc);
    change(&items, &pc, &mut store, &[pick("win.power.sleep")], "s1");
    let fewer = set_of(&[item("win.power.display", json!(0), "power-setting")]);
    let history = History::parse(&store.text).unwrap();
    let plan = plan_revert(
        &fewer,
        &history,
        &RevertTarget::Session("s1".into()),
        &mut PcReader(pc.clone()),
    )
    .unwrap();
    assert_eq!(plan.steps[0].state, RevertState::NoDefinition);
}

// ---- 値の入れ物（電源プラン。イシュー #50） ----

fn in_plan(pc: &Shared, id: &str, plan: &str) {
    pc.borrow_mut()
        .containers
        .insert(id.to_string(), Ok(Some(plan.to_string())));
}

/// 変えるときは、読んだ入れ物を記録に書き、同じ入れ物を書く口に渡す。
#[test]
fn the_container_is_recorded_and_given_to_the_writer() {
    let items = samples();
    let pc = pc();
    in_plan(&pc, "win.power.sleep", "plan-a");
    let mut store = record(&pc);
    change(&items, &pc, &mut store, &[pick("win.power.sleep"), pick("win.power.display")], "s1");
    let history = History::parse(&store.text).unwrap();
    let changes = &history.session("s1").unwrap().changes;
    assert_eq!(changes[0].container.as_deref(), Some("plan-a"));
    assert_eq!(changes[1].container, None);
    assert!(journal(&pc).contains(&"write win.power.sleep 0 in plan-a".to_string()));
    assert!(journal(&pc).contains(&"write win.power.display 0".to_string()));
}

/// 入れ物を読めなかったら、記録に書かず、変えない。
#[test]
fn an_unreadable_container_stops_the_item_before_the_record() {
    let items = samples();
    let pc = pc();
    pc.borrow_mut().containers.insert(
        "win.power.sleep".into(),
        Err(Unread::Error("PowerGetActiveScheme returned error 5 (sample)".into())),
    );
    let mut store = record(&pc);
    let plan = plan_for(&items, &pc, &[pick("win.power.sleep")]);
    let report = execute(
        &plan,
        &session("s1"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    assert!(matches!(
        report.items[0].outcome,
        Outcome::CannotRead(ReadProblem::Unread(Unread::Error(_)))
    ));
    assert_eq!(journal(&pc), ["record session"]);
    assert_eq!(value_of(&pc, "win.power.sleep"), json!(1800));
}

/// 戻す計画を作ったあとで入れ物が変わったら、戻す直前に気づいて、記録にも書かず、書かない。
#[test]
fn a_container_switched_after_the_revert_plan_is_not_written() {
    let items = samples();
    let pc = pc();
    in_plan(&pc, "win.power.sleep", "plan-a");
    let mut store = record(&pc);
    change(&items, &pc, &mut store, &[pick("win.power.sleep")], "s1");
    let plan = revert_plan(&items, &pc, &store, RevertTarget::Session("s1".into())).unwrap();
    assert_eq!(plan.steps[0].state, RevertState::Ready);
    assert_eq!(plan.steps[0].container.as_deref(), Some("plan-a"));

    in_plan(&pc, "win.power.sleep", "plan-b");
    pc.borrow_mut().journal.clear();
    let report = execute_revert(
        &plan,
        &session("r1"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    assert_eq!(
        report.items[0].outcome,
        Outcome::OtherContainer {
            recorded: "plan-a".into(),
            now: Some("plan-b".into()),
        }
    );
    assert_eq!(journal(&pc), ["record session"]);

    // 新しく計画を作ると、入れ物が違うと分かる
    let plan = revert_plan(&items, &pc, &store, RevertTarget::Session("s1".into())).unwrap();
    assert_eq!(
        plan.steps[0].state,
        RevertState::OtherContainer {
            recorded: "plan-a".into(),
            now: Some("plan-b".into()),
        }
    );
    assert!(!plan.has_work());
}

/// 入れ物のない古い記録（0.4.2 まで）も読める。入れ物を比べずに、これまでどおり戻す。
#[test]
fn an_old_record_without_a_container_is_still_put_back() {
    let items = samples();
    let pc = pc();
    pc.borrow_mut()
        .values
        .insert("win.power.sleep".into(), ReadResult::Value(json!(0)));
    in_plan(&pc, "win.power.sleep", "plan-b");
    let mut store = record(&pc);
    store.text = concat!(
        r#"{"type":"session","session":"s1","time":"2026-12-04T16:00:00+09:00","version":"0.4.2","action":"change"}"#,
        "\n",
        r#"{"type":"before","session":"s1","item":"win.power.sleep","device":null,"before":1800,"after":0,"reverts":null}"#,
        "\n",
        r#"{"type":"result","session":"s1","item":"win.power.sleep","device":null,"result":"changed","now":0,"reason":null}"#,
        "\n",
    )
    .to_string();
    let plan = revert_plan(&items, &pc, &store, RevertTarget::Session("s1".into())).unwrap();
    assert_eq!(plan.steps[0].container, None);
    assert_eq!(plan.steps[0].state, RevertState::Ready);
    let report = execute_revert(
        &plan,
        &session("r1"),
        &mut PcReader(pc.clone()),
        &mut PcWriter(pc.clone()),
        &mut store,
    );
    assert_eq!(report.items[0].outcome, Outcome::Changed);
    assert_eq!(value_of(&pc, "win.power.sleep"), json!(1800));
    // 戻したときの記録には、書いた入れ物が入る
    let history = History::parse(&store.text).unwrap();
    assert_eq!(
        history.session("r1").unwrap().changes[0].container.as_deref(),
        Some("plan-b")
    );
}
