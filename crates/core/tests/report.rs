//! 報告のテスト（イシュー #14）。
//!
//! 作り物の読む口はこのテストの中にだけ置く。製品には入れない。
//! `LIVENEST_REPORT_SAMPLE_DIR` を決めて動かすと、架空の PC（Streaming PC 01）の報告の見本を、そのフォルダーに書く。

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use livenest_core::compare::{check, DeviceReading, ReadResult, Reader, Reading, Unread};
use livenest_core::items::{Item, ItemSet, OsVersion};
use livenest_core::record::{Action, DeviceRef, Entry, History, ResultKind};
use livenest_core::report::{escape, make_report, to_html, to_json, Facts, Lang, When};
use serde_json::{json, Value};

const WINDOWS: OsVersion = OsVersion::Windows { build: 26100 };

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

/// 作り物の読む口。決めた項目だけ答え、ほかは「読めなかった」。
struct FakeReader(BTreeMap<&'static str, Reading>);

impl Reader for FakeReader {
    fn value_name(&mut self, item: &Item, value: &Value) -> Option<String> {
        // 電源プランの名前は OS が持っている（見本用の架空の名前の対応）
        if item.id != "win.power.plan-high-performance" {
            return None;
        }
        match value.as_str()? {
            "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c" => Some("High performance".into()),
            "381b4222-f694-41f0-9685-ff5bb260df2e" => Some("Balanced".into()),
            _ => None,
        }
    }

    fn read(&mut self, item: &Item) -> Reading {
        self.0.get(item.id.as_str()).cloned().unwrap_or_else(|| {
            Reading::Single(ReadResult::Failed(Unread::Error(
                "livenest-fake-reader has no answer".to_string(),
            )))
        })
    }
}

fn single(r: ReadResult) -> Reading {
    Reading::Single(r)
}

/// 架空の PC の読んだ結果。ネットワーク アダプターは管理者の権限がなくて読めない。
fn sample_reader() -> FakeReader {
    FakeReader(BTreeMap::from([
        ("win.power.plan-high-performance", single(ReadResult::Value(json!("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c")))),
        ("win.power.sleep-never-ac", single(ReadResult::Managed(json!(0)))),
        ("win.power.display-never-off-ac", single(ReadResult::Value(json!(600)))),
        ("win.power.disk-never-off-ac", single(ReadResult::Value(json!(0)))),
        ("win.power.usb-selective-suspend", single(ReadResult::Value(json!(1)))),
        ("win.power.fast-startup-off", single(ReadResult::Failed(Unread::NoValue))),
        ("win.power.hibernate-off", single(ReadResult::Value(json!(0)))),
        ("win.screen.screen-saver-off", single(ReadResult::Value(json!(false)))),
        ("win.startup.automatic-sign-in", single(ReadResult::Value(json!(0)))),
        ("win.time.sync-source", single(ReadResult::Value(json!("time.windows.com,0x9")))),
        ("win.network.adapter-power-saving-off", single(ReadResult::Failed(Unread::NeedsAdmin))),
        ("win.audio.enhancements-off", Reading::Devices(Vec::new())),
        ("win.service.print-spooler-off", single(ReadResult::Value(json!("automatic")))),
        ("win.service.search-indexing-off", single(ReadResult::Value(json!("automatic-delayed")))),
        ("win.service.telemetry-off", single(ReadResult::NotApplicable)),
        (
            "win.screen.scale-100",
            Reading::Devices(vec![
                DeviceReading { key: "\\\\.\\DISPLAY1".into(), label: "\\\\.\\DISPLAY1".into(), result: ReadResult::Value(json!(100)) },
                DeviceReading { key: "\\\\.\\DISPLAY2".into(), label: "\\\\.\\DISPLAY2".into(), result: ReadResult::Value(json!(125)) },
            ]),
        ),
    ]))
}

fn facts() -> Facts {
    Facts {
        pc: Ok("Streaming PC 01".into()),
        model: Ok("Sample Maker SP-01".into()),
        os: Ok("Windows 11".into()),
    }
}

const WHEN: When = When {
    utc_seconds: 1_796_380_200, // 2026-12-04T10:30:00Z
    offset_minutes: 540,
};

fn history(lines: &[Entry]) -> History {
    let text: String = lines.iter().map(|e| e.to_line() + "\n").collect();
    History::parse(&text).unwrap()
}

/// 架空の記録：スクリーンセーバーを変え、そのあと元に戻した。
fn user_history() -> History {
    history(&[
        Entry::Session { session: "change-1".into(), time: "2026-12-04T09:00:00Z".into(), version: "0.3.0".into(), action: Action::Change },
        Entry::Before { session: "change-1".into(), item: "win.screen.screen-saver-off".into(), device: None, before: json!(true), after: json!(false), reverts: None, container: None },
        Entry::Result { session: "change-1".into(), item: "win.screen.screen-saver-off".into(), device: None, result: ResultKind::Changed, now: Some(json!(false)), reason: None },
    ])
}

fn machine_history() -> History {
    history(&[
        Entry::Session { session: "change-2".into(), time: "2026-12-04T09:30:00Z".into(), version: "0.3.0".into(), action: Action::Change },
        Entry::Before { session: "change-2".into(), item: "win.power.plan-high-performance".into(), device: None, before: json!("381b4222-f694-41f0-9685-ff5bb260df2e"), after: json!("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"), reverts: None, container: None },
        Entry::Result { session: "change-2".into(), item: "win.power.plan-high-performance".into(), device: None, result: ResultKind::Changed, now: Some(json!("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c")), reason: None },
        Entry::Before { session: "change-2".into(), item: "win.power.display-never-off-ac".into(), device: None, before: json!(600), after: json!(0), reverts: None, container: None },
        Entry::Result { session: "change-2".into(), item: "win.power.display-never-off-ac".into(), device: None, result: ResultKind::RolledBack, now: Some(json!(600)), reason: Some("the value did not change".into()) },
    ])
}

/// 機材の名前にタグのような文字がある記録（逃がしのテスト用）。
fn device_history() -> History {
    let device = || Some(DeviceRef { key: "k".into(), label: "<b>Delta Capture 4K</b>".into() });
    history(&[
        Entry::Session { session: "change-3".into(), time: "2026-12-04T10:00:00Z".into(), version: "0.3.0".into(), action: Action::Change },
        Entry::Before { session: "change-3".into(), item: "win.audio.enhancements-off".into(), device: device(), before: json!(0), after: json!(1), reverts: None, container: None },
        Entry::Result { session: "change-3".into(), item: "win.audio.enhancements-off".into(), device: device(), result: ResultKind::Changed, now: Some(json!(1)), reason: None },
    ])
}

fn item_json<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == id)
        .unwrap_or_else(|| panic!("{id} is not in the report"))
}

