//! いまの値との比べ方と、状態のテスト（イシュー #6）。
//!
//! 作り物の読む口（`FakeReader`）はこのテストの中にだけ置く。製品には入れない。
//! 自動確認で、製品のソースと組み立てたアプリに `livenest-fake-reader` の字がないことを確かめている。

use std::collections::BTreeMap;

use livenest_core::compare::{
    check, summarize, target, DeviceReading, ReadResult, Reader, Reading, Role, State, Summary,
    Unread,
};
use livenest_core::items::{ItemSet, MacVersion, OsVersion};
use serde_json::{json, Value};

/// 作り物の読む口。項目ごとに決めた結果を返し、読んだ項目を覚える。
struct FakeReader {
    answers: BTreeMap<&'static str, Reading>,
    asked: Vec<String>,
}

impl FakeReader {
    fn new(answers: impl IntoIterator<Item = (&'static str, Reading)>) -> Self {
        FakeReader {
            answers: answers.into_iter().collect(),
            asked: Vec::new(),
        }
    }
}

impl Reader for FakeReader {
    fn read(&mut self, item: &livenest_core::items::Item) -> Reading {
        self.asked.push(item.id.clone());
        self.answers
            .get(item.id.as_str())
            .cloned()
            .unwrap_or_else(|| {
                Reading::Single(ReadResult::Failed(Unread::Error(
                    "livenest-fake-reader has no answer".to_string(),
                )))
            })
    }
}

fn value(v: Value) -> Reading {
    Reading::Single(ReadResult::Value(v))
}

fn device(key: &str, result: ReadResult) -> DeviceReading {
    DeviceReading {
        key: key.to_string(),
        label: format!("Delta Capture 4K ({key})"),
        result,
    }
}

/// 架空の項目を作る。`kind` は読み方、`apply` は変え方。
fn item(id: &str, read: Value, apply: Value, want: Value, profiles: Value) -> Value {
    let mac = id.starts_with("mac.");
    let mut item = json!({
        "id": id,
        "os": if mac {
            json!({ "family": "macos", "min_version": "15", "max_version": "26" })
        } else {
            json!({ "family": "windows", "min_build": 22000, "max_build": null })
        },
        "title": { "en": "Sample", "ja": "見本" },
        "why": { "en": "For the sample.", "ja": "見本のため。" },
        "source": [{
            "url": "https://learn.microsoft.com/sample",
            "checked": "2026-12-04",
            "official": true,
            "says": { "en": "It exists.", "ja": "ある。" }
        }],
        "read": read,
        "want": { "value": want, "profiles": profiles },
        "apply": apply,
        "revert": null,
        "needs": { "admin": { "read": false, "apply": false }, "restart": "none" },
        "risk": { "en": "None.", "ja": "ない。" }
    });
    if item["apply"]["kind"] != "manual" {
        item["revert"] = json!({ "kind": "restore-previous" });
    }
    item
}

fn automatic(id: &str, want: Value) -> Value {
    let profiles = json!({ "streamer": want, "video-playout": want, "audio-playout": want });
    item(
        id,
        json!({ "kind": "power-setting" }),
        json!({ "kind": "power-setting" }),
        want,
        profiles,
    )
}

fn steps_only(id: &str) -> Value {
    let mut item = item(
        id,
        json!({ "kind": "none", "cannot_check": { "en": "No way.", "ja": "方法がない。" } }),
        json!({ "kind": "manual", "steps": { "en": "Open Settings.", "ja": "設定を開く。" } }),
        Value::Null,
        json!({ "streamer": true, "video-playout": null, "audio-playout": true }),
    );
    item["title"] = json!({ "en": "Sample (Livenest cannot check this)", "ja": "見本（Livenest では確かめられない）" });
    item["want"]["text"] = json!({ "en": "On.", "ja": "オン。" });
    item
}

fn per_device(id: &str) -> Value {
    let mut item = item(
        id,
        json!({ "kind": "audio-endpoint-property" }),
        json!({ "kind": "manual", "steps": { "en": "Open Sound.", "ja": "サウンドを開く。" } }),
        json!(1),
        json!({ "streamer": 1, "video-playout": 1, "audio-playout": 1 }),
    );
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

const WINDOWS: OsVersion = OsVersion::Windows { build: 26100 };

fn states(items: &ItemSet, reader: &mut FakeReader) -> Vec<(String, State)> {
    check(items, &WINDOWS, None, reader)
        .into_iter()
        .map(|c| (c.item.id.clone(), c.state))
        .collect()
}

#[test]
fn set_when_the_value_matches() {
    let items = set_of(&[automatic("win.power.sleep", json!(0))]);
    let mut reader = FakeReader::new([("win.power.sleep", value(json!(0)))]);
    assert_eq!(
        states(&items, &mut reader),
        vec![("win.power.sleep".into(), State::Set)]
    );
}

#[test]
fn should_change_when_the_value_differs() {
    let items = set_of(&[automatic("win.power.sleep", json!(0))]);
    let mut reader = FakeReader::new([("win.power.sleep", value(json!(1800)))]);
    let checked = check(&items, &WINDOWS, None, &mut reader);
    assert_eq!(checked[0].state, State::ShouldChange);
    assert_eq!(checked[0].value, Some(json!(1800)));
    assert_eq!(checked[0].target.value, Some(&json!(0)));
}

#[test]
fn unknown_when_the_value_cannot_be_read() {
    let items = set_of(&[
        automatic("win.power.sleep", json!(0)),
        automatic("win.power.display", json!(0)),
    ]);
    let mut reader = FakeReader::new([
        (
            "win.power.sleep",
            Reading::Single(ReadResult::Failed(Unread::NeedsAdmin)),
        ),
        (
            "win.power.display",
            Reading::Single(ReadResult::Failed(Unread::Error("access denied".into()))),
        ),
    ]);
    assert_eq!(
        states(&items, &mut reader),
        vec![
            ("win.power.sleep".into(), State::Unknown(Unread::NeedsAdmin)),
            (
                "win.power.display".into(),
                State::Unknown(Unread::Error("access denied".into()))
            ),
        ]
    );
}

#[test]
fn steps_only_items_are_by_hand_and_are_not_read() {
    let items = set_of(&[steps_only("win.notify.sample")]);
    let mut reader = FakeReader::new([("win.notify.sample", value(json!(true)))]);
    assert_eq!(
        states(&items, &mut reader),
        vec![("win.notify.sample".into(), State::ByHand)]
    );
    assert!(
        reader.asked.is_empty(),
        "a steps-only item must not be read"
    );
}

#[test]
fn a_manual_item_with_a_value_is_compared() {
    // 手で行う項目でも、値を読めるものは読んで比べる（見本 N1 の時刻合わせ、イシュー #12）
    let items = set_of(&[per_device("win.audio.sample")]);
    let mut reader = FakeReader::new([(
        "win.audio.sample",
        Reading::Devices(vec![device("a", ReadResult::Value(json!(1)))]),
    )]);
    assert_eq!(
        states(&items, &mut reader),
        vec![("win.audio.sample".into(), State::Set)]
    );
}

#[test]
fn out_of_range_os_is_unknown_and_not_read() {
    let mut old = automatic("win.power.old", json!(0));
    old["os"]["max_build"] = json!(22631);
    let items = set_of(&[old]);
    let mut reader = FakeReader::new([("win.power.old", value(json!(0)))]);
    assert_eq!(
        states(&items, &mut reader),
        vec![("win.power.old".into(), State::Unknown(Unread::OutOfRange))]
    );
    assert!(reader.asked.is_empty());
}

#[test]
fn an_out_of_range_steps_only_item_is_unknown_not_by_hand() {
    let mut old = steps_only("win.update.old");
    old["os"]["max_build"] = json!(22631);
    let items = set_of(&[old]);
    let mut reader = FakeReader::new([]);
    assert_eq!(
        states(&items, &mut reader),
        vec![("win.update.old".into(), State::Unknown(Unread::OutOfRange))]
    );
    assert!(reader.asked.is_empty());
}

#[test]
fn devices_take_the_worst_state() {
    let items = set_of(&[per_device("win.audio.sample")]);
    let cases = [
        (
            vec![ReadResult::Value(json!(1)), ReadResult::Value(json!(1))],
            State::Set,
        ),
        (
            vec![
                ReadResult::Value(json!(1)),
                ReadResult::Failed(Unread::NeedsAdmin),
            ],
            State::Unknown(Unread::NeedsAdmin),
        ),
        (
            vec![
                ReadResult::Failed(Unread::NeedsAdmin),
                ReadResult::Value(json!(0)),
                ReadResult::Value(json!(1)),
            ],
            State::ShouldChange,
        ),
        (
            vec![ReadResult::NotApplicable, ReadResult::Value(json!(1))],
            State::Set,
        ),
        (vec![ReadResult::NotApplicable], State::NotApplicable),
        // 機材が1つもない
        (vec![], State::NotApplicable),
    ];
    for (results, expected) in cases {
        let devices: Vec<DeviceReading> = results
            .into_iter()
            .enumerate()
            .map(|(i, r)| device(&format!("d{i}"), r))
            .collect();
        let mut reader = FakeReader::new([("win.audio.sample", Reading::Devices(devices.clone()))]);
        let checked = check(&items, &WINDOWS, None, &mut reader);
        assert_eq!(checked[0].state, expected, "devices: {devices:?}");
        assert_eq!(checked[0].devices.len(), devices.len());
    }
}

#[test]
fn a_device_list_that_could_not_be_read_keeps_its_reason() {
    // 権限がなくて機材の一覧を作れなかったときは、1つの「分からない」で返る。理由を書き換えない
    let items = set_of(&[per_device("win.audio.sample")]);
    let mut reader = FakeReader::new([(
        "win.audio.sample",
        Reading::Single(ReadResult::Failed(Unread::NeedsAdmin)),
    )]);
    let checked = check(&items, &WINDOWS, None, &mut reader);
    assert_eq!(checked[0].state, State::Unknown(Unread::NeedsAdmin));
    assert!(checked[0].devices.is_empty());
    assert_eq!(checked[0].value, None);
}

#[test]
fn a_reading_of_the_wrong_shape_is_unknown() {
    let items = set_of(&[
        automatic("win.power.sleep", json!(0)),
        per_device("win.audio.sample"),
    ]);
    let mut reader = FakeReader::new([
        (
            "win.power.sleep",
            Reading::Devices(vec![device("a", ReadResult::Value(json!(0)))]),
        ),
        ("win.audio.sample", value(json!(1))),
    ]);
    for (_, state) in states(&items, &mut reader) {
        assert!(
            matches!(state, State::Unknown(Unread::Error(_))),
            "{state:?}"
        );
    }
}

#[test]
fn the_role_chooses_the_value() {
    let scale = item(
        "win.screen.scale",
        json!({ "kind": "display-scale" }),
        json!({ "kind": "manual", "steps": { "en": "Open Display.", "ja": "ディスプレイを開く。" } }),
        json!(100),
        json!({ "streamer": null, "video-playout": 100, "audio-playout": 125 }),
    );
    let items = set_of(&[scale]);
    let it = &items.items()[0];

    let none = target(it, None);
    assert_eq!((none.value, none.preselected), (Some(&json!(100)), false));
    let video = target(it, Some(Role::VideoPlayout));
    assert_eq!((video.value, video.preselected), (Some(&json!(100)), true));
    let audio = target(it, Some(Role::AudioPlayout));
    assert_eq!((audio.value, audio.preselected), (Some(&json!(125)), true));
    // 組の値が null（最初は選ばない）なら、定義の配信向けの値と比べる
    let streamer = target(it, Some(Role::Streamer));
    assert_eq!(
        (streamer.value, streamer.preselected),
        (Some(&json!(100)), false)
    );

    let reading = || FakeReader::new([("win.screen.scale", value(json!(125)))]);
    let state = |role| {
        check(&items, &WINDOWS, role, &mut reading())[0]
            .state
            .clone()
    };
    assert_eq!(state(Some(Role::AudioPlayout)), State::Set);
    assert_eq!(state(Some(Role::VideoPlayout)), State::ShouldChange);

    // 手順だけの項目は、比べる値を持たず、組で最初から選ぶかだけが決まる
    let items = set_of(&[steps_only("win.notify.sample")]);
    let it = &items.items()[0];
    assert_eq!(target(it, Some(Role::Streamer)).value, None);
    assert!(target(it, Some(Role::Streamer)).preselected);
    assert!(!target(it, Some(Role::VideoPlayout)).preselected);
}

#[test]
fn counts_for_the_top_sentence() {
    // 見本 N1：値を読む 6 項目のうち 3 つが配信向けでない。ほかに手で行う項目が 2 つ
    let mut list = Vec::new();
    let mut answers = Vec::new();
    for (id, read) in [
        ("win.sample.a", json!(0)),
        ("win.sample.b", json!(1)),
        ("win.sample.c", json!(0)),
        ("win.sample.d", json!(1800)),
        ("win.sample.e", json!(1)),
        ("win.sample.f", json!(0)),
    ] {
        list.push(automatic(id, json!(0)));
        answers.push((id, value(read)));
    }
    list.push(steps_only("win.notify.one"));
    list.push(steps_only("win.notify.two"));
    list.push(automatic("win.sample.unknown", json!(0)));
    answers.push((
        "win.sample.unknown",
        Reading::Single(ReadResult::Failed(Unread::NeedsAdmin)),
    ));
    list.push(per_device("win.audio.none"));
    answers.push(("win.audio.none", Reading::Devices(vec![])));
    let items = set_of(&list);
    let checked = check(
        &items,
        &WINDOWS,
        Some(Role::Streamer),
        &mut FakeReader::new(answers),
    );
    assert_eq!(
        summarize(&checked),
        Summary {
            total: 7,
            should_change: 3,
            unknown: 1,
            by_hand: 2,
            not_applicable: 1,
        }
    );
}

#[test]
fn only_items_for_this_os_are_checked() {
    let items = set_of(&[
        automatic("win.power.sleep", json!(0)),
        steps_only("mac.notify.sample"),
    ]);
    let mac = OsVersion::Macos {
        version: MacVersion::parse("15.6").unwrap(),
    };
    let checked = check(&items, &mac, None, &mut FakeReader::new([]));
    let ids: Vec<&str> = checked.iter().map(|c| c.item.id.as_str()).collect();
    assert_eq!(ids, vec!["mac.notify.sample"]);
}

#[test]
fn a_managed_value_is_compared_and_marked() {
    let items = set_of(&[
        automatic("win.power.sleep", json!(0)),
        automatic("win.power.display", json!(0)),
    ]);
    let mut reader = FakeReader::new([
        (
            "win.power.sleep",
            Reading::Single(ReadResult::Managed(json!(900))),
        ),
        (
            "win.power.display",
            Reading::Single(ReadResult::Managed(json!(0))),
        ),
    ]);
    let checked = check(&items, &WINDOWS, None, &mut reader);
    assert_eq!(checked[0].state, State::ShouldChange);
    assert!(checked[0].managed);
    assert_eq!(checked[0].value, Some(json!(900)));
    assert_eq!(checked[1].state, State::Set);
    assert!(checked[1].managed);
}

#[test]
fn no_value_is_unknown() {
    let items = set_of(&[automatic("win.power.sleep", json!(0))]);
    let mut reader = FakeReader::new([(
        "win.power.sleep",
        Reading::Single(ReadResult::Failed(Unread::NoValue)),
    )]);
    assert_eq!(
        states(&items, &mut reader),
        vec![("win.power.sleep".into(), State::Unknown(Unread::NoValue))]
    );
}

/// OS が値に名前を付けている読む口（電源プランの名前など）。
struct NamingReader;

impl Reader for NamingReader {
    fn read(&mut self, _item: &livenest_core::items::Item) -> Reading {
        value(json!("a"))
    }

    fn value_name(&mut self, _item: &livenest_core::items::Item, value: &Value) -> Option<String> {
        value.as_str().map(|v| format!("Plan {v}"))
    }
}

#[test]
fn names_given_by_the_os_are_kept() {
    let items = set_of(&[automatic("win.power.plan", json!("b"))]);
    let checked = check(&items, &WINDOWS, None, &mut NamingReader);
    assert_eq!(checked[0].state, State::ShouldChange);
    assert_eq!(checked[0].value_name.as_deref(), Some("Plan a"));
    assert_eq!(checked[0].want_name.as_deref(), Some("Plan b"));
}
