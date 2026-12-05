//! Livenest の権限つきの部分（設計書 6.5、イシュー #10）。
//!
//! アプリが「変える」を確かめて進めたときだけ、OS の権限の確認（UAC）を通して起動される。
//!
//! 1. 引数は `--plan <計画ファイル> --sha256 <指紋>` だけ
//! 2. 管理者の権限で動いていなければ、何もしない
//! 3. 計画ファイルを1回だけ読み、指紋を確かめ、実行ファイルの中の定義と照らす。1つでも外れたら計画ごと拒む
//! 4. 記録の入れ物を確かめる（違えば使わない）
//! 5. 中核の順（もう一度読む → 記録に前の値を書く → 変える → 読み直して確かめる）で行う
//!
//! 結果は終了コード（`livenest_core::helper::HelperExit`）と記録で返す。
//! 窓は出さない。下の出力は自動確認でこの実行ファイルを直接動かしたときに読むためのもの。

use livenest_core::helper::HelperExit;

#[cfg_attr(not(windows), allow(dead_code))]
mod embedded {
    include!(concat!(env!("OUT_DIR"), "/items.rs"));
}

fn main() {
    let exit = run();
    println!("exit = {} ({exit:?})", exit.code());
    std::process::exit(exit.code());
}

#[cfg(not(windows))]
fn run() -> HelperExit {
    eprintln!("livenest-helper runs only on Windows");
    HelperExit::OsProblem
}

#[cfg(windows)]
fn run() -> HelperExit {
    use std::io::Read;
    use std::time::{SystemTime, UNIX_EPOCH};

    use livenest_core::helper::{parse_plan, run_plan, MAX_PLAN_BYTES};
    use livenest_core::items::ItemSet;
    use livenest_core::record::{utc_time, FileRecord};
    use livenest_os_windows::{
        ensure_machine_record_folder, is_elevated, machine_record_folder, os_version,
        FolderProblem, WindowsReader, WindowsWriter, RECORD_FILE_NAME,
    };

    // 1. 引数
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (plan_path, sha256) = match args.as_slice() {
        [p, path, s, hash] if p == "--plan" && s == "--sha256" => (path.clone(), hash.clone()),
        _ => {
            println!("usage: livenest-helper --plan <file> --sha256 <hex>");
            return HelperExit::BadArguments;
        }
    };

    // 2. 権限
    match is_elevated() {
        Ok(true) => {}
        Ok(false) => return HelperExit::NotElevated,
        Err(why) => {
            println!("cannot tell whether this process is elevated: {why}");
            return HelperExit::NotElevated;
        }
    }

    // 3. 計画を1回だけ読む。読んだ中身で指紋を確かめるので、読んだあとで差し替えられても関係ない
    let mut bytes = Vec::new();
    let read = std::fs::File::open(&plan_path)
        .and_then(|file| file.take(MAX_PLAN_BYTES as u64 + 1).read_to_end(&mut bytes));
    if let Err(e) = read {
        println!("cannot read the plan {plan_path}: {e}");
        return HelperExit::BadArguments;
    }
    let plan = match parse_plan(&bytes, &sha256) {
        Ok(plan) => plan,
        Err(rejected) => {
            println!("refused: {rejected}");
            return rejected.exit();
        }
    };
    let items = match ItemSet::load(embedded::ITEMS.iter().copied()) {
        Ok(items) => items,
        Err(problems) => {
            for problem in problems {
                println!("definition: {problem}");
            }
            return HelperExit::DefinitionsBroken;
        }
    };
    let os = match os_version() {
        Ok(os) => os,
        Err(why) => {
            println!("cannot read the Windows version: {why}");
            return HelperExit::OsProblem;
        }
    };
    if let Err(rejected) = livenest_core::helper::check_plan(&items, &os, &plan) {
        // 記録の入れ物に触る前に拒む
        println!("refused: {rejected}");
        return rejected.exit();
    }

    // 4. 記録の入れ物
    let folder = match machine_record_folder() {
        Ok(folder) => folder,
        Err(problem) => {
            println!("cannot find the record folder: {problem:?}");
            return HelperExit::OsProblem;
        }
    };
    match ensure_machine_record_folder(&folder) {
        Ok(()) => {}
        Err(FolderProblem::Unsafe(found)) => {
            println!(
                "refused: {} has an unexpected owner or access list: {found}",
                folder.display()
            );
            return HelperExit::RecordFolderUnsafe;
        }
        Err(FolderProblem::Os(why)) => {
            println!("cannot prepare {}: {why}", folder.display());
            return HelperExit::OsProblem;
        }
    }
    let mut store = FileRecord::new(folder.join(RECORD_FILE_NAME));

    // 5. 行う
    let time = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(since) => utc_time(since.as_secs()),
        Err(e) => {
            println!("the clock is before 1970: {e}");
            return HelperExit::OsProblem;
        }
    };
    let result = run_plan(
        &items,
        &os,
        &plan,
        &time,
        env!("CARGO_PKG_VERSION"),
        &mut WindowsReader::new(),
        &mut WindowsWriter::new(),
        &mut store,
    );
    match result {
        Ok(done) => {
            if let Some(why) = &done.report.not_started {
                println!("not started: {why:?}");
            }
            for refused in &done.refused {
                println!("{}: not planned ({:?})", refused.item, refused.why);
            }
            for item in &done.report.items {
                println!(
                    "{}: {:?} (result recorded: {})",
                    item.item, item.outcome, item.result_recorded
                );
            }
            done.exit
        }
        Err(rejected) => {
            println!("refused: {rejected}");
            rejected.exit()
        }
    }
}

#[cfg(test)]
mod tests {
    use livenest_core::helper::helper_may_change;
    use livenest_core::items::{ItemSet, OsVersion};

    /// 取り込んだ定義が読み込め、権限つきで変えてよい項目が入っている。
    #[test]
    fn the_embedded_definitions_load() {
        let items = ItemSet::load(super::embedded::ITEMS.iter().copied()).unwrap();
        assert_eq!(items.items().len(), super::embedded::ITEMS.len());
        let os = OsVersion::Windows { build: 26100 };
        let allowed = items
            .items()
            .iter()
            .filter(|i| helper_may_change(i, &os).is_ok())
            .count();
        assert_eq!(allowed, 9);
    }
}
