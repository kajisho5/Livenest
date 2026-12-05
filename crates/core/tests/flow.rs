//! 変える流れと、元に戻す流れのテスト（イシュー #11）。
//!
//! 作り物の PC・書く口・記録・権限つきの部分はこのテストの中にだけ置く。製品には入れない。
//! 作り物の権限つきの部分は、本物と同じ検査と実行（`helper::run_plan`）を通す。

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use livenest_core::compare::{check, ReadResult, Reader, Reading, Role, Unread};
use livenest_core::flow::{
    change, chosen_for_use, merged, plan_change, put_back, read_history, Chosen, Container, Elevator,
    Failure, Fate, HelperLaunch, Place, Skip, Tools, ERROR_CANCELLED,
};
use livenest_core::helper::{parse_plan, run_plan, sha256_hex, HelperExit, HelperPlan};
use livenest_core::items::{Item, ItemSet, OsVersion};
use livenest_core::plan::{Session, WritePermit, Writer};
use livenest_core::record::{Action, RecordStore};
use serde_json::{json, Value};

const WINDOWS: OsVersion = OsVersion::Windows { build: 26100 };
const SLEEP: &str = "win.power.sleep-never-ac";
const DISPLAY: &str = "win.power.display-never-off-ac";
const FAST: &str = "win.power.fast-startup-off";
const SAVER: &str = "win.screen.screen-saver-off";
const PLAN: &str = "win.power.plan-high-performance";
const BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
const HIGH: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
/// 有効な電源プランの中にある値（電源の項目）
const IN_PLAN: [&str; 4] = [
    SLEEP,
    DISPLAY,
    "win.power.disk-never-off-ac",
    "win.power.usb-selective-suspend",
];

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
    // read_dir の順は場所によって違う。テストの結果が順に依らないよう、名前の順にそろえる
    files.sort();
    ItemSet::load(files.iter().map(|(n, t)| (n.as_str(), t.as_str()))).unwrap()
}

// ---- 作り物の PC ----

#[derive(Default)]
struct Pc {
    values: BTreeMap<String, Value>,
    /// 権限なしでは Windows が断る項目
    admin_only: Vec<String>,
    writes: Vec<String>,
    /// 本物と同じく、電源の項目の値を電源プランごとに持つ（`values` の名前は「プラン/項目」）
    per_plan: bool,
}

impl Pc {
    /// 値の置き場所の名前。電源プランごとに持つときは、いま有効なプランの中
    fn key(&self, id: &str) -> String {
        if self.per_plan && IN_PLAN.contains(&id) {
            let plan = self.values[PLAN].as_str().unwrap().to_string();
            format!("{plan}/{id}")
        } else {
            id.to_string()
        }
    }
}

type SharedPc = Rc<RefCell<Pc>>;

struct PcReader(SharedPc);

impl Reader for PcReader {
    fn read(&mut self, item: &Item) -> Reading {
        let pc = self.0.borrow();
        Reading::Single(match pc.values.get(&pc.key(&item.id)) {
            Some(v) => ReadResult::Value(v.clone()),
            None => ReadResult::Failed(Unread::NoValue),
        })
    }

    /// 本物と同じく、電源プランの中の項目では、いま有効なプランが入れ物
    fn container(&mut self, item: &Item) -> Result<Option<String>, Unread> {
        let pc = self.0.borrow();
        if pc.per_plan && IN_PLAN.contains(&item.id.as_str()) {
            Ok(Some(pc.values[PLAN].as_str().unwrap().to_string()))
        } else {
            Ok(None)
        }
    }

    fn container_name(&mut self, _item: &Item, container: &str) -> Option<String> {
        match container {
            BALANCED => Some("Balanced".into()),
            HIGH => Some("High performance".into()),
            _ => None,
        }
    }
}

/// 書く口。`elevated` が偽なら、`admin_only` の項目は断る（値は変わらない）。
struct PcWriter {
    pc: SharedPc,
    elevated: bool,
}

impl Writer for PcWriter {
    fn write(&mut self, permit: &WritePermit<'_>) -> Result<(), String> {
        let mut pc = self.pc.borrow_mut();
        let id = permit.item().id.clone();
        if !self.elevated && pc.admin_only.contains(&id) {
            return Err("Access is denied (error 5)".into());
        }
        pc.writes.push(format!(
            "{}{id} = {}",
            if self.elevated { "admin: " } else { "" },
            permit.value()
        ));
        // 本物と同じく、電源プランの中の項目は、許可にある入れ物（記録に書いたプラン）に書く
        let key = match permit.container() {
            Some(plan) => format!("{plan}/{id}"),
            None if pc.per_plan && IN_PLAN.contains(&id.as_str()) => {
                return Err("no power plan in the permit".into())
            }
            None => pc.key(&id),
        };
        pc.values.insert(key, permit.value().clone());
        Ok(())
    }
}

#[derive(Clone, Default)]
struct Memory(Rc<RefCell<String>>);

impl RecordStore for Memory {
    fn read_all(&mut self) -> Result<String, String> {
        Ok(self.0.borrow().clone())
    }
    fn append(&mut self, line: &str) -> Result<(), String> {
        let mut text = self.0.borrow_mut();
        text.push_str(line);
        text.push('\n');
        Ok(())
    }
}

/// 権限の確認でどう答えるか。
#[derive(Clone, Copy)]
enum Answer {
    Yes,
    No,
    /// 権限つきの部分が、この終了コードで終わる（何もしない）
    Exit(u32),
    /// 終わらない（何もしない）
    Hang,
}

