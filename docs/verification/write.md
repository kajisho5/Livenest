# Windows で値を書く検証の記録

イシュー #10 の記録。確認日：2026-12-04。

自動で変える Windows の 7 項目を、GitHub Actions の使い捨ての Windows で「変える → 読み直して確かめる → 戻す」の順に回した。あわせて、次の 3 つも確かめた。

- 決まりに合わない計画を、権限つきの部分が拒むこと
- 権限の確認が断られたとき、何も変わらないこと
- 戻す前に人が値を変えていたとき、確かめないまま上書きしないこと

手順は `scripts/verify/write/run-windows.ps1`、ワークフローは `.github/workflows/verify-write.yml`。開発者や利用者のPCでは回していない。

## 1. まとめ

- 2 つの環境の両方で、全 49 か所の確認が通った（失敗 0）
- 自動で変える 7 項目すべてで、変えた・戻したを読み直して確かめた（3 章）
- 決まりに合わない計画 9 種類と、引数の誤り 1 種類を、すべて拒んだ。どれも、設定と記録は変わらなかった（4 章）
- 権限の確認が断られたとき、権限つきの部分は動かず、設定と記録は変わらなかった（6 章）。ただし、確かめられたのは「決まりで自動で断る」場合だけ。人が「いいえ」を押す場合は確かめていない（8 章）
- 実機（本物のPC）ではまだ確かめていない

## 2. 確かめた環境

実際に動かした記録：https://github.com/kajisho5/Livenest/actions/runs/47294332282 （コミット 504bfdc）

| 名前 | Windows | 権限の確認の設定 |
|---|---|---|
| windows-latest | Windows Server 2025 Datacenter 10.0.26100（64 ビット） | EnableLUA = 1、ConsentPromptBehaviorAdmin = 0、ConsentPromptBehaviorUser = 3 |
| windows-11-arm | Windows 11 Enterprise 10.0.26200（ARM 64 ビット） | 同じ |

