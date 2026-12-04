//! 権限つきで動く小さな実行ファイル（検証用の試作）。
//!
//! 受け取るのは「計画ファイルの場所」と「その SHA-256」だけ。
//! 行うのは、取り込み済みの定義にある項目を、定義にある値にすることだけ。
//! 結果は終了コードと、記録（%ProgramData%\Livenest\changes.jsonl）で返す。

#[cfg(not(windows))]
fn main() {
    eprintln!("proto-helper runs on Windows only");
    std::process::exit(elevation_proto::EXIT_BAD_ARGS);
}

#[cfg(windows)]
fn main() {
    std::process::exit(imp::run());
}

#[cfg(windows)]
mod imp {
    use elevation_proto::win::{self, RecordDirError};
    use elevation_proto::*;
    use serde_json::{json, Value};
    use std::fs::OpenOptions;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn parse_args() -> Option<(PathBuf, String)> {
        let args: Vec<String> = std::env::args().skip(1).collect();
        match args.as_slice() {
            [a, plan, b, hash] if a == "--plan" && b == "--sha256" => {
                let ok = hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit());
                ok.then(|| (PathBuf::from(plan), hash.to_ascii_lowercase()))
            }
            _ => None,
        }
    }

    fn append(record: &Path, line: &Value) -> std::io::Result<()> {
        let mut f = OpenOptions::new().create(true).append(true).open(record)?;
        let mut s = serde_json::to_string(line)?;
        s.push('\n');
        f.write_all(s.as_bytes())?;
        f.sync_all()
    }

    fn now() -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
    }

    /// 記録から、その回にその項目を変える前の値を探す。
    /// 見つからなければ `None`。見つかったら `Some(前の値)`（前の値が「無かった」なら `Some(None)`）。
    fn before_value_from_record(record: &Path, run: &str, item: &str) -> Option<Option<u32>> {
        let text = std::fs::read_to_string(record).ok()?;
        let mut before: Option<Option<u32>> = None;
        let mut changed = false;
        for line in text.lines() {
            let v: Value = serde_json::from_str(line).ok()?; // 壊れた行があれば、戻さない
            if v["run"] != run || v["item"] != item {
                continue;
            }
            match v["phase"].as_str() {
                Some("before") => {
                    before = Some(v["before"].as_u64().map(|n| n as u32));
                }
                Some("after") if v["result"] == "changed" => changed = true,
                _ => {}
            }
        }
        if changed { before } else { None }
    }

    pub fn run() -> i32 {
        let Some((plan_path, expected_hash)) = parse_args() else {
            return EXIT_BAD_ARGS;
        };
        // マニフェストで必ず権限つきになるが、念のため自分でも確かめる。
        if win::is_elevated() != Ok(true) {
            return EXIT_NOT_ELEVATED;
        }
        // 計画は1回だけ読む。読んだ中身の指紋が、起動のときに渡された指紋と同じかを確かめる。
        let Ok(bytes) = std::fs::read(&plan_path) else {
            return EXIT_HASH_MISMATCH;
        };
        if sha256_hex(&bytes) != expected_hash {
            return EXIT_HASH_MISMATCH;
        }
        let defs = embedded_definitions();
        let (plan, steps) = match check_plan(&bytes, &defs) {
            Ok(x) => x,
            Err(refusal) => return refusal.exit_code(),
        };
        let Ok(dir) = win::record_dir() else {
            return EXIT_RECORD_DIR_UNSAFE;
        };
        match win::ensure_record_dir(&dir) {
            Ok(_) => {}
            Err(RecordDirError::Unsafe(_)) | Err(RecordDirError::Os { .. }) => {
                return EXIT_RECORD_DIR_UNSAFE;
            }
        }
        let record = dir.join(win::RECORD_FILE_NAME);

        // 戻す手は、始める前に記録から値を引いておく。1つでも引けなければ、計画ごと拒む。
        let mut todo: Vec<(ItemDef, Option<u32>, &'static str)> = Vec::new();
        for step in steps {
            match step {
                Checked::Apply { def, value } => todo.push((def, Some(value), "apply")),
                Checked::Revert { def, from_run } => {
                    match before_value_from_record(&record, &from_run, &def.id) {
                        Some(before) => todo.push((def, before, "revert")),
                        None => return EXIT_RECORD_MISSING,
                    }
                }
            }
        }

        let mut failed = false;
        for (def, want, action) in todo {
            let Target::RegistryDword { key, name } = &def.target;
            // 1. いまの値をもう一度読む
            let before = match win::read_dword(key, name) {
                Ok(v) => v,
                Err(code) => {
                    failed = true;
                    let _ = append(&record, &json!({"run": plan.run_id, "time": now(), "item": def.id,
                        "action": action, "phase": "after", "result": "not_changed",
                        "reason": format!("could not read the current value (error {code})")}));
                    continue;
                }
            };
            // 2. 変える前の値を記録に書く。書けなかったら、この項目は変えない
            if append(&record, &json!({"run": plan.run_id, "time": now(), "item": def.id,
                "action": action, "phase": "before", "before": before, "want": want}))
            .is_err()
            {
                failed = true;
                continue;
            }
            // 3. 変える
            let wrote = match want {
                Some(v) => win::write_dword(key, name, v),
                None => win::delete_value(key, name),
            };
            // 4. 読み直して確かめる
            let after = win::read_dword(key, name);
            let ok = wrote.is_ok() && after == Ok(want);
            if !ok {
                failed = true;
            }
            let line = json!({"run": plan.run_id, "time": now(), "item": def.id, "action": action,
                "phase": "after", "result": if ok { "changed" } else { "failed" },
                "after": after.ok().flatten(),
                "error": wrote.err().or(after.err())});
            if append(&record, &line).is_err() {
                failed = true;
            }
        }
        if failed { EXIT_PARTIAL_FAILURE } else { EXIT_OK }
    }
}
