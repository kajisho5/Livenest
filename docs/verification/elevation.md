# 権限の求め方と、記録の置き場所の検証

イシュー #3 の記録。確認日：2026-12-04。

「見るだけのときは権限なし、変えるときだけ権限つき」を Tauri でどう作るかを、公式の説明を読み、小さな試作を GitHub Actions で動かして決めた。試作と手順は `scripts/verify/elevation/` にある。製品のコードではない。

## 1. 決めたこと

### Windows（決定）

- アプリ本体は、ふつうの権限で動く（マニフェストは `asInvoker`）
- 変える仕事だけを行う小さな別の実行ファイル（以下「権限つきの部分」）を同梱する。マニフェストは `requireAdministrator`
- 利用者が「変える」を確かめて進めたときだけ、アプリが `ShellExecuteExW` の `runas` で権限つきの部分を起動する。OSの権限の確認（UAC）はここで出る。Tauri の shell プラグインは使わない
- 渡すものは「計画ファイルの場所」と「計画ファイルの SHA-256」の2つだけ。起動のときの引数で渡す
- 計画に書けるのは「項目の id」「変える・戻す」「定義にある値」だけ。場所・コマンド・戻す値は書けない
- 権限つきの部分は、項目の定義を実行ファイルの中に持つ（組み立てのときに取り込む）。計画を定義と照らし、1つでも外れたら計画ごと拒む
- 結果は、終了コードと記録で返す。アプリは記録を読んで結果を見せる
- 起動できなかったとき（断られた、禁止されている）は、権限つきの部分が動いていないので、何も変わらない
- 記録は `%ProgramData%\Livenest\changes.jsonl`。入れ物は権限つきの部分が作る。持ち主は Administrators、継承は切り、Users は読むだけにする
- 入れ物がすでにあって、持ち主かアクセスの決まりが違うときは、使わない。記録が書けないので、何も変えない

### macOS（未決。質問をイシューに書いた）

- Apple の説明にある今の方法（`SMAppService` で登録する LaunchDaemon）は、実際には動かせていない。「変える瞬間だけ」の決まりに合うかも確かめられていない
- 安全だと確かめられた方法がないので、当面の案は「管理者の権限が要る項目は、手で行う項目にする」
- 記録の置き場所 `/Library/Application Support/Livenest/` は、root でなければ作れない（実際に確かめた）。上の案にすると、この場所には書けない

## 2. 読んだもの

すべて 2026-12-04 に読んだ。

### Tauri

| 説明 | 読んだ内容 |
|---|---|
| Embedding External Binaries（sidecar）<br>https://v2.tauri.app/develop/sidecar/ | 別の実行ファイルは、`tauri.conf.json` の `bundle.externalBin` に書いて同梱する。ファイル名の終わりに、対象のOSを表す名前（`-x86_64-pc-windows-msvc` など）を付けたものを置く。起動は shell プラグインの `sidecar()` で行い、`capabilities` で `shell:allow-execute` か `shell:allow-spawn` を許す。渡せる引数は `args` で絞れる。**管理者の権限で起動する話は、このページにない** |
| shell プラグインのソース（`src/process/mod.rs`、2.3.5）<br>https://docs.rs/crate/tauri-plugin-shell/2.3.5/source/src/process/mod.rs | 起動は Rust の `std::process::Command`。権限を上げる指定（`runas`、ShellExecute）はない |
| Embedding Additional Files<br>https://v2.tauri.app/develop/resources/ | 実行ファイルではないファイルの同梱。今回の用途には使わない |
| Windows Installer<br>https://v2.tauri.app/distribute/windows-installer/ | NSIS のインストーラーは、何もしなければ「いまの利用者だけ」に入れる（`%LOCALAPPDATA%`、管理者の権限は要らない）。`installMode` を `perMachine` にすると全員向けに入り、管理者の権限が要る |

