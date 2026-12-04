# macOS の項目の検証の記録

確認日：2026-12-04　／　対象：イシュー #2　／　定義の置き場所：`items/macos/`

設計書 5.3 の候補を、1つずつ調べた記録。Apple の公式の説明がある項目だけを定義にした。値を読む方法が使えない項目は、「手順だけの項目」（Livenest では確かめられない項目）として定義にした。それ以外は、理由を書いて外した。

## 1. まとめ

- 定義にした項目は 11
  - 自動で変えられるもの 0
  - 値を読んで確かめるだけで、設定は手で行うもの 5（電源の5項目。`pmset` で読む）
  - 手順だけの項目 6（Livenest では確かめられない）
- 自動で変えられる項目が 0 なのは、次の2つの理由による
  - 電源の5項目は、変えるのに管理者（root）の権限が要る。macOS では当面、管理者の権限が要る項目は「手で行う項目」にする（設計書 6.5）
  - 利用者ごとの設定（通知、集中モード、スクリーンセーバ）は、権限なしで読む・変える方法で、Apple が説明していて、検証の環境で動かせるものが見つからなかった（3 章、7 章）
- 入れなかった候補は 3（9 章）。「FileVault の案内」は、別の項目にせず、自動ログインの項目の手順に入れた
- 対象は macOS 15（Sequoia）と macOS 26（Tahoe）。スクリーンセーバの項目だけは macOS 15 まで（3 章）。**macOS 27 では何も確かめていない**（GitHub Actions に macOS 27 の環境がない。2 章）
- 実機（本物のMac）では、まだ何も確かめていない。確かめたのは GitHub Actions の仮想のMac 4 種類だけ（2 章）
- 決めてほしかった4つのことは 2026-12-04 に利用者が決めた（10 章）。定義は変えていない

## 2. 確かめた環境と、確かめていない環境

実際に動かした記録：https://github.com/kajisho5/Livenest/actions/runs/47266295237 （コミット 98c6726）。11 項目すべてを、この回で動かした。下に写した出力は、すべてこの回のもの。

| 環境 | macOS | 機種の表示 | 分かったこと |
|---|---|---|---|
| `macos-15` | 15.8.2（24H232）、arm64 | `VirtualMac2,1`（Apple Virtual Machine 1、Apple M1 (Virtual)） | Apple シリコンでの読み方。Power Nap がある。停電後の起動はない |
| `macos-26` | 26.7.2（25G332）、arm64 | 同上 | 同上（macOS 26） |
| `macos-15-intel` | 15.7.9（24G830）、x86_64 | `Macmini6,2`（プロセッサ名は Unknown、画面は Apple Paravirtualized Graphics Device） | Intel での読み方。停電後の起動がある。Power Nap はない |
| `macos-26-intel` | 26.6.1（25G76）、x86_64 | 同上 | 同上（macOS 26） |

4 つとも仮想のMacで、次のとおり。

- 電源は `AC Power` だけ（`pmset -g ps` は `Now drawing from 'AC Power'`）。バッテリーがない
- スリープを止める仕組みが、環境の側で動いている（`pmset -g assertions` に `Anka sleeplessness`。7 章）。実際にスリープすること・画面が消えることは起きない
- 本物の画面と、本物のディスクがない
- FileVault はオフ。自動ログインは `runner` に設定済み
- 会社の管理に入っていない（`profiles status -type enrollment` は、DEP も MDM も `No`）
- サインインしているユーザー（`runner`）は管理者で、`sudo` がパスワードなしで通る

Apple シリコンの環境の表示（`macos-15`）。

```text
##### A. environment #####
  > sw_vers
    ProductName:		macOS
    ProductVersion:		15.8.2
    BuildVersion:		24H232
    (exit code 0)
  > uname -m
    arm64
    (exit code 0)
  > sysctl -n hw.model
    VirtualMac2,1
    (exit code 0)
  > system_profiler SPHardwareDataType (serial number and UUID lines removed)
    Hardware:

        Hardware Overview:

          Model Name: Apple Virtual Machine 1
          Model Identifier: VirtualMac2,1
          Model Number: VM0001LL/A
          Chip: Apple M1 (Virtual)
          Total Number of Cores: 3
          Memory: 7 GB
          System Firmware Version: mBoot-20457.41.3
          OS Loader Version: 11881.140.96.703.5
          Activation Lock Status: Disabled

  > id -un
    runner
    (exit code 0)
  > dseditgroup -o checkmember -m runner admin
    yes runner is a member of admin
    (exit code 0)
  tools that come with macOS:
    pmset            /usr/bin/pmset
    defaults         /usr/bin/defaults
    systemsetup      /usr/sbin/systemsetup
    softwareupdate   /usr/sbin/softwareupdate
    fdesetup         /usr/bin/fdesetup
    sysadminctl      /usr/sbin/sysadminctl
    system_profiler  /usr/sbin/system_profiler
    profiles         /usr/bin/profiles
    scutil           /usr/sbin/scutil
    caffeinate       /usr/bin/caffeinate
```

Intel の環境の表示（`macos-15-intel`）。

```text
##### A. environment #####
  > sw_vers
    ProductName:		macOS
    ProductVersion:		15.7.9
    BuildVersion:		24G830
    (exit code 0)
  > uname -m
    x86_64
    (exit code 0)
  > sysctl -n hw.model
    Macmini6,2
    (exit code 0)
  > system_profiler SPHardwareDataType (serial number and UUID lines removed)
    Hardware:

        Hardware Overview:

          Model Name: Mac mini
          Model Identifier: Macmini6,2
          Processor Name: Unknown
          Processor Speed: 3.19 GHz
          Number of Processors: 1
          Total Number of Cores: 4
          L2 Cache (per Core): 256 KB
          L3 Cache: 12 MB
          Memory: 14 GB
          System Firmware Version: 1.00
          OS Loader Version: 583~2317

  > id -un
    runner
    (exit code 0)
  > dseditgroup -o checkmember -m runner admin
    yes runner is a member of admin
    (exit code 0)
  tools that come with macOS:
    pmset            /usr/bin/pmset
    defaults         /usr/bin/defaults
    systemsetup      /usr/sbin/systemsetup
    softwareupdate   /usr/sbin/softwareupdate
    fdesetup         /usr/bin/fdesetup
    sysadminctl      /usr/sbin/sysadminctl
    system_profiler  /usr/sbin/system_profiler
    profiles         /usr/bin/profiles
    scutil           /usr/sbin/scutil
    caffeinate       /usr/bin/caffeinate
```

#### 確かめていないこと

- 本物のMac（デスクトップ、ノートブック、バッテリーのある機種）での動き
- macOS 27、macOS 14 以前での動き。定義の範囲は macOS 15〜26 で、範囲の外では Livenest は「分からない」と出す。macOS 27 は実機での検証（イシュー #15）に回した（10 章）
- 日本語の macOS での動き。`pmset -g custom` と `pmset -g cap` の出力が、表示の言葉で変わらないかどうかは確かめていない（検証の環境は英語）
- 設定を変えたあと、実際の本番でスリープや画面がどう動くか
- 「システム設定」の画面。手順の画面の文言は、どれも実際の画面では確かめていない

## 3. 定義にした項目

### 値を読んで確かめる項目（設定は手で行う）

5 項目とも、`pmset -g cap` で「そのMacに設定があるか」を見てから、`pmset -g custom` の `AC Power:` のまとまりから値を読む。どちらも管理者の権限なしで読めた（5 章）。読むのは、電源アダプタにつないでいるときの値だけ。

