# 見るだけの画面を確かめた記録（イシュー #8）

確認日：2026-12-04

## 見本用の結果で開いて撮影したもの

窓の中身（`dist`）をブラウザーで開き、アプリ本体への問い合わせだけを見本用の架空の結果に差し替えて撮った。撮り方は `tests/look-only/shot.mjs`、架空の結果は `tests/look-only/samples.mjs` にある。項目の題・理由・根拠は `items/windows` の定義のまま。値と状態だけが架空。

```
npm run build
node tests/look-only/shot.mjs docs/verification/look-only
```

| ファイル | 場面 |
|---|---|
| `should-change-ja.png`・`should-change-en.png` | 変えたほうがよい項目がある。読めない（権限・値がない）、当てはまらない、会社の管理、機材ごとの値も入れた |
| `should-change-open-ja.png`・`should-change-open-en.png` | 項目を開いて、理由と根拠を見る |
| `all-set-ja.png`・`all-set-en.png` | すべてが配信向けになっている |
| `some-unknown-ja.png`・`some-unknown-en.png` | 変えたほうがよい項目はないが、読めない項目がある |
| `problem-ja.png`・`problem-en.png` | 定義が決まりに合わず、一覧を作れない |

見本と並べたものは次のとおり（左が見本、右が撮影）。

| ファイル | 見本 | 撮影 |
|---|---|---|
| `compare-should-change.png` | `N4-LookOnly.png` | `should-change-en.png` |
| `compare-open.png` | `N5-LookOnly-Source.png` | `should-change-open-ja.png` |
| `compare-all-set.png` | `N2-After.png` | `all-set-en.png` |
| `compare-some-unknown.png` | `N4-LookOnly.png` | `some-unknown-en.png` |

`all-set` と `some-unknown` の撮影（英語・日本語）にはアンバー（#FFB020）と赤（#FF4D4D）に近い色の点が 1 つもないことを数えて確かめた。比べるために数えた `should-change-en.png` には、アンバーの点が 3806 あった。

撮るときに、行の右側・いちばん上の1文・下の文が窓の幅からはみ出していないことも確かめている（はみ出していれば `shot.mjs` が失敗する）。

## アプリ本体を起動して撮ったもの

GitHub Actions で、アプリを組み立てて起動し、画面を撮った（https://github.com/kajisho5/Livenest/actions/runs/47286821290 、コミット 9d95c9b）。

| ファイル | 分かったこと |
|---|---|
| `ci-windows.png` | Windows Server 2025 の仮想のPC（`windows-latest`）で、本物の値を読んで一覧が出た。ネットワーク アダプターは機材ごとに並び、当てはまらない機材は「Does not apply to this PC」と出た。行の上の白い札は、マウスが重なったときの説明 |
| `ci-macos.png` | macOS では「一覧を作れませんでした」と出た（OS のバージョンを読む部分がまだない） |

この撮影で、一覧のスクロールバーが明るく目立っていたので、暗い色にした（`src/index.css` の `.list-scroll`）。

## 見本（N4・N5）と違うところ

- 並びは「値を読む項目 → 当てはまらない項目 → 手で行う項目」で、その中は `id` の順にした（`src-tauri/src/look.rs`）。見本の並びは場面を見せるために選んだもので、決まりではない
- 権限がなくて機材の一覧を作れない項目（ネットワーク アダプター）は、機材を並べずに、項目の行に「読めない（管理者の権限が要る）」とだけ出す。Windows の読む口は欠けた一覧を「読めた」と出さないように、権限がないときは機材の一覧を作らない

## 確かめていないこと

- 本物のPCでの見た目と値。GitHub Actions の Windows で、アプリを入れて起動し、撮影している（`screens-Windows` の成果物）。ただし仮想のPCなので、音の機材などの値は出ない
- 日本語の Windows での見た目。言葉は OS の言語で選ぶ（日本語なら日本語、ほかは英語）
- 根拠の URL を押したときに、OS のブラウザーで開くこと（Windows・macOS の実機では押していない）
- macOS では OS のバージョンを読む部分がまだないので、一覧を作らずに「一覧を作れませんでした」と出る（GitHub Actions の macOS の撮影で確かめた。値を読むのはイシュー #9 から先）
