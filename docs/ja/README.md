<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/logo/logo-on-dark.svg">
    <img src="../../assets/logo/logo-on-light.svg" height="64" alt="Livenest">
  </picture>
</p>

<p align="center"><b>配信機・送出機にするPCの設定を、項目ごとに確かめて整えるソフト。</b><br>
いまの値を見せ、選んだ項目だけを変えます。変える前の値を先に書き残すので、元に戻せます。</p>

<p align="center">
  <a href="https://kajisho5.github.io/Livenest/ja/"><b>紹介のページ</b></a> ·
  <a href="../design.ja.md"><b>設計書</b></a> ·
  <a href="../../ROADMAP.md">ロードマップ</a> ·
  <a href="../../items/windows/">Windows の項目</a> ·
  <a href="../../items/macos/">macOS の項目</a> ·
  <a href="../design/screens/">画面の見本</a> ·
  <a href="../../README.md">English</a>
</p>

<p align="center">
  <a href="https://github.com/kajisho5/Livenest/actions/workflows/verify-windows-items.yml"><img alt="Windows の項目の定義を GitHub Actions で確かめた結果" src="https://github.com/kajisho5/Livenest/actions/workflows/verify-windows-items.yml/badge.svg?branch=main"></a>
</p>

> **いまの状態：バージョン 0.4.0 を先行公開しています。Windows では、選んだ設定だけを変え、元に戻せます。macOS では設定を読むだけで、何も変えません。本物のPCと本物のMacでは、まだ試していません。**
> 設計書、見た目、ロゴは 2026-12-04 に承認されました。バージョン 0.4.0 は、このPCの設定を読み、配信向けになっていない項目を見せます。Windows では、選んだ項目を、変える前の値を書き残してから変え、記録から元に戻します。macOS では、電源の設定を管理者の権限なしで読み、手で変える手順を見せます。設定の報告を HTML か JSON で書き出せます。Mac のアプリは Developer ID で署名し、Apple の公証を受けています。[Releases](https://github.com/kajisho5/Livenest/releases) から入手できます。

![Livenest の画面の見本。8つの設定が1本の線でつながっている。3つには、配信向けになっていないことを示すアンバーの印が付き、2つには、手で行うことを示す破線の輪が付いている](../design/screens/N1-Before.png)

<p align="center"><sub>これは設計の見本で、実際の画面ではありません。バージョン 0.4.0 では、スイッチは最初はすべて切れていて、入れた項目だけを変えます。絵に出ているのは、下の一覧にある Windows の 22 項目のうちの 8 つで、名前は定義の英語の題のままです。値は見本用です。</sub></p>

## 何をするソフトか

下は[設計書](../design.ja.md)に書いた最初のバージョンの範囲です。

- 設定の一覧を、いまの値・配信向けの値・状態の印つきで見せます。
- 項目を1つずつ選べます。用途ごとの組（配信機、映像送出機、音響送出機）から選び始めることもできます。組を選んだだけでは何も変わりません。
- 選んだ項目を変えます。その前に、変える前の値を記録に書きます。
- 記録から元に戻せます。1回分をまとめて戻すことも、1項目ずつ戻すこともできます。
- 自動では変えられない設定は手で行う手順として見せます。
- 報告を書き出せます。中身はPCの名前、OSのバージョン、項目ごとの値、変えた日時です。
- 英語と日本語。

使う場面は次のとおりです。新しいPCを現場に出す前。すでに使っているPCに、足りない設定だけを当てるとき。借りたPCを本番だけ整え、元に戻して返すとき。OSの大きな更新のあとに確かめるとき。

## なぜ作るか

Livecanary は見張り、Livecarrier は送ります。Livenest の役は、それらが安定して動くPCを用意することです。ほかの2つが入っていなくても、単独で使えます。

設計で避けているものは2つあります。1つは、根拠を示せない「おまじない」の設定です。もう1つは、変えた結果PCが使いにくくなり、元に戻せなくなることです。そのため、どの項目にも公式の根拠とそれを読んだ日付を書きます。選ばなければ何も変わりません。自動で変えたものは元に戻せます。

## 絶対にしないこと

下はこのソフトの決まりです。

- **選ばれた項目だけを変える。** 起動しただけ、見ただけでは何も変わりません。
- **変える前に書き残す。** 記録に書けなかったら、その設定は変えません。
- **元に戻せない設定は自動で変えない。** 手で行う手順を見せるだけにします。
- **推測で埋めない。** 値は「読めた」か「読めなかった」のどちらかです。読めなかったものを「設定済み」とは出しません。
- **根拠のない項目は入れない。** どの項目にも公式の説明のURLと確認日が要ります。文言は根拠が言っている範囲までにします。隠しの「おまかせ最適化」はありません。
- **通信しない。** PCの情報を外へ送りません。利用状況の送信も、自動更新の確認もしません。
- **管理者の権限は変える瞬間だけ。** 見るだけなら権限を求めません。
- **項目以外のことをしない。** アプリやドライバーの導入・削除、OSの入れ直し、アカウントの作成、BIOS・UEFI の設定の変更はしません。

## いまの状態

[`ROADMAP.md`](../../ROADMAP.md)、イシューの一覧、検証の記録を、2026-12-04 に確かめました。

| | |
|---|---|
| 承認済み | 設計書、画面の見本、見た目の決まり（[`DESIGN.md`](../../DESIGN.md)）、ロゴ |
| できている | Windows の項目を確かめて定義にした（[#1](https://github.com/kajisho5/Livenest/issues/1)）。macOS の項目を確かめて定義にした（[#2](https://github.com/kajisho5/Livenest/issues/2)）。Windows での権限の求め方を、試作を動かして決めた（[#3](https://github.com/kajisho5/Livenest/issues/3)）。アプリの土台を作った。Windows と macOS で組み立てて起動できる空の窓、自動の確認、自動のリリース（[#4](https://github.com/kajisho5/Livenest/issues/4)）。中核で、項目の定義を読み込み、決まりに合わないものを弾くところ（[#5](https://github.com/kajisho5/Livenest/issues/5)）。中核で、読んだ値を配信向けの値と比べて状態を決めるところ（[#6](https://github.com/kajisho5/Livenest/issues/6)）。Windows でいまの値を読むところ（[#7](https://github.com/kajisho5/Livenest/issues/7)）。Windows で、項目の一覧といまの値を見せる窓。何も変えない（[#8](https://github.com/kajisho5/Livenest/issues/8)）。中核で、変える計画、記録、元に戻す計画。中核は、変える前の値を項目ごとに先に記録に書き、ほかの人が変えた値を上書きしない（[#9](https://github.com/kajisho5/Livenest/issues/9)）。Windows で値を書くところ。PC全体の設定は、その変更のときだけ管理者の権限を持つ小さな別のプログラムが変え、項目の定義にない計画は断る（[#10](https://github.com/kajisho5/Livenest/issues/10)）。Windows で、項目を選び、確かめ、変え、記録を見て、元に戻す画面。最初は何も選ばれていない。Livenest が変えたあとにほかの人が変えた値は、入れたときだけ戻す（[#11](https://github.com/kajisho5/Livenest/issues/11)）。手で行う項目の手順と、用途（配信機・映像送出機・音響送出機）の選択。用途を選んでもスイッチが入るだけで何も変えず、スイッチは1つずつ切れる（[#12](https://github.com/kajisho5/Livenest/issues/12)）。macOS で、いまの値を管理者の権限なしで読むところ。macOS では見るだけで、管理者の権限が要る設定は当面は手で行う（[#13](https://github.com/kajisho5/Livenest/issues/13)）。報告を HTML か JSON で書き出すところ（[#14](https://github.com/kajisho5/Livenest/issues/14)）。 |
| 進めている | 配布（[#16](https://github.com/kajisho5/Livenest/issues/16)）。バージョン 0.4.0 から、Mac のアプリは GitHub Actions で Developer ID の証明書で署名し、Apple の公証にかけています。Windows の署名と説明書はまだです。 |
| まだ | 実機での検証（[#15](https://github.com/kajisho5/Livenest/issues/15)） |

予定しているバージョンは次のとおりです。

| バージョン | 入るもの |
|---|---|
| 0.1.0 | Windows で、見るだけ。何も変えない |
| 0.2.0 | Windows で、変える・記録する・元に戻す |
| 0.3.0 | Mac |
| 0.4.0 | 報告（HTML と JSON）と、署名して Apple の公証を受けた Mac のアプリ |
| 1.0.0 | 実機で確かめたあと。手で上げる |

### いまある Windows の項目

[`items/windows/`](../../items/windows/) に、Windows 11（ビルド 22000 以降）向けの定義が 22 あります。1項目が1つの JSON です。なぜ要るか、公式の根拠、値の読み方、変え方と戻し方を書いてあります。

| 種類 | 項目 |
|---|---|
| 自動で変えられる（7） | 電源プランを高パフォーマンスに。スリープしない、画面を消さない、ディスクを止めない（電源につないでいるとき）。USB のセレクティブ サスペンドを切る（電源につないでいるとき）。高速スタートアップを切る。スクリーンセーバーを切る |
| 値を読んで確かめる。変えるのは手で行う（6） | 休止状態。自動サインイン。時刻合わせ。機材ごとに見るものが3つ（オーディオの機能拡張、ネットワーク アダプターの省電力、表示の拡大率） |
| 手順だけ。Livenest では確かめられない（9） | 音の排他モード（2項目）。通話中の音量。USB ハブの省電力。Windows Update のアクティブ時間と一時停止。応答不可。ウェルカムの案内。ヒントと提案 |

ほかに 12 の候補を調べて、入れませんでした。候補ごとの理由は記録に書いてあります。

### いまある macOS の項目

[`items/macos/`](../../items/macos/) に、macOS 15（Sequoia）と macOS 26（Tahoe）向けの定義が 11 あります。自動で変えられる項目はありません。電源の設定は、変えるのに管理者の権限が要ります。macOS では当面、そういう設定を手で行う項目にしています。

| 種類 | 項目 |
|---|---|
| 自動で変えられる（0） | なし |
| 値を読んで確かめる。変えるのは手で行う（5） | スリープしない、画面を消さない、ハードディスクをスリープさせない（電源アダプタにつないでいるとき）。停電のあと自動で起動する。Power Nap を切る |
| 手順だけ。Livenest では確かめられない（6） | 「おやすみモード」集中モード。画面のミラーリング中・共有中の通知。スクリーンセーバ（macOS 15 だけ）。自動ログイン。日付と時刻を自動で合わせる。macOS のアップデートの自動インストール |

ほかに 3 つの候補を調べて、入れませんでした。候補ごとの理由は記録に書いてあります。

### 確かめたこと・確かめていないこと

[`docs/verification/windows-items.md`](../verification/windows-items.md)、[`docs/verification/macos-items.md`](../verification/macos-items.md)、[`docs/verification/elevation.md`](../verification/elevation.md) の記録によります。

- Windows の項目は GitHub Actions の使い捨ての仮想のPC 2 種類で動かしました。Windows 11 Enterprise（ARM64）と Windows Server 2025 です。
- 自動で変えられる 7 項目はすべて、そこで「変える、読む、戻す、読む」を動かしました。値は元に戻りました。
- 値は、管理者の権限がなくても読めました。ネットワーク アダプターの省電力だけは、読むのに管理者の権限が要ります。
- 権限の求め方は Windows Server 2025 で試作を動かして確かめました。変えた先はテスト用のレジストリだけです。
- macOS の項目は GitHub Actions の使い捨ての仮想のMac 4 種類で動かしました。macOS 15 と macOS 26 の、Apple シリコンと Intel です。
- macOS の電源の 5 つの値は、そこで管理者の権限なしで読めました。停電のあとの起動は Intel の環境にだけ、Power Nap は Apple シリコンの環境にだけありました。設定がない環境では「当てはまらない」になります。
- macOS の手で行う手順に書いたコマンド（`sudo pmset …`）は、そこで動かして、読み直して、元に戻しました。Power Nap のコマンドのあとは、`pmset` の出力に行が 1 つ（`SleepServices`）残ります。手順にそう書いてあります。
- アプリ自身も、同じ仮想のMac 4 種類で macOS の 11 項目をすべて読みました。値は手で確かめた値と同じでした（[`docs/verification/macos-read/`](../verification/macos-read/)）。

確かめていないことは次のとおりです。

- **本物のPCとMac。** x64 の Windows 11 のデスクトップやノートPC、Windows 10、日本語の Windows では動かしていません。本物のMac、バッテリーのあるMac、日本語の macOS でも動かしていません。
- **macOS 27。** GitHub Actions に macOS 27 の環境がありません。macOS の項目の範囲は macOS 15 から 26 までで、範囲の外では「分からない」と出します。
- **機材が要ること。** 仮想のPCには音の機材も USB の機器もありません。オーディオの機能拡張は実際の機材から値を読んだことがありません。
- 手で行う項目の手順と、画面の文言。実際の画面を開いて確かめていません。
- Windows の権限の確認（UAC）の画面。検証の環境では出ないので、人が断ったときの動きは見ていません。
- 会社のドメインやMDMで管理された設定。試したのは Windows のローカルのグループポリシーだけで、macOS では試していません。
- これらの設定で、配信が実際に安定するかどうか。項目の文は、根拠が言っている範囲までにしています。

## 予定している仕組み

この章は設計書にある予定です。

- **対応OS：** まず Windows、次に macOS。Tauri 2 を使い、中核は Rust、画面は React で作ります。
- **見る：** 項目ごとに読みます。結果は「読めた（値）」「読めなかった（理由）」「このOSには当てはまらない」のどれかです。そのあと、配信向けの値と比べます。
- **変える：** 1項目ずつ、もう一度読み、変える前の値を記録に書き、変え、読み直して確かめます。1つ失敗しても、ほかの項目は続けます。失敗は理由つきで見せます。
- **記録：** 追記だけです。記録が壊れていたら、「元に戻す」は出しません。
- **元に戻す：** いまの値が Livenest の変えた値と違っていたら、上書きする前に聞きます。
- **Windows での管理者の権限：** アプリ本体はふつうの権限で動きます。変える仕事は、小さな別の実行ファイルが行います。動くのは利用者が確かめて進めたあとだけです。定義にある項目と値だけでできた計画でなければ、拒みます。
- **macOS：** 当面、管理者の権限が要る設定は、手で行う項目にします。Apple がすすめている方法は署名が要ります。Mac のアプリには署名するようになりましたが、この方法はまだ試していません。

## 仲間のソフト

配信PCのための、3つの小さなソフトです。どれも単独で使えます。

| | | |
|---|---|---|
| [Livecanary](https://github.com/kajisho5/Livecanary) | 配信PCを見張り、先に知らせる | Windows と macOS 向けに、プレリリースを配っています。最新は [0.4.0](https://github.com/kajisho5/Livecanary/releases/tag/v0.4.0)（2026-12-04）。 |
| [Livecarrier](https://github.com/kajisho5/Livecarrier) | 送る | 設計は承認済み。まだ作っていません |
| **Livenest** | PCを整える | 設計は承認済み。作っているところ。Windows と macOS 向けに、プレリリースを配っています |

## ライセンス

[MIT ライセンス](../../LICENSE)です。

---

SEVENTHWELL が作っています。Livenest は Microsoft、Apple とは無関係です。
