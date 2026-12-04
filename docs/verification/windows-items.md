# Windows の項目の検証の記録

確認日：2026-12-04　／　対象：イシュー #1　／　定義の置き場所：`items/windows/`

設計書 5.2 の候補と、イシュー #1 のコメントで足された候補を、1つずつ調べた記録。公式の説明があり、読み方を実際に動かせたものだけを定義にした。それ以外は、理由を書いて外した。

## 1. まとめ

- 定義にした項目：10（自動で変えられるもの 7、確かめるだけで設定は手で行うもの 3）
- 機材ごとの設定（音・ネットワーク・USB ハブ・画面）：5 つ。定義の形が設計書にないので、形の案を書いて、承認を待っている（8 章）
- 入れなかった候補：17（9 章）
- 実機（本物のPC）では、まだ何も確かめていない。確かめたのは GitHub Actions の仮想のPC 2 種類だけ（2 章）

## 2. 確かめた環境と、確かめていない環境

実際に動かした記録：https://github.com/kajisho5/Livenest/actions/runs/47254921672 （コミット cabd669）

| 環境 | OS | 分かったこと |
|---|---|---|
| `windows-11-arm` | Windows 11 Enterprise 10.0.26200、ARM64、仮想のPC | Windows 11 での読み方・変え方・戻し方 |
| `windows-latest` | Windows Server 2025 Datacenter 10.0.26100、x64、仮想のPC | 同じ方法が Windows Server でも動くこと（Livenest の対象ではない。参考） |

どちらも Microsoft の仮想のPC（`Microsoft Corporation Virtual Machine`）で、次のものが無い。

- 音の機材（再生・録音の機材が 0）
- USB の機器（USB のクラスの機器が 0）
- 休止状態・スリープ（ファームウェアが対応していない）
- 本物のネットワーク アダプター（仮想のアダプターだけ）
- 会社の管理（ドメイン、Entra ID、MDM のどれにも入っていない）

#### 確かめていないこと

- 本物のPC（Windows 11 の x64、ノートPC、モダン スタンバイの機種）での動き
- Windows 10、Windows 11 の古いバージョン（22H2、23H2、24H2）での動き
- 日本語の Windows での動き（定義の読み方は、表示の言葉に頼らない口だけを使っている。ただし日本語の環境では動かしていない）
- 設定を変えたあと、実際の本番で USB 機器や画面がどう動くか

## 3. 定義にした項目

読み方は、すべて管理者ではないユーザーで読めることを確かめた（5 章）。

| id | 読み方 | 変え方 | 戻し方 | 管理者の権限（変えるとき） | 再起動 |
|---|---|---|---|---|---|
| `win.power.plan-high-performance` | `PowerGetActiveScheme`（`powercfg /getactivescheme`） | `powercfg /setactive 8c5e7fda-…` | `powercfg /setactive <前のプラン>` | 要らない | 要らない |
| `win.power.sleep-never-ac` | `PowerReadACValueIndex`（`powercfg /query`） | `powercfg /setacvalueindex … 0` と `/setactive` | 前の値を同じ方法で書く | 要らない | 要らない |
| `win.power.display-never-off-ac` | 同上 | 同上 | 同上 | 要らない | 要らない |
| `win.power.disk-never-off-ac` | 同上 | 同上 | 同上 | 要らない | 要らない |
| `win.power.usb-selective-suspend` | 同上 | 同上 | 同上 | 要らない | 要らない |
| `win.power.fast-startup-off` | レジストリ `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power` の `HiberbootEnabled` | `reg add … /d 0` | `reg add … /d <前の値>` | 要る | 要らない（次のシャットダウンから効く） |
| `win.screen.screen-saver-off` | `SystemParametersInfoW(SPI_GETSCREENSAVEACTIVE)` | `SystemParametersInfoW(SPI_SETSCREENSAVEACTIVE, FALSE)` | 同じ口で前の値を書く | 要らない（サインインしているユーザーの設定） | 要らない |
| `win.power.hibernate-off` | `GetPwrCapabilities` の `HiberFilePresent` | 手で行う（`powercfg /hibernate off`） | なし | 要る | 要らない |
| `win.startup.automatic-sign-in` | レジストリ `…\Winlogon` の `AutoAdminLogon` | 手で行う | なし | 要る | 要る |
| `win.time.sync-source` | レジストリ `…\W32Time\Parameters` の `Type` | 手で行う（設定の画面） | なし | 要る | 要らない |

項目ごとの根拠URL・確認日・当てはまるOS・副作用は、それぞれの JSON に書いた。

#### 決めたことと、その理由

- 電源の4項目は、電源につないでいるときの値だけを変える。 配信機・送出機は電源につないで使う。バッテリーのときの値には触らない
- 休止状態は「手で行う項目」にした。 変え方（`powercfg /hibernate off`）は公式の説明にある。しかし検証の環境は休止状態に対応しておらず、変えて戻す確認ができなかった。確かめていない変え方を自動にしない。実機で確かめられたら、自動に上げられる
- 自動サインインは「手で行う項目」にした。 公式の方法は、パスワードを平文でレジストリに書く。Livenest はパスワードを読まないし、書かない。どの用途の組でも、最初は選ばない
- 時刻は「時刻合わせが切られていないか」だけを見る。 最後に合った時刻は、言葉に頼らずに読む公式の口が見つからなかったので外した（9 章）
- 高速スタートアップの値がないPCでは、変えない。 値がないときに書いて、あとで消す流れは確かめていない

#### スクリーンセーバーの読み方で分かったこと

`SPI_GETSCREENSAVEACTIVE` は、スクリーンセーバーが始まるまでの時間が 0 秒のとき、有効にしても False のままだった（検証の環境は 0 秒だった）。False は「無効」または「始まるまでの時間が 0 秒」のどちらかで、どちらでもスクリーンセーバーは始まらない。変える確認は、確認の間だけ時間を 600 秒にし、Windows に入っているスクリーンセーバーを選んだ状態にして行った。終わったら元に戻した。

## 4. 読む → 変える → 読む → 戻す → 読む　の実際の出力

`scripts/verify/windows-items/verify-items.ps1` は、`items/windows/*.json` を読み、そこに書いた読み方・変え方・戻し方を動かす。いまの値がすでに配信向けの値と同じ項目は、いったん別の値にしてから確かめる（同じ値を書くだけでは、変わったことが分からないため）。

### Windows 11（`windows-11-arm`）

```text
OS: Microsoft Windows 11 Enterprise 10.0.26200 (build 26200), ARM64
User: runnervmxcptv\runneradmin  administrator: True
```

