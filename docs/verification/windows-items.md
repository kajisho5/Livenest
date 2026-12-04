# Windows の項目の検証の記録

確認日：2026-12-04　／　対象：イシュー #1　／　定義の置き場所：`items/windows/`

設計書 5.2 の候補と、イシュー #1 のコメントで足された候補を、1つずつ調べた記録。公式の説明がある項目だけを定義にした。値を読む公式の方法がない項目は、「手順だけの項目」（Livenest では確かめられない項目）として定義にした。それ以外は、理由を書いて外した。

## 1. まとめ

- 定義にした項目は 22
  - 自動で変えられるもの 7
  - 値を読んで確かめるだけで、設定は手で行うもの 6（うち 3 つは機材ごと）
  - 手順だけの項目 9（値を読む公式の方法がない。Livenest では確かめられない）
- 入れなかった候補は 12（9 章。うち 2 つは利用者が「入れない」と決めたもの）
- 実機（本物のPC）では、まだ何も確かめていない。確かめたのは GitHub Actions の仮想のPC 2 種類だけ（2 章）。音の機材と USB の機器がない環境なので、機材ごとの項目は、機材から値を読むところまで確かめられていない（8 章）
- 利用者が決めたこと（2026-12-04、イシュー #1 のコメント）は 10 章に書いた

## 2. 確かめた環境と、確かめていない環境

実際に動かした記録：https://github.com/kajisho5/Livenest/actions/runs/47257949604 （コミット 0bbb428）。22 項目すべてを、この回で動かした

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

下の 10 項目の読み方は、すべて管理者ではないユーザーで読めることを確かめた（5 章）。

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
- 時刻は「時刻合わせが切られていないか」だけを見る。 最後に合った時刻は、言葉に頼らずに読む公式の方法が見つからなかったので外した（9 章）
- 高速スタートアップの値がないPCでは、変えない。 値がないときに書いて、あとで消す流れは確かめていない

#### スクリーンセーバーの読み方で分かったこと

`SPI_GETSCREENSAVEACTIVE` は、スクリーンセーバーが始まるまでの時間が 0 秒のとき、有効にしても False のままだった（検証の環境は 0 秒だった）。False は「無効」または「始まるまでの時間が 0 秒」のどちらかで、どちらでもスクリーンセーバーは始まらない。変える確認は、確認の間だけ時間を 600 秒にし、Windows に入っているスクリーンセーバーを選んだ状態にして行った。終わったら元に戻した。

### 機材ごとの項目（値を読んで確かめる。設定は手で行う）

| id | 並べるもの | 読み方 | 管理者の権限（読むとき） | 検証の環境での結果 |
|---|---|---|---|---|
| `win.audio.enhancements-off` | 使える再生・録音の機材 | `IMMDevice::OpenPropertyStore` で `PKEY_AudioEndpoint_Disable_SysFx` | 要らない（公式の説明による。実際には確かめていない） | 機材が 0 台で「当てはまらない」。**機材から値を読んだことはない** |
| `win.network.adapter-power-saving-off` | ネットワーク アダプター | `MSFT_NetAdapterPowerManagementSettingData` の `AllowComputerToTurnOffDevice` | 要る | 仮想のアダプター 3 つを読めた |
| `win.screen.scale-100` | 画面 | `GetDpiForMonitor`（96 DPI が 100%） | 要らない | 仮想の画面 1 つを読めた（100%） |

3 つとも、変え方は「手で行う」にした。理由は次のとおり。

- オーディオの機能拡張：公式の書き方はある（同じプロパティに書く。管理者の権限が要る）。しかし検証の環境に音の機材がなく、変えて戻す確認ができなかった。実機で確かめられたら、自動に上げられる
- ネットワーク アダプター：公式の説明では、このプロパティは読み取り専用。変える公式の方法が見つからなかった
- 表示の拡大率：画面の拡大率を設定する公式の方法が見つからなかった