/// 作り物の権限つきの部分。本物と同じく、計画ファイルの中身を指紋で確かめ、検査して行う。
struct FakeHelper {
    items: ItemSet,
    pc: SharedPc,
    machine: Memory,
    answers: Vec<Answer>,
    launched: Vec<HelperPlan>,
    /// 権限の確認が出ているあいだに、ほかの人が変える値（起動したときに書く）
    moved_during_prompt: Vec<(String, Value)>,
    /// アプリと同じ時計（1 秒ずつ進める）
    clock: Rc<std::cell::Cell<u32>>,
}

impl Elevator for FakeHelper {
    fn run(&mut self, plan: &HelperPlan) -> HelperLaunch {
        self.launched.push(plan.clone());
        let answer = if self.answers.is_empty() {
            Answer::Yes
        } else {
            self.answers.remove(0)
        };
        match answer {
            Answer::No => HelperLaunch::NotStarted {
                error: ERROR_CANCELLED,
            },
            Answer::Exit(code) => HelperLaunch::Exited { code },
            Answer::Hang => HelperLaunch::StillRunning,
            Answer::Yes => {
                for (id, value) in self.moved_during_prompt.drain(..) {
                    let mut pc = self.pc.borrow_mut();
                    let key = pc.key(&id);
                    pc.values.insert(key, value);
                }
                let bytes = serde_json::to_vec(plan).unwrap();
                let plan = parse_plan(&bytes, &sha256_hex(&bytes)).unwrap();
                let mut reader = PcReader(self.pc.clone());
                let mut writer = PcWriter {
                    pc: self.pc.clone(),
                    elevated: true,
                };
                let mut store = self.machine.clone();
                // 本物の権限つきの部分は自分の時計で日時を書く。ここでは起動するたびに進める
                self.clock.set(self.clock.get() + 1);
                let time = format!("2026-12-04T01:12:{:02}Z", self.clock.get());
                let run = run_plan(
                    &self.items,
                    &WINDOWS,
                    &plan,
                    &time,
                    "0.0.0-test",
                    &mut reader,
                    &mut writer,
                    &mut store,
                );
                let exit = match run {
                    Ok(run) => run.exit,
                    Err(rejected) => rejected.exit(),
                };
                HelperLaunch::Exited {
                    code: exit.code() as u32,
                }
            }
        }
    }
}

struct World {
    items: ItemSet,
    pc: SharedPc,
    user: Memory,
    machine: Memory,
    helper: FakeHelper,
    clock: Rc<std::cell::Cell<u32>>,
}

impl World {
    fn new(answers: &[Answer]) -> World {
        let pc: SharedPc = Rc::default();
        {
            let mut p = pc.borrow_mut();
            p.values.insert(SLEEP.into(), json!(1800));
            p.values.insert(DISPLAY.into(), json!(600));
            p.values.insert(FAST.into(), json!(1));
            p.values.insert(SAVER.into(), json!(true));
        }
        let machine = Memory::default();
        let clock: Rc<std::cell::Cell<u32>> = Rc::default();
        World {
            items: windows_items(),
            pc: pc.clone(),
            user: Memory::default(),
            machine: machine.clone(),
            helper: FakeHelper {
                items: windows_items(),
                pc,
                machine,
                answers: answers.to_vec(),
                launched: Vec::new(),
                moved_during_prompt: Vec::new(),
                clock: clock.clone(),
            },
            clock,
        }
    }

    fn value(&self, id: &str) -> Value {
        let pc = self.pc.borrow();
        pc.values[&pc.key(id)].clone()
    }

    /// 電源プランごとに値を持つ PC にする。「バランス」と「高パフォーマンス」で値が違う
    fn with_power_plans(answers: &[Answer]) -> World {
        let w = World::new(answers);
        {
            let mut pc = w.pc.borrow_mut();
            pc.per_plan = true;
            pc.values.remove(SLEEP);
            pc.values.remove(DISPLAY);
            pc.values.insert(PLAN.into(), json!(BALANCED));
            pc.values.insert(format!("{BALANCED}/{SLEEP}"), json!(1800));
            pc.values.insert(format!("{BALANCED}/{DISPLAY}"), json!(600));
            pc.values.insert(format!("{HIGH}/{SLEEP}"), json!(3600));
            pc.values.insert(format!("{HIGH}/{DISPLAY}"), json!(900));
        }
        w
    }

    fn value_in(&self, plan: &str, id: &str) -> Value {
        self.pc.borrow().values[&format!("{plan}/{id}")].clone()
    }

    /// 確かめの画面を出したときの値で、選ぶ。
    fn chosen(&self, ids: &[&str]) -> Vec<Chosen> {
        ids.iter()
            .map(|id| Chosen {
                item: id.to_string(),
                seen: self.value(id),
            })
            .collect()
    }

    fn change(&mut self, chosen: &[Chosen]) -> livenest_core::flow::RunResult {
        let mut reader = PcReader(self.pc.clone());
        let mut writer = PcWriter {
            pc: self.pc.clone(),
            elevated: false,
        };
        let mut user = self.user.clone();
        let mut machine = self.machine.clone();
        let clock = self.clock.clone();
        let mut session = |kind: &str| {
            clock.set(clock.get() + 1);
            let count = clock.get();
            Session {
                id: format!("{kind}-{count}"),
                time: format!("2026-12-04T01:12:{count:02}Z"),
                version: "0.0.0-test".into(),
            }
        };
        let mut tools = Tools {
            reader: &mut reader,
            writer: &mut writer,
            user: &mut user,
            machine: &mut machine,
            elevator: &mut self.helper,
            session: &mut session,
        };
        change(&self.items, &WINDOWS, chosen, &mut tools)
    }