ここから分かったこと。sidecar のしくみは「同梱する」ところまでは使える。起動は shell プラグインではできない（ふつうの起動なので、権限が上がらない）。

### Microsoft

| 説明 | 読んだ内容 |
|---|---|
| Running with Administrator Privileges<br>https://learn.microsoft.com/windows/win32/secbp/running-with-administrator-privileges | ほとんどのアプリは `asInvoker` で動かす。権限が要る操作は別の処理に分け、本体は `asInvoker` のまま、要るときだけ `ShellExecute` の `runas`（または COM の昇格）で起動する |
| Application manifests（`trustInfo`）<br>https://learn.microsoft.com/windows/win32/sbscs/application-manifests | `requestedExecutionLevel` は `asInvoker`・`highestAvailable`・`requireAdministrator` の3つ |
| /MANIFESTUAC<br>https://learn.microsoft.com/cpp/build/reference/manifestuac-embeds-uac-information-in-manifest | リンカーの指定で、実行ファイルにこの宣言を埋め込める |
| ShellExecuteExW<br>https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shellexecuteexw | 失敗の理由は `GetLastError` で分かる。利用者が取り消したときは `ERROR_CANCELLED` |
| SHELLEXECUTEINFO（`runas`）<br>https://learn.microsoft.com/windows/win32/api/shellapi/ns-shellapi-shellexecuteinfoa | `runas` は管理者として起動する。UAC が、同意か管理者の資格情報を求める |
| UAC Architecture<br>https://learn.microsoft.com/windows/security/application-security/application-control/user-account-control/architecture | ふつうの起動（CreateProcess）は、マニフェストが求める権限に足りないと `ERROR_ELEVATION_REQUIRED` で断る。ShellExecute がそれを受けて、権限の確認へ回す |
| How User Account Control works<br>https://learn.microsoft.com/windows/security/application-security/application-control/user-account-control/how-it-works | 確認の画面は、発行元が確かめられた（署名あり）か、確かめられない（署名なし）かで色が変わる |
| User Account Control settings and configuration<br>https://learn.microsoft.com/windows/security/application-security/application-control/user-account-control/settings-and-configuration | 「標準ユーザーの昇格の要求を自動で断る」設定がある（`ConsentPromptBehaviorUser = 0`）。管理者向けには「確認なしで昇格」（`ConsentPromptBehaviorAdmin = 0`）もある |
| User Account Control for Game Developers<br>https://learn.microsoft.com/windows/win32/dxtecharts/user-account-control-for-game-developers | 標準ユーザーが別の管理者の資格情報で昇格すると、昇格した処理は**その管理者として**動く。利用者ごとの場所（HKCU、プロファイル）は、その管理者のものになる |
| ProgramData（Windows の応答ファイルの説明）<br>https://learn.microsoft.com/windows-hardware/customize/desktop/unattend/microsoft-windows-shell-setup-folderlocations-programdata | ProgramData は、標準ユーザーでもアプリがデータを置ける場所（権限を上げなくてよい） |

### Apple

| 説明 | 読んだ内容 |
|---|---|
| SMAppService<br>https://developer.apple.com/documentation/servicemanagement/smappservice | macOS 13 以降。アプリの中に置いた LoginItem・LaunchAgent・LaunchDaemon を登録・解除する。LaunchDaemon では、`/Library/LaunchDaemons` に設定ファイルを置く方法の代わりになる |
| Updating helper executables from earlier versions of macOS<br>https://developer.apple.com/documentation/servicemanagement/updating-helper-executables-from-earlier-versions-of-macos | 実行ファイルはアプリの中（例：`Contents/Resources`）、設定ファイルは `Contents/Library/LaunchDaemons` に置く。LaunchDaemon はシステムの段の処理なので、利用者の認証が要る。「システム設定」の「ログイン項目」にアプリごとの切り替えが出て、利用者が入・切できる |
| SMJobBless<br>https://developer.apple.com/documentation/servicemanagement/smjobbless(_:_:_:_:) | 使えるのは macOS 10.6 から 13.0 まで（非推奨）。アプリと権限つきの道具の両方に署名が要り、互いの署名の条件を書く決まりだった |
| AuthorizationExecuteWithPrivileges<br>https://developer.apple.com/documentation/security/authorizationexecutewithprivileges | 非推奨（10.7 まで）。どんな道具でも root で動かしてしまうので危ない、と書いてある。代わりに launchd が起動する道具か Service Management を使う、とある |
| Notarizing macOS software before distribution<br>https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution | 公証には、配る実行ファイルすべての署名、Developer ID の証明書、Hardened Runtime、時刻の印が要る |

