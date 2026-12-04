//! 自動確認の道具：GitHub Actions の Windows（使い捨ての環境）で、変える → 確かめる → 戻すを回す（イシュー #10）。
//!
//! 製品には入らない（`examples` は組み立てたアプリに含まれない）。利用者や開発者の PC では動かさない。
//! 手順は `scripts/verify/write/run-windows.ps1` にある。
//!
//! - `read <id>...`：いまの値を読む
//! - `plan <file> <session> change <id>...`：変える計画ファイルを書く（値は定義の配信向けの値）
//! - `plan <file> <session> revert <reverts> <id>[=<見た値の JSON>]...`：戻す計画ファイルを書く
//! - `raw <file> <JSON>`：決まりに合わない計画ファイルを、そのまま書く（拒まれることを確かめるため）
//! - `launch <helper> <file> [<sha256>]`：権限つきの部分を `runas` で起動する（アプリと同じ起動のしかた）
//! - `user-change <record> <session> <id>...`：利用者ごとの項目を、権限なしで変える（アプリが行うのと同じ順）
//! - `user-revert <record> <session> <reverts>`：利用者ごとの項目を、記録から戻す

fn main() {
    std::process::exit(windows_only::run());
}

#[cfg(not(windows))]
mod windows_only {
    pub fn run() -> i32 {
        eprintln!("try_write runs only on Windows");
        2
    }
}

#[cfg(windows)]
mod windows_only {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    use livenest_core::compare::{check, Reader, Reading};
    use livenest_core::helper::{
        sha256_hex, ChangeRequest, HelperExit, HelperPlan, RevertRequest, SCHEMA,
    };
    use livenest_core::items::ItemSet;
    use livenest_core::plan::{execute, make_plan, Selection, Session};
    use livenest_core::record::{utc_time, FileRecord, History};
    use livenest_core::revert::{execute_revert, plan_revert, RevertTarget};
    use livenest_os_windows::{launch_helper, os_version, Launch, WindowsReader, WindowsWriter};
    use serde_json::Value;

    fn items() -> ItemSet {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../items/windows");
        let mut files = Vec::new();
        for entry in fs::read_dir(&dir).expect("items/windows") {
            let path = entry.expect("entry").path();
            if path.extension().is_some_and(|e| e == "json") {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                files.push((name, fs::read_to_string(&path).expect("a definition")));
            }
        }
        ItemSet::load(files.iter().map(|(n, t)| (n.as_str(), t.as_str())))
            .expect("the definitions follow the rules")
    }