    /// 戻す前の確かめの画面のはじめのまま（まとまりの項目をすべて選んだまま）戻す。
    fn put_back(
        &mut self,
        place: Place,
        session: &str,
        confirmed: &[Chosen],
    ) -> livenest_core::flow::RunResult {
        let history = match place {
            Place::Machine => read_history(&mut self.machine.clone()),
            Place::User => read_history(&mut self.user.clone()),
        }
        .unwrap();
        let all: Vec<String> = history
            .session(session)
            .map(|s| s.changes.iter().map(|c| c.item.clone()).collect())
            .unwrap_or_default();
        self.put_back_picked(place, session, &all, confirmed)
    }

    /// 戻す項目を選んで戻す。
    fn put_back_picked(
        &mut self,
        place: Place,
        session: &str,
        picked: &[String],
        confirmed: &[Chosen],
    ) -> livenest_core::flow::RunResult {
        let mut reader = PcReader(self.pc.clone());
        let mut writer = PcWriter {
            pc: self.pc.clone(),
            elevated: false,
        };
        let mut user = self.user.clone();
        let mut machine = self.machine.clone();
        let clock = self.clock.clone();
        let mut session_fn = |kind: &str| {
            clock.set(clock.get() + 1);
            let count = clock.get();
            Session {
                id: format!("{kind}-{count}"),
                time: format!("2026-12-04T01:12:{count:02}Z"),
                version: "0.0.0-test".into(),
            }
        };
        let mut tools = Tools {
            reader: &mut reader,
            writer: &mut writer,
            user: &mut user,
            machine: &mut machine,
            elevator: &mut self.helper,
            session: &mut session_fn,
        };
        put_back(&self.items, place, session, picked, confirmed, &mut tools)
    }
}

fn fate<'a>(result: &'a livenest_core::flow::RunResult, id: &str) -> &'a Fate {
    &result.items.iter().find(|r| r.item == id).unwrap().fate
}

/// 確かめの画面の計画：選んだ項目だけが入り、いまの値・変えたあとの値・副作用・管理者の権限が分かる。
#[test]
fn the_confirm_plan_has_only_the_chosen_items() {
    let w = World::new(&[]);
    let mut reader = PcReader(w.pc.clone());
    let plan = plan_change(&w.items, &WINDOWS, &[SLEEP.into(), FAST.into()], &mut reader);
    let ids: Vec<&str> = plan.changes.iter().map(|c| c.item.id.as_str()).collect();
    assert_eq!(ids, [SLEEP, FAST]);
    assert_eq!(plan.changes[0].now, json!(1800));
    assert_eq!(plan.changes[0].after, json!(0));
    assert!(!plan.changes[0].risk().ja.is_empty());
    assert!(!plan.changes[0].needs_admin());
    assert!(plan.changes[1].needs_admin());
}

/// 権限が要る項目を先に変え、ほかはアプリが変える。選ばれていない項目は変えない。
#[test]
fn the_admin_item_goes_first_and_the_rest_is_changed_by_the_app() {
    let mut w = World::new(&[Answer::Yes]);
    let chosen = w.chosen(&[SLEEP, FAST, SAVER]);
    let result = w.change(&chosen);
    assert_eq!(result.stopped, None);
    for id in [SLEEP, FAST, SAVER] {
        assert_eq!(fate(&result, id), &Fate::Done, "{id}");
    }
    assert_eq!(w.value(FAST), json!(0));
    assert_eq!(w.value(SLEEP), json!(0));
    assert_eq!(w.value(SAVER), json!(false));
    assert_eq!(w.value(DISPLAY), json!(600), "not chosen, not changed");
    // 権限つきの部分は1回、高速スタートアップだけ
    assert_eq!(w.helper.launched.len(), 1);
    let writes = w.pc.borrow().writes.clone();
    assert_eq!(writes[0], format!("admin: {FAST} = 0"), "{writes:?}");
    // 記録は、権限つきの部分の分は PC 全体に、アプリの分は利用者ごとに
    let machine = read_history(&mut w.machine.clone()).unwrap();
    let user = read_history(&mut w.user.clone()).unwrap();
    assert_eq!(machine.sessions()[0].changes[0].item, FAST);
    let in_user: Vec<&str> = user.sessions()[0]
        .changes
        .iter()
        .map(|c| c.item.as_str())
        .collect();
    assert_eq!(in_user, [SLEEP, SAVER]);
}

/// 権限の確認で「いいえ」：権限が要る項目も、要らない項目も、何も変えずに止める。
#[test]
fn when_permission_is_not_given_nothing_is_changed() {
    let mut w = World::new(&[Answer::No]);
    let chosen = w.chosen(&[SLEEP, FAST, SAVER]);
    let result = w.change(&chosen);
    assert_eq!(
        result.stopped,
        Some(Failure::PermissionNotGiven {
            error: ERROR_CANCELLED
        })
    );
    for id in [SLEEP, FAST, SAVER] {
        assert_eq!(
            fate(&result, id),
            &Fate::Failed(Failure::PermissionNotGiven {
                error: ERROR_CANCELLED
            })
        );
    }
    assert!(w.pc.borrow().writes.is_empty());
    assert_eq!(w.user.0.borrow().as_str(), "");
    assert_eq!(w.machine.0.borrow().as_str(), "");
    assert_eq!(w.value(SLEEP), json!(1800));
}

