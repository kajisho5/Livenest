//! 定義の欄を読むための小さな道具。OS に依らないので、どこでもテストできる。

use livenest_core::items::Item;
use serde_json::Value;

/// `read` の文字の欄。ないときは、どの欄が欠けているかを返す。
pub fn read_str<'a>(item: &'a Item, name: &str) -> Result<&'a str, String> {
    item.read
        .details
        .get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("the definition has no read.{name}"))
}

/// `8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c` の形（波かっこはあってもよい）を、128 ビットの数にする。
pub fn guid(text: &str) -> Result<u128, String> {
    let bare = text.trim_start_matches('{').trim_end_matches('}');
    let groups: Vec<&str> = bare.split('-').collect();
    let sizes = [8, 4, 4, 4, 12];
    let shape_ok = groups.len() == 5
        && groups
            .iter()
            .zip(sizes)
            .all(|(g, n)| g.len() == n && g.bytes().all(|b| b.is_ascii_hexdigit()));
    if !shape_ok {
        return Err(format!("'{text}' is not a GUID"));
    }
    u128::from_str_radix(&groups.concat(), 16).map_err(|e| format!("'{text}' is not a GUID: {e}"))
}

/// GUID を小文字の `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` で書く（定義の書き方に合わせる）。
pub fn guid_text(value: u128) -> String {
    let hex = format!("{value:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// 引数の1つを、Windows の決まり（CommandLineToArgvW）どおりに引用符で囲む。
/// 引用符の前の `\` と、終わりの `\` を2倍にし、`"` の前に `\` を足す。
pub fn quote_argument(text: &str) -> String {
    let mut out = String::from("\"");
    let mut slashes = 0;
    for c in text.chars() {
        match c {
            '\\' => slashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(slashes * 2 + 1));
                out.push('"');
                slashes = 0;
            }
            _ => {
                out.push_str(&"\\".repeat(slashes));
                out.push(c);
                slashes = 0;
            }
        }
    }
    out.push_str(&"\\".repeat(slashes * 2));
    out.push('"');
    out
}

/// `{1da5d803-d492-4edd-8c23-e0c0ffee7f0e},5` の形の、プロパティの鍵。
pub fn property_key(text: &str) -> Result<(u128, u32), String> {
    let (id, pid) = text
        .rsplit_once(',')
        .ok_or_else(|| format!("'{text}' is not a property key"))?;
    let pid = pid
        .trim()
        .parse()
        .map_err(|_| format!("'{text}' is not a property key"))?;
    Ok((guid(id.trim())?, pid))
}

/// 実効 DPI を拡大率（%）にする。96 DPI が 100%。
pub fn scale_percent(dpi: u32) -> u32 {
    (dpi * 100 + 48) / 96
}

/// サービスの開始の種類（`QueryServiceConfigW` の `dwStartType` と、遅延開始の印）を、定義で使う名前にする。
/// ドライバーにしか使わない種類（0・1）や、知らない数は `None`（推測しない）。
pub fn service_start_name(start_type: u32, delayed: bool) -> Option<&'static str> {
    match (start_type, delayed) {
        (2, true) => Some("automatic-delayed"),
        (2, false) => Some("automatic"),
        (3, _) => Some("manual"),
        (4, _) => Some("disabled"),
        _ => None,
    }
}

/// 定義で使う名前を、書くときの開始の種類と遅延開始の印にする。遅延開始の印は、自動のときだけ書く（`None` は触らない）。
pub fn service_start_type(name: &str) -> Option<(u32, Option<bool>)> {
    match name {
        "automatic-delayed" => Some((2, Some(true))),
        "automatic" => Some((2, Some(false))),
        "manual" => Some((3, None)),
        "disabled" => Some((4, None)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guids() {
        let g = guid("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c").unwrap();
        assert_eq!(g, 0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c);
        assert_eq!(guid_text(g), "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c");
        assert_eq!(guid("{8C5E7FDA-E8BF-4A96-9A85-A6E23A8C635C}").unwrap(), g);
        assert!(guid("8c5e7fda-e8bf-4a96-9a85").is_err());
        assert!(guid("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635g").is_err());
        assert_eq!(
            guid_text(0x0012ee47_9041_4b5d_9b77_535fba8b1442),
            "0012ee47-9041-4b5d-9b77-535fba8b1442"
        );
    }

    #[test]
    fn arguments_are_quoted_the_way_windows_splits_them() {
        assert_eq!(
            quote_argument(r"C:\Users\a b\plan.json"),
            r#""C:\Users\a b\plan.json""#
        );
        assert_eq!(quote_argument(r"C:\dir\"), r#""C:\dir\\""#);
        assert_eq!(quote_argument(r#"a"b"#), r#""a\"b""#);
        assert_eq!(quote_argument(r#"a\"b"#), r#""a\\\"b""#);
        assert_eq!(quote_argument(""), "\"\"");
    }

    #[test]
    fn property_keys() {
        assert_eq!(
            property_key("{1da5d803-d492-4edd-8c23-e0c0ffee7f0e},5").unwrap(),
            (0x1da5d803_d492_4edd_8c23_e0c0ffee7f0e, 5)
        );
        assert!(property_key("{1da5d803-d492-4edd-8c23-e0c0ffee7f0e}").is_err());
        assert!(property_key("{1da5d803-d492-4edd-8c23-e0c0ffee7f0e},x").is_err());
    }

    #[test]
    fn scales() {
        assert_eq!(scale_percent(96), 100);
        assert_eq!(scale_percent(120), 125);
        assert_eq!(scale_percent(144), 150);
        assert_eq!(scale_percent(168), 175);
        assert_eq!(scale_percent(192), 200);
    }

    #[test]
    fn service_start_types_go_both_ways() {
        for (start, delayed) in [(2, true), (2, false), (3, false), (4, false)] {
            let name = service_start_name(start, delayed).unwrap();
            let (back, flag) = service_start_type(name).unwrap();
            assert_eq!(back, start, "{name}");
            if start == 2 {
                assert_eq!(flag, Some(delayed), "{name}");
            } else {
                assert_eq!(flag, None, "{name}");
            }
        }
        // ドライバーの種類と知らない数は、名前にしない
        for start in [0, 1, 5] {
            assert_eq!(service_start_name(start, false), None);
        }
        assert_eq!(service_start_type("boot"), None);
    }
}