### 手順だけの項目（Livenest では確かめられない）

値を読む公式の方法がない項目。Livenest は手順を見せるだけで、「設定済み」とは出さない。名前に「Livenest では確かめられない」と入れ、定義の `read` に理由を書いた。

| id | 手順の根拠 |
|---|---|
| `win.audio.exclusive-mode-off` | https://learn.microsoft.com/en-us/windows/win32/coreaudio/exclusive-mode-streams |
| `win.audio.exclusive-priority-off` | 同上 |
| `win.audio.communications-do-nothing` | https://learn.microsoft.com/en-us/windows/win32/coreaudio/stream-attenuation |
| `win.usb.hub-power-saving-off` | https://learn.microsoft.com/en-us/troubleshoot/windows-client/setup-upgrade-and-drivers/power-management-option-isnt-selected （Windows Vista 向けのページ） |
| `win.update.active-hours` | https://support.microsoft.com/en-us/windows/deployment/updates-lifecycle/keep-your-pc-up-to-date-with-active-hours |
| `win.update.pause-until-after-show` | https://support.microsoft.com/en-us/windows/deployment/updates-lifecycle/pause-updates-in-windows |
| `win.notify.do-not-disturb-on` | https://support.microsoft.com/en-us/windows/experience/notifications-and-do-not-disturb-in-windows |
| `win.notify.welcome-experience-off` | 同上 |
| `win.notify.tips-off` | 同上 |

手順の日本語の画面の文言は、Microsoft のサポートの日本語のページ（同じページの `ja-jp`）に合わせた。日本語のページが機械翻訳だった3つ（排他モード、USB ハブ、ネットワーク アダプター）は、英語の文言を括弧で添えた。**画面の文言は、どれも実際の画面では確かめていない。**

「排他モードを使わせない」は、用途の組「音響送出機」では最初は選ばない。再生ソフトが排他モードに頼っていることがあるため（イシューのコメントのとおり）。

## 4. 読む → 変える → 読む → 戻す → 読む　の実際の出力

`scripts/verify/windows-items/verify-items.ps1` は、`items/windows/*.json` を読み、そこに書いた読み方・変え方・戻し方を動かす。いまの値がすでに配信向けの値と同じ項目は、いったん別の値にしてから確かめる（同じ値を書くだけでは、変わったことが分からないため）。

### Windows 11（`windows-11-arm`）

```text
OS: Microsoft Windows 11 Enterprise 10.0.26200 (build 26200), ARM64
User: runnervmxcptv\runneradmin  administrator: True
```