```text
Mode: full
=== win.power.disk-never-off-ac ===
  READ -> 1200
  POLICY (PowerSettingAccessCheck) -> 0  (0 = not overridden by a group policy)
  POLICY (HKLM\Software\Policies\Microsoft\Power\PowerSettings\6738E2C4-E8A5-4A42-B16A-E040E769756E : ACSettingIndex) -> absent
  APPLY (wanted value: 0)
    > powercfg.exe /setacvalueindex SCHEME_CURRENT 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e 0
      (exit code 0)
    > powercfg.exe /setactive SCHEME_CURRENT
      (exit code 0)
  READ after apply -> 0
  REVERT (previous value: 1200)
    > powercfg.exe /setacvalueindex SCHEME_CURRENT 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e 1200
      (exit code 0)
    > powercfg.exe /setactive SCHEME_CURRENT
      (exit code 0)
  READ after revert -> 1200
=== win.power.display-never-off-ac ===
  READ -> 0
  POLICY (PowerSettingAccessCheck) -> 0  (0 = not overridden by a group policy)
  POLICY (HKLM\Software\Policies\Microsoft\Power\PowerSettings\3C0BC021-C8A8-4E07-A973-6B14CBCB2B7E : ACSettingIndex) -> absent
  (current value already equals the wanted value; first set the alternate value 600)
    > powercfg.exe /setacvalueindex SCHEME_CURRENT 7516b95f-f776-4464-8c53-06167f40cc99 3c0bc021-c8a8-4e07-a973-6b14cbcb2b7e 600
      (exit code 0)
    > powercfg.exe /setactive SCHEME_CURRENT
      (exit code 0)
  READ after alternate -> 600
  APPLY (wanted value: 0)
    > powercfg.exe /setacvalueindex SCHEME_CURRENT 7516b95f-f776-4464-8c53-06167f40cc99 3c0bc021-c8a8-4e07-a973-6b14cbcb2b7e 0
      (exit code 0)
    > powercfg.exe /setactive SCHEME_CURRENT
      (exit code 0)
  READ after apply -> 0
  REVERT (previous value: 0)
    > powercfg.exe /setacvalueindex SCHEME_CURRENT 7516b95f-f776-4464-8c53-06167f40cc99 3c0bc021-c8a8-4e07-a973-6b14cbcb2b7e 0
      (exit code 0)
    > powercfg.exe /setactive SCHEME_CURRENT
      (exit code 0)
  READ after revert -> 0
=== win.power.fast-startup-off ===
  READ -> 1
  POLICY (HKLM\Software\Policies\Microsoft\Windows\System : HiberbootEnabled) -> absent
  APPLY (wanted value: 0)
    > reg.exe add HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power /v HiberbootEnabled /t REG_DWORD /d 0 /f
      The operation completed successfully.
      (exit code 0)
  READ after apply -> 0
  REVERT (previous value: 1)
    > reg.exe add HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power /v HiberbootEnabled /t REG_DWORD /d 1 /f
      The operation completed successfully.
      (exit code 0)
  READ after revert -> 1
=== win.power.hibernate-off ===
  READ -> False
  manual item: nothing is changed
=== win.power.plan-high-performance ===
  READ -> 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
  POLICY (PowerSettingAccessCheck) -> 0  (0 = not overridden by a group policy)
  POLICY (HKLM\Software\Policies\Microsoft\Power\PowerSettings : ActivePowerScheme) -> absent
  (current value already equals the wanted value; first set the alternate value 381b4222-f694-41f0-9685-ff5bb260df2e)
    > powercfg.exe /setactive 381b4222-f694-41f0-9685-ff5bb260df2e
      (exit code 0)
  READ after alternate -> 381b4222-f694-41f0-9685-ff5bb260df2e
  APPLY (wanted value: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c)
    > powercfg.exe /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
      (exit code 0)
  READ after apply -> 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
  REVERT (previous value: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c)
    > powercfg.exe /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
      (exit code 0)
  READ after revert -> 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
=== win.power.sleep-never-ac ===
  READ -> 0
  POLICY (PowerSettingAccessCheck) -> 0  (0 = not overridden by a group policy)
  POLICY (HKLM\Software\Policies\Microsoft\Power\PowerSettings\29F6C1DB-86DA-48C5-9FDB-F2B67B1F44DA : ACSettingIndex) -> absent
  (current value already equals the wanted value; first set the alternate value 1800)
    > powercfg.exe /setacvalueindex SCHEME_CURRENT 238c9fa8-0aad-41ed-83f4-97be242c8f20 29f6c1db-86da-48c5-9fdb-f2b67b1f44da 1800
      (exit code 0)
    > powercfg.exe /setactive SCHEME_CURRENT
      (exit code 0)
  READ after alternate -> 1800
  APPLY (wanted value: 0)
    > powercfg.exe /setacvalueindex SCHEME_CURRENT 238c9fa8-0aad-41ed-83f4-97be242c8f20 29f6c1db-86da-48c5-9fdb-f2b67b1f44da 0
      (exit code 0)
    > powercfg.exe /setactive SCHEME_CURRENT
      (exit code 0)
  READ after apply -> 0
  REVERT (previous value: 0)
    > powercfg.exe /setacvalueindex SCHEME_CURRENT 238c9fa8-0aad-41ed-83f4-97be242c8f20 29f6c1db-86da-48c5-9fdb-f2b67b1f44da 0
      (exit code 0)
    > powercfg.exe /setactive SCHEME_CURRENT
      (exit code 0)
  READ after revert -> 0
=== win.power.usb-selective-suspend ===
  READ -> 1
  POLICY (PowerSettingAccessCheck) -> 0  (0 = not overridden by a group policy)
  APPLY (wanted value: 0)
    > powercfg.exe /setacvalueindex SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0
      (exit code 0)
    > powercfg.exe /setactive SCHEME_CURRENT
      (exit code 0)
  READ after apply -> 0
  REVERT (previous value: 1)
    > powercfg.exe /setacvalueindex SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 1
      (exit code 0)
    > powercfg.exe /setactive SCHEME_CURRENT
      (exit code 0)
  READ after revert -> 1
=== win.screen.screen-saver-off ===
  READ -> False
  POLICY (HKCU\Software\Policies\Microsoft\Windows\Control Panel\Desktop : ScreenSaveActive) -> absent
  (as found: SCRNSAVE.EXE=absent, time-out=0 seconds)
  (test setup: select C:\Windows\System32\scrnsave.scr for the duration of the check)
  (test setup: set the screen saver time-out to 600 seconds for the duration of the check)
  READ (with the test setup) -> True
  APPLY (wanted value: False)
    > SystemParametersInfoW(SPI_SETSCREENSAVEACTIVE, False, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE)
  READ after apply -> False
  REVERT (previous value: True)
    > SystemParametersInfoW(SPI_SETSCREENSAVEACTIVE, True, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE)
  READ after revert -> True
  (test setup removed: SCRNSAVE.EXE=absent, time-out=0 seconds)
=== win.startup.automatic-sign-in ===
  READ -> 1
  manual item: nothing is changed
=== win.time.sync-source ===
  READ -> NTP
  POLICY (HKLM\SOFTWARE\Policies\Microsoft\W32Time\Parameters : Type) -> absent
  manual item: nothing is changed
=== summary ===
win.power.disk-never-off-ac          read=read            before=1200                                   change=changed and reverted
win.power.display-never-off-ac       read=read            before=0                                      change=changed and reverted
win.power.fast-startup-off           read=read            before=1                                      change=changed and reverted
win.power.hibernate-off              read=read            before=False                                  change=manual item (nothing to change)
win.power.plan-high-performance      read=read            before=8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c   change=changed and reverted
win.power.sleep-never-ac             read=read            before=0                                      change=changed and reverted
win.power.usb-selective-suspend      read=read            before=1                                      change=changed and reverted
win.screen.screen-saver-off          read=read            before=True                                   change=changed and reverted
win.startup.automatic-sign-in        read=read            before=1                                      change=manual item (nothing to change)
win.time.sync-source                 read=read            before=NTP                                    change=manual item (nothing to change)
RESULT: all steps that were run succeeded
```