ここから分かったことは次の3つ。

- Apple が今すすめているのは `SMAppService` で登録する LaunchDaemon。古い2つ（`SMJobBless`、`AuthorizationExecuteWithPrivileges`）は非推奨
- LaunchDaemon は「登録しておいて、利用者が切るまで残る」しくみ。Windows の UAC のような「その1回だけ権限を上げる」しくみは、読んだ範囲の説明にはなかった
- 署名・公証への影響：権限つきの道具もアプリの中に入れて、Developer ID で署名し、Hardened Runtime を付けて、まとめて公証に出すことになる。Tauri はこの置き方（`Contents/Library/LaunchDaemons`）と登録（Swift か Objective-C の呼び出し）を用意していないので、自前で作ることになる

## 3. 比べた方法（Windows）

| 方法 | 見るだけで権限が要るか | 権限つきで動く範囲 | 計画にない操作を拒めるか | 判定 |
|---|---|---|---|---|
| **A. 小さな別の実行ファイルを、変えるときだけ `runas` で起動** | 要らない | 変える間だけ。小さな実行ファイルだけ | 拒める（定義を中に持つ） | **採用** |
| B. アプリ全体を管理者として起動 | 要る（起動のたびに確認が出る） | 画面（WebView）も含めた全部 | — | 不採用。イシューで禁止。Microsoft も本体は `asInvoker` をすすめている |
| C. 常駐のサービスを入れておき、アプリから頼む | 要らない | 常に動いている | 拒めるが、作る量が増える | 不採用。「権限は変える瞬間だけ」に合わない。変えるたびのOSの確認もなくなる |
| D. PowerShell や `reg.exe` を `runas` で起動し、コマンドを渡す | 要らない | 変える間だけ | **拒めない**（渡すものがコマンドそのもの） | 不採用。確認の画面にも Livenest ではなく PowerShell と出る |
| E. COM の昇格 | 要らない | 変える間だけ | 拒める | 不採用。入れるときに COM の登録が要り、A より作る量が多い。試していない |

### 計画の渡し方

| 渡し方 | 確かめたあとで差し替えられるか | 判定 |
|---|---|---|
| **計画ファイル＋その SHA-256 を起動の引数で渡す** | 差し替えると指紋が合わず、拒まれる（実験 7） | **採用** |
| 計画ファイルの場所だけを渡す | 差し替えられる（起動してから読むまでの間） | 不採用 |
| 計画の中身をまるごと引数で渡す | 差し替えられない | 不採用。引用符の扱いで壊れやすい。項目が増えると長さの上限に近づく |
| 起動したあとで、名前つきパイプで渡す | つなぐ相手を確かめる作りが要る | 不採用。作る量が多く、下の「守れないこと」は同じ |

`runas` での起動では、標準入力などを親から引き継げない。そのため、渡せるのは引数かファイルになる。

### 守れること・守れないこと

#### 守れること

- 計画にない操作はしない。権限つきの部分は、中に持つ定義の項目を、定義にある値にすることしかできない。レジストリの場所もコマンドも、計画からは受け取らない
- 利用者が確かめたあとで、計画ファイルを差し替えられても実行しない（指紋が合わない）
- 戻す値は計画に書けない。記録（管理者だけが書ける）から読む
- OSの権限の確認を通らずに、権限つきの部分を動かす道はない（ふつうの起動は 740 で断られる。実験 9）

