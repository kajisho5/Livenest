// 実行ファイルに「どの権限で動くか」の宣言（マニフェスト）を埋め込む。
// proto-helper は必ず管理者の権限で動く。proto-app は起動した人と同じ権限で動く。
fn main() {
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if os == "windows" && env == "msvc" {
        println!("cargo:rustc-link-arg-bin=proto-helper=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bin=proto-helper=/MANIFESTUAC:level='requireAdministrator' uiAccess='false'"
        );
        println!("cargo:rustc-link-arg-bin=proto-app=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bin=proto-app=/MANIFESTUAC:level='asInvoker' uiAccess='false'"
        );
    }
}