このあと、もう一度すべて読み、変える前の値に戻っていることを確かめた（同じ記録の「3. 変えたあと、元の値に戻っていることを読み直す」）。

### Windows Server 2025（`windows-latest`）　まとめだけ

```text
OS: Microsoft Windows Server 2025 Datacenter 10.0.26100 (build 26100), AMD64
User: runnervmop6rv\runneradmin  administrator: True
=== summary ===
win.power.disk-never-off-ac          read=read            before=0                                      change=changed and reverted
win.power.display-never-off-ac       read=read            before=0                                      change=changed and reverted
win.power.fast-startup-off           read=read            before=0                                      change=changed and reverted
win.power.hibernate-off              read=read            before=False                                  change=manual item (nothing to change)
win.power.plan-high-performance      read=read            before=8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c   change=changed and reverted
win.power.sleep-never-ac             read=read            before=0                                      change=changed and reverted
win.power.usb-selective-suspend      read=read            before=1                                      change=changed and reverted
win.screen.screen-saver-off          read=read            before=True                                   change=changed and reverted
win.startup.automatic-sign-in        read=read            before=1                                      change=manual item (nothing to change)
win.time.sync-source                 read=read            before=NTP                                    change=manual item (nothing to change)
```

Windows 11 と違ったのは、最初の値だけ（ディスクが 0、高速スタートアップが 0）。高速スタートアップは、いったん 1 にしてから確かめた。

```text
=== win.power.fast-startup-off ===
  READ -> 0
  POLICY (HKLM\Software\Policies\Microsoft\Windows\System : HiberbootEnabled) -> absent
  (current value already equals the wanted value; first set the alternate value 1)
    > reg.exe add HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power /v HiberbootEnabled /t REG_DWORD /d 1 /f
      The operation completed successfully.
      (exit code 0)
  READ after alternate -> 1
  APPLY (wanted value: 0)
    > reg.exe add HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power /v HiberbootEnabled /t REG_DWORD /d 0 /f
      The operation completed successfully.
      (exit code 0)
  READ after apply -> 0
  REVERT (previous value: 0)
    > reg.exe add HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power /v HiberbootEnabled /t REG_DWORD /d 0 /f
      The operation completed successfully.
      (exit code 0)
  READ after revert -> 0
```

## 5. 管理者ではないユーザーでの結果

設計書の「見るだけなら権限を求めない」を確かめるため、管理者ではないユーザーを一時的に作り、そのユーザーで読み、変えられるかを種類ごとに試した（`standard-user.ps1`）。試したものは、その場で元に戻した。作ったユーザーは最後に消した。

### Windows 11

```text
created local user 'lnverify' (member of Users; not an administrator)
starting C:\Program Files\PowerShell\7\pwsh.EXE as lnverify
process exit code: 0
----- output written by the standard user -----
--- 1. read every item as a standard user ---
OS: Microsoft Windows 11 Enterprise 10.0.26200 (build 26200), ARM64
User: runnervmxcptv\lnverify  administrator: False
Mode: read
=== win.power.disk-never-off-ac ===
  READ -> 1200
=== win.power.display-never-off-ac ===
  READ -> 0
=== win.power.fast-startup-off ===
  READ -> 1
=== win.power.hibernate-off ===
  READ -> False
=== win.power.plan-high-performance ===
  READ -> 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
=== win.power.sleep-never-ac ===
  READ -> 0
=== win.power.usb-selective-suspend ===
  READ -> 1
=== win.screen.screen-saver-off ===
  READ -> False
=== win.startup.automatic-sign-in ===
  READ -> 1
=== win.time.sync-source ===
  READ -> NTP
=== summary ===
RESULT: all steps that were run succeeded
(verify-items.ps1 exit code 0)
--- 2. can a standard user change each kind of setting? ---
  before -> rc=0 value=1200
  > powercfg.exe /setacvalueindex SCHEME_CURRENT 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e 1260
    (exit code 0)
  > powercfg.exe /setactive SCHEME_CURRENT
    (exit code 0)
  after the attempt (wanted 1260) -> rc=0 value=1260
  > powercfg.exe /setacvalueindex SCHEME_CURRENT 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e 1200
    (exit code 0)
  > powercfg.exe /setactive SCHEME_CURRENT
    (exit code 0)
  at the end -> rc=0 value=1200 (was 1200)
  before -> 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
  > powercfg.exe /setactive 381b4222-f694-41f0-9685-ff5bb260df2e
    (exit code 0)
  after the attempt (wanted 381b4222-f694-41f0-9685-ff5bb260df2e) -> 381b4222-f694-41f0-9685-ff5bb260df2e
  > powercfg.exe /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
    (exit code 0)
  at the end -> 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c (was 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c)
  before -> active=False time-out=0 seconds
  after turning on -> True
  after turning off -> False
  at the end -> active=False time-out=0 seconds (was active=False time-out=0)
  before -> absent
  > reg.exe add HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power /v LivenestVerifyProbe /t REG_DWORD /d 1 /f
    ERROR: Access is denied.
    (exit code 1)
  after the attempt -> absent
  before -> HiberFilePresent=False
  > powercfg.exe /hibernate off
    Hibernation failed with the following error: A required privilege is not held by the client.
    The following items are preventing hibernation on this system.
    	The system firmware does not support hibernation.
    (exit code 1)
  after the attempt -> HiberFilePresent=False
----- end -----
removed local user 'lnverify' (net user /delete exit code 0)
```

Windows Server 2025 でも同じ結果だった。

```text
OS: Microsoft Windows Server 2025 Datacenter 10.0.26100 (build 26100), AMD64
User: runnervmop6rv\lnverify  administrator: False
RESULT: all steps that were run succeeded
(verify-items.ps1 exit code 0)
```

#### 分かったこと

- 10 項目とも、管理者の権限なしで読めた
- 電源プランと、プランの中の値は、管理者の権限なしで変えられた（公式の説明にも「既定では、権限のないユーザーも電源の設定を変えられる」とある：https://learn.microsoft.com/en-us/windows/win32/power/power-policy-settings ）
- スクリーンセーバーは、そのユーザー自身の設定なので、権限なしで変えられた
- `HKLM` のレジストリ（高速スタートアップ）は「Access is denied」で書けなかった。管理者の権限が要る
- 休止状態は「A required privilege is not held by the client」で変えられなかった。管理者の権限が要る

## 6. USB のセレクティブ サスペンドが、電源オプションに出ていないPC

### 見分け方（公式の説明）