#### 守れないこと

- 同じ利用者として動く別のプログラムが、自分で権限つきの部分を `runas` で起動することは止められない。権限つきの部分からは、誰が起動したかを確かめられない。ただし、そのときもOSの権限の確認が出る。利用者が許したとしても、できるのは定義にある項目を定義にある値にすることだけで、記録に残り、元に戻せる
- アプリが「いまの利用者だけ」向けに入っていると、実行ファイルの置き場所をその利用者が書き換えられる。権限つきの部分を別物に差し替えられるおそれがある。配布のときに「全員向け（`perMachine`、`Program Files`）」で入れることと、署名することで手当てする。全員向けの入れ方は 0.4.2 で入れた（GitHub Actions で、入れた場所にふつうの利用者が書けないことを確かめる）。署名は #16 で決める

## 4. 実験（Windows）

GitHub Actions の `windows-latest` で動かした。実行：https://github.com/kajisho5/Livenest/actions/runs/47253764130 （ジョブ `windows`、すべての確かめが PASS）。下の出力はこの実行の記録から写した。この実行は、あとの変更で macOS のジョブが取り消されたので、全体の結果は「取り消し」と出る。手順は `scripts/verify/elevation/run-windows.ps1`。

試作の中身は次のとおり。

- `proto-app.exe`：アプリ本体の役。マニフェストは `asInvoker`
- `proto-helper.exe`：権限つきの部分の役。マニフェストは `requireAdministrator`
- 変える先は、テスト用のレジストリ（`HKLM\SOFTWARE\LivenestVerify` の `SampleA`・`SampleB`）。OSの実際の設定には触れていない
- ふつうの利用者の役として、管理者ではない利用者 `lnverify` をその場で作り、終わりに消した

### 実験 0　この環境でできること・できないこと

```
Microsoft Windows Server 2025 Datacenter 10.0.26100
BUILTIN\Administrators   ...  Mandatory group, Enabled by default, Enabled group, Group owner
Mandatory Label\High Mandatory Level                          Label            S-1-16-12288
EnableLUA = 1
ConsentPromptBehaviorAdmin = 0
ConsentPromptBehaviorUser = 3
PromptOnSecureDesktop = 1
> proto-app whoami (this job)
elevated = Ok(true)
```

このジョブは、はじめから管理者の権限つきで動いている。そのうえ `ConsentPromptBehaviorAdmin = 0`（管理者は確認なしで昇格）になっている。**だから、この環境では権限の確認の画面は出ないし、「いいえ」を押すこともできない。** 確認の画面にかかわることは、下の「確かめていないこと」に入れた。

### 実験 2　実行ファイルに埋め込まれた宣言

```
proto-app.exe: <requestedExecutionLevel level='asInvoker' uiAccess='false' />
proto-helper.exe: <requestedExecutionLevel level='requireAdministrator' uiAccess='false' />
```

### 実験 3　ふつうの利用者の処理

```
> (as lnverify) "C:\Program Files\LivenestVerify\proto-app.exe" whoami
elevated = Ok(false)
integrity = Ok(
    0x2000,
)
Mandatory Label\Medium Mandatory Level Label            S-1-16-8192
```

### 実験 4　ProgramData の下に、何もせずにフォルダーを作るとどうなるか

```
> icacls "C:\ProgramData\LivenestDefaultAcl"
C:\ProgramData\LivenestDefaultAcl NT AUTHORITY\SYSTEM:(I)(OI)(CI)(F)
                                  BUILTIN\Administrators:(I)(OI)(CI)(F)
                                  CREATOR OWNER:(I)(OI)(CI)(IO)(F)
                                  BUILTIN\Users:(I)(OI)(CI)(RX)
                                  BUILTIN\Users:(I)(CI)(WD,AD,WEA,WA)
> (as lnverify) cmd /c "echo planted> "C:\ProgramData\LivenestDefaultAcl\planted.txt""
exit = 0
planted.txt exists = True
```

