# macOS で値を読んだ記録（イシュー #13）

確認日：2026-12-04

## 何を確かめたか

GitHub Actions の使い捨ての仮想の Mac 4 種類で、`items/macos` の 11 項目をすべて読んだ。ふつうの権限で動かし、何も変えていない。

```
cargo test -p livenest-os-macos --test read_all -- --nocapture --test-threads=1
```

`.github/workflows/build.yml` の `mac-read` で動く。テストは次のことを確かめる。

- 値を読める 5 項目は「設定済み」「変えたほうがよい」「このOSには当てはまらない」のどれか。OSのバージョンが範囲の外なら「分からない」
- 手順だけの 6 項目は「手で行う」。OSのバージョンが範囲の外なら「分からない」
- OSのバージョンと PC の名前を読める

## 読んだ結果（コミット bd15686 の CI）

| 項目 | macos-15（Apple シリコン） | macos-26（Apple シリコン） | macos-15-intel | macos-26-intel |
|---|---|---|---|---|
| OSのバージョン | 15.8.2 | 26.7.2 | 15.7.9 | 26.6.1 |
| `mac.power.sleep-never-ac` | 0・設定済み | 0・設定済み | 0・設定済み | 0・設定済み |
| `mac.power.display-never-off-ac` | 0・設定済み | 0・設定済み | 0・設定済み | 0・設定済み |
| `mac.power.disk-never-off-ac` | 0・設定済み | 0・設定済み | 0・設定済み | 0・設定済み |
| `mac.power.power-nap-off` | 1・変えたほうがよい | 1・変えたほうがよい | 当てはまらない | 当てはまらない |
| `mac.power.restart-after-power-failure` | 当てはまらない | 当てはまらない | 0・変えたほうがよい | 0・変えたほうがよい |
| `mac.screen.screen-saver-off` | 手で行う | 分からない（範囲の外） | 手で行う | 分からない（範囲の外） |
| ほかの手順だけの 5 項目 | 手で行う | 手で行う | 手で行う | 手で行う |

どの値も M0 で同じ環境を手で確かめた値（`docs/verification/macos-items.md`）と同じ。Power Nap は Apple シリコンにだけ、停電のあとの起動は Intel にだけある。

スクリーンセーバーの項目は macOS 15 だけで確かめた（定義の `os.max_version` が 15）。macOS 26 では、手順が合っているか確かめていないので「分からない」と出し、手順は出さない（設計書 6.1・10章）。

## アプリの画面

`ci-macos-26.png` は、同じ CI の「macOS のアプリの組み立てと起動」で、アプリ本体を macOS 26 で起動して撮ったもの。PC の名前は GitHub Actions の仮想の Mac の名前。

- 見るだけのバージョンの見本（`N4-LookOnly.png`）と同じ形。用途の札と「変える」は出ない（macOS では見るだけ。設計書 6.2）
- 値は定義の `labels`・`unit` の言葉で出す（「Never」「On → Off」）
- 下の帯は「On this OS, this version only looks. Nothing on this PC has been changed.」

## 変える・戻すについて

macOS では、Livenest は値を変えない（設計書 6.2・6.5）。管理者の権限が要る電源の設定は手で行う項目で、手順に書いたコマンド（`sudo pmset …`）を変えて戻した実際の出力は、M0 の記録（`docs/verification/macos-items.md` の 4 章）にある。

## 確かめていないこと

- 本物の Mac。バッテリーのある Mac（電源の節が「AC Power」と「Battery Power」に分かれる）。日本語の macOS
- macOS 27（GitHub Actions に環境がない。範囲の外なので「分からない」と出る）
- 会社の管理（MDM）で決められた電源の設定