| 状態 | 見分け方 | 根拠 |
|---|---|---|
| 隠されている | `PowerReadSettingAttributes(サブグループ, 設定)` の戻り値に `POWER_ATTRIBUTE_HIDE`（1）が立っている | https://learn.microsoft.com/en-us/windows/win32/api/powrprof/nf-powrprof-powerreadsettingattributes |
| このPCに無い | `PowerReadACValueIndex` が 0 以外（エラー）を返す | https://learn.microsoft.com/en-us/windows/win32/api/powrprof/nf-powrprof-powerreadacvalueindex |

「このPCに無い」ときにどのエラー番号が返るかは、公式の説明に書かれていない（「失敗したら 0 以外」とだけある）。実際に動かしたところ、作り物の GUID では 2（見つからない）が返った。Livenest は「0 以外なら、当てはまらない」と扱う。番号には頼らない。

### 実際の出力（Windows 11）

見つけたときの状態。検証の環境では、隠されていなかった。

```text
##### C1. USB selective suspend: as found #####
  PowerReadSettingAttributes(USB sub, selective suspend) -> 0  (bit 1 = POWER_ATTRIBUTE_HIDE)
  PowerReadACValueIndex -> rc=0 value=1
  HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerSettings\2a737441-1930-4402-8d77-b2bebba308a3\48e6b7a6-50f5-4782-a5d4-53bb8f07e226 : Attributes -> absent
  > powercfg.exe /query SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3
    Power Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)
      GUID Alias: SCHEME_MIN
      Subgroup GUID: 2a737441-1930-4402-8d77-b2bebba308a3  (USB settings)
        Power Setting GUID: 48e6b7a6-50f5-4782-a5d4-53bb8f07e226  (USB selective suspend setting)
          Possible Setting Index: 000
          Possible Setting Friendly Name: Disabled
          Possible Setting Index: 001
          Possible Setting Friendly Name: Enabled
        Current AC Power Setting Index: 0x00000001
        Current DC Power Setting Index: 0x00000001
    (exit code 0)
  > powercfg.exe /qh SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3
    Power Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)
      GUID Alias: SCHEME_MIN
      Subgroup GUID: 2a737441-1930-4402-8d77-b2bebba308a3  (USB settings)
        Power Setting GUID: 0853a681-27c8-4100-a2fd-82013e970683  (Hub Selective Suspend Timeout)
          Minimum Possible Setting: 0x00000000
          Maximum Possible Setting: 0x000186a0
          Possible Settings increment: 0x00000001
          Possible Settings units: Millisecond
        Current AC Power Setting Index: 0x00000032
        Current DC Power Setting Index: 0x00000032
        Power Setting GUID: 48e6b7a6-50f5-4782-a5d4-53bb8f07e226  (USB selective suspend setting)
          Possible Setting Index: 000
          Possible Setting Friendly Name: Disabled
          Possible Setting Index: 001
          Possible Setting Friendly Name: Enabled
        Current AC Power Setting Index: 0x00000001
        Current DC Power Setting Index: 0x00000001
        Power Setting GUID: 498c044a-201b-4631-a522-5c744ed4e678  (Setting IOC on all TDs)
          Possible Setting Index: 000
          Possible Setting Friendly Name: Disabled
          Possible Setting Index: 001
          Possible Setting Friendly Name: Enabled
        Current AC Power Setting Index: 0x00000001
        Current DC Power Setting Index: 0x00000001
        Power Setting GUID: d4e98f31-5ffe-4ce1-be31-1b38b384c009  (USB 3 Link Power Mangement)
          Possible Setting Index: 000
          Possible Setting Friendly Name: Off
          Possible Setting Index: 001
          Possible Setting Friendly Name: Minimum power savings
          Possible Setting Index: 002
          Possible Setting Friendly Name: Moderate power savings
          Possible Setting Index: 003
          Possible Setting Friendly Name: Maximum power savings
        Current AC Power Setting Index: 0x00000002
        Current DC Power Setting Index: 0x00000002
    (exit code 0)
```

存在しない設定（作り物の GUID）を読んだとき。

```text
##### C2. a setting that does not exist (made-up GUID) #####
  PowerReadSettingAttributes(USB sub, made-up GUID) -> 0
  PowerReadACValueIndex(made-up GUID) -> rc=2 value=0
  > powercfg.exe /query SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 11111111-2222-3333-4444-555555555555
    The power scheme, subgroup or setting specified does not exist.
    (exit code 1)
```

わざと隠してから、読む・変える・戻す。そのあと表示を元に戻した。

```text
##### C3. USB selective suspend: hide it, then read / change / revert while hidden #####
  > powercfg.exe /attributes 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 +ATTRIB_HIDE
    (exit code 0)
  attributes after +ATTRIB_HIDE -> 1
  HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerSettings\2a737441-1930-4402-8d77-b2bebba308a3\48e6b7a6-50f5-4782-a5d4-53bb8f07e226 : Attributes -> 1
  powercfg /query while hidden (hidden settings are not listed):
  > powercfg.exe /query SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3
    Power Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)
      GUID Alias: SCHEME_MIN
    (exit code 0)
  READ while hidden -> rc=0 value=1
  > powercfg.exe /setacvalueindex SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0
    (exit code 0)
  > powercfg.exe /setactive SCHEME_CURRENT
    (exit code 0)
  READ after change while hidden (wanted 0) -> rc=0 value=0
  > powercfg.exe /setacvalueindex SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 1
    (exit code 0)
  > powercfg.exe /setactive SCHEME_CURRENT
    (exit code 0)
  READ after revert while hidden (wanted 1) -> rc=0 value=1
  > powercfg.exe /attributes 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 -ATTRIB_HIDE
    (exit code 0)
  attributes after -ATTRIB_HIDE -> 0
  powercfg /query while shown:
  > powercfg.exe /query SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3
    Power Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)
      GUID Alias: SCHEME_MIN
      Subgroup GUID: 2a737441-1930-4402-8d77-b2bebba308a3  (USB settings)
        Power Setting GUID: 48e6b7a6-50f5-4782-a5d4-53bb8f07e226  (USB selective suspend setting)
          Possible Setting Index: 000
          Possible Setting Friendly Name: Disabled
          Possible Setting Index: 001
          Possible Setting Friendly Name: Enabled
        Current AC Power Setting Index: 0x00000001
        Current DC Power Setting Index: 0x00000001
    (exit code 0)
  > powercfg.exe /attributes 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 -ATTRIB_HIDE
    (exit code 0)
  > powercfg.exe /setacvalueindex SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 1
    (exit code 0)
  > powercfg.exe /setactive SCHEME_CURRENT
    (exit code 0)
  at the end: attributes=0 (was 0) value=1 (was 1)
```

#### 分かったこと

- 隠されていても、同じ方法（`PowerReadACValueIndex`、`powercfg /setacvalueindex`）で読めて、変えられて、戻せた。Windows Server 2025 でも同じだった
- 隠すと、`powercfg /query` には出なくなる（`/qh` には出る）。だから Livenest は `powercfg /query` の出力ではなく、`PowerReadACValueIndex` で読む
- 隠すと、レジストリ `HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerSettings\<サブグループ>\<設定>` の `Attributes` が 1 になった。ただしこの置き場所は、公式の説明に見つからなかった。定義では使っていない