管理者が作ったフォルダーでも、何もしなければ、ふつうの利用者がその中にファイルを作れる。**「ProgramData に置けば管理者だけが書ける」は成り立たない。** アクセスの決まりを自分で付ける必要がある。

### 実験 5　ふつうの利用者が、記録の入れ物を先に作っていたら

```
> (as lnverify) cmd /c mkdir "C:\ProgramData\Livenest"
exit = 0
owner = runnervmop6rv\lnverify
> proto-app launch --helper ...\proto-helper.exe --plan ...\valid-apply.json
launch: helper exit = 16 (refused: record folder has an unexpected owner or access list)
PASS  helper refuses a record folder it did not create safely (exit 16)
PASS  nothing was changed
PASS  no record file was written
```

ふつうの利用者でも `%ProgramData%\Livenest` を先に作れて、その持ち主になれる。権限つきの部分は、持ち主とアクセスの決まりを毎回確かめ、違えば使わない。設計書 6.2 の「記録に書けなかったら変えない」のとおり、何も変わらなかった。

### 実験 6　正しい計画

使った計画は `plans/valid-apply.json`。

```json
{"schema":1,"run_id":"run-0001","steps":[
  {"action":"apply","item":"verify.sample-a","value":1},
  {"action":"apply","item":"verify.sample-b","value":2}
]}
```

```
> proto-app read-reg (before)
verify.sample-a = Ok(None)
verify.sample-b = Ok(None)
launch: runas C:\Program Files\LivenestVerify\proto-helper.exe --plan "D:\a\Livenest\Livenest\scripts\verify\elevation\plans\valid-apply.json" --sha256 0011809080bdc78895d0d01f56301fbc1add2f01c8d718264e379b1e2b6a3698
launch: helper exit = 0 (done: every step was applied and recorded)
> proto-app read-reg (after)
verify.sample-a = Ok(Some(1))
verify.sample-b = Ok(Some(2))
> icacls "C:\ProgramData\Livenest"
C:\ProgramData\Livenest NT AUTHORITY\SYSTEM:(OI)(CI)(F)
                        BUILTIN\Administrators:(OI)(CI)(F)
                        BUILTIN\Users:(OI)(CI)(RX)
> icacls "C:\ProgramData\Livenest\changes.jsonl"
C:\ProgramData\Livenest\changes.jsonl NT AUTHORITY\SYSTEM:(F)
                                      BUILTIN\Administrators:(F)
                                      BUILTIN\Users:(RX)
SDDL (owner and access list) = O:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)
> type "C:\ProgramData\Livenest\changes.jsonl"
{"action":"apply","before":null,"item":"verify.sample-a","phase":"before","run":"run-0001","time":1796352271,"want":1}
{"action":"apply","after":1,"error":null,"item":"verify.sample-a","phase":"after","result":"changed","run":"run-0001","time":1796352271}
{"action":"apply","before":null,"item":"verify.sample-b","phase":"before","run":"run-0001","time":1796352271,"want":2}
{"action":"apply","after":2,"error":null,"item":"verify.sample-b","phase":"after","result":"changed","run":"run-0001","time":1796352271}
```

入れ物は、継承なし（`D:P`）、持ち主 Administrators（`O:BA`）、SYSTEM と Administrators は全部、Users は読むだけ、で作れた。記録は「変える前」が先、「変えたあと」が後の順で書かれている。

### 実験 7　拒むべき計画

| 計画 | 終了コード | 設定 | 記録 |
|---|---|---|---|
| 定義にない項目（`win.startup.anything`）が混じっている | 14 | 変わらない | 変わらない |
| 余計な欄（レジストリの場所 `key` と `command`）がある | 13 | 変わらない | 変わらない |
| 定義が許していない値（`7`） | 15 | 変わらない | 変わらない |
| 形式の番号が違う | 13 | 変わらない | 変わらない |
| 記録にない回から戻そうとする | 17 | 変わらない | 変わらない |
| 指紋を取ったあとで計画ファイルが差し替わった | 12 | 変わらない | 変わらない |
| 引数が違う | 10 | — | — |