/// 権限つきの部分が計画を拒んだとき（記録の入れ物が違う、など）も、何も変えずに止める。
#[test]
fn when_the_helper_refuses_nothing_is_changed() {
    let mut w = World::new(&[Answer::Exit(HelperExit::RecordFolderUnsafe.code() as u32)]);
    let chosen = w.chosen(&[SLEEP, FAST]);
    let result = w.change(&chosen);
    assert_eq!(
        result.stopped,
        Some(Failure::HelperRefused(HelperExit::RecordFolderUnsafe))
    );
    assert!(w.pc.borrow().writes.is_empty());
}

/// Windows が権限なしの変更を断った PC 全体の項目は、権限つきの部分で変え直す。
#[test]
fn a_change_refused_without_rights_is_retried_with_the_helper() {
    let mut w = World::new(&[Answer::Yes]);
    w.pc.borrow_mut().admin_only.push(SLEEP.into());
    let chosen = w.chosen(&[SLEEP, SAVER]);
    let result = w.change(&chosen);
    assert_eq!(fate(&result, SLEEP), &Fate::Done);
    assert_eq!(fate(&result, SAVER), &Fate::Done);
    assert_eq!(w.value(SLEEP), json!(0));
    assert_eq!(w.helper.launched.len(), 1);
    // 利用者ごとの記録には「変わらなかった」、PC 全体の記録には「変えた」が残る
    let user = read_history(&mut w.user.clone()).unwrap();
    let sleep = user.sessions()[0].changes.iter().find(|c| c.item == SLEEP).unwrap();
    assert_eq!(
        sleep.result.as_ref().unwrap().kind,
        livenest_core::record::ResultKind::NotChanged
    );
    let machine = read_history(&mut w.machine.clone()).unwrap();
    assert_eq!(machine.sessions()[0].changes[0].item, SLEEP);
}

/// 変え直すときに「いいえ」：その項目だけが変えられなかった。ほかは変わっている（一部が失敗）。
#[test]
fn a_retry_without_permission_fails_only_that_item() {
    let mut w = World::new(&[Answer::No]);
    w.pc.borrow_mut().admin_only.push(SLEEP.into());
    let chosen = w.chosen(&[SLEEP, SAVER]);
    let result = w.change(&chosen);
    assert_eq!(result.stopped, None);
    assert_eq!(fate(&result, SAVER), &Fate::Done);
    assert_eq!(
        fate(&result, SLEEP),
        &Fate::Failed(Failure::PermissionNotGiven {
            error: ERROR_CANCELLED
        })
    );
    assert_eq!(w.value(SLEEP), json!(1800));
    let now = &result.items.iter().find(|r| r.item == SLEEP).unwrap().now;
    assert_eq!(now, &Some(json!(1800)));
}

/// 確かめの画面を出したあとで値が変わっていたら、その項目は変えない。
#[test]
fn a_value_that_moved_after_the_confirm_screen_is_not_changed() {
    let mut w = World::new(&[]);
    let chosen = w.chosen(&[SLEEP, SAVER]);
    w.pc.borrow_mut().values.insert(SLEEP.into(), json!(3600));
    let result = w.change(&chosen);
    assert_eq!(
        fate(&result, SLEEP),
        &Fate::Failed(Failure::MovedSinceShown { now: json!(3600) })
    );
    assert_eq!(w.value(SLEEP), json!(3600));
    assert_eq!(fate(&result, SAVER), &Fate::Done);
}

/// 権限つきの部分が終わらず、記録に結果もないときは「分からない」。変えたとは言わない。
#[test]
fn a_helper_that_does_not_finish_is_unknown() {
    let mut w = World::new(&[Answer::Hang]);
    let chosen = w.chosen(&[FAST]);
    let result = w.change(&chosen);
    assert!(matches!(fate(&result, FAST), Fate::Unknown(_)));
}

/// すでに配信向けの値の項目は、何も書かずに「もともとそうだった」。
#[test]
fn an_item_already_set_is_not_written() {
    let mut w = World::new(&[]);
    w.pc.borrow_mut().values.insert(SLEEP.into(), json!(0));
    let result = w.change(&[Chosen {
        item: SLEEP.into(),
        seen: json!(1800),
    }]);
    assert_eq!(fate(&result, SLEEP), &Fate::AlreadyThere);
    assert!(w.pc.borrow().writes.is_empty());
}

/// 2か所の記録を合わせて新しい順に並べ、戻せるかが分かる。戻したあとは戻せない。
#[test]
fn the_two_records_are_shown_together_newest_first() {
    let mut w = World::new(&[Answer::Yes, Answer::Yes]);
    let chosen = w.chosen(&[SLEEP, FAST]);
    w.change(&chosen);
    let machine = read_history(&mut w.machine.clone()).unwrap();
    let user = read_history(&mut w.user.clone()).unwrap();
    let list = merged(Some(&machine), Some(&user));
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].place, Place::User, "written after the helper ran");
    assert!(list.iter().all(|e| e.can_put_back));

    // PC 全体の分を戻す（権限つきの部分で）
    let fast_session = list[1].session.id.clone();
    let result = w.put_back(Place::Machine, &fast_session, &[]);
    assert_eq!(fate(&result, FAST), &Fate::Done);
    assert_eq!(w.value(FAST), json!(1));
    let machine = read_history(&mut w.machine.clone()).unwrap();
    let list = merged(Some(&machine), Some(&user));
    let back = list
        .iter()
        .find(|e| e.session.id == fast_session)
        .unwrap();
    assert!(!back.can_put_back);
    assert_eq!(list[0].session.action, Action::Revert);
}