```text
Mode: full
=== win.audio.communications-do-nothing ===
  READ -> cannot check (steps-only item: there is no value to read)
  manual item: nothing is changed
=== win.audio.enhancements-off ===
  READ -> not applicable (no device of this kind on this machine)
  manual item: nothing is changed
=== win.audio.exclusive-mode-off ===
  READ -> cannot check (steps-only item: there is no value to read)
  manual item: nothing is changed
=== win.audio.exclusive-priority-off ===
  READ -> cannot check (steps-only item: there is no value to read)
  manual item: nothing is changed
=== win.network.adapter-power-saving-off ===
  READ -> 3 device(s)
    device: Ethernet 5 (Microsoft Hyper-V Network Adapter #3) | key={550F2A09-AC31-4FDD-9B7D-450548D8BC17} | value=0 
    device: Ethernet 6 (Mellanox ConnectX-5 Ex Virtual Adapter) | key={4BE80B95-C49F-468F-90D0-FB28280B1BE2} | value=2 
    device: vEthernet (Default Switch) (Hyper-V Virtual Ethernet Adapter) | key={4A489B2C-F957-49A4-843A-40EAE8BD4449} | could not read (AllowComputerToTurnOffDevice is empty for this adapter)
  manual item: nothing is changed
=== win.notify.do-not-disturb-on ===
  READ -> cannot check (steps-only item: there is no value to read)
  manual item: nothing is changed
=== win.notify.tips-off ===
  READ -> cannot check (steps-only item: there is no value to read)
  manual item: nothing is changed
=== win.notify.welcome-experience-off ===
  READ -> cannot check (steps-only item: there is no value to read)
  manual item: nothing is changed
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
=== win.screen.scale-100 ===
  READ -> 1 device(s)
    device: \\.\DISPLAY1 | key=\\.\DISPLAY1 | value=100 effective DPI 96, primary=True
  manual item: nothing is changed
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
=== win.update.active-hours ===
  READ -> cannot check (steps-only item: there is no value to read)
  manual item: nothing is changed
=== win.update.pause-until-after-show ===
  READ -> cannot check (steps-only item: there is no value to read)
  manual item: nothing is changed
=== win.usb.hub-power-saving-off ===
  READ -> cannot check (steps-only item: there is no value to read)
  manual item: nothing is changed
=== summary ===
win.audio.communications-do-nothing  read=cannot-check    before=                                       change=manual item (nothing to change)
win.audio.enhancements-off           read=not-applicable  before=                                       change=manual item (nothing to change)
win.audio.exclusive-mode-off         read=cannot-check    before=                                       change=manual item (nothing to change)
win.audio.exclusive-priority-off     read=cannot-check    before=                                       change=manual item (nothing to change)
win.network.adapter-power-saving-off read=read-each       before=3 device(s)                            change=manual item (nothing to change)
win.notify.do-not-disturb-on         read=cannot-check    before=                                       change=manual item (nothing to change)
win.notify.tips-off                  read=cannot-check    before=                                       change=manual item (nothing to change)
win.notify.welcome-experience-off    read=cannot-check    before=                                       change=manual item (nothing to change)
win.power.disk-never-off-ac          read=read            before=1200                                   change=changed and reverted
win.power.display-never-off-ac       read=read            before=0                                      change=changed and reverted
win.power.fast-startup-off           read=read            before=1                                      change=changed and reverted
win.power.hibernate-off              read=read            before=False                                  change=manual item (nothing to change)
win.power.plan-high-performance      read=read            before=8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c   change=changed and reverted
win.power.sleep-never-ac             read=read            before=0                                      change=changed and reverted
win.power.usb-selective-suspend      read=read            before=1                                      change=changed and reverted
win.screen.scale-100                 read=read-each       before=1 device(s)                            change=manual item (nothing to change)
win.screen.screen-saver-off          read=read            before=True                                   change=changed and reverted
win.startup.automatic-sign-in        read=read            before=1                                      change=manual item (nothing to change)
win.time.sync-source                 read=read            before=NTP                                    change=manual item (nothing to change)
win.update.active-hours              read=cannot-check    before=                                       change=manual item (nothing to change)
win.update.pause-until-after-show    read=cannot-check    before=                                       change=manual item (nothing to change)
win.usb.hub-power-saving-off         read=cannot-check    before=                                       change=manual item (nothing to change)
RESULT: all steps that were run succeeded
```

このあと、もう一度すべて読み、変える前の値に戻っていることを確かめた（同じ記録の「3. 変えたあと、元の値に戻っていることを読み直す」）。

### Windows Server 2025（`windows-latest`）　まとめだけ