| id | 読む設定 | 配信向けの値 | 手順のコマンド | 検証の環境での結果 |
|---|---|---|---|---|
| `mac.power.sleep-never-ac` | `sleep` | 0 | `sudo pmset -c sleep 0` | 4 つとも読めた（0）。変えて戻せた |
| `mac.power.display-never-off-ac` | `displaysleep` | 0 | `sudo pmset -c displaysleep 0` | 4 つとも読めた（0）。変えて戻せた |
| `mac.power.disk-never-off-ac` | `disksleep` | 0 | `sudo pmset -c disksleep 0` | 4 つとも読めた（0）。変えて戻せた |
| `mac.power.restart-after-power-failure` | `autorestart` | 1 | `sudo pmset -c autorestart 1` | Intel の 2 つで読めた（0）。変えて戻せた。Apple シリコンの 2 つは「当てはまらない」（`pmset -g cap` に `autorestart` がない） |
| `mac.power.power-nap-off` | `powernap` | 0 | `sudo pmset -c powernap 0` | Apple シリコンの 2 つで読めた（1）。変えて戻せた。ただし、戻したあとも行が 1 つ残った（4 章）。Intel の 2 つは「当てはまらない」 |

根拠は、Apple の `pmset` のマニュアル（Apple が公開しているソースの `pmset.1`。同じ文がMacの `man pmset` に入っていることを、検証の環境で確かめた。6 章）と、Macユーザガイドの各ページ。項目ごとの根拠URL・確認日・副作用は、それぞれの JSON に書いた。

#### 決めたことと、その理由

- 5 項目とも「手で行う項目」にした。 マニュアルに「設定を変えるには root として実行しなければならない」とあり、実際に `sudo` なしでは断られた（5 章）。macOS では当面、管理者の権限が要る項目は自動で変えない（設計書 6.5）
- 手順にはコマンド（`sudo pmset -c …`）を書いた。 コマンドは、検証の環境で実際に動かして、値が変わること・戻せることを確かめた（4 章）
- 手順には「システム設定」の画面での場所も書いた。ただし、画面の設定と `pmset` の値が同じものだとは、Apple の説明に書かれていない。 手順にもそう書いた。画面で変えたあとは、Livenest で値を読み直して確かめる
- 電源アダプタにつないでいるときの値だけを見る。 配信機・送出機は電源につないで使う。バッテリーのときの値は見ない。Windows の項目と同じ
- そのMacに設定がないときは「当てはまらない」と出す。 `pmset -g cap` の `Capabilities for AC Power:` に設定の名前がないときに限る。「設定済み」とは出さない
- 停電後の起動は、`pmset` の `autorestart` で読む。 macOS 26 の「エネルギー」設定の説明には、「停電後に自動的に起動」のほかに「電源の接続時に起動」（しない・停電後・常に）がある。macOS 26 の `man pmset` には `autorestartatconnect` という設定も載っている（6 章）。この 2 つがどう関わるかは、Apple の説明に書かれていないので、項目は `autorestart` だけを見る

### 手順だけの項目（Livenest では確かめられない）

Livenest は手順を見せるだけで、「設定済み」とは出さない。名前に「Livenest では確かめられない」と入れ、定義の `read` に理由を書いた。

| id | 当てはまる macOS | 値を読まない理由 | 手順の根拠 |
|---|---|---|---|
| `mac.notify.do-not-disturb-on` | 15〜26 | Apple が説明している口（`INFocusStatusCenter`）はある。しかし、どの集中モードがオンかは分からず、読む前にシステムが利用者に許可を尋ねる。検証の環境では試せなかった | https://support.apple.com/guide/mac-help/mchl999b7c1a/26/mac/26 |
| `mac.notify.mirroring-notifications-off` | 15〜26 | プログラムから読む方法で、Apple が説明しているものが見つからなかった | https://support.apple.com/guide/mac-help/mh40583/26/mac/26 |
| `mac.screen.screen-saver-off` | 15 だけ | 同上。Apple が `idleTime` というキーを説明しているのは、構成プロファイルについてだけ（7 章） | https://support.apple.com/guide/mac-help/mh11784/15.0/mac/15.0 |
| `mac.startup.automatic-login` | 15〜26 | 同上（7 章） | https://support.apple.com/en-us/102316 |
| `mac.time.set-automatically` | 15〜26 | Apple が説明している `systemsetup` は、管理者の権限がないと読めなかった（5 章）。macOS では当面、Livenest は管理者の権限を求めない | https://support.apple.com/guide/mac-help/mchlp2996/26/mac/26 |
| `mac.update.install-macos-updates-off` | 15〜26 | プログラムから読む方法で、Apple が説明しているものが見つからなかった。`softwareupdate --schedule` で分かるのは、自動の確認がオンかどうかだけ（7 章） | https://support.apple.com/guide/mac-help/mchlpx1065/26/mac/26 |

手順の日本語の画面の文言は、Apple のサポートの日本語のページ（同じページの `ja-jp`）に合わせた。定義の中のかぎ括弧つきの文言を、日本語のページの文と突き合わせて、すべて載っていることを確かめた。**画面の文言は、どれも実際の画面では確かめていない。**

#### 決めたことと、その理由

- スクリーンセーバの項目は macOS 15 だけにした。 macOS 15 向けの「ロック画面」設定の説明には「使用していない場合はスクリーンセーバを開始」がある。macOS 26 向けの同じページには、この行がない。macOS 26 で、スクリーンセーバが始まるまでの時間をどこで決めるかを書いた Apple の説明は、見つからなかった
- 自動ログインは、どの用途の組でも最初は選ばない。 Macを起動できる人は誰でも、そのアカウントに入れてしまうため。Windows の項目と同じ。FileVault がオンの間は使えないことを、手順に書いた。Livenest は FileVault を切らないし、切るように勧めもしない
- 「通知の表示」は、「画面のミラーリング中・共有中は通知を止める」にした。 Apple の説明が、プレゼンテーションを例に挙げている設定。説明が言っているのはミラーリングと共有だけで、デスクトップを広げて使う画面（拡張）にも効くとは書かれていない。項目の文にも、そう書いた
- 集中モードは手順だけにした。 Apple が説明している口は使わないと、利用者が決めた（10 章）

## 4. 読む → 手順のコマンドで変える → 読む → 戻す → 読む　の実際の出力

`scripts/verify/macos-items/verify_items.py` は、`items/macos/*.json` を読み、そこに書いた読み方を動かす。`--mode full` では、手順のコマンド（`apply.command`）をそのまま動かし、読み直して、前の値に戻し、もう一度読む。いまの値がすでに配信向けの値と同じ項目は、いったん別の値にしてから確かめる（同じ値を書くだけでは、変わったことが分からないため）。

macOS の項目は、どれも「手で行う項目」。Livenest は自分では変えない。ここで変えているのは、手順に書いたコマンドが本当に動くことを確かめるため。

### 読むだけ（4 つの環境、すべての出力）

`macos-15`（macOS 15.8.2、arm64）

```text
macOS 15.8.2, arm64
Mode: read
=== mac.notify.do-not-disturb-on ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.notify.mirroring-notifications-off ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.power.disk-never-off-ac ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       standby
       powernap
       ttyskeepawake
       tcpkeepalive
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.display-never-off-ac ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       standby
       powernap
       ttyskeepawake
       tcpkeepalive
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.power-nap-off ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       standby
       powernap
       ttyskeepawake
       tcpkeepalive
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 1
=== mac.power.restart-after-power-failure ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       standby
       powernap
       ttyskeepawake
       tcpkeepalive
      (exit code 0)
  READ -> not applicable ('autorestart' is not in 'Capabilities for AC Power')
=== mac.power.sleep-never-ac ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       standby
       powernap
       ttyskeepawake
       tcpkeepalive
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.screen.screen-saver-off ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.startup.automatic-login ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.time.set-automatically ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.update.install-macos-updates-off ===
  READ -> cannot check (steps-only item: there is no value to read)

RESULT: ok
```

`macos-26`（macOS 26.7.2、arm64）。スクリーンセーバの項目は、範囲の外なので読まない。