- `ConsentPromptBehaviorAdmin = 0` は「管理者は確認の画面なしで権限を上げる」設定。GitHub Actions の Windows はこの設定なので、確認の画面は出ない
- 権限つきの部分は `C:\Program Files\LivenestVerifyWrite\` に置いた。管理者しか書き込めない場所
- 権限つきの部分は毎回 `ShellExecuteExW` の `runas` で起動した。アプリから起動するときと同じ口
- 変える前の値がすでに配信に向く値のときは、変わったことを確かめられない。そのときは Livenest の外（`powercfg` など）で一度別の値にしてから回した。手順の出力に、その操作も残してある

## 3. 全項目の変えた・戻した

値は、権限つきの部分が書いたあとに、別の処理で読み直したもの。

### 権限つきの部分が変える 6 項目

| 項目 | 環境 | 変える前 | 変えたあと | 戻したあと |
|---|---|---|---|---|
| win.power.plan-high-performance | Server 2025 | 381b4222…（バランス） | 8c5e7fda…（高パフォーマンス） | 381b4222… |
| | Windows 11 | 381b4222… | 8c5e7fda… | 381b4222… |
| win.power.sleep-never-ac | Server 2025 | 1800 | 0 | 1800 |
| | Windows 11 | 900 | 0 | 900 |
| win.power.display-never-off-ac | Server 2025 | 600 | 0 | 600 |
| | Windows 11 | 300 | 0 | 300 |
| win.power.disk-never-off-ac | Server 2025 | 1200 | 0 | 1200 |
| | Windows 11 | 1200 | 0 | 1200 |
| win.power.usb-selective-suspend | Server 2025 | 1 | 0 | 1 |
| | Windows 11 | 1 | 0 | 1 |
| win.power.fast-startup-off | Server 2025 | 1 | 0 | 1 |
| | Windows 11 | 1 | 0 | 1 |

- どの回も権限つきの部分の終了コードは 0（Done）
- 電源プランは両方の環境で最初から高パフォーマンスだった。変わったことを確かめるため、先にバランスを有効にした
- 電源の 5 項目はそのときに有効なプラン（バランス）の値

### アプリが権限なしで変える 1 項目

| 項目 | 環境 | 変える前 | 変えたあと | 戻したあと |
|---|---|---|---|---|
| win.screen.screen-saver-off | Server 2025 | true | false | true |
| | Windows 11 | true | false | true |

- この項目は利用者ごとの設定なので、権限つきの部分では変えない。管理者の権限なしで変え、記録は利用者ごとの場所に書く（設計書 6.5）
- 両方の環境とも、スクリーン セーバーが選ばれていなかった（SCRNSAVE.EXE がない、待ち時間 0 秒）。この状態では「使う」にしても読める値が変わらない（M0 の記録と同じ）。そのため、確かめる間だけ Windows に入っている `scrnsave.scr` を選び、待ち時間を 600 秒にした。最後に元へ戻した

### 記録（Windows 11 の例）

`C:\ProgramData\Livenest\changes.jsonl` の一部。変える前の値（`before`）を書いてから変え、結果（`result`）を書いている。

```
{"type":"session","session":"ci-five-change","time":"2026-12-04T08:06:15Z","version":"0.1.0","action":"change"}
{"type":"before","session":"ci-five-change","item":"win.power.sleep-never-ac","device":null,"before":900,"after":0,"reverts":null}
{"type":"result","session":"ci-five-change","item":"win.power.sleep-never-ac","device":null,"result":"changed","now":0,"reason":null}
{"type":"session","session":"ci-five-revert","time":"2026-12-04T08:06:16Z","version":"0.1.0","action":"revert"}
{"type":"before","session":"ci-five-revert","item":"win.power.sleep-never-ac","device":null,"before":0,"after":900,"reverts":"ci-five-change"}
{"type":"result","session":"ci-five-revert","item":"win.power.sleep-never-ac","device":null,"result":"changed","now":900,"reason":null}
```

戻すときは変えたときと逆の順に戻している（記録の全文は、ワークフローの出力にある）。

## 4. 権限つきの部分が拒んだ計画

どれも、権限つきの部分を `runas` で起動して渡した。両方の環境で同じ結果だった。

| 渡した計画 | 終了コード | 設定 | 記録 |
|---|---|---|---|
| 定義にない項目 | 14（UnknownItem） | 変わらない | 変わらない |
| レジストリの場所とコマンドを書いた計画 | 13（Malformed） | 変わらない | 変わらない |
| 定義が許していない値 | 15（ValueNotAllowed） | 変わらない | 変わらない |
| 利用者ごとの項目（スクリーン セーバー） | 18（ItemNotAllowed） | 変わらない | 変わらない |
| 手で行う項目 | 18（ItemNotAllowed） | 変わらない | 変わらない |
| 戻す値を書いた計画 | 13（Malformed） | 変わらない | 変わらない |
| 計画の形のバージョン（schema）が違う | 13（Malformed） | 変わらない | 変わらない |
| 記録にない回を戻す計画 | 17（RecordUnusable） | 変わらない | 変わらない |
| 指紋（SHA-256）を取ったあとで中身を差し替えた計画 | 12（HashMismatch） | 変わらない | 変わらない |
| 引数の誤り | 10（BadArguments） | （確かめていない） | （確かめていない） |

### 記録の入れ物を、ふつうの利用者が先に作っていたとき

ふつうの利用者 `lnwrite` が `C:\ProgramData\Livenest` を先に作った状態で、変える計画を渡した。権限つきの部分はその入れ物を使わずに 16（RecordFolderUnsafe）で終わった。設定は変わらず、記録も書かれなかった。

## 5. 戻す前に、人が値を変えていたとき

1. 権限つきの部分で `win.power.sleep-never-ac` を 0 にした（終了コード 0）
2. Livenest の外で、3600 に変えた
3. 利用者が確かめていない計画（`seen` なし）で戻そうとした → 20（NotAllDone）。値は 3600 のまま
4. 利用者が見た値を 60 として戻そうとした（いまの値と違う） → 20（NotAllDone）。値は 3600 のまま
5. 利用者が見た値を 3600 として戻した → 0（Done）。値は 900（変える前の値）に戻った

3 と 4 の回は記録に何も書かれなかった。5 の回だけが `before: 3600` として記録に残った。

## 6. 権限の確認が断られたとき

GitHub Actions には確認の画面で「いいえ」を押す人がいない。そこで、この手順の間だけ、Microsoft が説明している「標準ユーザーの昇格の要求を自動で断る」設定（`ConsentPromptBehaviorUser = 0`）にした。そのうえで、ふつうの利用者 `lnwrite` として、2 項目を変える計画で権限つきの部分を起動した。

```
launch: runas C:\Program Files\LivenestVerifyWrite\livenest-helper.exe --plan C:\lnwrite-out\denied.json --sha256 d564c03d…
launch: NOT STARTED (ShellExecuteExW failed, GetLastError = 1260). The helper did not run; nothing was changed.
```

- `ShellExecuteExW` は失敗し、権限つきの部分は起動しなかった（1260 は、決まりで止められたときの番号）
- 2 項目の値と記録は、どちらも変わらなかった
- 両方の環境で同じ結果だった

## 7. 記録の入れ物

権限つきの部分が作った `C:\ProgramData\Livenest` の持ち主とアクセスの決まりは、両方の環境で次のとおりだった。

```
O:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)
```

持ち主は Administrators、継承は切ってある、SYSTEM と Administrators は全部できる、Users は読むだけ。M0（`elevation.md`）で決めたとおり。

## 8. 確かめていないこと

- **人が確認の画面で「いいえ」を押す場合。** GitHub Actions では確認の画面が出ないので、押せない。確かめたのは、決まりで自動で断る場合（1260）だけ。「いいえ」のとき（1223、`ERROR_CANCELLED`）も、`ShellExecuteExW` が失敗して権限つきの部分が起動しない点は同じ。コードでも同じ道を通る。ただし、実際には確かめていない
- **実機（本物のPC）。** 仮想のPC 2 種類だけで確かめた
- **Windows 10。** GitHub Actions に Windows 10 の環境がないので、確かめていない
- **署名。** 権限つきの部分にはまだ署名していない。確認の画面の見え方（発行元の表示）は確かめていない
- **アプリの画面から変える・戻す流れ。** 画面はイシュー #11 で作る。今回は確かめ用の小さな道具（`crates/os-windows/examples/try_write.rs`。製品には入らない）から呼んだ
- **待つ時間を過ぎた場合（StillRunning）と、終了コードが取れない場合（NoExitCode）。** 起こす方法がないので、確かめていない