```text
OS: Microsoft Windows Server 2025 Datacenter 10.0.26100 (build 26100), AMD64
User: runnervmop6rv\runneradmin  administrator: True
=== summary ===
win.audio.communications-do-nothing  read=cannot-check    before=                                       change=manual item (nothing to change)
win.audio.enhancements-off           read=not-applicable  before=                                       change=manual item (nothing to change)
win.audio.exclusive-mode-off         read=cannot-check    before=                                       change=manual item (nothing to change)
win.audio.exclusive-priority-off     read=cannot-check    before=                                       change=manual item (nothing to change)
win.network.adapter-power-saving-off read=read-each       before=3 device(s)                            change=manual item (nothing to change)
win.notify.do-not-disturb-on         read=cannot-check    before=                                       change=manual item (nothing to change)
win.notify.tips-off                  read=cannot-check    before=                                       change=manual item (nothing to change)
win.notify.welcome-experience-off    read=cannot-check    before=                                       change=manual item (nothing to change)
win.power.disk-never-off-ac          read=read            before=0                                      change=changed and reverted
win.power.display-never-off-ac       read=read            before=0                                      change=changed and reverted
win.power.fast-startup-off           read=read            before=0                                      change=changed and reverted
win.power.hibernate-off              read=read            before=False                                  change=manual item (nothing to change)
win.power.plan-high-performance      read=read            before=8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c   change=changed and reverted
win.power.sleep-never-ac             read=read            before=0                                      change=changed and reverted
win.power.usb-selective-suspend      read=read            before=1                                      change=changed and reverted
win.screen.scale-100                 read=read-each       before=1 device(s)                            change=manual item (nothing to change)
win.screen.screen-saver-off          read=read            before=True                                   change=changed and reverted
win.startup.automatic-sign-in        read=read            before=1                                      change=manual item (nothing to change)
win.time.sync-source                 read=read            before=NTP                                    change=manual item (nothing to change)
win.update.active-hours              read=cannot-check    before=                                       change=manual item (nothing to change)
win.update.pause-until-after-show    read=cannot-check    before=                                       change=manual item (nothing to change)
win.usb.hub-power-saving-off         read=cannot-check    before=                                       change=manual item (nothing to change)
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
=== win.audio.communications-do-nothing ===
  READ -> cannot check (steps-only item: there is no value to read)
=== win.audio.enhancements-off ===
  READ -> not applicable (no device of this kind on this machine)
=== win.audio.exclusive-mode-off ===
  READ -> cannot check (steps-only item: there is no value to read)
=== win.audio.exclusive-priority-off ===
  READ -> cannot check (steps-only item: there is no value to read)
=== win.network.adapter-power-saving-off ===
  READ -> unknown: this item needs administrator rights to read, and this user is not an administrator (not read)
=== win.notify.do-not-disturb-on ===
  READ -> cannot check (steps-only item: there is no value to read)
=== win.notify.tips-off ===
  READ -> cannot check (steps-only item: there is no value to read)
=== win.notify.welcome-experience-off ===
  READ -> cannot check (steps-only item: there is no value to read)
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
=== win.screen.scale-100 ===
  READ -> 1 device(s)
    device: \\.\DISPLAY1 | key=\\.\DISPLAY1 | value=100 effective DPI 96, primary=True
=== win.screen.screen-saver-off ===
  READ -> False
=== win.startup.automatic-sign-in ===
  READ -> 1
=== win.time.sync-source ===
  READ -> NTP
=== win.update.active-hours ===
  READ -> cannot check (steps-only item: there is no value to read)
=== win.update.pause-until-after-show ===
  READ -> cannot check (steps-only item: there is no value to read)
=== win.usb.hub-power-saving-off ===
  READ -> cannot check (steps-only item: there is no value to read)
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

### Windows Server 2025

```text
OS: Microsoft Windows Server 2025 Datacenter 10.0.26100 (build 26100), AMD64
User: runnervmop6rv\lnverify  administrator: False
RESULT: all steps that were run succeeded
(verify-items.ps1 exit code 0)
--- 2. can a standard user change each kind of setting? ---
  before -> rc=0 value=0
  > powercfg.exe /setacvalueindex SCHEME_CURRENT 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e 1260
    You do not have the permissions required to perform this action.
    (exit code 1)
  > powercfg.exe /setactive SCHEME_CURRENT
    You do not have the permissions required to perform this action.
    (exit code 1)
  after the attempt (wanted 1260) -> rc=0 value=0
  > powercfg.exe /setacvalueindex SCHEME_CURRENT 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e 0
    You do not have the permissions required to perform this action.
    (exit code 1)
  > powercfg.exe /setactive SCHEME_CURRENT
    You do not have the permissions required to perform this action.
    (exit code 1)
  at the end -> rc=0 value=0 (was 0)
  before -> 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
  > powercfg.exe /setactive 381b4222-f694-41f0-9685-ff5bb260df2e
    You do not have the permissions required to perform this action.
    (exit code 1)
  after the attempt (wanted 381b4222-f694-41f0-9685-ff5bb260df2e) -> 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
  > powercfg.exe /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
    You do not have the permissions required to perform this action.
    (exit code 1)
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