```text
macOS 26.7.2, arm64
Mode: read
=== mac.notify.do-not-disturb-on ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.notify.mirroring-notifications-off ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.power.disk-never-off-ac ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       standby
       powernap
       ttyskeepawake
       tcpkeepalive
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.display-never-off-ac ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       standby
       powernap
       ttyskeepawake
       tcpkeepalive
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.power-nap-off ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       standby
       powernap
       ttyskeepawake
       tcpkeepalive
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 1
=== mac.power.restart-after-power-failure ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       standby
       powernap
       ttyskeepawake
       tcpkeepalive
      (exit code 0)
  READ -> not applicable ('autorestart' is not in 'Capabilities for AC Power')
=== mac.power.sleep-never-ac ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       standby
       powernap
       ttyskeepawake
       tcpkeepalive
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.screen.screen-saver-off ===
  out of range for this macOS (the item covers 15 to 15): shown as unknown, nothing is read
=== mac.startup.automatic-login ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.time.set-automatically ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.update.install-macos-updates-off ===
  READ -> cannot check (steps-only item: there is no value to read)

RESULT: ok
```

`macos-15-intel`（macOS 15.7.9、x86_64）

```text
macOS 15.7.9, x86_64
Mode: read
=== mac.notify.do-not-disturb-on ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.notify.mirroring-notifications-off ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.power.disk-never-off-ac ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       autorestart
       standby
       standbydelayhigh
       standbydelaylow
       highstandbythreshold
       ttyskeepawake
       hibernatemode
       hibernatefile
       proximitywake
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.display-never-off-ac ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       autorestart
       standby
       standbydelayhigh
       standbydelaylow
       highstandbythreshold
       ttyskeepawake
       hibernatemode
       hibernatefile
       proximitywake
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.power-nap-off ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       autorestart
       standby
       standbydelayhigh
       standbydelaylow
       highstandbythreshold
       ttyskeepawake
       hibernatemode
       hibernatefile
       proximitywake
      (exit code 0)
  READ -> not applicable ('powernap' is not in 'Capabilities for AC Power')
=== mac.power.restart-after-power-failure ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       autorestart
       standby
       standbydelayhigh
       standbydelaylow
       highstandbythreshold
       ttyskeepawake
       hibernatemode
       hibernatefile
       proximitywake
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.sleep-never-ac ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       autorestart
       standby
       standbydelayhigh
       standbydelaylow
       highstandbythreshold
       ttyskeepawake
       hibernatemode
       hibernatefile
       proximitywake
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.screen.screen-saver-off ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.startup.automatic-login ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.time.set-automatically ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.update.install-macos-updates-off ===
  READ -> cannot check (steps-only item: there is no value to read)

RESULT: ok
```

`macos-26-intel`（macOS 26.6.1、x86_64）

```text
macOS 26.6.1, x86_64
Mode: read
=== mac.notify.do-not-disturb-on ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.notify.mirroring-notifications-off ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.power.disk-never-off-ac ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       autorestart
       standby
       standbydelayhigh
       standbydelaylow
       highstandbythreshold
       ttyskeepawake
       hibernatemode
       hibernatefile
       proximitywake
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       standbydelaylow      4200
       hibernatefile        /var/vm/sleepimage
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.display-never-off-ac ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       autorestart
       standby
       standbydelayhigh
       standbydelaylow
       highstandbythreshold
       ttyskeepawake
       hibernatemode
       hibernatefile
       proximitywake
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       standbydelaylow      4200
       hibernatefile        /var/vm/sleepimage
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.power-nap-off ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       autorestart
       standby
       standbydelayhigh
       standbydelaylow
       highstandbythreshold
       ttyskeepawake
       hibernatemode
       hibernatefile
       proximitywake
      (exit code 0)
  READ -> not applicable ('powernap' is not in 'Capabilities for AC Power')
=== mac.power.restart-after-power-failure ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       autorestart
       standby
       standbydelayhigh
       standbydelaylow
       highstandbythreshold
       ttyskeepawake
       hibernatemode
       hibernatefile
       proximitywake
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       standbydelaylow      4200
       hibernatefile        /var/vm/sleepimage
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.sleep-never-ac ===
    > pmset -g cap
      Capabilities for AC Power:
       displaysleep
       disksleep
       sleep
       autorestart
       standby
       standbydelayhigh
       standbydelaylow
       highstandbythreshold
       ttyskeepawake
       hibernatemode
       hibernatefile
       proximitywake
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       standbydelaylow      4200
       hibernatefile        /var/vm/sleepimage
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.screen.screen-saver-off ===
  out of range for this macOS (the item covers 15 to 15): shown as unknown, nothing is read
=== mac.startup.automatic-login ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.time.set-automatically ===
  READ -> cannot check (steps-only item: there is no value to read)
=== mac.update.install-macos-updates-off ===
  READ -> cannot check (steps-only item: there is no value to read)

RESULT: ok
```

### 変えて戻す（`macos-15`、Apple シリコン）

下の出力では、`pmset -g cap` を実行した部分（コマンドの行から終了コードの行まで）だけを省いた。中身は、上の「読むだけ」の出力と同じだった。ほかの行は、そのまま写した。

```text
macOS 15.8.2, arm64
Mode: full
=== mac.notify.do-not-disturb-on ===
  READ -> cannot check (steps-only item: there is no value to read)
  nothing is changed
=== mac.notify.mirroring-notifications-off ===
  READ -> cannot check (steps-only item: there is no value to read)
  nothing is changed
=== mac.power.disk-never-off-ac ===
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 0
  (the value is already the wanted value; set it to 10 first so that a change can be seen)
    > sudo pmset -c disksleep 10
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            10
      (exit code 0)
  READ -> 10
  APPLY by the command in the steps (wanted value: 0)
    > sudo pmset -c disksleep 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 0
  UNDO by the command in the steps (previous value: 0)
    > sudo pmset -c disksleep 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.display-never-off-ac ===
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 0
  (the value is already the wanted value; set it to 10 first so that a change can be seen)
    > sudo pmset -c displaysleep 10
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         10
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 10
  APPLY by the command in the steps (wanted value: 0)
    > sudo pmset -c displaysleep 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 0
  UNDO by the command in the steps (previous value: 0)
    > sudo pmset -c displaysleep 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.power-nap-off ===
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
      (exit code 0)
  READ -> 1
  APPLY by the command in the steps (wanted value: 0)
    > sudo pmset -c powernap 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             0
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
       SleepServices        0
      (exit code 0)
  READ -> 0
  UNDO by the command in the steps (previous value: 1)
    > sudo pmset -c powernap 1
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
       SleepServices        1
      (exit code 0)
  READ -> 1
=== mac.power.restart-after-power-failure ===
  READ -> not applicable ('autorestart' is not in 'Capabilities for AC Power')
  nothing is changed
=== mac.power.sleep-never-ac ===
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
       SleepServices        1
      (exit code 0)
  READ -> 0
  (the value is already the wanted value; set it to 30 first so that a change can be seen)
    > sudo pmset -c sleep 30
      Warning: Idle sleep timings for "AC Power" may not behave as expected.
      - Display sleep should have a lower timeout than system sleep.
      - Disk sleep should be non-zero whenever system sleep is non-zero.
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                30
       tcpkeepalive         1
       disksleep            0
       SleepServices        1
      (exit code 0)
  READ -> 30
  APPLY by the command in the steps (wanted value: 0)
    > sudo pmset -c sleep 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
       SleepServices        1
      (exit code 0)
  READ -> 0
  UNDO by the command in the steps (previous value: 0)
    > sudo pmset -c sleep 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standby              0
       powernap             1
       ttyskeepawake        1
       displaysleep         0
       sleep                0
       tcpkeepalive         1
       disksleep            0
       SleepServices        1
      (exit code 0)
  READ -> 0
=== mac.screen.screen-saver-off ===
  READ -> cannot check (steps-only item: there is no value to read)
  nothing is changed
=== mac.startup.automatic-login ===
  READ -> cannot check (steps-only item: there is no value to read)
  nothing is changed
=== mac.time.set-automatically ===
  READ -> cannot check (steps-only item: there is no value to read)
  nothing is changed
=== mac.update.install-macos-updates-off ===
  READ -> cannot check (steps-only item: there is no value to read)
  nothing is changed

=== pmset -g custom: before the checks and after everything was put back ===
  AC Power: SleepServices: before '(not shown)', after '1'  <- left behind; the item definition says so (apply.leaves)

RESULT: ok
```