/// 食い違い：選ばなければ戻さない。見た値のままなら戻す。見たあとでまた変わっていたら戻さない。
#[test]
fn a_conflict_is_put_back_only_when_the_user_chose_it() {
    let mut w = World::new(&[]);
    let chosen = w.chosen(&[SLEEP, SAVER]);
    w.change(&chosen);
    let session = read_history(&mut w.user.clone()).unwrap().sessions()[0].id.clone();
    // 誰かが手で変えた
    w.pc.borrow_mut().values.insert(SLEEP.into(), json!(3600));

    let kept = w.put_back(Place::User, &session, &[]);
    assert_eq!(fate(&kept, SLEEP), &Fate::Skipped(Skip::ConflictKept));
    assert_eq!(fate(&kept, SAVER), &Fate::Done);
    assert_eq!(w.value(SLEEP), json!(3600));

    let moved = w.put_back(
        Place::User,
        &session,
        &[Chosen {
            item: SLEEP.into(),
            seen: json!(60),
        }],
    );
    assert_eq!(fate(&moved, SLEEP), &Fate::Failed(Failure::ConflictMoved));
    assert_eq!(w.value(SLEEP), json!(3600));

    let done = w.put_back(
        Place::User,
        &session,
        &[Chosen {
            item: SLEEP.into(),
            seen: json!(3600),
        }],
    );
    assert_eq!(fate(&done, SLEEP), &Fate::Done);
    assert_eq!(w.value(SLEEP), json!(1800));
    assert_eq!(fate(&done, SAVER), &Fate::Skipped(Skip::AlreadyReverted));
}

/// 1項目ずつ戻す（設計書 6.4）：選ばなかった項目は戻さず、記録にも書かない。あとで残りを戻せる。
#[test]
fn only_the_picked_items_are_put_back() {
    let mut w = World::new(&[]);
    let chosen = w.chosen(&[SLEEP, SAVER]);
    w.change(&chosen);
    let session = read_history(&mut w.user.clone()).unwrap().sessions()[0].id.clone();
    let sleep_after = w.value(SLEEP);
    let saver_after = w.value(SAVER);

    let result = w.put_back_picked(Place::User, &session, &[SAVER.to_string()], &[]);
    assert_eq!(fate(&result, SAVER), &Fate::Done);
    assert_eq!(fate(&result, SLEEP), &Fate::Skipped(Skip::NotChosen));
    assert_eq!(w.value(SLEEP), sleep_after, "not picked, so not written");
    assert_ne!(w.value(SAVER), saver_after);
    let history = read_history(&mut w.user.clone()).unwrap();
    let revert = history.sessions().iter().find(|s| s.action == Action::Revert).unwrap();
    let ids: Vec<&str> = revert.changes.iter().map(|c| c.item.as_str()).collect();
    assert_eq!(ids, [SAVER], "only the picked item is in the record");
    let list = merged(None, Some(&history));
    let first = list.iter().find(|e| e.session.id == session).unwrap();
    assert!(first.can_put_back, "the rest can still be put back");

    // 残りを戻す
    let rest = w.put_back_picked(Place::User, &session, &[SLEEP.to_string()], &[]);
    assert_eq!(fate(&rest, SLEEP), &Fate::Done);
    assert_eq!(fate(&rest, SAVER), &Fate::Skipped(Skip::AlreadyReverted));
    assert_eq!(w.value(SLEEP), json!(1800));
}

/// PC 全体の分を1項目だけ戻す：権限つきの部分に渡す計画にも、選んだ項目しか入らない。
#[test]
fn the_helper_gets_only_the_picked_items() {
    let mut w = World::new(&[Answer::Yes, Answer::Yes]);
    let chosen = w.chosen(&[FAST, SLEEP]);
    w.change(&chosen);
    let session = read_history(&mut w.machine.clone()).unwrap().sessions()[0].id.clone();
    let result = w.put_back_picked(Place::Machine, &session, &[], &[]);
    assert_eq!(fate(&result, FAST), &Fate::Skipped(Skip::NotChosen));
    assert_eq!(w.value(FAST), json!(0), "nothing picked, nothing written");
    assert!(result.stopped.is_none());
}

/// PC 全体の分を戻すときに「いいえ」：何も戻さない。
#[test]
fn putting_back_without_permission_changes_nothing() {
    let mut w = World::new(&[Answer::Yes, Answer::No]);
    let chosen = w.chosen(&[FAST]);
    w.change(&chosen);
    let session = read_history(&mut w.machine.clone()).unwrap().sessions()[0].id.clone();
    let writes = w.pc.borrow().writes.len();
    let result = w.put_back(Place::Machine, &session, &[]);
    assert!(matches!(
        result.stopped,
        Some(Failure::PermissionNotGiven { .. })
    ));
    assert_eq!(w.pc.borrow().writes.len(), writes);
    assert_eq!(w.value(FAST), json!(0));
}

// ---- 用途の組（イシュー #12） ----