#### 分かったこと

- 22 項目のうち 12 項目は、管理者の権限なしで読み方が動いた（Windows 11・Windows Server 2025 とも）。このうちオーディオの機能拡張は、機材が 0 台で「当てはまらない」と出ただけで、値は読んでいない。残りは、手順だけの 9 項目（読む値がない）と、ネットワーク アダプターの 1 項目（管理者の権限が要る）
- 電源プランと、プランの中の値は、**Windows 11 では**管理者の権限なしで変えられた。**Windows Server 2025 では断られた**（「You do not have the permissions required to perform this action.」）。公式の説明には「既定では、権限のないユーザーも電源の設定を変えられる」とある（https://learn.microsoft.com/en-us/windows/win32/power/power-policy-settings ）が、OSによって違った。定義では「管理者の権限は要らない」とし、断られたときは権限を求める、と注記した
- スクリーンセーバーは、そのユーザー自身の設定なので、権限なしで変えられた
- `HKLM` のレジストリ（高速スタートアップ）は「Access is denied」で書けなかった。管理者の権限が要る
- 休止状態は「A required privilege is not held by the client」で変えられなかった。管理者の権限が要る
- ネットワーク アダプターの省電力は、管理者の権限がないと正しく読めなかった。1つ前の回（https://github.com/kajisho5/Livenest/actions/runs/のある項目）の決まりは次のとおり。）で権限なしで読んだところ、Windows 11 では 3 つのうち 1 つしか返らず、Windows Server 2025 ではエラーになった。欠けた一覧を「読めた」と出さないよう、権限がないときは読まずに「分からない」と出すことにした

権限なしで読んだときの出力（1つ前の回。Windows 11）。

```text
=== win.network.adapter-power-saving-off ===
  READ -> 1 device(s)
    device: vEthernet (Default Switch) (Hyper-V Virtual Ethernet Adapter) | key={5E60A678-867B-45FA-A77B-E44D4E13E4E6} | could not read (AllowComputerToTurnOffDevice is empty for this adapter)
```

同じく、Windows Server 2025。

```text
=== win.network.adapter-power-saving-off ===
  READ -> unknown: needs administrator, as the definition says (A device attached to the system is not functioning. )
```

#### 前の記録の訂正

この記録の最初のバージョン（PR #20）には、「Windows Server 2025 でも同じ結果だった」と書いていた。これは誤りだった。Windows Server 2025 の出力の先頭だけを見て書いており、電源の設定の変更が断られていたことを見落としていた。上のとおり直した。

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
  options listed: /LIST, /QUERY, /QUERYALTITUDES, /CHANGE, /CHANGENAME /DUPLICATESCHEME /DELETE, /DELETESETTING /SETACTIVE, /GETACTIVESCHEME /SETACVALUEINDEX /SETDCVALUEINDEX /IMPORT /EXPORT /ALIASES /GETSECURITYDESCRIPTOR /SETSECURITYDESCRIPTOR /HIBERNATE, /A
