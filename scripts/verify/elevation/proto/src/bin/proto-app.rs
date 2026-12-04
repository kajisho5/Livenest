//! アプリ本体の役（検証用の試作）。ふつうの権限で動き、権限つきの部分を呼ぶ。

#[cfg(not(windows))]
fn main() {
    eprintln!("proto-app runs on Windows only");
    std::process::exit(2);
}

#[cfg(windows)]
fn main() {
    std::process::exit(imp::run());
}

#[cfg(windows)]
mod imp {
    use elevation_proto::win::{self, LaunchOutcome};
    use elevation_proto::*;
    use std::fs::OpenOptions;
    use std::io::Write;
    use std::path::PathBuf;

    fn arg_after(args: &[String], flag: &str) -> Option<String> {
        args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned()
    }

    fn os_err(e: &std::io::Error) -> String {
        match e.raw_os_error() {
            Some(code) => format!("DENIED (os error {code})"),
            None => format!("FAILED ({e})"),
        }
    }

    pub fn run() -> i32 {
        let args: Vec<String> = std::env::args().skip(1).collect();
        match args.first().map(String::as_str) {
            Some("whoami") => {
                println!("elevated = {:?}", win::is_elevated());
                println!("integrity = {:#x?}", win::integrity_rid());
                0
            }
            Some("read-reg") => {
                for def in embedded_definitions().items {
                    let Target::RegistryDword { key, name } = &def.target;
                    println!("{} = {:?}", def.id, win::read_dword(key, name));
                }
                0
            }
            Some("try-write-reg") => {
                // ふつうの権限のまま、守られた場所へ書いてみる。
                let def = &embedded_definitions().items[0];
                let Target::RegistryDword { key, name } = &def.target;
                match win::write_dword(key, name, 1) {
                    Ok(()) => { println!("write HKLM\\{key}\\{name}: WROTE"); 1 }
                    Err(code) => { println!("write HKLM\\{key}\\{name}: DENIED (error {code})"); 0 }
                }
            }
            Some("read-record") => {
                let path = win::record_dir().expect("ProgramData").join(win::RECORD_FILE_NAME);
                match std::fs::read_to_string(&path) {
                    Ok(text) => { print!("{text}"); 0 }
                    Err(e) => { println!("read {}: {}", path.display(), os_err(&e)); 1 }
                }
            }
            Some("try-write-record") => {
                // ふつうの権限のまま、記録の入れ物へ書いてみる。1つでも通ったら失敗（終了コード 1）。
                let dir = win::record_dir().expect("ProgramData");
                let record = dir.join(win::RECORD_FILE_NAME);
                let mut wrote_any = false;
                let mut report = |what: &str, r: std::io::Result<()>| match r {
                    Ok(()) => { println!("{what}: WROTE"); wrote_any = true; }
                    Err(e) => println!("{what}: {}", os_err(&e)),
                };
                report("append to changes.jsonl", OpenOptions::new().append(true).open(&record)
                    .and_then(|mut f| f.write_all(b"{\"forged\":true}\n")));
                report("overwrite changes.jsonl", std::fs::write(&record, b"{}"));
                report("create a new file", std::fs::write(dir.join("planted.txt"), b"x"));
                report("create a subfolder", std::fs::create_dir(dir.join("planted")));
                report("rename changes.jsonl", std::fs::rename(&record, dir.join("moved.jsonl")));
                report("delete changes.jsonl", std::fs::remove_file(&record));
                if wrote_any { 1 } else { 0 }
            }
            Some("spawn-direct") => {
                // ふつうの起動（CreateProcess）で、権限つきの部分を直接起動してみる。
                let helper = PathBuf::from(arg_after(&args, "--helper").expect("--helper"));
                match std::process::Command::new(&helper).status() {
                    Ok(s) => { println!("direct start: STARTED, exit = {:?}", s.code()); 0 }
                    Err(e) => { println!("direct start: NOT STARTED (os error {:?}: {e})", e.raw_os_error()); 40 }
                }
            }
            Some("launch") => {
                let helper = PathBuf::from(arg_after(&args, "--helper").expect("--helper"));
                let plan = arg_after(&args, "--plan").expect("--plan");
                // --hash-from は検証専用。「確かめたあとで計画ファイルを差し替えられた」場面を作る。
                let hash_src = arg_after(&args, "--hash-from").unwrap_or_else(|| plan.clone());
                let hash = sha256_hex(&std::fs::read(&hash_src).expect("read plan"));
                let params = format!("--plan \"{plan}\" --sha256 {hash}");
                println!("launch: runas {} {params}", helper.display());
                match win::launch_elevated(&helper, &params, 60_000) {
                    LaunchOutcome::NotStarted { last_error } => {
                        println!("launch: NOT STARTED (ShellExecuteEx failed, GetLastError = {last_error}). The helper did not run; nothing was changed.");
                        30
                    }
                    LaunchOutcome::TimedOut => { println!("launch: helper did not finish in 60 s"); 31 }
                    LaunchOutcome::Exited { code } => {
                        println!("launch: helper exit = {code} ({})", exit_meaning(code as i32));
                        code as i32
                    }
                }
            }
            _ => {
                eprintln!("usage: proto-app whoami|read-reg|try-write-reg|read-record|try-write-record|spawn-direct|launch");
                2
            }
        }
    }
}