### 「表記を出す」ことについて

- 表記を出す・隠す公式の口は `PowerWriteSettingAttributes`（https://learn.microsoft.com/en-us/windows/win32/api/powrprof/nf-powrprof-powerwritesettingattributes ）
- よく使われている `powercfg -attributes … -ATTRIB_HIDE` は、検証の環境で動いた。しかし、公式の説明（https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/powercfg-command-line-options ）にも、`powercfg /?` の出力にも載っていない

```text
##### B. powercfg built-in help: is /attributes listed? #####
  powercfg /? -> 94 lines
  lines that mention 'attrib': 0
  options listed: /LIST, /QUERY, /QUERYALTITUDES, /CHANGE, /CHANGENAME /DUPLICATESCHEME /DELETE, /DELETESETTING /SETACTIVE, /GETACTIVESCHEME /SETACVALUEINDEX /SETDCVALUEINDEX /IMPORT /EXPORT /ALIASES /GETSECURITYDESCRIPTOR /SETSEC
```

- 決めたこと：Livenest は表記を出さない。隠されていても読めて変えられるので、出す必要がない。PCの設定を1つ余計に変えずに済む。「表記を出す」を別の項目にするかどうかは、利用者が決めること（10 章の質問 3）
- 確かめていないこと：本当に表記が出ていない実機での動き。検証の環境では、わざと隠して確かめた。イシューのコメントにあった「コマンドでは出なかった。レジストリでは出た」という報告は、再現していない

機材ごとに切る方法（https://learn.microsoft.com/en-us/windows-hardware/drivers/usbcon/winusb-power-management ）は、ドライバーを作る人向けの説明で、機材のレジストリに書く値の説明だった。利用者のPCで機材ごとに切る公式の口は見つからなかった。

## 7. 会社の管理（グループポリシー）で決められた設定の見分け方

### 公式の説明で分かったこと

| 何を見るか | 見分け方 | 根拠 |
|---|---|---|
| ポリシーの値の置き場所 | ポリシーの値は、`HKLM\Software\Policies`、`HKCU\Software\Policies`、`HKLM\Software\Microsoft\Windows\CurrentVersion\Policies`、`HKCU\Software\Microsoft\Windows\CurrentVersion\Policies` のどれかに書かれる | https://learn.microsoft.com/en-us/previous-versions/windows/desktop/policy/implementing-registry-based-policy |
| 電源の設定 | `PowerSettingAccessCheck` が 1260（`ERROR_ACCESS_DISABLED_BY_POLICY`）を返す。値は `HKLM\Software\Policies\Microsoft\Power\PowerSettings\<設定の GUID>` の `ACSettingIndex` | https://learn.microsoft.com/en-us/windows/win32/api/powrprof/nf-powrprof-powersettingaccesscheck 、https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-power 、https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-power |
| 電源プラン | `PowerSettingAccessCheck(ACCESS_ACTIVE_SCHEME)`。値は `HKLM\Software\Policies\Microsoft\Power\PowerSettings` | 同上 |
| 高速スタートアップ | `HKLM\Software\Policies\Microsoft\Windows\System` の `HiberbootEnabled` | https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-wininit |
| スクリーンセーバー | `HKCU\Software\Policies\Microsoft\Windows\Control Panel\Desktop` の `ScreenSaveActive` | https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-controlpaneldisplay |
| 時刻 | `HKLM\SOFTWARE\Policies\Microsoft\W32Time` の下 | https://learn.microsoft.com/en-us/windows-server/networking/windows-time-service/windows-time-service-tools-and-settings |
| どのポリシーが当たっているか | `gpresult /r /scope computer` | https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/gpresult |

項目ごとの置き場所は、それぞれの JSON の `read.policy` に書いた。USB のセレクティブ サスペンドは、専用のポリシーの説明が見つからなかったので、`PowerSettingAccessCheck` だけを書いた。

### 実際に動かして分かったこと（Windows 11）

ポリシーの置き場所に、手で値を書いただけのとき。`PowerSettingAccessCheck` は 0 のままで、値も変えられた。レジストリに値があるだけでは、電源の設定は「管理されている」にならなかった。

```text
##### D1. group policy: where a policy for a power setting shows up #####
  before: PowerSettingAccessCheck(AC, disk idle) -> 0   PowerReadACValueIndex -> rc=0 value=1200
  HKLM\Software\Policies\Microsoft\Power\PowerSettings\6738e2c4-e8a5-4a42-b16a-e040e769756e : ACSettingIndex -> absent
  write a policy value by hand (the place the documented policy "Turn Off the hard disk (plugged in)" uses):
  > reg.exe add HKLM\Software\Policies\Microsoft\Power\PowerSettings\6738e2c4-e8a5-4a42-b16a-e040e769756e /v ACSettingIndex /t REG_DWORD /d 300 /f
    The operation completed successfully.
    (exit code 0)
  HKLM\Software\Policies\Microsoft\Power\PowerSettings\6738e2c4-e8a5-4a42-b16a-e040e769756e : ACSettingIndex -> 300
  with policy value: PowerSettingAccessCheck(AC, disk idle) -> 0  (1260 = ERROR_ACCESS_DISABLED_BY_POLICY)
  with policy value: PowerReadACValueIndex -> rc=0 value=1200
  try to change the setting while the policy value is there:
  > powercfg.exe /setacvalueindex SCHEME_CURRENT 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e 777
    (exit code 0)
  > powercfg.exe /setactive SCHEME_CURRENT
    (exit code 0)
  after the attempt: PowerReadACValueIndex -> rc=0 value=777
  > powercfg.exe /query SCHEME_CURRENT 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e
    Power Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)
      GUID Alias: SCHEME_MIN
      Subgroup GUID: 0012ee47-9041-4b5d-9b77-535fba8b1442  (Hard disk)
        GUID Alias: SUB_DISK
        Power Setting GUID: 6738e2c4-e8a5-4a42-b16a-e040e769756e  (Turn off hard disk after)
          GUID Alias: DISKIDLE
          Minimum Possible Setting: 0x00000000
          Maximum Possible Setting: 0xffffffff
          Possible Settings increment: 0x00000001
          Possible Settings units: Seconds
        Current AC Power Setting Index: 0x00000309
        Current DC Power Setting Index: 0x000004b0
    (exit code 0)
  > reg.exe delete HKLM\Software\Policies\Microsoft\Power\PowerSettings\6738e2c4-e8a5-4a42-b16a-e040e769756e /f
    The operation completed successfully.
    (exit code 0)
  > powercfg.exe /setacvalueindex SCHEME_CURRENT 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e 1200
    (exit code 0)
  > powercfg.exe /setactive SCHEME_CURRENT
    (exit code 0)
  after removing the policy value: PowerSettingAccessCheck -> 0  PowerReadACValueIndex -> rc=0 value=1200 (was 1200)
```

グループポリシーのしくみを通したとき（ローカルのグループポリシーの `Registry.pol` を書いて `gpupdate` で当てた）。`PowerSettingAccessCheck` は 1260 を返し、読んだ値はポリシーの値（300）になり、変えようとすると `powercfg` が断った。ポリシーを外すと、元に戻った。