```

- 決めたこと：Livenest は表記を出さない。隠されていても読めて変えられるので、出す必要がない。PCの設定を1つ余計に変えずに済む。利用者も「別の項目にしない」と決めた（10 章）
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
    Created on ‎12/‎3/‎2026 at 7:17:43 PM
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
        Last time Group Policy was applied: 12/3/2026 at 7:17:36 PM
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

## 8. 機材ごとの項目

機材ごとの項目の形（`each`）は、2026-12-04 に承認された。形と決まりは設計書 5.1 に書いた。定義にした 3 項目と、機材ごとの手順だけの項目は 3 章の表のとおり。

### 実際の出力（Windows 11）

音の機材。機材を並べる口は動いたが、機材が 0 台だった。

```text
##### E. audio endpoints (per-device settings) #####
  service Audiosrv -> Running, start type Automatic
  service AudioEndpointBuilder -> Running, start type Automatic
  registry HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render -> 0 endpoint keys
  registry HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Capture -> 0 endpoint keys
  IMMDeviceEnumerator::EnumAudioEndpoints(eAll, all states) -> 0 endpoints
  HKCU\Software\Microsoft\Multimedia\Audio : UserDuckingPreference -> absent
```

オーディオの機能拡張の値（0 と 1）の意味。公式の説明のページには名前（`ENDPOINT_SYSFX_ENABLED`・`ENDPOINT_SYSFX_DISABLED`）だけがあり、数は Windows SDK のヘッダーにあった。

```text
##### E1b. audio enhancements: the numbers behind ENDPOINT_SYSFX_ENABLED / DISABLED (Windows SDK header) #####
  C:\Program Files (x86)\Windows Kits\10\Include\10.0.26100.0\um\mmdeviceapi.h
    line 168: #define ENDPOINT_SYSFX_ENABLED          0x00000000  // System Effects are enabled.
    line 169: #define ENDPOINT_SYSFX_DISABLED         0x00000001  // System Effects are disabled.
```

画面。

```text
##### E3. displays (per-device settings) #####
  EnumDisplayMonitors -> 1 displays
    device|primary|effective DPI|GetDpiForMonitor result = \\.\DISPLAY1|True|96|0
  HKCU\Control Panel\Desktop : LogPixels -> absent
```

ネットワーク アダプター。

```text
##### F. network adapters (per-device settings) #####
  adapter: Ethernet 5 | Microsoft Hyper-V Network Adapter #3 | Up
  adapter: Ethernet 6 | Mellanox ConnectX-5 Ex Virtual Adapter | Up
  adapter: vEthernet (Default Switch) | Hyper-V Virtual Ethernet Adapter | Up
  Get-NetAdapterPowerManagement -> 3 objects
  MSFT_NetAdapterPowerManagementSettingData -> 3 objects
    Ethernet 5: InstanceID={550F2A09-AC31-4FDD-9B7D-450548D8BC17} AllowComputerToTurnOffDevice=Unsupported (0=Unsupported 1=Disabled 2=Enabled)
    Ethernet 6: InstanceID={4BE80B95-C49F-468F-90D0-FB28280B1BE2} AllowComputerToTurnOffDevice=Enabled (0=Unsupported 1=Disabled 2=Enabled)
    vEthernet (Default Switch): InstanceID={4A489B2C-F957-49A4-843A-40EAE8BD4449} AllowComputerToTurnOffDevice= (0=Unsupported 1=Disabled 2=Enabled)
    Ethernet 5: AllowComputerToTurnOffDevice=Unsupported SelectiveSuspend=Unsupported DeviceSleepOnDisconnect=Inactive WakeOnMagicPacket=Unsupported
    Ethernet 6: AllowComputerToTurnOffDevice=Enabled SelectiveSuspend=Unsupported DeviceSleepOnDisconnect=Inactive WakeOnMagicPacket=Unsupported
    vEthernet (Default Switch): AllowComputerToTurnOffDevice= SelectiveSuspend=Unsupported DeviceSleepOnDisconnect=Unsupported WakeOnMagicPacket=Unsupported