const ROLES: [Role; 3] = [Role::Streamer, Role::VideoPlayout, Role::AudioPlayout];

/// 組を選んでも、値は何も変わらない。読むだけで、書く口も権限つきの部分も記録も使わない。
#[test]
fn choosing_a_use_changes_nothing() {
    let w = World::new(&[]);
    let before = w.pc.borrow().values.clone();
    for role in ROLES {
        let mut reader = PcReader(w.pc.clone());
        let checked = check(&w.items, &WINDOWS, None, &mut reader);
        let picked = chosen_for_use(&checked, role);
        assert!(
            !picked.is_empty(),
            "{role:?} picks the items that should change"
        );
    }
    assert_eq!(w.pc.borrow().values, before);
    assert!(w.pc.borrow().writes.is_empty());
    assert!(w.helper.launched.is_empty());
    let mut user = w.user.clone();
    let mut machine = w.machine.clone();
    assert_eq!(user.read_all().unwrap(), "");
    assert_eq!(machine.read_all().unwrap(), "");
}

/// 組で入れるのは、その組の値があり、変えたほうがよいと読めて、選べば計画に入る項目だけ。
/// 設定済み・分からない・手で行う項目は入れない。
#[test]
fn a_use_picks_only_items_that_can_be_changed() {
    let w = World::new(&[]);
    w.pc.borrow_mut().values.insert(SAVER.into(), json!(false));
    let mut reader = PcReader(w.pc.clone());
    let checked = check(&w.items, &WINDOWS, None, &mut reader);
    for role in ROLES {
        let mut picked = chosen_for_use(&checked, role);
        picked.sort();
        assert_eq!(picked, [DISPLAY, FAST, SLEEP], "{role:?}");
    }
}

/// 組の値が入っている自動の項目では、組の値は定義の配信向けの値と同じ。
/// 変える流れと権限つきの部分は、定義の配信向けの値だけを書くため（設計書 5.4）。
#[test]
fn use_values_of_automatic_items_equal_the_wanted_value() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../items");
    let mut files = Vec::new();
    for os in ["windows", "macos"] {
        for entry in fs::read_dir(root.join(os)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "json") {
                let name = format!("{os}/{}", path.file_name().unwrap().to_string_lossy());
                files.push((name, fs::read_to_string(&path).unwrap()));
            }
        }
    }
    let set = ItemSet::load(files.iter().map(|(n, t)| (n.as_str(), t.as_str()))).unwrap();
    for item in set.items().iter().filter(|i| !i.is_manual()) {
        let p = &item.want.profiles;
        for value in [&p.streamer, &p.video_playout, &p.audio_playout] {
            assert!(
                value.is_null() || *value == item.want.value,
                "{}: a use value differs from the wanted value",
                item.id
            );
        }
    }
}

// ---- 電源プランと、ほかの電源の項目（バグの直し。電源の項目は、有効なプランの中の値を変える） ----

/// プランとほかの電源の項目を一緒に選ぶ：プランを先に変え、ほかの項目は新しいプランの中で変える。
/// 確かめの画面の値は前のプランの値なので、「確かめたあとで変わった」にはしない。
#[test]
fn power_items_chosen_with_the_plan_are_changed_in_the_new_plan() {
    let mut w = World::with_power_plans(&[]);
    let chosen = w.chosen(&[DISPLAY, PLAN]);
    assert_eq!(chosen[0].seen, json!(600), "the confirm screen shows the Balanced value");
    let result = w.change(&chosen);
    assert_eq!(fate(&result, PLAN), &Fate::Done);
    assert_eq!(fate(&result, DISPLAY), &Fate::Done);
    assert_eq!(w.value(PLAN), json!(HIGH));
    assert_eq!(w.value_in(HIGH, DISPLAY), json!(0));
    assert_eq!(w.value_in(BALANCED, DISPLAY), json!(600), "the old plan is not touched");
    // 記録の前の値は、新しいプランの中の値
    let user = read_history(&mut w.user.clone()).unwrap();
    let display = user
        .sessions()
        .iter()
        .flat_map(|s| s.changes.iter())
        .find(|c| c.item == DISPLAY)
        .unwrap();
    assert_eq!(display.before, json!(900));
}

/// プランの変更が権限なしで断られたら、権限つきの部分でプランを変えてから、ほかの電源の項目を変える。
#[test]
fn a_refused_plan_is_switched_with_the_helper_before_the_other_power_items() {
    let mut w = World::with_power_plans(&[Answer::Yes]);
    w.pc.borrow_mut().admin_only.push(PLAN.into());
    let chosen = w.chosen(&[PLAN, DISPLAY]);
    let result = w.change(&chosen);
    assert_eq!(fate(&result, PLAN), &Fate::Done);
    assert_eq!(fate(&result, DISPLAY), &Fate::Done);
    assert_eq!(w.value(PLAN), json!(HIGH));
    assert_eq!(w.value_in(HIGH, DISPLAY), json!(0));
    assert_eq!(w.value_in(BALANCED, DISPLAY), json!(600), "nothing written into the old plan");
}