```
launch: helper exit = 14 (refused: plan names an item that is not in the embedded definitions)
launch: helper exit = 13 (refused: plan is malformed (unknown field, wrong schema, or not JSON))
launch: helper exit = 15 (refused: plan asks for a value the definition does not allow)
launch: helper exit = 17 (refused: no record to revert from)
launch: runas ...\proto-helper.exe --plan "...\plans\std-apply.json" --sha256 0011809080bdc78895d0d01f56301fbc1add2f01c8d718264e379b1e2b6a3698
launch: helper exit = 12 (refused: plan file does not match the hash given at launch)
```

1つ目の計画は、正しい手と定義にない手が1つずつ入っている。正しいほうも実行されなかった（計画ごと拒む）。「設定が変わらない」はレジストリの読み直しで、「記録が変わらない」は記録ファイルの SHA-256 で確かめた。

### 実験 8　ふつうの利用者にできること・できないこと

```
> (as lnverify) proto-app.exe read-reg
verify.sample-a = Ok(Some(1))
verify.sample-b = Ok(Some(2))
> (as lnverify) proto-app.exe read-record
{"action":"apply","before":null,"item":"verify.sample-a","phase":"before","run":"run-0001", ...
> (as lnverify) proto-app.exe try-write-reg
write HKLM\SOFTWARE\LivenestVerify\SampleA: DENIED (error 5)
> (as lnverify) proto-app.exe try-write-record
append to changes.jsonl: DENIED (os error 5)
overwrite changes.jsonl: DENIED (os error 5)
create a new file: DENIED (os error 5)
create a subfolder: DENIED (os error 5)
rename changes.jsonl: DENIED (os error 5)
delete changes.jsonl: DENIED (os error 5)
```

ふつうの権限で、設定も記録も読める。書こうとすると、どれも「アクセスが拒否されました」（エラー 5）ではっきり断られる。

### 実験 9　権限つきの部分を、ふつうの起動で動かそうとする

```
> (as lnverify) proto-app.exe spawn-direct --helper "C:\Program Files\LivenestVerify\proto-helper.exe"
direct start: NOT STARTED (os error Some(740): The requested operation requires elevation. (os error 740))
```

Tauri の shell プラグインと同じ起動のしかた（`std::process::Command`）では、起動そのものが断られる。

### 実験 10　権限を求めて、断られる

この環境では、確認の画面に人が答えられない。そこで、Microsoft の説明にある「標準ユーザーの昇格の要求を自動で断る」設定（`ConsentPromptBehaviorUser = 0`）をこの手順の間だけ入れ、ふつうの利用者として `runas` で起動した。**人が「いいえ」を押したのではなく、OSが設定に従って断った場合の出力である。**

```
> (as lnverify) proto-app.exe launch --helper "C:\Program Files\LivenestVerify\proto-helper.exe" --plan "C:\lnverify-out\std-apply.json"
launch: runas C:\Program Files\LivenestVerify\proto-helper.exe --plan "C:\lnverify-out\std-apply.json" --sha256 ca9ee1bb13427f22f5095401b9a27e8399cd89ce3bf9db510a93908f512a0edd
launch: NOT STARTED (ShellExecuteEx failed, GetLastError = 1260). The helper did not run; nothing was changed.
exit = 30
PASS  elevation was denied and the helper did not start (app exit 30)
PASS    settings unchanged
PASS    record unchanged
```

`ShellExecuteExW` が失敗を返し（1260 ＝ ポリシーで禁止）、権限つきの部分は起動しなかった。設定も記録も変わっていない。

