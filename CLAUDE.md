# Livenest

配信機・映像送出機にするPC（Windows・Mac）の設定を、項目ごとに確かめて整えるソフト。いまの値を見せ、選んだ項目だけを変え、変える前の値を書き残し、元に戻せる。

設計書とデザインは承認済み（2026-12-04）。実装は 2026-12-04 に「GO」が出た。**`ROADMAP.md` の順に進める。**

## 最初に読むもの

1. `docs/design.ja.md`（設計書。迷ったらここが正）
2. `DESIGN.md`（見た目の決まり）と `docs/design/screens/`（画面の見本。見た目はここが正）
3. `ROADMAP.md`（順番と、いまどこか）
4. 取り組むイシューの本文（「やらないこと」まで読む）

## 守ること

- **選ばれた項目だけを変える。** 利用者が選んで「変える」を押した項目以外は、何も変えない。起動しただけ、見ただけでは何も変わらない
- **変える前に書き残す。** 変える前の値を記録に書けなかったら、その項目は変えない
- **元に戻せない項目は自動で変えない。** 手で行う項目として、手順を見せるだけにする
- **推測で埋めない。** いまの値は「読めた」か「読めなかった」。読めなかったものを「設定済み」と出さない
- **項目には根拠URLと確認日が必須。** 文言は根拠が言っている範囲まで。根拠のない項目は入れない
- **通信しない。** PCの情報を外へ送らない。利用状況の送信、自動更新の確認はしない
- **管理者の権限は変える瞬間だけ。** 見るだけなら権限を求めない
- **項目以外のことをしない。** アプリの導入・削除、ドライバーの導入、OSの入れ直し、アカウントの作成はしない。頼まれていない機能・他サービス連携も足さない
- **ごまかさない。** テストを通すためだけのエラーの握りつぶし、雑な代用品、型のごまかしは禁止。原因を直す
- 設計書にない判断が必要になったら、作り進めずにイシューへ質問を書いて止まる
- サンプル・テストデータは架空の名前（Streaming PC 01、サンプル会場A、Delta Capture 4K）
- 文章では「版」を使わず「バージョン」と書く
- 日本語の文（画面の文言、項目の文、説明書、設計書）を書いたり直したりしたら、yomiyasu（https://github.com/nanaism/yomiyasu ）の手順で見直す。意味・条件・言い切りの強さは変えない
- git のコミットの作者メールは `info@seventh-well.com`

## つくり

- `crates/core`：項目の定義の読み込み、いまの値との比べ方、変える計画、記録、元に戻す計画、報告。OSに依らずテストできる。判断はすべてここ
- `crates/os-windows`・`crates/os-macos`：値を読む・書く。中核が決めたことを実行するだけ
- `src-tauri`：窓。中核を呼ぶだけ
- `src`：窓の中身（React）
- `items`：項目の定義（JSON）
- `assets/logo`：ロゴとアプリのアイコン
- `docs`：設計書、画面の見本、検証の記録
- `site`：紹介のページ（LP。Astro で組み立て、GitHub Pages に出す。設計書 12 章）
- `tests/look-only`：窓の中身を見本用の架空の結果で開いて撮影する。製品には入らない

## 確かめ方

- `cargo test -p livenest-core`
- `cargo clippy -p livenest-core -p livenest-os-windows -p livenest-os-macos --all-targets -- -D warnings`
- `npm run build`（型の検査と、窓の中身の組み立て）
- アプリ本体（`src-tauri`）は Linux では組み立てられない。`rustup target add x86_64-pc-windows-msvc` のあと `cargo clippy -p livenest --target x86_64-pc-windows-msvc -- -D warnings` で検査する
- アプリ本体の組み立て、起動の確認、撮影は GitHub Actions（`.github/workflows/build.yml`。Windows・macOS）で行う。撮影は `screens-Windows`・`screens-macOS` という名前の成果物に入る
- 紹介のページは `cd site && npm ci && npm run build` で組み立て、`node scripts/shoot.mjs <出力先>` で撮れる。アプリの窓を変えたら `site/scripts/screens.mjs` で窓の画像を撮り直す
- 画面を変えたら実際に開いて撮影して確認する。窓の中身だけなら `npm run build` のあと `node tests/look-only/shot.mjs <出力先>` で撮れる

## リリース

`Cargo.toml` と `package.json` のバージョンを揃えて上げ、`docs/release-notes/<バージョン>.md` を書く。main に入ると、そのバージョンの札（タグ）がまだ無いときだけ自動でリリースされる。メジャーバージョンは自動では上げない。

- バージョン 0.0.0 は「まだ出さない」の印。0.0.0 のあいだは main に入ってもリリースしない。0.1.0 に上げるのは ROADMAP の M1 が終わったとき
- 1.0 より前のバージョンは先行公開（pre-release）として出る