```

USB の機器。0 台だった。

```text
##### G. USB hubs (per-device settings) #####
  Get-PnpDevice -Class USB -> 0 devices
```

### 分かったこと

- ネットワーク アダプターの `AllowComputerToTurnOffDevice` は、0（対応していない）・2（有効）・値なし、の 3 通りが出た。値なしのアダプターは「読めなかった」と出す。0 のアダプターは「当てはまらない」
- 画面は、`GetDpiForMonitor` の結果が 96 DPI（100%）だった

### 確かめていないこと

- **音の機材から値を読むこと。** 検証の環境には音の機材がない。`win.audio.enhancements-off` の読み方は、公式の口を呼ぶところまでしか動いていない。定義の `read.unverified` にも書いた
- 本物のネットワーク アダプター（有線・無線）、「無効」（1）の値
- 100% 以外の拡大率の画面、画面が 2 つ以上あるPC
- USB ハブ、排他モード、排他モードの優先、通信の設定の手順（画面を開いて確かめていない）
- 機材ごとの項目は、機材のある実機でしか確かめられない。GitHub Actions では確かめられない

## 9. 入れなかった候補と、理由

| 候補 | 入れなかった理由 | 調べたページ |
|---|---|---|
| ロック画面までの時間 | 利用者が「入れない」と決めた（「画面を消さない」「スクリーンセーバーを切る」で足りる） | — |
| USB のセレクティブ サスペンドの「表記を出す」 | 利用者が「別の項目にしない」と決めた（出さなくても読めて変えられた。6 章） | — |
| 再起動の通知 | 公式の方法はポリシーだけで、Livenest はポリシーの置き場所に書かない。画面での手順の公式の説明も、調べたページには見つからなかった | https://learn.microsoft.com/en-us/windows/deployment/update/waas-restart |
| システムの効果音を止める | 値を読む・変える公式の方法も、画面での手順の公式の説明も、見つからなかった | Microsoft Learn を検索（見つかったのは質問掲示板だけ） |
| 起動音を止める | 公式の説明は、OSを配るときの設定（応答ファイルの `DisableStartupSound`）だけ。動いているPCでの手順の説明は見つからなかった | https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/unattend/microsoft-windows-authentication-authui-disablestartupsound |
| 従量制の扱い | 候補が、従量制を「入れる」のか「切る」のかを決めていない。画面での手順の説明はある | https://support.microsoft.com/en-us/windows/experience/connectivity-networking/metered-connections-in-windows |
| スタートアップの整理 | 起動時に動くものの置き場所（Run キー）は公式の説明にある。しかし「止める・戻す」公式の方法が見つからない（消すと元に戻せない）。一覧から選ぶ形も、設計書にない | https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys |
| 最後に時刻が合った時刻 | `w32tm /query /status` で出る。しかし出力は人が読む文で、言葉に頼らずに読む公式の方法が見つからない | https://learn.microsoft.com/en-us/windows-server/networking/windows-time-service/windows-time-service-tools-and-settings |
| BIOS・UEFI の自動起動 | 手順だけの項目にはできる。しかし設定の名前と手順がPCの作り手ごとに違い、1つのページを根拠にできない。作り手ごとの公式のページを集める必要がある。イシュー #12（手で行う項目と、用途の組）で扱うのがよい | — |
| ASIO の利用 | 手順だけの項目にはできる。しかし、手順は機材の作り手のドライバーごとに違う。また候補が「何をどうする」のかを決めていない。イシュー #12 で扱うのがよい | — |
| タスクでの自動起動・自動終了 | 手順だけの項目にはできる。しかし、何時に何を動かすかは現場ごとに違い、項目として勧める値がない。イシュー #12 で扱うのがよい | — |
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
    Root Delay: 0.0000861s
    Root Dispersion: 0.0100002s
    ReferenceId: 0x564D5450 (source IP:  86.77.84.80)
    Last Successful Sync Time: 12/3/2026 7:18:09 PM
    Source: VM IC Time Synchronization Provider
    Poll Interval: 10 (1024s)
    (exit code 0)
```