アプリの側は、失敗の番号によらず「`ShellExecuteExW` が失敗したら、何も変わっていない」と扱う。人が「いいえ」を押したときの番号は、Microsoft の説明では `ERROR_CANCELLED`（1223）。これは実際には見ていない。

### 実験 11　記録から元に戻す

計画（`plans/revert.json`）には、戻す値を書いていない。「どの回の、どの項目か」だけを書く。

```
launch: helper exit = 0 (done: every step was applied and recorded)
> proto-app read-reg
verify.sample-a = Ok(None)
verify.sample-b = Ok(None)
{"action":"revert","before":1,"item":"verify.sample-a","phase":"before","run":"run-0003","time":1796352274,"want":null}
{"action":"revert","after":null,"error":null,"item":"verify.sample-a","phase":"after","result":"changed","run":"run-0003","time":1796352274}
{"action":"revert","before":2,"item":"verify.sample-b","phase":"before","run":"run-0003","time":1796352274,"want":null}
{"action":"revert","after":null,"error":null,"item":"verify.sample-b","phase":"after","result":"changed","run":"run-0003","time":1796352274}
PASS  record only grew (append-only): 8 lines
```

戻したことも、記録の終わりに足されている。

## 5. 実験（macOS）

GitHub Actions の `macos-latest` で動かした。実行：https://github.com/kajisho5/Livenest/actions/runs/47253283768 （ジョブ `macos`、すべての確かめが PASS）。この実行の Windows のジョブは、手順の書きまちがい（変数名の重なり）で途中で止まったので、全体の結果は「失敗」と出る。手順は `scripts/verify/elevation/run-macos.sh`。

確かめたのは、記録の置き場所の権限だけ。権限つきで設定を変えるしくみ（`SMAppService`）は動かしていない。

```
ProductVersion:		26.7.2
uid=501(runner) gid=20(staff) groups=20(staff),...,80(admin),...
> sudo -n true (does this runner have sudo without a password?)
yes: sudo works without a password here (a real Mac asks for one)
> ls -ld "/Library/Application Support"
drwxr-xr-x  12 root  admin  384 Nov  9 04:17 /Library/Application Support
> mkdir "/Library/Application Support/Livenest"
mkdir: /Library/Application Support/Livenest: Permission denied
> sudo install -d -o root -g wheel -m 755 "/Library/Application Support/Livenest"
drwxr-xr-x  3 root  wheel  96 Dec  4 02:39 /Library/Application Support/Livenest
-rw-r--r--  1 root  wheel  61 Dec  4 02:39 /Library/Application Support/Livenest/changes.jsonl
> cat "/Library/Application Support/Livenest/changes.jsonl"
{"run":"run-0001","item":"verify.sample-a","phase":"before"}
sh: /Library/Application Support/Livenest/changes.jsonl: Permission denied      （追記）
touch: /Library/Application Support/Livenest/planted.txt: Permission denied     （新しいファイル）
mv: rename ... to ...: Permission denied                                        （名前の変更）
rm: /Library/Application Support/Livenest/changes.jsonl: Permission denied      （削除）
> pmset -a displaysleep 0  (the same value it already has)
'pmset' must be run as root...
```

ここから分かったことは次の4つ。

- `/Library/Application Support/Livenest/` は、管理者のグループに入っている利用者でも、root にならなければ作れない
- root で作って `root:wheel`・755（ファイルは 644）にすれば、ふつうの権限で読めて、書けない
- 電源の設定（`pmset`）は、読むのはふつうの権限でできて、書くのは root が要る
- この環境は `sudo` がパスワードなしで通る。実際の Mac とは違う

## 6. 決めた理由

### Windows

