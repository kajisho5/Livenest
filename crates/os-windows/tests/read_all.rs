//! GitHub Actions の Windows で、すべての Windows の項目を読む（イシュー #7。読むだけで、何も変えない）。
//!
//! 結果は `cargo test -p livenest-os-windows -- --nocapture` で表に出る。
#![cfg(windows)]

use std::fs;
use std::path::Path;

use livenest_core::compare::{check, ReadResult, State, Unread};
use livenest_core::items::ItemSet;
use livenest_os_windows::{is_elevated, os_version, WindowsReader};

fn load_items() -> ItemSet {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../items/windows");
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).expect("items/windows") {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "json") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            files.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    ItemSet::load(files.iter().map(|(n, t)| (n.as_str(), t.as_str())))
        .expect("the definitions follow the rules")
}

fn has_reason(why: &Unread) -> bool {
    match why {
        Unread::Error(text) => !text.trim().is_empty(),
        Unread::NeedsAdmin | Unread::NoValue | Unread::OutOfRange => true,
    }
}

#[test]
fn every_windows_item_is_read_or_has_a_reason() {
    let items = load_items();
    let os = os_version().expect("the Windows version can be read");
    println!("OS: {os:?}, elevated: {:?}", is_elevated());
    let checked = check(&items, &os, None, &mut WindowsReader::new());
    assert_eq!(
        checked.len(),
        items.items().len(),
        "every Windows item is checked"
    );

    let mut bad = Vec::new();
    for c in &checked {
        let shown = match (&c.value, c.devices.is_empty()) {
            (Some(v), _) => format!("{v}{}", if c.managed { " (managed)" } else { "" }),
            (None, false) => format!("{} device(s)", c.devices.len()),
            (None, true) => String::from("-"),
        };
        println!("{:<44} {:<40} {:?}", c.item.id, shown, c.state);
        for d in &c.devices {
            println!(
                "    {} | {} | {:?} | {:?}",
                d.label, d.key, d.result, d.state
            );
            if let ReadResult::Failed(why) = &d.result {
                if !has_reason(why) {
                    bad.push(format!("{} / {}: no reason", c.item.id, d.label));
                }
            }
        }
        match &c.state {
            State::Unknown(why) if !has_reason(why) => {
                bad.push(format!("{}: no reason", c.item.id))
            }
            // 値を読む項目が「手で行う」になってはいけない（読まなかったことになる）
            State::ByHand if !c.item.is_steps_only() => {
                bad.push(format!("{}: not read", c.item.id))
            }
            _ => {}
        }
        if c.item.is_steps_only() {
            assert_eq!(c.state, State::ByHand, "{}", c.item.id);
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 権限が要らず、M0 で GitHub Actions の Windows でも読めた項目は、ここでも読めること。
#[test]
fn items_read_in_m0_are_read_on_the_runner() {
    let items = load_items();
    let os = os_version().unwrap();
    let checked = check(&items, &os, None, &mut WindowsReader::new());
    for id in [
        "win.power.plan-high-performance",
        "win.power.sleep-never-ac",
        "win.power.display-never-off-ac",
        "win.power.disk-never-off-ac",
        "win.power.usb-selective-suspend",
        "win.power.hibernate-off",
        "win.screen.screen-saver-off",
        "win.time.sync-source",
    ] {
        let c = checked
            .iter()
            .find(|c| c.item.id == id)
            .unwrap_or_else(|| panic!("{id} is missing"));
        assert!(
            matches!(
                c.state,
                State::Set | State::ShouldChange | State::NotApplicable
            ),
            "{id} was not read: {:?}",
            c.state
        );
    }
}

/// 報告に書く機種（イシュー #14）。GitHub Actions の Windows でも読めること。
#[test]
fn the_model_is_read() {
    let model = livenest_os_windows::pc_model();
    println!("model: {model:?}");
    assert!(model.is_ok_and(|m| !m.trim().is_empty()), "the model can be read");
}
