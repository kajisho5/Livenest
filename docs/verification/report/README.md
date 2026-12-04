# 報告の書き出しを確かめた記録（イシュー #14）

確認日：2026-12-04

形式はイシュー #14 に書いた案のとおり（https://github.com/kajisho5/Livenest/issues/14#issuecomment-7409567387 ）。利用者から「自動で承認して進めてよい」と言われていたので、この案で作った。

## 報告の見本

架空の PC（Streaming PC 01、機種は Sample Maker SP-01）の読んだ結果と記録から、中核（`crates/core/src/report.rs`）で作った。作り方は `crates/core/tests/report.rs` にある。

```
LIVENEST_REPORT_SAMPLE_DIR=<出力先> cargo test -p livenest-core --test report write_samples
```

| ファイル | 中身 |
|---|---|
| `report-sample-ja.html`・`report-sample-en.html` | 人が読む報告。画面と同じ言葉で書く |
| `report-sample-ja.png`・`report-sample-en.png` | 上の HTML をブラウザーで開いて撮ったもの |
| `report-sample.json` | 機械が読む報告 |

見本の中で確かめられること。

- ネットワーク アダプターは「分からない（管理者の権限が要る）」、高速スタートアップは「分からない（値が入っていない）」のまま。「設定済み」にしていない
- 会社の管理で決められた値（スリープ）は「設定済み。会社の管理で決められている」
- 画面ごとの拡大率は画面ごとの値を出す
- 変えた履歴はPC全体の記録と利用者ごとの記録を合わせて新しい順。日時はその PC の時刻（見本では UTC+09:00）
- 変えたのに狙った値にならず、前の値に戻した項目は「前の値に戻した」と理由を出す

## 窓の中の「報告を書き出す」

`report-saved-ja.png`・`report-saved-en.png` は、窓の中身を見本用の架空の結果で開き、「報告を書き出す」を押したあとの画面（`tests/look-only`）。保存の画面は OS のものなので、ここでは出ない。書いた場所を下の帯に出す。長いときは途中で切り、全体は指を重ねると出る。

## テストで確かめていること

`crates/core/tests/report.rs`

- `an_unknown_item_stays_unknown_in_both_formats`：読めなかった項目は JSON では `"state": "unknown"` と理由、HTML では「分からない（理由）」。その行に「設定済み」は出ない
- `an_out_of_range_item_is_unknown_not_set`：確かめた OS の範囲の外ではどの項目も「分からない」
- `values_facts_and_history_are_written`：PC のこと、値、会社の管理、機材ごとの値、2 か所の記録が入る
- `unread_facts_and_broken_records_are_said_as_they_are`：機種が読めなければ「読めなかった（理由）」。壊れた記録は、壊れていることと理由を書き、読めた記録はそのまま入れる
- `html_escapes_everything_and_loads_nothing_from_outside`：PC の名前・機材の名前・読めなかった理由にタグのような文字があっても、タグにならない。外の書体・画像・スクリプトを読まない

機種の読み取りは GitHub Actions の Windows（`crates/os-windows/tests/read_all.rs` の `the_model_is_read`）と Mac（`crates/os-macos/tests/read_all.rs`）で確かめる。コミット 788212f の CI で読めた値は次のとおり。

| 環境 | 機種 |
|---|---|
| Windows（アプリの組み立てと起動のジョブ） | Microsoft Corporation Virtual Machine |
| macos-15（Apple シリコン） | VirtualMac2,1 |
| macos-26（Apple シリコン） | VirtualMac2,1 |
| macos-15-intel | Macmini6,2 |
| macos-26-intel | Macmini6,2 |

`ci-macos-26.png` は、同じ CI でアプリ本体を macOS 26 で起動して撮ったもの。下の帯の右に「Write a report」が出る。

## 確かめていないこと

- 本物の PC での、OS の保存の画面と書き出し
- 印刷したときの見た目
