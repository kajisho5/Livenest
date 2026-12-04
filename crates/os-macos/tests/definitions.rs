//! macOS の定義が、読む口の決まり（読むコマンドは `pmset -g custom` と `pmset -g cap` だけ）に合っていること。
//! OS に依らないので、どこでもテストできる。

use std::fs;
use std::path::Path;

use livenest_core::items::{ItemSet, ReadKind};
use livenest_os_macos::pmset::spec;

#[test]
fn every_pmset_item_has_a_spec_the_reader_accepts() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../items/macos");
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).expect("items/macos") {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "json") {
            let name = format!("macos/{}", path.file_name().unwrap().to_string_lossy());
            files.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    let set = ItemSet::load(files.iter().map(|(n, t)| (n.as_str(), t.as_str())))
        .expect("the definitions follow the rules");
    let mut pmset = 0;
    for item in set.items() {
        match item.read.kind {
            ReadKind::PmsetCustom => {
                let s = spec(item).unwrap_or_else(|e| panic!("{}: {e}", item.id));
                assert_eq!(s.power_source, "AC Power", "{}", item.id);
                assert!(!item.needs.admin.read, "{}: reading needs no rights", item.id);
                pmset += 1;
            }
            ReadKind::None => {}
            other => panic!("{}: macOS does not read {other:?}", item.id),
        }
    }
    assert_eq!(pmset, 5);
}