- 「見るだけなら権限を求めない」「権限は変える瞬間だけ」を、OSのしくみだけで満たせる。本体は `asInvoker` なので、起動しても見ても確認は出ない。権限つきで動くのは、変える間の小さな実行ファイルだけ
- Microsoft の説明がすすめている形と同じ（本体は `asInvoker`、権限が要る操作は別の処理に分けて `runas`）
- 権限つきの部分を `requireAdministrator` にしておくと、ふつうの起動では動かない（740）。うっかり権限なしで動いて、途中まで変えて失敗する、ということが起きない
- 定義を実行ファイルの中に持つので、権限つきの部分ができることの範囲は、組み立てたときに決まる。利用者が書き換えられる場所の定義ファイルを権限つきで読むと、そこから何でも変えられてしまう
- 結果を記録で返すと、記録が「何をしたか」のただ1つの元になる。アプリが見せる結果と、記録が食い違わない

設計書とのかかわりは次のとおり。

- 設計書 5.1 は「項目はソフトの中に書き込まず、`items/` の JSON で持つ」としている。これは変えない。項目は `items/` の JSON のまま持ち、組み立てのときに実行ファイルへ取り込む。動いているときに、外のファイルから読み直さない
- 設計書 8 の「判断はすべて中核」も変えない。計画の検査は中核に置き、アプリと権限つきの部分の両方が同じ中核を使う

### macOS

決められなかった。理由は次の3つ。

- Apple が今すすめている方法（`SMAppService` の LaunchDaemon）は、署名したアプリと、利用者の「ログイン項目」での許可が要る。GitHub Actions では動かせない
- この方法は、権限つきの処理を登録しておくしくみで、利用者が切るまで登録が残る。「権限は変える瞬間だけ」の決まりに合うと言えるかを、確かめられていない
- 古い方法は Apple が非推奨にしている。使わない

## 7. 確かめていないこと

### Windows

- **権限の確認（UAC）の画面が出ること。** この環境では出ない（実験 0）
- **人が「いいえ」を押したときに何も変わらないこと。** 確かめたのは、OSが設定に従って断った場合（実験 10）。アプリの側の扱いは同じ（`ShellExecuteExW` の失敗）だが、「いいえ」を押した場合の出力は取れていない
- 管理者のグループに入っている利用者が、ふつうの権限（権限を絞られた状態）で使っている場合の動き。この環境では作れなかった。確かめたのは、管理者ではない利用者の場合
- 標準ユーザーが、別の管理者の資格情報を入れて昇格した場合の動き
- 確認の画面に出る名前と発行元（署名がないと「不明な発行元」になるはず。署名は #16）
- Tauri でこの実行ファイルを同梱して、インストーラーで入れたときの置き場所と、そこからの起動（#4・#10）
- Windows 11 と Windows 10 での動き。確かめたのは Windows Server 2025（10.0.26100）だけ
- ウイルス対策ソフトが、`runas` での起動を止めないか

### macOS

- 権限つきで設定を変えるしくみは、どれも実際には動かしていない
- `SMAppService` を Tauri のアプリから使えるか、署名・公証が通るか
- 実際の Mac（`sudo` にパスワードが要る）での動き

## 8. 残った質問（イシュー #3 に書いた）

1. **macOS をどうするか。** 当面の案：管理者の権限が要る項目は「手で行う項目」にして、手順（コマンド）を見せる。権限が要らない項目だけを自動で変える。そのとき記録は `/Library/Application Support/Livenest/` には書けないので、利用者ごとの場所（`~/Library/Application Support/Livenest/`）に置くことになる
2. **利用者ごとの設定（Windows の HKCU など）を、誰が変えて、どこに記録するか。** 標準ユーザーが別の管理者の資格情報で昇格すると、権限つきの部分は「その管理者」として動く。利用者ごとの設定を権限つきの部分で変えると、別の人の設定を変えてしまう。案：利用者ごとの設定は、アプリが権限なしで変える。その記録は `%ProgramData%` には書けないので、利用者ごとの場所（`%LOCALAPPDATA%\Livenest\`）に置く。設計書 6.3 は「置き場所はPCごと」としているので、ここは決めてもらう必要がある

どちらも、項目の定義（#1・#2）が固まると、当てはまる項目がどれだけあるかが分かる。