    fn session(id: &str) -> Session {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_secs();
        Session {
            id: id.to_string(),
            time: utc_time(seconds),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }

    pub fn run() -> i32 {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        match args.as_slice() {
            ["read", ids @ ..] => read(ids),
            ["plan", file, id, "change", ids @ ..] => {
                let items = items();
                let requests = ids
                    .iter()
                    .map(|i| ChangeRequest {
                        item: i.to_string(),
                        value: items
                            .items()
                            .iter()
                            .find(|x| x.id == *i)
                            .map(|x| x.want.value.clone())
                            .unwrap_or(Value::Null),
                        seen: None,
                    })
                    .collect();
                write_plan(
                    file,
                    &HelperPlan::Change {
                        schema: SCHEMA,
                        session: id.to_string(),
                        items: requests,
                    },
                )
            }
            ["plan", file, id, "revert", reverts, ids @ ..] => {
                let requests = ids
                    .iter()
                    .map(|i| match i.split_once('=') {
                        Some((item, seen)) => RevertRequest {
                            item: item.to_string(),
                            seen: Some(serde_json::from_str(seen).expect("seen is JSON")),
                        },
                        None => RevertRequest {
                            item: i.to_string(),
                            seen: None,
                        },
                    })
                    .collect();
                write_plan(
                    file,
                    &HelperPlan::Revert {
                        schema: SCHEMA,
                        session: id.to_string(),
                        reverts: reverts.to_string(),
                        items: requests,
                    },
                )
            }
            ["raw", file, json] => {
                fs::write(file, json.as_bytes()).expect("write the plan");
                println!("{file}: sha256 {}", sha256_hex(json.as_bytes()));
                0
            }
            ["launch", helper, file] => launch(helper, file, None),
            ["launch", helper, file, sha] => launch(helper, file, Some(sha)),
            ["user-change", record, id, ids @ ..] => user_change(record, id, ids),
            ["user-revert", record, id, reverts] => user_revert(record, id, reverts),
            _ => {
                eprintln!("see the comment at the top of try_write.rs for the commands");
                2
            }
        }
    }

    fn read(ids: &[&str]) -> i32 {
        let items = items();
        let mut reader = WindowsReader::new();
        for id in ids {
            match items.items().iter().find(|i| i.id == *id) {
                Some(item) => match reader.read(item) {
                    Reading::Single(result) => println!("{id} = {result:?}"),
                    Reading::Devices(list) => println!("{id} = {} devices", list.len()),
                },
                None => println!("{id} = (no such item)"),
            }
        }
        0
    }

    fn write_plan(file: &str, plan: &HelperPlan) -> i32 {
        let text = serde_json::to_string(plan).expect("a plan is JSON");
        fs::write(file, text.as_bytes()).expect("write the plan");
        println!("{file}: {text}");
        println!("{file}: sha256 {}", sha256_hex(text.as_bytes()));
        0
    }

    fn launch(helper: &str, file: &str, sha: Option<&str>) -> i32 {
        let bytes = fs::read(file).expect("read the plan");
        let hash = sha.map_or_else(|| sha256_hex(&bytes), str::to_string);
        println!("launch: runas {helper} --plan {file} --sha256 {hash}");
        match launch_helper(&PathBuf::from(helper), &PathBuf::from(file), &hash, 120_000) {
            Launch::Exited { code } => {
                let meaning = HelperExit::from_code(code as i32)
                    .map_or_else(|| "unknown".to_string(), |e| format!("{e:?}"));
                println!("launch: helper exit = {code} ({meaning})");
                code as i32
            }
            Launch::NotStarted { error } => {
                println!(
                    "launch: NOT STARTED (ShellExecuteExW failed, GetLastError = {error}). The helper did not run; nothing was changed."
                );
                30
            }
            Launch::StillRunning => {
                println!("launch: the helper is still running after 120 s");
                31
            }
            Launch::NoExitCode { error } => {
                println!("launch: the helper ran, but its exit code could not be read ({error})");
                32
            }
        }
    }

    fn user_change(record: &str, id: &str, ids: &[&str]) -> i32 {
        let items = items();
        let os = os_version().expect("the Windows version");
        let mut reader = WindowsReader::new();
        let checked = check(&items, &os, None, &mut reader);
        let selected: Vec<Selection> = ids
            .iter()
            .map(|i| Selection {
                item: i.to_string(),
                device: None,
            })
            .collect();
        let plan = make_plan(&checked, &selected);
        for refused in &plan.refused {
            println!("{}: not planned ({:?})", refused.item, refused.why);
        }
        let report = execute(
            &plan,
            &session(id),
            &mut reader,
            &mut WindowsWriter::new(),
            &mut FileRecord::new(record),
        );
        print_report(&report)
    }

    fn user_revert(record: &str, id: &str, reverts: &str) -> i32 {
        let items = items();
        let mut store = FileRecord::new(record);
        let text = livenest_core::record::RecordStore::read_all(&mut store).expect("record");
        let history = History::parse(&text).expect("the record is not broken");
        let mut reader = WindowsReader::new();
        let plan = plan_revert(
            &items,
            &history,
            &RevertTarget::Session(reverts.to_string()),
            &mut reader,
        )
        .expect("a revert plan");
        for step in &plan.steps {
            println!("{}: {:?} (now {:?})", step.item_id, step.state, step.now);
        }
        let report = execute_revert(
            &plan,
            &session(id),
            &mut reader,
            &mut WindowsWriter::new(),
            &mut store,
        );
        print_report(&report)
    }

    fn print_report(report: &livenest_core::plan::Report) -> i32 {
        if let Some(why) = &report.not_started {
            println!("not started: {why:?}");
            return 1;
        }
        let mut ok = true;
        for item in &report.items {
            println!(
                "{}: {:?} (result recorded: {})",
                item.item, item.outcome, item.result_recorded
            );
            ok &= item.outcome == livenest_core::plan::Outcome::Changed;
        }
        if ok {
            0
        } else {
            1
        }
    }
}