```text
##### D1b. group policy: a real local policy (Registry.pol + gpupdate) for the same power setting #####
  before: Registry.pol exists=False gpt.ini exists=False  PowerReadACValueIndex -> 1200
  wrote C:\Windows\System32\GroupPolicy\Machine\Registry.pol (232 bytes) and gpt.ini Version=1
  > gpupdate.exe /target:computer /force
    Updating policy...
    Computer Policy update has completed successfully.
    (exit code 0)
  HKLM\Software\Policies\Microsoft\Power\PowerSettings\6738e2c4-e8a5-4a42-b16a-e040e769756e : ACSettingIndex -> 300
  with the policy applied: PowerSettingAccessCheck(AC, disk idle) -> 1260  (1260 = ERROR_ACCESS_DISABLED_BY_POLICY)
  with the policy applied: PowerReadACValueIndex -> rc=0 value=300
  try to change the setting while the policy is applied:
  > powercfg.exe /setacvalueindex SCHEME_CURRENT 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e 777
    Group policy override settings exist for this power scheme or power setting.
    (exit code 1)
  > powercfg.exe /setactive SCHEME_CURRENT
    (exit code 0)
  after the attempt: PowerReadACValueIndex -> rc=0 value=300
  > powercfg.exe /query SCHEME_CURRENT 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e
    Power Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)
      GUID Alias: SCHEME_MIN
      Subgroup GUID: 0012ee47-9041-4b5d-9b77-535fba8b1442  (Hard disk)
        GUID Alias: SUB_DISK
        Power Setting GUID: 6738e2c4-e8a5-4a42-b16a-e040e769756e  (Turn off hard disk after)
          GUID Alias: DISKIDLE
          Minimum Possible Setting: 0x00000000
          Maximum Possible Setting: 0xffffffff
          Possible Settings increment: 0x00000001
          Possible Settings units: Seconds
        Current AC Power Setting Index: 0x0000012c
        Current DC Power Setting Index: 0x000004b0
    (exit code 0)
  > gpresult.exe /r /scope computer
    Microsoft (R) Windows (R) Operating System Group Policy Result tool v2.0
    © Microsoft Corporation. All rights reserved.
    Created on ‎12/‎3/‎2026 at 6:53:25 PM
    RSOP data for  on runnervmxcptv : Logging Mode
    -----------------------------------------------
    OS Configuration:            Standalone Workstation
    OS Version:                  10.0.26200
    Site Name:                   N/A
    Roaming Profile:
    Local Profile:
    Connected over a slow link?: No
    COMPUTER SETTINGS
    ------------------
        Last time Group Policy was applied: 12/3/2026 at 6:53:18 PM
        Group Policy was applied from:      N/A
        Group Policy slow link threshold:   500 kbps
        Domain Name:                        runnervmxcptv
        Domain Type:                        <Local Computer>
        Applied Group Policy Objects
        -----------------------------
            Local Group Policy
        The computer is a part of the following security groups
        -------------------------------------------------------
    (exit code 0)
  > gpupdate.exe /target:computer /force
    Updating policy...
    Computer Policy update has completed successfully.
    (exit code 0)
  HKLM\Software\Policies\Microsoft\Power\PowerSettings\6738e2c4-e8a5-4a42-b16a-e040e769756e : ACSettingIndex -> absent
  > powercfg.exe /setacvalueindex SCHEME_CURRENT 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e 1200
    (exit code 0)
  > powercfg.exe /setactive SCHEME_CURRENT
    (exit code 0)
  after removing the policy: PowerSettingAccessCheck -> 0  PowerReadACValueIndex -> rc=0 value=1200 (was 1200)
```

#### ポリシーの木と、参加の状態

```text
##### D2. group policy: the four policy trees, gpresult, join state #####
  HKLM:\Software\Policies -> 2 subkeys: Google, Microsoft
  HKLM:\Software\Microsoft\Windows\CurrentVersion\Policies -> 5 subkeys: Attachments, DataCollection, Ext, NonEnum, System
  HKCU:\Software\Policies -> 2 subkeys: Microsoft, Power
  HKCU:\Software\Microsoft\Windows\CurrentVersion\Policies -> 1 subkeys: Explorer
  > gpresult.exe /r /scope computer
    OS Configuration:            Standalone Workstation
    Site Name:                   N/A
        Group Policy was applied from:      N/A
        Applied Group Policy Objects
            Local Group Policy
  > dsregcmd.exe /status
                 AzureAdJoined : NO
              EnterpriseJoined : NO
                  DomainJoined : NO
               WorkplaceJoined : NO
```

#### 分かったこと

- 電源の項目は、`PowerSettingAccessCheck` が 1260 なら「管理されている」と出して、変えない。このとき読める値は、ポリシーの値
- レジストリの項目（高速スタートアップ、スクリーンセーバー、時刻）は、`read.policy` の置き場所に値があれば「管理されている」と出して、変えない
- ポリシーの木には、会社の管理がなくても、アプリやOSが作ったキーがある（検証の環境では `Google`、`Microsoft`、`Power`）。「木にキーがある」だけでは、管理されているとは言えない。項目ごとの値で見る

#### 確かめていないこと

- ドメインやMDM（Intune など）から当たったポリシー。確かめたのは、ローカルのグループポリシーだけ
- MDMで当たった設定の見分け方。公式の説明（https://learn.microsoft.com/en-us/windows/client-management/mdm-diagnose-enrollment ）は調べ方の案内で、項目ごとの読み方は見つけていない。MDMのポリシーの多くは、上と同じポリシーの置き場所に書かれる（上の表の根拠のページに、置き場所が載っている）。そうでないものは、見分けられない
- レジストリの項目（高速スタートアップ、スクリーンセーバー、時刻）に、本物のポリシーを当てる確認

## 8. 機材ごとの設定（定義の形の承認を待っている）

イシューのコメントのとおり、機材ごとの設定は、設計書 5.1 の形では書けない。**下の案が承認されるまで、`items/` には入れない。**

### 形の案

いまの項目に、欄を1つ足す。

```json
{
  "id": "win.audio.enhancements-off",
  "each": {
    "kind": "audio-endpoint",
    "filter": { "flow": ["render", "capture"], "state": ["active"] },
    "key": "endpoint-id",
    "label": "friendly-name"
  },
  "read": { "kind": "audio-endpoint-property", "property": "PKEY_AudioEndpoint_Disable_SysFx" },
  "want": { "value": 1, "profiles": { "streamer": 1, "video-playout": 1, "audio-playout": 1 } }
}
```

| 欄 | 中身 |
|---|---|
| `each.kind` | 何を並べるか。`audio-endpoint`（音の機材）、`network-adapter`、`usb-hub`、`display` |
| `each.filter` | 並べる機材の絞り込み（例：いま使える再生・録音の機材だけ） |
| `each.key` | 機材を見分ける、変わらない名前。記録にはこれを書く |
| `each.label` | 画面に出す名前（例：「Delta Capture 4K」） |

決まりの案は次のとおり。