### 変えて戻す（`macos-15-intel`、Intel）

同じく、`pmset -g cap` を実行した部分だけを省いた。

```text
macOS 15.7.9, x86_64
Mode: full
=== mac.notify.do-not-disturb-on ===
  READ -> cannot check (steps-only item: there is no value to read)
  nothing is changed
=== mac.notify.mirroring-notifications-off ===
  READ -> cannot check (steps-only item: there is no value to read)
  nothing is changed
=== mac.power.disk-never-off-ac ===
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
  (the value is already the wanted value; set it to 10 first so that a change can be seen)
    > sudo pmset -c disksleep 10
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            10
      (exit code 0)
  READ -> 10
  APPLY by the command in the steps (wanted value: 0)
    > sudo pmset -c disksleep 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
  UNDO by the command in the steps (previous value: 0)
    > sudo pmset -c disksleep 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.display-never-off-ac ===
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
  (the value is already the wanted value; set it to 10 first so that a change can be seen)
    > sudo pmset -c displaysleep 10
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         10
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 10
  APPLY by the command in the steps (wanted value: 0)
    > sudo pmset -c displaysleep 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
  UNDO by the command in the steps (previous value: 0)
    > sudo pmset -c displaysleep 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.power-nap-off ===
  READ -> not applicable ('powernap' is not in 'Capabilities for AC Power')
  nothing is changed
=== mac.power.restart-after-power-failure ===
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
  APPLY by the command in the steps (wanted value: 1)
    > sudo pmset -c autorestart 1
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          1
       disksleep            0
      (exit code 0)
  READ -> 1
  UNDO by the command in the steps (previous value: 0)
    > sudo pmset -c autorestart 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.power.sleep-never-ac ===
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
  (the value is already the wanted value; set it to 30 first so that a change can be seen)
    > sudo pmset -c sleep 30
      Warning: Idle sleep timings for "AC Power" may not behave as expected.
      - Display sleep should have a lower timeout than system sleep.
      - Disk sleep should be non-zero whenever system sleep is non-zero.
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                30
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 30
  APPLY by the command in the steps (wanted value: 0)
    > sudo pmset -c sleep 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
  UNDO by the command in the steps (previous value: 0)
    > sudo pmset -c sleep 0
      (exit code 0)
    > pmset -g custom
      AC Power:
       Sleep On Power Button 1
       standbydelayhigh     4200
       proximitywake        1
       standby              0
       ttyskeepawake        1
       hibernatemode        0
       highstandbythreshold 50
       hibernatefile        /var/vm/sleepimage
       standbydelaylow      4200
       displaysleep         0
       sleep                0
       autorestart          0
       disksleep            0
      (exit code 0)
  READ -> 0
=== mac.screen.screen-saver-off ===
  READ -> cannot check (steps-only item: there is no value to read)
  nothing is changed
=== mac.startup.automatic-login ===
  READ -> cannot check (steps-only item: there is no value to read)
  nothing is changed
=== mac.time.set-automatically ===
  READ -> cannot check (steps-only item: there is no value to read)
  nothing is changed
=== mac.update.install-macos-updates-off ===
  READ -> cannot check (steps-only item: there is no value to read)
  nothing is changed

=== pmset -g custom: before the checks and after everything was put back ===
  no difference

RESULT: ok
```

### macOS 26 の 2 つの環境

`macos-26` の出力は、`macos-15` と次の点だけが違った。`macos-26-intel` と `macos-15-intel` の違いも、同じ 3 点だけだった。

- macOS のバージョンの行
- `pmset -g custom` の中の、行の並び順（値は同じ）
- スクリーンセーバの項目が「範囲の外」になること

確認の前後を比べた結果は、`macos-26` が `macos-15` と同じ（`SleepServices` の行が残る）、`macos-26-intel` が `macos-15-intel` と同じ（`no difference`）。

### 分かったこと

- 値を読めた項目は、4 つの環境のすべてで、手順のコマンドで狙った値になり、前の値に戻せた
- **Power Nap のコマンドのあとに、行が 1 つ残る。** Apple シリコンの 2 つの環境で、`sudo pmset -c powernap 0` のあと、`pmset -g custom` に、それまで出ていなかった `SleepServices` という行が出た。値は `powernap` と同じ（0 か 1）になり、`sudo pmset -c powernap 1` で戻したあとも行は残った。この行の説明は、`man pmset` にない。行を消す方法で説明のあるものは見つからなかった。このことを、項目の手順と定義（`apply.leaves`）に書いた
- 検証のスクリプトは、確認の前後で `pmset -g custom` の全体を比べる。定義に書かれていない違いが残れば、失敗にする。Intel の 2 つの環境は `no difference` だった
- `sleep` を 0 以外にすると、`pmset` が注意を出した（`Display sleep should have a lower timeout than system sleep` など）。確認のためにいったん 30 にしたときに出たもので、終了コードは 0。手順のコマンド（0 にする）では出なかった
- 4 つの環境とも、もとの値が `sleep`・`displaysleep`・`disksleep` とも 0 だった。0 以外の値から 0 にするところは、確認のためにいったん 10 や 30 にしてから動かした

## 5. 管理者ではないユーザーでの結果

設計書の「見るだけなら権限を求めない」を確かめるため、管理者ではないユーザー（`lnverify`）を一時的に作り、`sudo -u lnverify` でそのユーザーとして読み、変えられるかを試した（`probe-environment.sh` の C と D）。作ったユーザーは最後に消した。そのユーザーで画面にログインして試したのではない。

`macos-15` の出力。

```text
##### C. pmset: can a change be made without sudo? (signed-in user, member of admin) #####
  displaysleep (AC Power) before: '0'
  > pmset -c displaysleep 7
    'pmset' must be run as root...
    (exit code 1)
  displaysleep (AC Power) after the attempt without sudo: '0'

##### D. a user who is not an administrator: read, and try to change #####
  > sudo sysadminctl -addUser lnverify*** not shown)
    sysadminctl: ----------------------------
    sysadminctl: No clear text password or interactive option was specified (adduser, change/reset password will not allow user to use FDE) !
    sysadminctl: ----------------------------
    IOServiceMatchingfailed for: AppleM2ScalerParavirtDriver
    sysadminctl: Creating user record…
    sysadminctl: Assigning UID: 502 GID: 20
    sysadminctl: Creating home directory at /Users/lnverify
  > dseditgroup -o checkmember -m lnverify admin
    no lnverify is NOT a member of admin
    (exit code 67)
  > sudo -u lnverify pmset -g custom
    AC Power:
     Sleep On Power Button 1
     standby              0
     powernap             1
     ttyskeepawake        1
     displaysleep         0
     sleep                0
     tcpkeepalive         1
     disksleep            0
     SleepServices        1
    (exit code 0)
  > sudo -u lnverify pmset -g cap
    Capabilities for AC Power:
     displaysleep
     disksleep
     sleep
     standby
     powernap
     ttyskeepawake
     tcpkeepalive
    (exit code 0)
  > sudo -u lnverify pmset -c displaysleep 7
    'pmset' must be run as root...
    (exit code 1)
  displaysleep (AC Power) before: '0', after the attempt by lnverify: '0'
  > sudo -u lnverify systemsetup -getusingnetworktime
    You need administrator access to run this tool... exiting!
    (exit code 0)
  > sudo -u lnverify fdesetup status
    FileVault is Off.
    (exit code 0)
  > sudo -u lnverify softwareupdate --schedule
    Automatic checking for updates is turned on
    (exit code 0)
  > sudo -u lnverify profiles status -type enrollment
    Enrolled via DEP: No
    MDM enrollment: No
    (exit code 0)
  > sudo sysadminctl -deleteUser lnverify
    sysadminctl: ----------------------------
    sysadminctl: No clear text password or interactive option was specified (adduser, change/reset password will not allow user to use FDE) !
    sysadminctl: ----------------------------
    sysadminctl: Killing all processes for UID 502
    sysadminctl: Removing lnverify's home at /Users/lnverify
    sysadminctl: Deleting Public share point for lnverify
    sysadminctl: Deleting record for lnverify
    sysadminctl: AOSKit INFO: Disabling BTMM for user, no zone found for uid=502, usersToZones: (null)
  the temporary user is gone
```

