//! GitHub Actions の macOS で、すべての macOS の項目を読む（イシュー #13。読むだけで、何も変えない）。
//!
//! 結果は `cargo test -p livenest-os-macos --test read_all -- --nocapture` で表に出る。
#![cfg(target_os = "macos")]

use std::fs;
use std::path::Path;

use livenest_core::compare::{check, State, Unread};
use livenest_core::items::ItemSet;
use livenest_os_macos::{os_label, os_version, pc_model, pc_name, MacReader};

fn load_items() -> ItemSet {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../items/macos");
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).expect("items/macos") {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "json") {
            let name = format!("macos/{}", path.file_name().unwrap().to_string_lossy());
            files.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    ItemSet::load(files.iter().map(|(n, t)| (n.as_str(), t.as_str())))
        .expect("the definitions follow the rules")
}

#[test]
fn every_macos_item_is_read() {
    let items = load_items();
    let os = os_version().expect("the macOS version can be read");
    println!("OS: {os:?} / {:?} / name read: {} / model: {:?}", os_label(), pc_name().is_ok(), pc_model());
    let checked = check(&items, &os, None, &mut MacReader::new());

    let mut bad = Vec::new();
    for c in &checked {
        let shown = c.value.as_ref().map_or("-".to_string(), ToString::to_string);
        println!("{:<44} {:<6} {:?}", c.item.id, shown, c.state);
        if c.item.is_steps_only() {
            // 範囲の中なら「手で行う」、外なら「分からない」（macOS 26 のスクリーンセーバの項目など）
            if !matches!(c.state, State::ByHand | State::Unknown(Unread::OutOfRange)) {
                bad.push(format!("{}: a steps-only item is {:?}", c.item.id, c.state));
            }
            continue;
        }
        match &c.state {
            // 値を読む項目は、読めたか「当てはまらない」のどちらか。GitHub Actions の Mac では、M0 で 5 項目ともそうなった
            State::Set | State::ShouldChange | State::NotApplicable => {}
            State::Unknown(Unread::OutOfRange) => {
                println!("    (outside the checked macOS versions)");
            }
            other => bad.push(format!("{}: {other:?}", c.item.id)),
        }
    }
    assert!(os_label().is_ok(), "the OS name can be read");
    assert!(pc_name().is_ok(), "the computer name can be read");
    assert!(pc_model().is_ok(), "the model can be read");
    assert!(bad.is_empty(), "{bad:#?}");
}