1. `each` のある項目は、機材ごとに読む。結果は「機材・値・状態」の一覧になる
2. 項目の状態は、機材の中でいちばん悪いものにする（1台でも「変えたほうがよい」なら、その項目は「変えたほうがよい」）
3. 変えるかどうかは、機材ごとに選べる
4. 記録には、機材の `key` と `label`、前の値を書く。**前の値を書けなかった機材は変えない**（いまの決まりと同じ）
5. 元に戻すときに機材がつながっていなければ、「機材が見つからないので戻せない」と出し、記録は残す。つなぎ直せば戻せる
6. 機材が1つもないPCでは「当てはまらない」と出す。「設定済み」とは出さない
7. あとからつないだ機材は、次に見たときに並ぶ

### 待っている候補

| 候補 | 公式の説明 | 読み方・変え方 | 検証の環境で動かした結果 |
|---|---|---|---|
| オーディオの機能拡張を切る | https://learn.microsoft.com/en-us/windows/win32/coreaudio/pkey-audioendpoint-disable-sysfx 、https://support.microsoft.com/en-us/windows/hardware/audio/fix-sound-or-audio-problems-in-windows （「機能拡張が音の問題を起こすことがある。切ると直ることがある」） | `IMMDevice::OpenPropertyStore` で `PKEY_AudioEndpoint_Disable_SysFx` を読む・書く。書くには管理者の権限が要る（https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-immdevice-openpropertystore ） | 機材を並べる口は動いた。機材が 0 だったので、値は読めていない |
| 排他モードを切る | https://learn.microsoft.com/en-us/windows/win32/coreaudio/exclusive-mode-streams （設定の意味と、画面での変え方） | 値の置き場所の公式の説明が見つからない。**手で行う項目になる見込み** | 同上 |
| 排他モードの優先を切る | 同上 | 同上 | 同上 |
| ネットワーク アダプターの省電力を切る | https://learn.microsoft.com/en-us/powershell/module/netadapter/get-netadapterpowermanagement 、https://learn.microsoft.com/en-us/powershell/module/netadapter/set-netadapterpowermanagement | `Get-NetAdapterPowerManagement`・`Set-NetAdapterPowerManagement`（公式の説明では、管理者の権限が要る） | 読めた。仮想のアダプターなので、ほとんどが「Unsupported」。変える確認はしていない |
| USB ハブの「電力の節約のために電源を切る」を外す | 画面での操作の説明だけ（https://learn.microsoft.com/en-us/troubleshoot/windows-client/setup-upgrade-and-drivers/power-management-option-isnt-selected ） | 値を読む・変える公式の口が見つからない。**手で行う項目になる見込み** | USB の機器が 0 |
| 表示の拡大率を 100% に | https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/dpi-related-apis-and-registry-settings | 説明にあるレジストリ（`LogPixels` など）は Windows 8.1 のころの、すべての画面で同じ拡大率にする方式。画面ごとの拡大率の公式の口は見つからない | `LogPixels` は無かった |

音の機材を並べた出力（Windows 11）。

```text
##### E. audio endpoints (per-device settings) #####
  service Audiosrv -> Running, start type Automatic
  service AudioEndpointBuilder -> Running, start type Automatic
  registry HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render -> 0 endpoint keys
  registry HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Capture -> 0 endpoint keys
  IMMDeviceEnumerator::EnumAudioEndpoints(eAll, all states) -> 0 endpoints
  HKCU\Software\Microsoft\Multimedia\Audio : UserDuckingPreference -> absent
```

ネットワーク アダプターを読んだ出力（Windows 11）。

```text
##### F. network adapters (per-device settings) #####
  adapter: Ethernet 6 | Mellanox ConnectX-5 Ex Virtual Adapter | Up
  adapter: vEthernet (Default Switch) | Hyper-V Virtual Ethernet Adapter | Up
  adapter: Ethernet 5 | Microsoft Hyper-V Network Adapter #3 | Up
  Get-NetAdapterPowerManagement -> 3 objects
    Ethernet 6: AllowComputerToTurnOffDevice=Enabled SelectiveSuspend=Unsupported DeviceSleepOnDisconnect=Inactive WakeOnMagicPacket=Unsupported
    vEthernet (Default Switch): AllowComputerToTurnOffDevice= SelectiveSuspend=Unsupported DeviceSleepOnDisconnect=Unsupported WakeOnMagicPacket=Unsupported
    Ethernet 5: AllowComputerToTurnOffDevice=Unsupported SelectiveSuspend=Unsupported DeviceSleepOnDisconnect=Inactive WakeOnMagicPacket=Unsupported
```

USB の機器を並べた出力（Windows 11）。

```text
##### G. USB hubs (per-device settings) #####
  Get-PnpDevice -Class USB -> 0 devices
```

**確かめていないこと**：機材ごとの設定は、どれも実機では読めていない。形が承認されたら、音の機材・USB の機材・本物のネットワーク アダプターがあるPCで確かめる必要がある。GitHub Actions では確かめられない。

## 9. 入れなかった候補と、理由

| 候補 | 入れなかった理由 | 調べたページ |
|---|---|---|
| 更新の時間帯（アクティブ時間） | 公式の方法は、ポリシーの置き場所（`HKLM\Software\Policies\Microsoft\Windows\WindowsUpdate`）に書く方法だけ。書くと、そのPCは「管理されている」扱いになる。設定の画面が使っている置き場所は、公式の説明に見つからない。質問 1 | https://learn.microsoft.com/en-us/windows/deployment/update/waas-restart |
| 更新を一時停止する | 設定の画面とポリシー以外の、公式の口が見つからない | https://learn.microsoft.com/en-us/windows/deployment/update/waas-wu-settings |
| 再起動の通知 | ポリシーだけ。質問 1 と同じ | https://learn.microsoft.com/en-us/windows/deployment/update/waas-restart |
| 通知を止める（応答不可） | 画面での操作の説明だけ。値を読む・変える公式の口が見つからない | https://support.microsoft.com/en-us/windows/experience/notifications-and-do-not-disturb-in-windows |
| ウェルカムの案内、ヒントと提案を止める | 公式の方法はポリシーだけ（`Software\Policies\Microsoft\Windows\CloudContent` の `DisableSoftLanding` など）。ユーザーごとの設定の置き場所は、公式の説明に見つからない。質問 1 と同じ | https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-experience 、https://learn.microsoft.com/en-us/windows/privacy/manage-connections-from-windows-operating-system-components-to-microsoft-services |
| システムの効果音を止める | サウンドの設定を切り替える公式の口が見つからない | Microsoft Learn を検索（見つかったのは質問掲示板だけ） |
| 起動音を止める | 公式の説明は、OSを配るときの設定（応答ファイルの `DisableStartupSound`）だけ。動いているPCの値の置き場所は、公式の説明に見つからない | https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/unattend/microsoft-windows-authentication-authui-disablestartupsound |
| 通信の設定を「何もしない」にする | 設定の意味は公式の説明にある。値の置き場所は見つからない。**手で行う項目の候補**（8 章の形とは別。PC全体の設定） | https://learn.microsoft.com/en-us/windows/win32/coreaudio/stream-attenuation |
| 従量制の扱い | 画面での操作の説明だけ。接続ごとの設定で、公式の口が見つからない | https://support.microsoft.com/en-us/windows/experience/connectivity-networking/metered-connections-in-windows |
| ロック画面までの時間 | 候補が指す設定が1つに決まらない（画面を消すまでの時間、スクリーンセーバーのパスワード、サインインを求めるまでの時間）。質問 2 | — |
| スタートアップの整理 | 起動時に動くものの置き場所（Run キー）は公式の説明にある。しかし「止める・戻す」公式の口が見つからない（消すと元に戻せない）。一覧から選ぶ形も、設計書にない | https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys |
| 最後に時刻が合った時刻 | `w32tm /query /status` で出る。しかし出力は人が読む文で、言葉に頼らずに読む公式の口が見つからない | https://learn.microsoft.com/en-us/windows-server/networking/windows-time-service/windows-time-service-tools-and-settings |
| BIOS・UEFI の自動起動、ASIO の利用 | Microsoft の説明がない（PCの作り手、機材の作り手の説明になる）。質問 4 | — |
| タスクでの自動起動・自動終了 | 「済んだかどうか」を1つの値で読めない。手順だけの項目の形が要る。質問 4 | — |
| サンプルレートの食い違い | イシューのコメントのとおり、公式の根拠が見つかっていないので入れない | — |