ほかの 3 つの環境でも、結果は同じだった。

### 分かったこと

- `pmset -g custom` と `pmset -g cap` は、管理者ではないユーザーでも読めた
- `pmset -c …` は、`sudo` がないと断られた（`'pmset' must be run as root...`、終了コード 1）。管理者のユーザー（`runner`）でも、管理者ではないユーザーでも同じ。値は変わらなかった
- `systemsetup -getusingnetworktime` は、`sudo` がないと `You need administrator access to run this tool... exiting!` と答えた。**このとき終了コードは 0 だった。** 終了コードでは、読めなかったことが分からない
- `fdesetup status`、`softwareupdate --schedule`、`profiles status -type enrollment` は、管理者ではないユーザーでも答えが返った。どれも定義には使っていない

## 6. `pmset` で分かること

`macos-26` の出力。終わりに、そのMacに入っている `man pmset` の、設定の説明の部分を写した。

```text
##### B. pmset: what it shows #####
  > pmset -g custom
    AC Power:
     Sleep On Power Button 1
     standby              0
     ttyskeepawake        1
     powernap             1
     displaysleep         0
     sleep                0
     tcpkeepalive         1
     disksleep            0
     SleepServices        1
    (exit code 0)
  > pmset -g cap
    Capabilities for AC Power:
     displaysleep
     disksleep
     sleep
     standby
     powernap
     ttyskeepawake
     tcpkeepalive
    (exit code 0)
  > pmset -g
    System-wide power settings:
    Currently in use:
     powernap             1
     SleepServices        1
     sleep                0 (sleep prevented by mds, mds_stores, addonsd, powerd)
     Sleep On Power Button 1
     ttyskeepawake        1
     tcpkeepalive         1
     disksleep            0
     standby              0
     displaysleep         0 (display sleep prevented by addonsd)
    (exit code 0)
  > pmset -g ps
    Now drawing from 'AC Power'
    (exit code 0)
  > man pmset (the SETTING and SETTINGS parts, as installed on this machine)
    SETTING
         pmset can modify the values of any of the power management settings
         defined below. You may specify one or more setting & value pairs on the
         command-line invocation of pmset.  The -a, -b, -c, -u flags determine
         whether the settings apply to battery ( -b ), charger (wall power) ( -c
         ), UPS ( -u ) or all ( -a ).

         Use a minutes argument of 0 to set the idle time to never for sleep
         disksleep and displaysleep

         pmset must be run as root in order to modify any settings.

    SETTINGS
         displaysleep - display sleep timer; replaces 'dim' argument in 10.4
         (value in minutes, or 0 to disable)
         disksleep - disk spindown timer; replaces 'spindown' argument in 10.4
         (value in minutes, or 0 to disable)
         sleep - system sleep timer (value in minutes, or 0 to disable)
         womp - wake on ethernet magic packet (value = 0/1). Same as "Wake for
         network access" in System Settings.
         ring - wake on modem ring (value = 0/1)
         powernap - enable/disable Power Nap on supported machines (value = 0/1)
         proximitywake - On supported systems, this option controls system wake
         from sleep based on proximity of devices using same iCloud id. (value =
         0/1)
         autorestart - automatic restart on power loss (value = 0/1)
         autorestartatconnect - automatic restart on power connect (value = 0/1)
         lidwake - wake the machine when the laptop lid (or clamshell) is opened
         (value = 0/1)
         acwake - wake the machine when power source (AC/battery) is changed
         (value = 0/1)
         lessbright - slightly turn down display brightness when switching to this
         power source (value = 0/1)
         halfdim - display sleep will use an intermediate half-brightness state
         between full brightness and fully off  (value = 0/1)
         sms - use Sudden Motion Sensor to park disk heads on sudden changes in G
         force (value = 0/1)
         hibernatemode - change hibernation mode. Please use caution. (value =
         integer)
         hibernatefile - change hibernation image file location. Image may only be
         located on the root volume. Please use caution. (value = path)
         ttyskeepawake - prevent idle system sleep when any tty (e.g. remote login
         session) is 'active'. A tty is 'inactive' only when its idle time exceeds
         the system sleep timer. (value = 0/1)
         networkoversleep - this setting affects how OS X networking presents
         shared network services during system sleep. This setting is not used by
         all platforms; changing its value is unsupported.
         destroyfvkeyonstandby - Destroy File Vault Key when going to standby
         mode. By default File vault keys are retained even when system goes to
         standby. If the keys are destroyed, user will be prompted to enter the
         password while coming out of standby mode.(value: 1 - Destroy, 0 -
         Retain)
```

- `man pmset` の文は、定義の根拠にした `pmset.1`（Apple が公開しているソース）の文と同じだった（`displaysleep`・`disksleep`・`sleep`・`powernap`・`autorestart` の説明と、「root として実行しなければならない」の文）
- macOS 26 の `man pmset` には、`autorestartatconnect` の行がある。macOS 15 の `man pmset` には、この行がない
- `pmset -g` の `sleep` の行には、スリープを止めているものの名前が出る（`sleep prevented by …`）。定義が読むのは `pmset -g custom` のほうで、こちらには出ない

`systemsetup` で見た電源の設定（参考。`sudo` が要る。定義には使っていない）。`macos-15` の出力。時刻の設定も、ここに一緒に出ている。

```text
##### E. time #####
  > systemsetup -getusingnetworktime
    You need administrator access to run this tool... exiting!
    (exit code 0)
  > sudo systemsetup -getusingnetworktime
    Network Time: Off
    (exit code 0)
  > sudo systemsetup -getnetworktimeserver
    Network Time Server: 0.pool.ntp.org
    (exit code 0)

##### F. power settings as systemsetup shows them (for comparison with pmset) #####
  > sudo systemsetup -getcomputersleep
    Computer Sleep: Never
    (exit code 0)
  > sudo systemsetup -getdisplaysleep
    Display Sleep: Never
    (exit code 0)
  > sudo systemsetup -getharddisksleep
    Hard Disk Sleep: Never
    (exit code 0)
  > sudo systemsetup -getrestartpowerfailure
    Restart After Power Failure: Not supported on this machine.
    (exit code 0)
```

`macos-15-intel` では、停電後の起動のところが違った。

```text
##### F. power settings as systemsetup shows them (for comparison with pmset) #####
  > sudo systemsetup -getcomputersleep
    Computer Sleep: Never
    (exit code 0)
  > sudo systemsetup -getdisplaysleep
    Display Sleep: Never
    (exit code 0)
  > sudo systemsetup -getharddisksleep
    Hard Disk Sleep: Never
    (exit code 0)
  > sudo systemsetup -getrestartpowerfailure
    Restart After Power Failure: Off
    (exit code 0)
```

`pmset` の値（0）と、`systemsetup` の表示（`Never`）は合っていた。停電後の起動は、`pmset -g cap` に `autorestart` がない Apple シリコンの環境で、`systemsetup` も `Not supported on this machine.` と答えた。

## 7. 定義に使わなかった読み方（参考）

外した読み方や、手順だけの項目にした設定が、検証の環境でどう見えたか。Apple が「設定を読む方法」として説明していない置き場所を含む。**定義には使っていない。**

### 時刻

上の 6 章の出力のとおり。`sudo systemsetup -getusingnetworktime` は `Network Time: Off`、`-getnetworktimeserver` は `Network Time Server: 0.pool.ntp.org` と答えた。答えは人が読む文で、`sudo` が要る。

### 更新

`macos-15` の出力。