#[test]
fn an_unknown_item_stays_unknown_in_both_formats() {
    let set = windows_items();
    let checked = check(&set, &WINDOWS, None, &mut sample_reader());
    let report = make_report(&facts(), WHEN, "0.4.0", &checked, None, None);

    let json: Value = serde_json::from_str(&to_json(&report)).unwrap();
    let adapter = item_json(&json, "win.network.adapter-power-saving-off");
    assert_eq!(adapter["state"], "unknown");
    assert_eq!(adapter["reason"], json!({"kind": "needs-admin"}));
    assert_eq!(adapter["value"], Value::Null);
    let fast = item_json(&json, "win.power.fast-startup-off");
    assert_eq!(fast["state"], "unknown");
    assert_eq!(fast["reason"], json!({"kind": "no-value"}));
    // 読まない項目（手順だけ）は「手で行う」で、値はない
    let tips = item_json(&json, "win.notify.tips-off");
    assert_eq!(tips["state"], "by-hand");
    assert_eq!(tips["value"], Value::Null);
    // 「分からない」の数は、画面の1文と同じ数え方
    assert_eq!(json["summary"]["unknown"], 2);

    let ja = to_html(&report, &set, Lang::Ja);
    let row = |id: &str| {
        let at = ja.find(&format!("<span class=\"id\">{id}</span>")).unwrap();
        let end = at + ja[at..].find("</tr>").unwrap();
        ja[at..end].to_string()
    };
    let adapter_row = row("win.network.adapter-power-saving-off");
    assert!(adapter_row.contains("分からない（管理者の権限が要る）"), "{adapter_row}");
    assert!(!adapter_row.contains("設定済み"), "{adapter_row}");
    assert!(row("win.power.fast-startup-off").contains("分からない（値が入っていない）"));
    let en = to_html(&report, &set, Lang::En);
    assert!(en.contains("Could not read: needs administrator rights"));
}

