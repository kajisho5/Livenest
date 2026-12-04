# 変える・記録・元に戻す画面を確かめた記録（イシュー #11）

確認日：2026-12-04

## 見本用の結果で開いて撮影したもの

窓の中身（`dist`）をブラウザーで開き、アプリ本体への問い合わせだけを見本用の架空の結果に差し替えて撮った。ボタンとスイッチは、撮影のときに実際に押して進めた。アプリ本体には何も頼んでいないので、どの PC の設定も変わっていない。撮り方は `tests/look-only/shot.mjs`、架空の結果は `tests/look-only/samples.mjs` にある。項目の題・副作用・値の名前は `items/windows` の定義のまま。

```
npm run build
node tests/look-only/shot.mjs docs/verification/change
```

（このフォルダーには、#11 の画面の撮影だけを残した。一覧の撮影は `docs/verification/look-only` にある。）

| ファイル | 場面 |
|---|---|
| `change-chosen-ja.png`・`change-chosen-en.png` | 一覧で、変える項目を 3 つ選んだ |
| `change-confirm-ja.png`・`change-confirm-en.png` | 変える前の確かめ（見本 N6） |
| `change-result-partial-ja.png`・`change-result-partial-en.png` | 一部が変えられなかった（見本 N7） |
| `change-result-declined-ja.png`・`change-result-declined-en.png` | Windows が管理者の権限を与えなかったので、何も変えていない（見本 N8） |
| `record-ja.png`・`record-en.png` | 変えた記録（見本 N3）。PC全体の記録と利用者ごとの記録を、新しい順に 1 つに並べる |
| `record-empty-ja.png`・`record-empty-en.png` | まだ何も変えていない |
| `put-back-conflict-ja.png`・`put-back-conflict-en.png` | 戻す前の確かめ。Livenest が変えたあとに値が変わった項目がある（見本 N9） |
| `put-back-result-ja.png`・`put-back-result-en.png` | 「これも戻す」を入れて、3 つを戻した |

見本と並べたものは次のとおり（左が見本、右が撮影）。

| ファイル | 見本 | 撮影 |
|---|---|---|
| `compare-list.png` | `N1-Before.png` | `change-chosen-en.png` |
| `compare-confirm.png` | `N6-Confirm.png` | `change-confirm-en.png` |
| `compare-result-partial.png` | `N7-Result-Partial.png` | `change-result-partial-en.png` |
| `compare-result-declined.png` | `N8-Result-Declined-ja.png` | `change-result-declined-ja.png` |
| `compare-record.png` | `N3-Record.png` | `record-en.png` |
| `compare-conflict.png` | `N9-Conflict-ja.png` | `put-back-conflict-ja.png` |

撮るときに、行の右側・いちばん上の1文・下の帯が窓の幅からはみ出していないことも確かめている（はみ出していれば `shot.mjs` が失敗する）。スイッチを押したあとに入っていなければ、これも失敗にする。

## 見本と違うところ

- 一覧のスイッチは、最初は切ってある（見本 N1 では入っている）。利用者が選んだ項目だけを変えるため。スイッチは Livenest が変えられる項目にだけ出し、設定済みの項目には出さない
- 一覧の左下の「Where this advice comes from」の代わりに、「変えた記録」を置いた。根拠はこれまでどおり行を開くと見られる
- 結果の画面の「変えた 2 つを元に戻す」の代わりに、「記録を見る」を置いた。1 回の「変える」がPC全体の記録と利用者ごとの記録の 2 つに分かれることがあり、戻すのは記録の 1 回分ずつだから
- 記録の画面に「First look at this PC」（初めて見たとき）は出さない。見ただけのときは記録に書かない（設計書 6.3。記録は変えたときと戻したときだけ）
- 結果の画面の補足は「今日 10:12 に終えた。変えた項目は、変える前の値と一緒に記録にある。」にした。見本の「変えられなかったものも含めて、結果はすべて記録にある」は、記録に書けなかったので変えなかった項目には当てはまらない
- 失敗の理由は、Windows が返した文をそのまま出す（見本は「エラー 5：アクセスが拒否されました」のように整えていた）