/// プランを変えられなかったら、ほかの電源の項目は、確かめの画面で見たいまのプランの中で変える。
#[test]
fn when_the_plan_cannot_be_switched_the_other_power_items_stay_in_the_current_plan() {
    let mut w = World::with_power_plans(&[Answer::No]);
    w.pc.borrow_mut().admin_only.push(PLAN.into());
    let chosen = w.chosen(&[PLAN, DISPLAY]);
    let result = w.change(&chosen);
    assert!(matches!(fate(&result, PLAN), Fate::Failed(_)));
    assert_eq!(fate(&result, DISPLAY), &Fate::Done);
    assert_eq!(w.value(PLAN), json!(BALANCED));
    assert_eq!(w.value_in(BALANCED, DISPLAY), json!(0));
    assert_eq!(w.value_in(HIGH, DISPLAY), json!(900));
}

// ---- 電源プランの中の項目を戻す（イシュー #50。変えたときと別のプランには書かない） ----

/// 利用者ごとの記録で、その項目を変えたまとまりの名前。
fn user_session_with(w: &World, id: &str) -> String {
    let user = read_history(&mut w.user.clone()).unwrap();
    user.sessions()
        .iter()
        .find(|s| s.changes.iter().any(|c| c.item == id))
        .unwrap()
        .id
        .clone()
}

/// 変えるとき、電源プランの中の項目には、書いたプランを記録に書く。ほかの項目には書かない。
#[test]
fn the_record_says_which_power_plan_was_changed() {
    let mut w = World::with_power_plans(&[]);
    let chosen = w.chosen(&[SLEEP, SAVER]);
    let result = w.change(&chosen);
    assert_eq!(fate(&result, SLEEP), &Fate::Done);
    let user = read_history(&mut w.user.clone()).unwrap();
    let changes: Vec<_> = user.sessions().iter().flat_map(|s| s.changes.iter()).collect();
    let sleep = changes.iter().find(|c| c.item == SLEEP).unwrap();
    assert_eq!(sleep.container.as_deref(), Some(BALANCED));
    let saver = changes.iter().find(|c| c.item == SAVER).unwrap();
    assert_eq!(saver.container, None);
    let text = w.user.0.borrow().clone();
    assert!(text.contains(&format!("\"container\":\"{BALANCED}\"")));
    assert_eq!(text.matches("\"container\"").count(), 1, "only the item inside a power plan");
}

/// 変えたあとで別の電源プランに切り替えていたら、戻さない。どちらのプランにも書かない。
/// 記録のプランに切り替えてから戻すと、記録のプランに戻る。
#[test]
fn a_power_item_is_not_put_back_into_another_power_plan() {
    let mut w = World::with_power_plans(&[]);
    let chosen = w.chosen(&[SLEEP]);
    w.change(&chosen);
    assert_eq!(w.value_in(BALANCED, SLEEP), json!(0));
    let session = user_session_with(&w, SLEEP);

    // 利用者が「高パフォーマンス」に切り替えた
    w.pc.borrow_mut().values.insert(PLAN.into(), json!(HIGH));
    let writes = w.pc.borrow().writes.len();
    let result = w.put_back(Place::User, &session, &[]);
    assert_eq!(
        fate(&result, SLEEP),
        &Fate::Failed(Failure::OtherContainer {
            recorded: Container {
                id: BALANCED.into(),
                name: Some("Balanced".into()),
            },
            now: Some(Container {
                id: HIGH.into(),
                name: Some("High performance".into()),
            }),
        })
    );
    assert_eq!(w.pc.borrow().writes.len(), writes, "nothing written");
    assert_eq!(w.value_in(HIGH, SLEEP), json!(3600), "the other plan is not touched");
    assert_eq!(w.value_in(BALANCED, SLEEP), json!(0));
    assert_eq!(w.value(PLAN), json!(HIGH), "Livenest does not switch the plan");

    // 記録のプランに戻してから戻す
    w.pc.borrow_mut().values.insert(PLAN.into(), json!(BALANCED));
    let result = w.put_back(Place::User, &session, &[]);
    assert_eq!(fate(&result, SLEEP), &Fate::Done);
    assert_eq!(w.value_in(BALANCED, SLEEP), json!(1800));
    assert_eq!(w.value_in(HIGH, SLEEP), json!(3600));
}

/// プランと一緒に変えた項目は、新しいプランのまま戻せる。先にプランを戻すと、別のプランになるので戻さない。
#[test]
fn power_items_changed_with_the_plan_go_back_only_while_that_plan_is_active() {
    let mut w = World::with_power_plans(&[]);
    let chosen = w.chosen(&[DISPLAY, PLAN]);
    w.change(&chosen);
    let display_session = user_session_with(&w, DISPLAY);
    let plan_session = user_session_with(&w, PLAN);

    // プランを先に戻すと、表示の項目を変えたプラン（高パフォーマンス）は有効でなくなる
    let result = w.put_back(Place::User, &plan_session, &[]);
    assert_eq!(fate(&result, PLAN), &Fate::Done);
    assert_eq!(w.value(PLAN), json!(BALANCED));
    let result = w.put_back(Place::User, &display_session, &[]);
    assert!(matches!(
        fate(&result, DISPLAY),
        Fate::Failed(Failure::OtherContainer { .. })
    ));
    assert_eq!(w.value_in(BALANCED, DISPLAY), json!(600), "the Balanced plan is not touched");
    assert_eq!(w.value_in(HIGH, DISPLAY), json!(0));

    // 高パフォーマンスに切り替えてから戻すと、そのプランの中で戻る
    w.pc.borrow_mut().values.insert(PLAN.into(), json!(HIGH));
    let result = w.put_back(Place::User, &display_session, &[]);
    assert_eq!(fate(&result, DISPLAY), &Fate::Done);
    assert_eq!(w.value_in(HIGH, DISPLAY), json!(900));
    assert_eq!(w.value_in(BALANCED, DISPLAY), json!(600));
}