#[test]
fn an_out_of_range_item_is_unknown_not_set() {
    let set = windows_items();
    // 確かめた範囲より前の Windows（ビルド 19045 は Windows 10）
    let old = OsVersion::Windows { build: 19045 };
    let checked = check(&set, &old, None, &mut sample_reader());
    let report = make_report(&facts(), WHEN, "0.4.0", &checked, None, None);
    let json: Value = serde_json::from_str(&to_json(&report)).unwrap();
    for item in json["items"].as_array().unwrap() {
        assert_eq!(item["state"], "unknown", "{}", item["id"]);
        assert_eq!(item["reason"], json!({"kind": "out-of-range"}));
    }
    let ja = to_html(&report, &set, Lang::Ja);
    assert!(!ja.contains("class=\"state set\""));
}

#[test]
fn values_facts_and_history_are_written() {
    let set = windows_items();
    let checked = check(&set, &WINDOWS, None, &mut sample_reader());
    let machine = machine_history();
    let user = user_history();
    let report = make_report(&facts(), WHEN, "0.4.0", &checked, Some(Ok(&machine)), Some(Ok(&user)));
    let json: Value = serde_json::from_str(&to_json(&report)).unwrap();

    assert_eq!(json["format"], "livenest-report");
    assert_eq!(json["schema"], 1);
    assert_eq!(json["livenest"], "0.4.0");
    assert_eq!(json["written"], json!({"utc": "2026-12-04T10:30:00Z", "local": "2026-12-04T19:30:00+09:00"}));
    assert_eq!(json["pc"]["name"], json!({"value": "Streaming PC 01"}));
    assert_eq!(json["pc"]["model"], json!({"value": "Sample Maker SP-01"}));

    let display = item_json(&json, "win.power.display-never-off-ac");
    assert_eq!(display["state"], "should-change");
    assert_eq!(display["value"], 600);
    assert_eq!(display["want"], 0);
    let sleep = item_json(&json, "win.power.sleep-never-ac");
    assert_eq!(sleep["managed"], true);
    let scale = item_json(&json, "win.screen.scale-100");
    assert_eq!(scale["devices"].as_array().unwrap().len(), 2);
    assert_eq!(scale["devices"][1]["value"], 125);
    assert_eq!(scale["devices"][1]["state"], "should-change");

    // 新しい順。PC全体の記録と利用者ごとの記録を合わせる
    let sessions = json["history"]["sessions"].as_array().unwrap();
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[0]["id"], "change-2");
    assert_eq!(sessions[0]["place"], "machine");
    assert_eq!(sessions[0]["changes"][1]["result"], "rolled-back");
    assert_eq!(sessions[0]["changes"][1]["reason"], "the value did not change");
    assert_eq!(sessions[1]["place"], "user");
    assert_eq!(sessions[1]["changes"][0]["before"], true);

    let ja = to_html(&report, &set, Lang::Ja);
    assert!(ja.contains("<html lang=\"ja\">"));
    assert!(ja.contains("Streaming PC 01"));
    assert!(ja.contains("Sample Maker SP-01"));
    assert!(ja.contains("2026-12-04 19:30（UTC+09:00）"));
    assert!(ja.contains("High performance"));
    assert!(ja.contains("会社の管理で決められている"));
    assert!(ja.contains("前の値に戻した（the value did not change）"));
    assert!(ja.contains("2026-12-04 18:30（UTC+09:00） · 変えた"));
}