```text
##### G. software update #####
  > softwareupdate --schedule
    Automatic checking for updates is turned on
    (exit code 0)
  > man softwareupdate (lines about --schedule, as installed on this machine)
         softwareupdate --schedule

         softwareupdate --help

    --
         --schedule  Returns the per-machine automatic (background) check
                     preference.

         -h | --help
  for reference only (this file is not described on Apple's pages as the place to read the setting):
  > defaults read /Library/Preferences/com.apple.SoftwareUpdate
    {
        AutoUpdate = 0;
        AutoUpdateRestartRequired = 0;
        AutomaticDownload = 0;
        AutomaticallyInstallMacOSUpdates = 0;
        ConfigDataInstall = 0;
        CriticalUpdateInstall = 0;
        DDMPersistedErrorKey =     {
            count = 2;
            reason = "Error Domain=SUMacControllerError Code=7507 \\"[SUMacControllerErrorAccessRequestDenied=7507] Access request was denied\\" UserInfo={NSDebugDescription=[SUMacControllerErrorAccessRequestDenied=7507] Access request was denied, NSLocalizedDescription=The software update request for this process was denied as another process is currently performing an operation. Please try again later.}";
            timestamp = "2026-11-08T20:22:57-08:00";
        };
        FirstOfferDateDictionary =     {
            "MSU_UPDATE_24H232_patch_15.8.2_minor" = "2026-11-09 04:02:33 +0000";
            "MSU_UPDATE_24H241_patch_15.8.3_minor" = "2026-11-30 03:44:11 +0000";
            "MSU_UPDATE_26B123_patch_27.2_major" = "2026-11-09 04:02:33 +0000";
            "MSU_UPDATE_26B131_patch_27.2.1_major" = "2026-11-30 03:44:11 +0000";
        };
        LastAttemptBuildVersion = "15.8.2 (24H232)";
        LastAttemptSystemVersion = "15.8.2 (24H232)";
        LastBackgroundSuccessfulDate = "2026-11-30 03:47:34 +0000";
        LastCollectedLoginCredentialDate = "2026-11-09 04:20:44 +0000";
        LastFullSuccessfulDate = "2026-11-30 05:01:08 +0000";
        LastRecommendedMajorOSBundleIdentifier = "";
        LastResultCode = 2;
        LastSessionSuccessful = 1;
        LastSuccessfulBackgroundMSUScanDate = "2026-11-30 03:47:39 +0000";
        LastSuccessfulDate = "2026-11-30 05:01:10 +0000";
        PrimaryLanguages =     (
            en,
            "en-US"
        );
        RecommendedUpdates =     (
                    {
                "Display Name" = "macOS Sequoia 15.8.3";
                "Display Version" = "15.8.3";
                Identifier = "MSU_UPDATE_24H241_patch_15.8.3_minor";
                MobileSoftwareUpdate = 1;
                "Product Key" = "MSU_UPDATE_24H241_patch_15.8.3_minor";
            }
        );
    }
    (exit code 0)
  > ls -l /Library/Preferences/com.apple.SoftwareUpdate.plist
    -rw-r--r--@ 1 root  wheel  1610 Nov 30 05:01 /Library/Preferences/com.apple.SoftwareUpdate.plist
    (exit code 0)
```

- `softwareupdate --schedule` は、`man softwareupdate` によると「自動の（裏での）確認の設定」を返す。「macOSアップデートをインストール」とは別の設定
- `/Library/Preferences/com.apple.SoftwareUpdate` には `AutomaticallyInstallMacOSUpdates` という値があった。Apple がこのキーを説明しているのは、構成プロファイルについてだけ（ https://developer.apple.com/documentation/devicemanagement/softwareupdate 。macOS 26 で非推奨、macOS 27 で削除と書かれている）。動いているMacの設定を読む場所としての説明は見つからなかったので、使っていない

### 自動ログインと FileVault

`macos-15` の出力。

```text
##### H. automatic login and FileVault #####
  > fdesetup status
    FileVault is Off.
    (exit code 0)
  for reference only (not described on Apple's pages as a way to read the setting):
  > sysadminctl -autologin status
    sysadminctl: Automatic login user: runner
    (exit code 0)
  > defaults read /Library/Preferences/com.apple.loginwindow autoLoginUser
    runner
    (exit code 0)
```

`sysadminctl -autologin status` と、`com.apple.loginwindow` の `autoLoginUser` は、検証の環境では答えが返った。しかし、どちらも「自動ログインの設定を読む方法」として説明している Apple のページが見つからなかったので、使っていない。

### スクリーンセーバ

`macos-15` の出力。

```text
##### I. screen saver #####
  for reference only (Apple documents the key idleTime for configuration profiles, not for this command):
  > defaults -currentHost read com.apple.screensaver idleTime
    defaults:
    The domain/default pair of (com.apple.screensaver, idleTime) does not exist
    (exit code 1)
  > defaults -currentHost read com.apple.screensaver
    defaults:
    Domain com.apple.screensaver does not exist
    (exit code 1)

##### I2. screen saver: does the per-user value do anything here? (for reference only; put back afterwards) #####
  before: domain absent, idleTime absent
  seconds since the last keyboard or mouse input (HIDIdleTime): 58
  screen saver processes before:
  > pmset -g assertions
    2026-12-04 04:29:36 +0000
    Assertion status system-wide:
       BackgroundTask                 1
       PreventDiskIdle                1
       ApplePushServiceTask           0
       UserIsActive                   1
       PreventUserIdleDisplaySleep    1
       PreventSystemSleep             0
       ExternalMedia                  0
       PreventUserIdleSystemSleep     1
       NetworkClientActive            1
    Listed by owning process:
       pid 109(mds): [0x0000001f000b80c0] 00:00:38 BackgroundTask named: "com.apple.metadata.mds.power"
       pid 486(cloudd): [0x0000004200018108] 00:00:02 PreventUserIdleSystemSleep named: "NSURLSessionTask 3D30C60D-FEF5-43BC-A1F1-99808961C11D"
    	Timeout will fire in 10797 secs Action=TimeoutActionTurnOff
       pid 486(cloudd): [0x0000004400018109] 00:00:00 PreventUserIdleSystemSleep named: "NSURLSessionTask B599AEBB-E4A7-45C1-B704-58114680A10A"
    	Timeout will fire in 10799 secs Action=TimeoutActionTurnOff
       pid 300(mds_stores): [0x00000025000b80cd] 00:00:32 BackgroundTask named: "com.apple.metadata.mds_stores.power"
       pid 150(runningboardd): [0x0000003d00018102] 00:00:07 PreventUserIdleSystemSleep named: "osservice<com.apple.siriknowledged(501)>150-981-286:FLLogger"
    	Created for PID: 981.
       pid 367(addonsd): [0x000000100001804f] 00:00:53 PreventUserIdleSystemSleep named: "Anka sleeplessness"
       pid 367(addonsd): [0x000000100005804e] 00:00:53 NoDisplaySleepAssertion named: "Anka sleeplessness"
       pid 367(addonsd): [0x00000010000f8050] 00:00:53 PreventDiskIdle named: "Anka sleeplessness"
       pid 367(addonsd): [0x0000001000118051] 00:00:52 NetworkClientActive named: "Anka sleeplessness"
       pid 94(powerd): [0x0000000700018001] 00:01:02 PreventUserIdleSystemSleep named: "Powerd - Prevent sleep while display is on"
       pid 94(powerd): [0x0000000700098002] 00:01:02 UserIsActive named: "com.apple.powerd.ws.initialize"
       pid 151(WindowServer): [0x0000000a00098027] 00:00:58 UserIsActive named: "com.apple.iohideventsystem.queue.tickle.nxevent service:IOHIDSystem pid:321 process:Dock"
    Kernel Assertions: 0x4=USB
       id=501  level=255 0x4=USB creat= description=com.apple.usb.externaldevice.0ca00000 owner=Virtual USB Digitizer
       id=502  level=255 0x4=USB creat= description=com.apple.usb.externaldevice.0c900000 owner=Virtual USB Keyboard
    (exit code 0)
  > defaults -currentHost write com.apple.screensaver idleTime -int 60
    (exit code 0)
  > defaults -currentHost read com.apple.screensaver idleTime
    60
    (exit code 0)
  after waiting 90 seconds with idleTime 60: screen saver started: no
  screen saver processes:
  seconds since the last keyboard or mouse input (HIDIdleTime): 149
  > defaults -currentHost delete com.apple.screensaver
    (exit code 0)
  after putting it back: domain absent, idleTime absent
```

