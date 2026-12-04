//! 組み立てのとき、`items/` の定義をアプリに取り込む（動いているときに外のファイルを読まない）。
//! 定義の中身はソースに書かない。ファイルをそのまま `include_str!` で入れるだけ。

use std::fs;
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../items");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut lines = Vec::new();
    for family in ["windows", "macos"] {
        let dir = root.join(family);
        println!("cargo:rerun-if-changed={}", dir.display());
        let mut names: Vec<String> = fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
            .map(|entry| {
                entry
                    .expect("a file in items/")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .filter(|name| name.ends_with(".json"))
            .collect();
        names.sort();
        for name in names {
            let path = dir.join(&name).canonicalize().expect("an item file");
            println!("cargo:rerun-if-changed={}", path.display());
            lines.push(format!(
                "    ({:?}, include_str!({:?})),",
                format!("{family}/{name}"),
                path.display().to_string()
            ));
        }
    }
    let out = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("items.rs");
    let code = format!(
        "/// `items/` の定義（ファイルの名前と中身）。組み立てのときに取り込んだもの。\npub static ITEM_FILES: &[(&str, &str)] = &[\n{}\n];\n",
        lines.join("\n")
    );
    fs::write(out, code).expect("write items.rs");
    tauri_build::build()
}
