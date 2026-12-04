//! 項目の定義の読み込みと検査のテスト（イシュー #5）。

use std::fs;
use std::path::{Path, PathBuf};

use livenest_core::items::{Fit, ItemSet, MacVersion, OsVersion, Problem, ProblemKind};
use serde_json::{json, Value};

/// 検査を通る、自動で変える項目（架空）。
fn automatic() -> Value {
    json!({
        "id": "win.power.sample-setting",
        "os": { "family": "windows", "min_build": 22000, "max_build": null },
        "title": { "en": "Sample setting", "ja": "見本の設定" },
        "why": { "en": "For the sample.", "ja": "見本のため。" },
        "source": [{
            "url": "https://learn.microsoft.com/sample",
            "checked": "2026-12-04",
            "official": true,
            "says": { "en": "It exists.", "ja": "ある。" }
        }],
        "read": { "kind": "power-setting", "subgroup": "SUB_SLEEP", "setting": "STANDBYIDLE", "source": "ac" },
        "want": {
            "value": 0,
            "profiles": { "streamer": 0, "video-playout": 0, "audio-playout": null }
        },
        "apply": { "kind": "power-setting", "subgroup": "SUB_SLEEP", "setting": "STANDBYIDLE", "source": "ac" },
        "revert": { "kind": "restore-previous" },
        "needs": { "admin": { "read": false, "apply": false }, "restart": "none" },
        "risk": { "en": "The PC stays on.", "ja": "PC が起きたままになる。" }
    })
}

/// 検査を通る、手順だけの項目（架空）。
fn steps_only() -> Value {
    json!({
        "id": "mac.notify.sample-steps",
        "os": { "family": "macos", "min_version": "15", "max_version": "26" },
        "title": { "en": "Sample steps (Livenest cannot check this)", "ja": "見本の手順（Livenest では確かめられない）" },
        "why": { "en": "For the sample.", "ja": "見本のため。" },
        "source": [{
            "url": "https://support.apple.com/sample",
            "checked": "2026-12-04",
            "official": true,
            "says": { "en": "It exists.", "ja": "ある。" }
        }],
        "read": { "kind": "none", "cannot_check": { "en": "No way to read it.", "ja": "読む方法がない。" } },
        "want": {
            "value": null,
            "profiles": { "streamer": null, "video-playout": null, "audio-playout": null },
            "text": { "en": "On.", "ja": "オン。" }
        },
        "apply": { "kind": "manual", "steps": { "en": "Open Settings.", "ja": "設定を開く。" } },
        "revert": null,
        "needs": { "admin": { "read": false, "apply": false }, "restart": "none" },
        "risk": { "en": "None known.", "ja": "知られていない。" }
    })
}

fn file_of(item: &Value) -> String {
    format!("{}.json", item["id"].as_str().unwrap())
}

fn load(items: &[Value]) -> Result<ItemSet, Vec<Problem>> {
    let files: Vec<(String, String)> = items
        .iter()
        .map(|item| (file_of(item), item.to_string()))
        .collect();
    ItemSet::load(
        files
            .iter()
            .map(|(name, text)| (name.as_str(), text.as_str())),
    )
}

fn problems(items: &[Value]) -> Vec<ProblemKind> {
    load(items)
        .expect_err("the items should be refused")
        .into_iter()
        .map(|p| p.kind)
        .collect()
}

#[test]
fn good_items_load() {
    let set = load(&[automatic(), steps_only()]).expect("both items follow the rules");
    assert_eq!(set.items().len(), 2);
    assert!(set.items()[1].is_steps_only());
    assert!(set.items()[1].is_manual());
}

#[test]
fn missing_source_is_an_error() {
    let mut item = automatic();
    item.as_object_mut().unwrap().remove("source");
    assert!(matches!(problems(&[item])[..], [ProblemKind::Source(_)]));

    let mut item = automatic();
    item["source"] = json!([]);
    assert!(matches!(problems(&[item])[..], [ProblemKind::Source(_)]));
}