#[test]
fn unread_facts_and_broken_records_are_said_as_they_are() {
    let set = windows_items();
    let checked = check(&set, &WINDOWS, None, &mut sample_reader());
    let facts = Facts {
        pc: Ok("Streaming PC 01".into()),
        model: Err("the query for Win32_ComputerSystem failed".into()),
        os: Ok("Windows 11".into()),
    };
    let user = user_history();
    let report = make_report(
        &facts,
        WHEN,
        "0.4.0",
        &checked,
        Some(Err("the record is broken at line 3: not JSON".into())),
        Some(Ok(&user)),
    );
    let json: Value = serde_json::from_str(&to_json(&report)).unwrap();
    assert_eq!(json["pc"]["model"], json!({"unread": "the query for Win32_ComputerSystem failed"}));
    assert_eq!(json["history"]["problems"], json!([{"place": "machine", "detail": "the record is broken at line 3: not JSON"}]));
    // 読めた記録はそのまま入る
    assert_eq!(json["history"]["sessions"].as_array().unwrap().len(), 1);

    let ja = to_html(&report, &set, Lang::Ja);
    assert!(ja.contains("読めなかった（the query for Win32_ComputerSystem failed）"));
    assert!(ja.contains("PC全体の設定の記録を読めない（the record is broken at line 3: not JSON）"));
}

#[test]
fn html_escapes_everything_and_loads_nothing_from_outside() {
    let set = windows_items();
    let mut reader = sample_reader();
    reader.0.insert(
        "win.power.disk-never-off-ac",
        single(ReadResult::Failed(Unread::Error("<script>alert(1)</script>".into()))),
    );
    let checked = check(&set, &WINDOWS, None, &mut reader);
    let facts = Facts {
        pc: Ok("<img src=x onerror=alert(1)>".into()),
        model: Ok("A & B \"Studio\"".into()),
        os: Ok("Windows 11".into()),
    };
    let machine = device_history();
    let report = make_report(&facts, WHEN, "0.4.0", &checked, Some(Ok(&machine)), None);
    for lang in [Lang::En, Lang::Ja] {
        let html = to_html(&report, &set, lang);
        assert!(!html.contains("<script"), "a script tag got through");
        assert!(!html.contains("<img"), "an image tag got through");
        assert!(!html.contains("<b>"), "a device label became a tag");
        assert!(html.contains("&lt;b&gt;Delta Capture 4K&lt;/b&gt;"));
        assert!(html.contains(&escape("<script>alert(1)</script>")));
        assert!(html.contains("A &amp; B &quot;Studio&quot;"));
        // 外のものを読まない（書体・画像・スクリプト・リンク）
        // 利用者の文字は逃がされているので、引用符つきの属性やタグは Livenest が書いたものだけ
        for outside in ["src=\"", "href=\"", "url(", "@import", "<link", "<iframe", "<object"] {
            assert!(!html.contains(outside), "the report refers to something outside: {outside}");
        }
        assert!(html.contains("default-src 'none'"));
    }
}

#[test]
fn write_samples_when_asked() {
    let Ok(dir) = std::env::var("LIVENEST_REPORT_SAMPLE_DIR") else {
        return;
    };
    let set = windows_items();
    let checked = check(&set, &WINDOWS, None, &mut sample_reader());
    let machine = machine_history();
    let user = user_history();
    let report = make_report(&facts(), WHEN, "0.4.0", &checked, Some(Ok(&machine)), Some(Ok(&user)));
    let dir = Path::new(&dir);
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("report-sample-ja.html"), to_html(&report, &set, Lang::Ja)).unwrap();
    fs::write(dir.join("report-sample-en.html"), to_html(&report, &set, Lang::En)).unwrap();
    fs::write(dir.join("report-sample.json"), to_json(&report)).unwrap();
}