参考：外した候補が、検証の環境でどう見えたか（公式の説明にない置き場所を含む。定義には使っていない）。

```text
##### I. candidates that were left out: what this machine shows (for reference only) #####
  HKCU\Control Panel\Desktop : LogPixels -> absent
  HKCU\Control Panel\Desktop : Win8DpiScaling -> 0
  HKCU\Control Panel\Desktop : ScreenSaveActive -> 1
  HKCU\AppEvents\Schemes :  -> .Default
  HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Authentication\LogonUI\BootAnimation : DisableStartupSound -> 1
  HKLM\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings : ActiveHoursStart -> absent
  HKLM\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings : ActiveHoursEnd -> absent
  HKLM\Software\Policies\Microsoft\Windows\WindowsUpdate : SetActiveHours -> absent
  HKLM\Software\Policies\Microsoft\Windows\CloudContent : DisableSoftLanding -> absent
  HKLM:\Software\Microsoft\Windows\CurrentVersion\Run -> 1 entries: SecurityHealth
  HKCU:\Software\Microsoft\Windows\CurrentVersion\Run -> 1 entries: OneDriveSetup
```

時刻（Windows 11）。`w32tm /query /status` の出力は、人が読む文。

```text
##### H. time #####
  service W32Time -> Running, start type Automatic
  HKLM\SYSTEM\CurrentControlSet\Services\W32Time\Parameters : Type -> NTP
  > w32tm.exe /query /status
    Leap Indicator: 0(no warning)
    Stratum: 4 (secondary reference - syncd by (S)NTP)
    Precision: -23 (119.209ns per tick)
    Root Delay: 0.0001382s
    Root Dispersion: 0.0100002s
    ReferenceId: 0x564D5450 (source IP:  86.77.84.80)
    Last Successful Sync Time: 12/3/2026 6:53:38 PM
    Source: VM IC Time Synchronization Provider
    Poll Interval: 10 (1024s)
    (exit code 0)
```

## 10. 質問（設計書にない判断）

イシュー #1 にも同じ質問を書いた。答えが出るまで、該当の候補は入れない。

1. **ポリシーの置き場所に、Livenest が自分で書いてよいか。** 更新の時間帯、再起動の通知、ヒントと提案は、公式の方法がポリシーしかない。書くと、設定の画面に「一部の設定は組織によって管理されています」と出るようになる。元に戻すことはできる
2. **「ロック画面までの時間」は、どの設定のことか。**
3. **USB のセレクティブ サスペンドの「表記を出す」を、別の項目にするか。** いまは、出さなくても読めて変えられるので、項目にしていない
4. **Microsoft 以外の作り手の公式の説明（PCの作り手の BIOS の説明、Steinberg の ASIO の説明）を、根拠にしてよいか。** また、値を読めない「手順だけの項目」を作ってよいか

## 11. JSON の形

設計書 5.1 の欄を、次の形で埋めた。5.1 に書かれていない細かい形は、ここで仮に決めたもの。中核（イシュー #5）で読み込みを作るときに、見直してよい。

| 欄 | 形 |
|---|---|
| `id` | `win.<まとまり>.<名前>`。ファイル名は `<id>.json` |
| `os` | `family`、`min_build`、`max_build`（上限なしは `null`）、`note`（公式の説明が言っている範囲） |
| `title`・`why`・`risk` | `{ "en": …, "ja": … }` |
| `source` | 一覧。1件ごとに `url`、`checked`（確認日）、`official`、`says`（そのページが言っていること） |
| `read` | `kind`（`power-setting`、`power-active-scheme`、`registry`、`power-capability`、`system-parameter`）と、その種類ごとの欄。`policy` は、会社の管理を見分ける場所（5.1 にはない。設計書 10 章の「読めた範囲で管理されていると出す」のために足した） |
| `want` | `value` と、用途の組ごとの `profiles`（`streamer`＝配信機、`video-playout`＝映像送出機、`audio-playout`＝音響送出機）。`null` は「最初は選ばない」 |
| `apply` | `kind` と欄。`kind` が `manual` なら「手で行う項目」で、`steps` に手順 |
| `revert` | `kind: restore-previous`（記録した前の値を、同じ口で書く）。手で行う項目は `null` |
| `needs` | `admin.read`、`admin.apply`、`restart`（`none`・`sign-out`・`restart`） |

`scripts/verify/windows-items/check_items.py` が、根拠URL・確認日・戻し方・id の重なり・英語と日本語を検査する。自動確認で動く。

## 12. 確かめたこと・確かめていないこと

#### 確かめたこと

- 10 項目すべての読み方を、Windows 11（ARM64）と Windows Server 2025 の仮想のPCで動かし、値が読めた
- 自動で変えられる 7 項目すべてで、変える → 読む → 戻す → 読む を動かし、変わったこと・戻ったことを読んで確かめた
- 10 項目すべてを、管理者ではないユーザーで読めた。どの変更に管理者の権限が要るかも、実際に試した
- USB のセレクティブ サスペンドは、隠されていても読めて、変えられて、戻せた
- 電源の設定にグループポリシーが当たっていると、`PowerSettingAccessCheck` で分かり、変更は断られた
- 根拠URLは、すべて 2026-12-04 に開いて、書いてあることを読んだ

#### 確かめていないこと

- 本物のPCでの動き（2 章）。とくに、USB 機器・音の機材・休止状態・モダン スタンバイ
- 休止状態を変える・戻すこと（だから「手で行う項目」にした）
- 高速スタートアップの値がないPCでの動き
- 「高パフォーマンス」のプランがないPC（モダン スタンバイ）での動き。検証の環境には、プランがあった
- 機材ごとの設定のすべて（8 章）
- ドメインやMDMから当たったポリシー（7 章）
- 設定を変えた結果、配信や送出が実際に安定するかどうか。根拠のページが言っている範囲を、文言で超えないようにしている