`macos-15-intel` の出力（I2 の部分）。

```text
##### I2. screen saver: does the per-user value do anything here? (for reference only; put back afterwards) #####
  before: domain absent, idleTime absent
  seconds since the last keyboard or mouse input (HIDIdleTime): 1013
  screen saver processes before:
  > pmset -g assertions
    2026-12-04 04:25:53 +0000
    Assertion status system-wide:
       BackgroundTask                 1
       PreventDiskIdle                1
       ApplePushServiceTask           0
       UserIsActive                   1
       PreventUserIdleDisplaySleep    1
       PreventSystemSleep             0
       ExternalMedia                  0
       PreventUserIdleSystemSleep     1
       NetworkClientActive            1
    Listed by owning process:
       pid 291(addonsd): [0x000000160001801c] 00:16:58 PreventUserIdleSystemSleep named: "Anka sleeplessness"
       pid 291(addonsd): [0x000000160005801b] 00:16:58 NoDisplaySleepAssertion named: "Anka sleeplessness"
       pid 291(addonsd): [0x00000016000f801d] 00:16:58 PreventDiskIdle named: "Anka sleeplessness"
       pid 291(addonsd): [0x000000160011801e] 00:16:58 NetworkClientActive named: "Anka sleeplessness"
       pid 155(WindowServer): [0x0000001b00098020] 00:16:54 UserIsActive named: "com.apple.iohideventsystem.queue.tickle.nxevent service:IOHIDSystem pid:383 process:Dock"
       pid 275(mds_stores): [0x00000410000b8134] 00:00:00 BackgroundTask named: "com.apple.metadata.mds_stores.power"
    Kernel Assertions: 0x4=USB
       id=501  level=255 0x4=USB creat= description=com.apple.usb.externaldevice.07900000 owner=vCommunicator
       id=502  level=255 0x4=USB creat= description=com.apple.usb.externaldevice.07c00000 owner=IOUSBHostDevice
       id=503  level=255 0x4=USB creat= description=com.apple.usb.externaldevice.07d00000 owner=IOUSBHostDevice
       id=504  level=255 0x4=USB creat= description=com.apple.usb.externaldevice.07b00000 owner=IOUSBHostDevice
       id=505  level=255 0x4=USB creat= description=com.apple.usb.externaldevice.07a00000 owner=IOUSBHostDevice
    Idle sleep preventers: IODisplayWrangler
    (exit code 0)
  > defaults -currentHost write com.apple.screensaver idleTime -int 60
    (exit code 0)
  > defaults -currentHost read com.apple.screensaver idleTime
    60
    (exit code 0)
  after waiting 90 seconds with idleTime 60: screen saver started: no
  screen saver processes:
  seconds since the last keyboard or mouse input (HIDIdleTime): 1104
  > defaults -currentHost delete com.apple.screensaver
    (exit code 0)
  after putting it back: domain absent, idleTime absent
```

- 4 つの環境とも、`com.apple.screensaver` の設定は、最初は無かった
- `idleTime` を 60（秒）と書いて 90 秒待っても、スクリーンセーバは始まらなかった。4 つの環境とも同じ
- **この結果からは、何も言えない。** 検証の環境では、画面を消さない・スリープさせない仕組みが動いていた（`Anka sleeplessness`、`UserIsActive`）。値が効かないのか、環境のせいで始まらないのかを、分けられなかった
- 書いた値は消して、書く前の状態（設定が無い）に戻した

### 画面

`macos-15` の出力（何も出なかった）。

```text
##### J. displays #####
  > system_profiler SPDisplaysDataType
    (exit code 0)
```

`macos-15-intel` の出力。

```text
##### J. displays #####
  > system_profiler SPDisplaysDataType
    system_profiler: Device PreExisted [00000001000002e7] Apple Paravirtual device
    Graphics/Displays:

        Apple Paravirtualized Graphics Device:

          Chipset Model: Apple Paravirtualized Graphics Device
          Type: GPU
          VRAM (Total): 64 MB
          Vendor: Apple (0x106b)
          Device ID: 0xeeee
          Revision ID: 0x0000
          Metal Support: Metal 2
          Displays:
            Display:
              Resolution: 1920 x 1080 (1080p FHD - Full High Definition)
              UI Looks like: 1920 x 1080 @ 30.00Hz
              Framebuffer Depth: 24-Bit Color (ARGB8888)
              Main Display: Yes
              Mirror: Off
              Online: Yes
              Connection Type: Internal
    (exit code 0)
```

Apple シリコンの 2 つの環境では、`system_profiler SPDisplaysDataType` は何も出さなかった（終了コード 0）。Intel の 2 つの環境では、仮想の画面が 1 つ出た。

### 会社の管理

`macos-15` の出力。

```text
##### K. managed by an organization? #####
  > profiles status -type enrollment
    Enrolled via DEP: No
    MDM enrollment: No
    (exit code 0)
  > ls -la /Library/Managed Preferences
    total 0
    drwxr-xr-x   2 root  wheel    64 Dec  4 04:28 .
    drwxr-xr-x  67 root  wheel  2144 Nov 30 05:06 ..
    (exit code 0)

probe finished: everything that was changed was put back
```

4 つの環境とも、会社の管理に入っていなかった。**管理されているMacで、設定がどう見えるかは確かめていない。** `pmset` の値が構成プロファイルで決められているかどうかを見分ける方法も、確かめていない。定義の `read.policy` は `null` のまま。

## 8. 根拠のページを読んだ記録

定義の根拠URLは、すべて 2026-12-04 に開いて、定義の `says` に書いたことが載っているのを読んだ。

| ページ | 使った項目 |
|---|---|
| https://raw.githubusercontent.com/apple-oss-distributions/PowerManagement/main/pmset/pmset.1 （Apple が公開している `pmset` のマニュアルのソース） | 電源の 5 項目 |
| https://support.apple.com/guide/mac-help/mchle41a6ccd/26/mac/26 （スリープとスリープ解除の設定） | スリープ、画面、ディスク |
| https://support.apple.com/guide/mac-help/mchlfc3b7879/26/mac/26 （「バッテリー」設定） | ディスク |
| https://support.apple.com/guide/mac-help/mh11784/26/mac/26 （「ロック画面」設定、macOS 26） | 画面 |
| https://support.apple.com/guide/mac-help/mh11784/15.0/mac/15.0 （「ロック画面」設定、macOS 15） | スクリーンセーバ |
| https://support.apple.com/guide/mac-help/mchl4b68853d/15.0/mac/15.0 （スクリーンセーバを使う、macOS 15） | スクリーンセーバ |
| https://developer.apple.com/documentation/devicemanagement/screensaver （構成プロファイルの説明） | スクリーンセーバ（読み方には使っていない） |
| https://support.apple.com/guide/mac-help/mh40774/26/mac/26 （Power Nap） | Power Nap |
| https://support.apple.com/guide/mac-help/mchlp1168/26/mac/26 （「エネルギー」設定） | 停電後の起動 |
| https://support.apple.com/guide/remote-desktop/about-systemsetup-apd95406b8d/mac （`systemsetup` について） | 停電後の起動、時刻 |
| https://support.apple.com/guide/mac-help/mchl613dc43f/26/mac/26 （集中モードを設定する） | 集中モード |
| https://support.apple.com/guide/mac-help/mchl999b7c1a/26/mac/26 （集中モードをオン・オフにする） | 集中モード |
| https://developer.apple.com/documentation/intents/infocusstatuscenter （集中モードの状態を読む口） | 集中モード（使わない理由として） |
| https://support.apple.com/guide/mac-help/mh40583/26/mac/26 と https://support.apple.com/guide/mac-help/mh40583/15.0/mac/15.0 （「通知」設定） | ミラーリング中の通知 |
| https://support.apple.com/en-us/102316 （自動ログイン） | 自動ログイン |
| https://support.apple.com/guide/mac-help/mchlp2996/26/mac/26 （日付と時刻を自動で設定する） | 時刻 |
| https://support.apple.com/guide/mac-help/mchlpx1065/26/mac/26 （Macを最新の状態に保つ） | 更新 |
| https://developer.apple.com/documentation/devicemanagement/softwareupdate （構成プロファイルの説明） | 更新（読み方には使っていない） |