#[test]
fn source_without_url_date_or_official_is_an_error() {
    let mut item = automatic();
    item["source"][0]["url"] = json!("http://example.com/plain-http");
    assert!(matches!(problems(&[item])[..], [ProblemKind::Source(_)]));

    let mut item = automatic();
    item["source"][0].as_object_mut().unwrap().remove("checked");
    assert!(matches!(problems(&[item])[..], [ProblemKind::Source(_)]));

    let mut item = automatic();
    item["source"][0]["checked"] = json!("2026-02-30");
    assert!(matches!(problems(&[item])[..], [ProblemKind::Source(_)]));

    let mut item = automatic();
    item["source"][0]["official"] = json!(false);
    assert!(matches!(problems(&[item])[..], [ProblemKind::Source(_)]));
}

#[test]
fn apply_without_revert_is_an_error() {
    let mut item = automatic();
    item["revert"] = Value::Null;
    assert_eq!(problems(&[item]), vec![ProblemKind::ApplyWithoutRevert]);

    let mut item = automatic();
    item.as_object_mut().unwrap().remove("revert");
    assert_eq!(problems(&[item]), vec![ProblemKind::ApplyWithoutRevert]);
}

#[test]
fn duplicate_id_is_an_error() {
    // 同じ id を2つのファイルに置く
    let first = automatic();
    let second = automatic();
    let files = [
        ("windows/win.power.sample-setting.json", first.to_string()),
        ("other/win.power.sample-setting.json", second.to_string()),
    ];
    let found = ItemSet::load(files.iter().map(|(n, t)| (*n, t.as_str())))
        .expect_err("a duplicate id must be refused");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].file, "other/win.power.sample-setting.json");
    assert_eq!(
        found[0].kind,
        ProblemKind::DuplicateId {
            id: "win.power.sample-setting".to_string(),
            other_file: "windows/win.power.sample-setting.json".to_string(),
        }
    );
}

#[test]
fn missing_english_or_japanese_is_an_error() {
    let mut item = automatic();
    item["title"].as_object_mut().unwrap().remove("ja");
    assert_eq!(
        problems(&[item]),
        vec![ProblemKind::MissingLanguage("item.title".to_string())]
    );

    let mut item = automatic();
    item["source"][0]["says"]["en"] = json!("  ");
    assert_eq!(
        problems(&[item]),
        vec![ProblemKind::MissingLanguage(
            "item.source[0].says".to_string()
        )]
    );

    let mut item = steps_only();
    item["apply"]["steps"].as_object_mut().unwrap().remove("en");
    assert_eq!(
        problems(&[item]),
        vec![ProblemKind::MissingLanguage("item.apply.steps".to_string())]
    );
}

#[test]
fn names_for_values_must_be_text() {
    let mut item = automatic();
    item["read"]["labels"] = json!({ "0": { "en": "Never", "ja": "なし" } });
    item["read"]["unit"] = json!({ "en": " seconds", "ja": " 秒" });
    assert!(load(&[item]).is_ok());

    let mut item = automatic();
    item["read"]["labels"] = json!({ "0": "Never" });
    assert_eq!(
        problems(&[item]),
        vec![ProblemKind::Invalid(
            "read.labels.0 must have en and ja".to_string()
        )]
    );

    let mut item = automatic();
    item["read"]["labels"] = json!({});
    item["read"]["unit"] = json!("seconds");
    assert_eq!(problems(&[item]).len(), 2);
}

#[test]
fn one_bad_item_refuses_the_whole_set() {
    let mut bad = steps_only();
    bad["title"] = json!({ "en": "Sample steps", "ja": "見本の手順" });
    let found = load(&[automatic(), bad]).expect_err("the set must not load");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].file, "mac.notify.sample-steps.json");
}

