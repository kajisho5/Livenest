//! 組み立てのときに行うこと（設計書 6.5、イシュー #10）。
//!
//! 1. 実行ファイルに「管理者の権限がなければ起動しない」宣言（マニフェスト）を埋め込む
//! 2. `items/windows/` の定義を実行ファイルに取り込む。動いているときに外のファイルから読まない
//!    （利用者が書き換えられる場所の定義を権限つきで読むと、そこから何でも変えられてしまうため）

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if os == "windows" && target_env == "msvc" {
        println!("cargo:rustc-link-arg-bin=livenest-helper=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bin=livenest-helper=/MANIFESTUAC:level='requireAdministrator' uiAccess='false'"
        );
    }

    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let dir = manifest.join("../../items/windows");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|entry| entry.expect("a folder entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no definitions in {}", dir.display());
    let mut code = String::from("/// 組み立てのときに取り込んだ `items/windows/` の定義。\npub const ITEMS: &[(&str, &str)] = &[\n");
    for path in &files {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = format!(
            "windows/{}",
            path.file_name().expect("a file name").to_string_lossy()
        );
        let full = path.canonicalize().expect("the definition exists");
        code.push_str(&format!(
            "    ({name:?}, include_str!({:?})),\n",
            full.display().to_string()
        ));
    }
    code.push_str("];\n");
    let out = PathBuf::from(env::var("OUT_DIR").expect("set by cargo")).join("items.rs");
    fs::write(&out, code).unwrap_or_else(|e| panic!("cannot write {}: {e}", out.display()));
}