## 10. 利用者が決めたこと（2026-12-04）

質問への答えは、イシュー #1 のコメントに記録されている（ https://github.com/kajisho5/Livenest/issues/1#issuecomment-7399683850 ）。

| 決まったこと | この記録・定義でしたこと |
|---|---|
| ポリシーの置き場所に Livenest は書かない。更新の時間帯などは「手で行う項目」にする | 更新のアクティブ時間、ウェルカムの案内、ヒントと提案を、手順だけの項目にした。再起動の通知は、手順の公式の説明が見つからず、外した |
| 「ロック画面までの時間」は入れない | 入れていない |
| USB の「表記を出す」ことは、別の項目にしない | 項目にしていない |
| Microsoft 以外の作り手の公式の説明を根拠にしてよい。値を読めない「手順だけの項目」を作ってよい。画面と定義に「確かめられない項目」と明記する | 設計書 5.1 に書いた。手順だけの項目を 9 つ定義にした。今回の根拠は、すべて Microsoft の説明 |
| 機材ごとの項目の形（`each`）は、提案のとおり | 設計書 5.1 に書いた。3 項目を定義にした |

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

足した形（設計書 5.1 に書いたもの）は次のとおり。

| 欄 | 形 |
|---|---|
| `each` | 機材ごとの項目にだけ書く。`kind`（`audio-endpoint`・`network-adapter`・`usb-hub`・`display`）、`filter`、`key`、`label` |
| `read.kind` が `none` | 手順だけの項目。`read.cannot_check` に、確かめられない理由を書く。`apply.kind` は `manual` だけ。名前に「Livenest では確かめられない」（英語は cannot check）を入れる。検査がこれを確かめる |
| `want.text` | 手順だけの項目の「こうなっていればよい」という文。`want.value` は `null`。`profiles` は、その用途の組で最初から選ぶなら `true` |
| `read.unverified` | 実機で確かめていない読み方に書く注記 |

## 12. 確かめたこと・確かめていないこと

#### 確かめたこと

- 値を読む 13 項目のうち、機材のない 1 項目（オーディオの機能拡張）を除く 12 項目で、Windows 11（ARM64）と Windows Server 2025 の仮想のPCで値が読めた
- 自動で変えられる 7 項目すべてで、変える → 読む → 戻す → 読む を動かし、変わったこと・戻ったことを読んで確かめた
- 管理者ではないユーザーで読める項目と、読めない項目を、実際に試して分けた。どの変更に管理者の権限が要るかも試した
- USB のセレクティブ サスペンドは、隠されていても読めて、変えられて、戻せた
- 電源の設定にグループポリシーが当たっていると、`PowerSettingAccessCheck` で分かり、変更は断られた
- 根拠URLは、すべて 2026-12-04 に開いて、書いてあることを読んだ
- 定義の検査が、機材ごとの項目と手順だけの項目の決まりを破った定義を落とすこと（`test_check_items.py`）

#### 確かめていないこと

- 本物のPCでの動き（2 章）。とくに、USB 機器・音の機材・休止状態・モダン スタンバイ
- 音の機材から値を読むこと（8 章）
- 休止状態を変える・戻すこと（だから「手で行う項目」にした）
- 高速スタートアップの値がないPCでの動き
- 「高パフォーマンス」のプランがないPC（モダン スタンバイ）での動き。検証の環境には、プランがあった
- 手で行う手順と、画面の文言のすべて。画面を開いて確かめていない。手順だけの 9 項目は、Livenest では済んだかどうかを確かめられない
- ドメインやMDMから当たったポリシー（7 章）
- 設定を変えた結果、配信や送出が実際に安定するかどうか。根拠のページが言っている範囲を、文言で超えないようにしている