#[test]
fn other_rules() {
    // 手で行う項目に戻し方がある
    let mut item = steps_only();
    item["revert"] = json!({ "kind": "restore-previous" });
    assert_eq!(problems(&[item]).len(), 1);

    // 知らない読み方
    let mut item = automatic();
    item["read"]["kind"] = json!("guess");
    assert!(matches!(problems(&[item])[..], [ProblemKind::Invalid(_)]));

    // ファイルの名前が id と違う
    let item = automatic();
    let found = ItemSet::load([("win.power.other-name.json", item.to_string().as_str())])
        .expect_err("the file name must match the id");
    assert!(matches!(found[0].kind, ProblemKind::Invalid(_)));

    // id の頭が OS と合わない
    let mut item = automatic();
    item["id"] = json!("mac.power.sample-setting");
    assert!(matches!(problems(&[item])[..], [ProblemKind::Invalid(_)]));

    // 上限の欄そのものがない
    let mut item = automatic();
    item["os"].as_object_mut().unwrap().remove("max_build");
    assert!(matches!(problems(&[item])[..], [ProblemKind::Invalid(_)]));

    // 「版」の字
    let mut item = automatic();
    item["why"]["ja"] = json!("新しい\u{7248}のため。");
    assert!(matches!(problems(&[item])[..], [ProblemKind::Invalid(_)]));

    // 機材ごとの欄が null
    let mut item = automatic();
    item["each"] = Value::Null;
    assert!(matches!(problems(&[item])[..], [ProblemKind::Invalid(_)]));

    // JSON として読めない
    let found = ItemSet::load([("win.power.broken.json", "{")]).expect_err("broken JSON");
    assert!(matches!(found[0].kind, ProblemKind::NotJson(_)));
}

#[test]
fn items_are_chosen_by_os_and_version() {
    let mut old_windows = automatic();
    old_windows["id"] = json!("win.power.only-old");
    old_windows["os"]["max_build"] = json!(22631);
    let set = load(&[automatic(), old_windows, steps_only()]).unwrap();

    let windows = OsVersion::Windows { build: 26100 };
    let chosen: Vec<(&str, Fit)> = set
        .for_os(&windows)
        .into_iter()
        .map(|(item, fit)| (item.id.as_str(), fit))
        .collect();
    assert_eq!(
        chosen,
        vec![
            ("win.power.sample-setting", Fit::InRange),
            ("win.power.only-old", Fit::OutOfRange),
        ]
    );

    let mac = |v: &str| OsVersion::Macos {
        version: MacVersion::parse(v).unwrap(),
    };
    let fits =
        |os: &OsVersion| -> Vec<Fit> { set.for_os(os).into_iter().map(|(_, f)| f).collect() };
    assert_eq!(fits(&mac("15.6.1")), vec![Fit::InRange]);
    assert_eq!(fits(&mac("26.2")), vec![Fit::InRange]);
    assert_eq!(fits(&mac("14.7")), vec![Fit::OutOfRange]);
    assert_eq!(fits(&mac("27.0")), vec![Fit::OutOfRange]);
}

fn repo_items() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../items")
}

/// `items/` のすべての定義が検査を通る（自動確認で落とすため）。
#[test]
fn every_definition_in_items_passes() {
    let mut files = Vec::new();
    for family in ["windows", "macos"] {
        let dir = repo_items().join(family);
        for entry in
            fs::read_dir(&dir).unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "json") {
                let name = format!("{family}/{}", path.file_name().unwrap().to_string_lossy());
                files.push((name, fs::read_to_string(&path).unwrap()));
            }
        }
    }
    assert!(
        files.len() >= 33,
        "expected the 33 definitions, found {}",
        files.len()
    );
    let set = match ItemSet::load(files.iter().map(|(n, t)| (n.as_str(), t.as_str()))) {
        Ok(set) => set,
        Err(found) => {
            let lines: Vec<String> = found.iter().map(ToString::to_string).collect();
            panic!("definitions that break the rules:\n{}", lines.join("\n"));
        }
    };
    assert_eq!(set.items().len(), files.len());
    let windows = set.for_os(&OsVersion::Windows { build: 26100 });
    assert!(windows
        .iter()
        .all(|(item, fit)| item.id.starts_with("win.") && *fit == Fit::InRange));
    let mac = set.for_os(&OsVersion::Macos {
        version: MacVersion::parse("15.6").unwrap(),
    });
    assert!(mac.iter().all(|(item, _)| item.id.starts_with("mac.")));
    assert_eq!(windows.len() + mac.len(), set.items().len());
}
