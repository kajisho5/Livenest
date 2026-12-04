# 権限の求め方と、記録の置き場所の検証（イシュー #3）

検証用の使い捨ての試作。製品のコードではない。結果と決めたことは `docs/verification/elevation.md` にある。

- `proto/`：試作（Rust）。`proto-app` がアプリ本体の役、`proto-helper` が権限つきの部分の役
- `plans/`：試す計画。正しいものと、拒まれるべきもの
- `run-windows.ps1`・`run-macos.sh`：実験の手順

動かすのは GitHub Actions（`.github/workflows/verify-elevation.yml`）だけにする。手順は、利用者を作り、UAC の設定を一時的に変え、`%ProgramData%\Livenest` や `/Library/Application Support/Livenest` を作って消す。手元のPCでは動かさないこと。

計画の検査だけなら、どのOSでも `proto/` で `cargo test` を動かせる。