読んで気づいたこと。

- Macユーザガイドのページは、macOS のバージョンを選べる。選べるバージョンに macOS 27 がある。定義の根拠にしたのは macOS 26 と macOS 15 のページで、macOS 27 のページは読んでいない
- macOS 26 の「ロック画面」設定のページは、「電源アダプタ接続時に使用していない場合はディスプレイをオフにする」の説明を、「スクリーンセーバが始まるまでの時間を選ぶ」と書いている（英語のページ）。設定の名前と説明が合っていないので、定義では設定の名前だけを引いた
- `systemsetup` のページには、「`systemsetup` の前には必ず `sudo` を付ける」とある

## 9. 入れなかった候補と、理由

| 候補 | 入れなかった理由 | 調べたページ |
|---|---|---|
| ロックまでの時間 | Windows の同じ候補は、利用者が「入れない」と決めた（「画面を消さない」「スクリーンセーバーを切る」で足りる）。macOS についても、利用者が入れないと決めた（2026-12-04。10 章）。Apple の説明はあるので、手順だけの項目にはできる | https://support.apple.com/guide/mac-help/mh11784/26/mac/26 （「スクリーンセーバの開始後またはディスプレイがオフになったあとにパスワードを要求」） |
| 解像度の確認 | 候補が「どの解像度ならよいか」を決めていない。配信機・送出機に向く解像度を書いた Apple の説明も見つからなかった。比べる値がないので、項目にできない。`system_profiler SPDisplaysDataType` は、Apple シリコンの検証の環境では何も出さなかった（7 章） | — |
| ログイン項目の整理 | 画面での手順の説明はある。しかし、ログイン項目を「止める・戻す」方法や、一覧を読む方法で、Apple が説明しているものが見つからなかった。削除すると元に戻せない。一覧から選ぶ形も、設計書にない。Windows の「スタートアップの整理」と同じ理由 | https://support.apple.com/guide/mac-help/mtusr003/26/mac/26 、 https://support.apple.com/guide/mac-help/mh15189/26/mac/26 |

項目にしなかったもの。

| 候補 | 扱い |
|---|---|
| FileVault が入っていると自動ログインできないことの案内 | 別の項目にせず、`mac.startup.automatic-login` の `why` と手順に書いた |
| スクリーンセーバ（macOS 26） | macOS 26 向けの説明が見つからなかったので、項目の範囲を macOS 15 までにした（3 章） |

## 10. 決めてほしかったことと、決まったこと

設計書にない判断なので、作り進めずにここへ書いた。4つとも、2026-12-04 に利用者が決めた。どれも定義をいまの形のままにする答えだったので、定義は変えていない。

| 決めてほしかったこと | 決まったこと |
|---|---|
| 集中モードを、Apple が説明している口（`INFocusStatusCenter`）で読むか。読むなら、Livenest が初めて読むときに、システムが利用者に許可を尋ねる。分かるのは「集中モードの最中かどうか」だけで、「おやすみモード」かどうかは分からない。署名したアプリで試す必要があり、いまは確かめられない | 読まない。手順だけの項目のまま |
| 「ロックまでの時間」を macOS でも入れないか | 入れない。Windows と同じ扱い（9 章） |
| macOS 27 をどうするか。GitHub Actions に環境がなく、確かめられない。実機での確認（イシュー #15）に回すか | イシュー #15 に回す。それまでは、範囲は macOS 15〜26 のまま。macOS 27 では「分からない」と出る |
| Power Nap の手順のコマンドは、`SleepServices` の行を残す（4 章）。このまま手順に載せてよいか | このまま載せる。行が残ることは、手順に書いてある |

## 11. JSON の形

Windows の項目（`docs/verification/windows-items.md` の 11 章）と同じ形。macOS で違うところと、足したところは次のとおり。

| 欄 | 形 |
|---|---|
| `id` | `mac.<まとまり>.<名前>`。ファイル名は `<id>.json` |
| `os` | `family` は `macos`。`min_version`、`max_version`（上限なしは `null`）。「15」は、15 で始まるすべてのバージョンを指す。`note` に、確かめた範囲を書く |
| `read.kind` | `pmset-custom`（`pmset -g custom` から読む）か、`none`（手順だけの項目） |
| `read` の欄（`pmset-custom`） | `power_source`（`AC Power`）、`setting`、`command`、`capability_command`、`values`（値の意味）、`not_applicable_when`（「当てはまらない」と出す条件）、`unverified`（実機で確かめていないこと）、`policy`（いまは `null`） |
| `apply.command`・`apply.undo_command` | 手順に書いたコマンド。検証のスクリプトが、このコマンドをそのまま動かす。Livenest は実行しない |
| `apply.leaves` | 手順のコマンドのあとに残るもの。`lines`（`pmset -g custom` に残る行の名前）と `note`。いまは Power Nap の項目だけ |

`scripts/verify/windows-items/check_items.py` が、macOS の項目も検査する。macOS では、ビルド番号の代わりにバージョンの範囲（`min_version`・`max_version`）を必須にした。`id` の先頭（`win.`・`mac.`）が `os.family` と合うことも検査する。壊れた定義を落とすことは、`test_check_items.py` で確かめている。

## 12. 確かめたこと・確かめていないこと

#### 確かめたこと

- 値を読む 5 項目を、4 つの仮想のMac（macOS 15 と 26、Apple シリコンと Intel）で読んだ。3 項目は 4 つとも読めた。停電後の起動は Intel の 2 つで、Power Nap は Apple シリコンの 2 つで読めた。設定がない環境では「当てはまらない」になった
- 読めた項目は、手順のコマンドで狙った値になり、前の値に戻せた。確認の前後で `pmset -g custom` の全体を比べ、残った違いは Power Nap のあとの `SleepServices` の行だけだった
- `pmset` の値は、管理者ではないユーザーで読めた。変えるのは、`sudo` がないと断られた
- `systemsetup` で時刻の設定を読むには、管理者の権限が要った
- 根拠URLは、すべて 2026-12-04 に開いて、書いてあることを読んだ。日本語の画面の文言は、Apple の日本語のページと突き合わせた
- 定義の検査が、macOS のバージョンの範囲がない定義や、形の違う定義を落とすこと（`test_check_items.py`）
- ログは、4 つの環境とも末尾まで読んだ

#### 確かめていないこと

- 本物のMacでの動き（2 章）。とくに、実際にスリープすること・画面が消えること・ディスクが止まること・停電のあとに起動すること・Power Nap が働くこと
- macOS 27、macOS 14 以前
- バッテリーのあるMac（ノートブック）での `pmset` の出力。検証の環境は `AC Power` だけだった
- 日本語の macOS での `pmset` の出力
- 「システム設定」の画面と、画面の文言のすべて。画面を開いて確かめていない
- 画面で変えた設定が、`pmset` の値に出るかどうか
- 手順だけの 6 項目。Livenest では、済んだかどうかを確かめられない
- 集中モードを読む口（`INFocusStatusCenter`）。説明を読んだだけで、動かしていない
- 会社の管理（MDM・構成プロファイル）に入っているMacでの見え方（7 章）
- スクリーンセーバの利用者ごとの値（`idleTime`）が効くかどうか（7 章。環境のせいで分けられなかった）
- 設定を変えた結果、配信や送出が実際に安定するかどうか。根拠のページが言っている範囲を、文言で超えないようにしている
