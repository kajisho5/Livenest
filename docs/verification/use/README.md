# 用途の組と、手で行う項目の画面を確かめた記録（イシュー #12）

確認日：2026-12-04

## 見本用の結果で開いて撮影したもの

窓の中身（`dist`）をブラウザーで開き、アプリ本体への問い合わせだけを見本用の架空の結果に差し替えて撮った。用途の札とスイッチは、撮影のときに実際に押した。アプリ本体には何も頼んでいないので、どの PC の設定も変わっていない。撮り方は `tests/look-only/shot.mjs`、架空の結果は `tests/look-only/samples.mjs` にある。項目の題・手順・理由・根拠は `items/windows` の定義のまま。

```
npm run build
node tests/look-only/shot.mjs <出力先>
```

（このフォルダーには、#12 の画面の撮影だけを残した。）

| ファイル | 場面 |
|---|---|
| `use-chosen-ja.png`・`use-chosen-en.png` | 「映像送出機」を選んだ一覧（見本 N10）。組に入り、変えたほうがよい項目のスイッチが入る。スクリーンセーバーのスイッチは、撮影のときに 1 つ切った |
| `use-steps-ja.png`・`use-steps-en.png` | Livenest が確かめられない手で行う項目を開いた（見本 N11） |
| `use-steps-check-ja.png`・`use-steps-check-en.png` | Livenest が値を読める手で行う項目を開いた。「読み直す」がある（見本 N12） |

見本と並べたものは次のとおり（左が見本、右が撮影）。

| ファイル | 見本 | 撮影 |
|---|---|---|
| `compare-use.png` | `N10-Use-ja.png` | `use-chosen-ja.png` |
| `compare-steps.png` | `N11-Steps-ja.png` | `use-steps-ja.png` |
| `compare-steps-check.png` | `N12-Steps-Check.png` | `use-steps-check-en.png` |

撮るときに、行の右側・いちばん上の1文・下の帯が窓の幅からはみ出していないことを確かめている（はみ出していれば `shot.mjs` が失敗する）。スイッチを押したあとに思ったとおり入っていない、または切れていないときも失敗にする。

## 組を選んでも値が変わらないこと

`crates/core/tests/flow.rs` で確かめている。

- `choosing_a_use_changes_nothing`：3 つの組をそれぞれ選んでも、作り物の PC の値は変わらず、書く口・権限つきの部分・記録のどれも使わない
- `a_use_picks_only_items_that_can_be_changed`：組で入れるのは、変えたほうがよいと読めて、選べば計画に入る項目だけ。設定済み・分からない・手で行う項目は入れない
- `use_values_of_automatic_items_equal_the_wanted_value`：自動で変える項目では、組の値は定義の配信向けの値と同じ（変える流れと権限つきの部分は、定義の配信向けの値だけを書くため）

## 見本と違うところ

- 見本は 8 項目に絞って描いた。撮影は Windows の定義 22 項目すべてを並べるので、数と並びが見本と違う
- 根拠を開いたとき、根拠ごとに「根拠が言っていること」の文も出す（一覧の見本 N5 と同じ）。見本 N11・N12 では省いていた
- 用途の札は、Livenest が設定を変えられる OS でだけ出す（いまは Windows だけ）