/// 権限の確認が出ているあいだに値が変わったら、権限つきの部分はその項目を変えない。
#[test]
fn the_helper_does_not_change_a_value_that_moved_during_the_permission_prompt() {
    let mut w = World::new(&[Answer::Yes]);
    w.helper.moved_during_prompt.push((FAST.into(), json!(2)));
    let chosen = w.chosen(&[FAST]);
    let result = w.change(&chosen);
    assert_eq!(
        fate(&result, FAST),
        &Fate::Failed(Failure::MovedSinceShown { now: json!(2) })
    );
    assert_eq!(w.value(FAST), json!(2));
}

/// 権限つきの部分で戻すとき、権限の確認のあいだに前の値に戻っていたら「もともとそうだった」。
#[test]
fn putting_back_a_value_that_is_already_back_is_already_there() {
    let mut w = World::new(&[Answer::Yes, Answer::Yes]);
    let chosen = w.chosen(&[FAST]);
    assert_eq!(fate(&w.change(&chosen), FAST), &Fate::Done);
    let machine = read_history(&mut w.machine.clone()).unwrap();
    let session = machine.sessions()[0].id.clone();
    w.helper.moved_during_prompt.push((FAST.into(), json!(1)));
    let result = w.put_back(Place::Machine, &session, &[]);
    assert_eq!(fate(&result, FAST), &Fate::AlreadyThere);
    assert_eq!(w.value(FAST), json!(1));
}

// ---- Livenest が変えたあとで戻った項目（設計書 6.1） ----

fn drifts(w: &World) -> Vec<livenest_core::drift::Drift> {
    let mut reader = PcReader(w.pc.clone());
    let checked = check(&w.items, &WINDOWS, None, &mut reader);
    let user = read_history(&mut w.user.clone()).unwrap();
    let machine = read_history(&mut w.machine.clone()).unwrap();
    livenest_core::drift::drifted(
        &checked,
        &[(Place::Machine, &machine), (Place::User, &user)],
        &mut reader,
    )
}

/// 変えたあとで値が配信向けでなくなった項目だけを出す。変えた値のままの項目、選ばれていない項目は出さない。
#[test]
fn an_item_that_went_back_after_livenest_changed_it_is_found() {
    let mut w = World::new(&[Answer::Yes]);
    let chosen = w.chosen(&[SLEEP, SAVER, FAST]);
    w.change(&chosen);
    assert!(drifts(&w).is_empty(), "nothing has moved yet");

    // 何か（Windows の更新、手で変えた、など）が値を戻した
    w.pc.borrow_mut().values.insert(SLEEP.into(), json!(1800));
    w.pc.borrow_mut().values.insert(FAST.into(), json!(1));
    let found = drifts(&w);
    let ids: Vec<&str> = found.iter().map(|d| d.item.as_str()).collect();
    assert_eq!(ids, [FAST, SLEEP], "in the order of the checked list (file names)");
    let sleep = found.iter().find(|d| d.item == SLEEP).unwrap();
    assert_eq!(sleep.place, Place::User);
    assert_eq!(sleep.after, json!(0));
    assert_eq!(sleep.now, json!(1800));
    let fast = found.iter().find(|d| d.item == FAST).unwrap();
    assert_eq!(fast.place, Place::Machine, "changed by the part with administrator rights");
    assert_eq!(w.value(DISPLAY), json!(600));
    assert!(!ids.contains(&DISPLAY), "never changed by Livenest");
}

/// 元に戻した項目は、Livenest が戻したので出さない。もう一度変えたら、新しいほうと比べる。
#[test]
fn an_item_put_back_by_livenest_is_not_reported() {
    let mut w = World::new(&[]);
    let chosen = w.chosen(&[SLEEP]);
    w.change(&chosen);
    let first = user_session_with(&w, SLEEP);
    w.put_back(Place::User, &first, &[]);
    assert_eq!(w.value(SLEEP), json!(1800));
    assert!(drifts(&w).is_empty(), "put back by Livenest, not drifted");

    let chosen = w.chosen(&[SLEEP]);
    w.change(&chosen);
    w.pc.borrow_mut().values.insert(SLEEP.into(), json!(900));
    let found = drifts(&w);
    assert_eq!(found.len(), 1);
    assert_ne!(found[0].session, first, "the newer change is compared");
    assert_eq!(found[0].now, json!(900));
}

/// 電源プランの中の項目は、変えたときのプランが有効なときだけ比べる。別のプランの値は比べない。
#[test]
fn a_power_item_is_compared_only_in_the_plan_it_was_changed_in() {
    let mut w = World::with_power_plans(&[]);
    let chosen = w.chosen(&[SLEEP]);
    w.change(&chosen);
    // 別のプラン（高パフォーマンス、スリープ 3600）に切り替えた：変えたあとで戻ったのではない
    w.pc.borrow_mut().values.insert(PLAN.into(), json!(HIGH));
    assert!(drifts(&w).is_empty());
    // 変えたプランに戻すと、そのプランの値が戻っていたことが分かる
    w.pc.borrow_mut().values.insert(PLAN.into(), json!(BALANCED));
    w.pc
        .borrow_mut()
        .values
        .insert(format!("{BALANCED}/{SLEEP}"), json!(1800));
    let found = drifts(&w);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].item, SLEEP);
}
