// The words of the landing page, in English and Japanese. Most come from the README (already
// reviewed); the Japanese was reviewed again with yomiyasu. Say only what the README and the
// verification records say: the app has not been tried on a real PC or Mac.

export type Lang = "en" | "ja";
type Words = Record<Lang, string>;
/** A title and one or two sentences under it. */
export type Pair = Record<Lang, [string, string]>;

export const w = {
  other: { en: "日本語", ja: "English" },
  title: {
    en: "Set up a streaming PC, one setting at a time",
    ja: "配信PCの設定を、項目ごとに確かめて整えます",
  },
  lead: {
    en: "Livenest shows the current value of each setting and changes only the ones you choose. It writes the old value down first, so every change can be put back.",
    ja: "いまの値を見せ、選んだ項目だけを変えます。変える前の値を先に書き残すので、元に戻せます。",
  },
  free: {
    en: "Free and open source, for Windows 11 and macOS 15 to 26.",
    ja: "無料で、ソースコードを公開しています。Windows 11 と macOS 15〜26 で動きます。",
  },
  windows: { en: "Download for Windows", ja: "Windows 用をダウンロード" },
  windowsSub: { en: "Installer (.exe)", ja: "インストーラー（.exe）" },
  mac: { en: "Download for Mac", ja: "Mac 用をダウンロード" },
  macSub: { en: "Disk image (.dmg)", ja: "ディスクイメージ（.dmg）" },
  early: {
    en: "A pre-release. On Windows it changes the settings you choose and can put them back. On macOS it only reads, and shows the steps to change them by hand. It has not been tried on a real PC or Mac yet.",
    ja: "先行公開です。Windows では、選んだ設定を変え、元に戻せます。macOS では読むだけで、変える手順を見せます。本物のPCとMacでは、まだ試していません。",
  },
  listAlt: {
    en: "The Livenest window: a list of settings joined by one line. Fast startup has an amber mark, because it is not set for streaming, and its switch is on.",
    ja: "Livenest の窓。設定の一覧が1本の線でつながっている。高速スタートアップには配信向けになっていないことを示すアンバーの印が付き、スイッチが入っている。",
  },
  sample: {
    en: "The app's window, with made-up values.",
    ja: "アプリの窓です。値は見本用です。",
  },

  whenTitle: { en: "When to use it", ja: "こんなときに" },
  when: [
    {
      en: ["Before a new PC goes on site", "See which settings are not set for streaming, in one list."],
      ja: ["新しいPCを現場に出す前", "配信向けになっていない設定を、一覧で確かめられます。"],
    },
    {
      en: ["A PC already in use that misses a few settings", "Only the settings you choose are changed. Nothing else."],
      ja: ["使っているPCに、足りない設定だけを当てる", "選んだ項目のほかは、何も変えません。"],
    },
    {
      en: ["A borrowed PC, set up for one show", "The old values are in the record, so you can put them back before you return it."],
      ja: ["借りたPCを、本番のあいだだけ整える", "変える前の値が記録に残るので、返す前に元に戻せます。"],
    },
    {
      en: ["After a large OS update", "Read the settings again and see whether any of them moved."],
      ja: ["OSの大きな更新のあと", "もう一度読んで、変わった設定がないかを確かめられます。"],
    },
  ] satisfies Pair[],

  howTitle: { en: "How it works", ja: "使い方" },
  how: [
    {
      en: ["Look", "Livenest reads each setting and compares it with the value suited to streaming. A value it could not read is shown as unknown, never as set."],
      ja: ["見る", "設定ごとにいまの値を読み、配信向けの値と比べます。読めなかった値は「分からない」と出し、「設定済み」とは出しません。"],
    },
    {
      en: ["Choose", "Turn on the switch of each setting to change. You can start from a use: streaming, video playback or audio playback. Choosing changes nothing by itself."],
      ja: ["選ぶ", "変える項目のスイッチを入れます。用途（配信機、映像送出機、音響送出機）から選び始めることもできます。選んだだけでは何も変わりません。"],
    },
    {
      en: ["Change", "Livenest writes the old value to the record, changes the setting and reads it again. On Windows it asks for administrator rights only for settings of the whole PC, and only at that moment."],
      ja: ["変える", "変える前の値を記録に書いてから変え、読み直して確かめます。Windows では、PC全体の設定を変えるときだけ、その時に管理者の権限を求めます。"],
    },
    {
      en: ["Put back", "From the record, put back a whole run at once, or only the settings you choose. If someone changed a value after Livenest, it asks before overwriting it."],
      ja: ["元に戻す", "記録から、1回分をまとめて、または選んだ項目だけを戻せます。Livenest のあとにほかの人が変えた値は、上書きする前に聞きます。"],
    },
  ] satisfies Pair[],
  confirmAlt: {
    en: "The confirm screen: each chosen setting with its current value, the new value, and whether a restart is needed.",
    ja: "確かめの画面。選んだ設定ごとに、いまの値、変えたあとの値、再起動が要るかが並ぶ。",
  },
  recordAlt: {
    en: "The record screen: what Livenest changed on this PC, newest first, with the value before and after, and a button to put each run back.",
    ja: "記録の画面。Livenest がこのPCで変えたことが新しい順に並び、変える前と後の値と、元に戻すボタンがある。",
  },

  neverTitle: { en: "What it will never do", ja: "絶対にしないこと" },
  never: [
    {
      en: ["It changes only what you chose", "Starting the app or looking at the list changes nothing."],
      ja: ["選ばれた項目だけを変える", "起動しただけ、見ただけでは何も変わりません。"],
    },
    {
      en: ["It writes the old value down first", "If the record cannot be written, that setting is not changed."],
      ja: ["変える前に書き残す", "記録に書けなかったら、その設定は変えません。"],
    },
    {
      en: ["It does not automate what cannot be undone", "Such settings are shown as steps to do by hand."],
      ja: ["元に戻せない設定は自動で変えない", "手で行う手順を見せるだけにします。"],
    },
    {
      en: ["No item without a source", "Every item names an official source and the date it was read. There is no hidden “optimise everything”."],
      ja: ["根拠のない項目は入れない", "どの項目にも公式の説明のURLと確認日があります。隠しの「おまかせ最適化」はありません。"],
    },
    {
      en: ["It does not talk to the network", "Nothing about the PC is sent anywhere. No usage data, no update checks."],
      ja: ["通信しない", "PCの情報を外へ送りません。利用状況の送信も、自動更新の確認もしません。"],
    },
    {
      en: ["It does only the items", "It does not install or remove apps or drivers, reinstall the OS, create accounts or change BIOS settings."],
      ja: ["項目以外のことをしない", "アプリやドライバーの導入・削除、OSの入れ直し、アカウントの作成、BIOS の設定の変更はしません。"],
    },
  ] satisfies Pair[],

  itemsTitle: { en: "The settings it checks", ja: "確かめる設定" },
  itemsLead: {
    en: "Each setting is one file with the reason, the official sources, how the value is read, and how it is changed and put back.",
    ja: "設定ごとに1つのファイルがあり、なぜ要るか、公式の根拠、値の読み方、変え方と戻し方を書いてあります。",
  },
  itemsHead: { en: ["", "Windows", "macOS"], ja: ["", "Windows", "macOS"] },
  itemsRows: [
    { en: "Changed by Livenest", ja: "Livenest が変える", windows: 10, mac: 0 },
    { en: "Read by Livenest, changed by hand", ja: "Livenest が読み、変えるのは手で", windows: 6, mac: 5 },
    { en: "Steps only", ja: "手順だけ", windows: 10, mac: 6 },
  ],
  itemsWindowsLink: { en: "The Windows settings", ja: "Windows の設定" },
  itemsMacLink: { en: "The macOS settings", ja: "macOS の設定" },

  checkedTitle: { en: "What was tried, and what was not", ja: "試したこと、まだのこと" },
  checked: {
    en: "The items were checked on disposable virtual machines on GitHub Actions: two kinds of Windows and four kinds of Mac (macOS 15 and 26, Apple silicon and Intel). The automatic Windows items were changed, read and put back there, and the values returned to where they started.",
    ja: "項目は、GitHub Actions の使い捨ての仮想の環境で確かめました。Windows は 2 種類、Mac は 4 種類（macOS 15 と 26、Apple シリコンと Intel）です。Windows の自動で変える項目は、そこで変えて、読んで、元に戻し、値が元に戻ることを確かめました。",
  },
  notChecked: {
    en: "Not yet: any real PC or Mac, a Japanese-language OS, and anything that needs real audio or USB devices. Windows 10 is not supported.",
    ja: "まだのこと：本物のPCとMac、日本語のOS、実際の音の機材や USB の機器が要ること。Windows 10 には対応していません。",
  },
  records: { en: "The records", ja: "記録" },

  installTitle: { en: "Install", ja: "入れ方" },
  install: {
    en: "Every version is a pre-release on GitHub. Open the Releases page and download the .exe for Windows or the .dmg for Mac.",
    ja: "どのバージョンも GitHub の先行公開です。リリースのページを開き、Windows は .exe、Mac は .dmg を落とします。",
  },
  installWindows: {
    en: "Windows: the installer is not code-signed yet, so Windows SmartScreen may warn before it runs. It installs into Program Files for everyone on the PC, so it asks for administrator rights.",
    ja: "Windows：インストーラーにはまだ署名がありません。実行する前に、Windows の SmartScreen が警告を出すことがあります。PC の全員向けに Program Files へ入れるので、入れるときに管理者の権限を求めます。",
  },
  installMacSigned: {
    en: "Mac: the app is signed with a Developer ID and notarized by Apple. It runs on Apple silicon and Intel Macs.",
    ja: "Mac：アプリは Developer ID で署名し、Apple の公証を受けています。Apple シリコンと Intel の Mac で動きます。",
  },
  installMacUnsigned: {
    en: "Mac: up to version 0.3.0 the app is not notarized by Apple, and macOS asks you to allow it in Privacy & Security. From the next version it is signed with a Developer ID and notarized.",
    ja: "Mac：バージョン 0.3.0 までは Apple の公証を受けていないので、macOS が「プライバシーとセキュリティ」での許可を求めます。次のバージョンから、Developer ID で署名し、Apple の公証を受けたものになります。",
  },
  appleHelp: { en: "How to open an app that macOS stopped (Apple)", ja: "macOS が止めたアプリの開き方（Apple の説明）" },

  family: {
    en: "Part of a family of three small apps for streaming PCs. Livecanary watches and warns early, and Livecarrier sends. Each works alone.",
    ja: "配信PCのための、3つの小さなソフトの1つです。Livecanary は見張って先に知らせ、Livecarrier は送ります。どれも単独で使えます。",
  },
  notAffiliated: {
    en: "Livenest is not made by, or connected with, Microsoft or Apple. Windows is a trademark of the Microsoft group of companies; Mac and macOS are trademarks of Apple Inc.",
    ja: "Livenest は Microsoft や Apple が作ったものではなく、両社とは関係ありません。Windows は Microsoft グループの商標、Mac と macOS は Apple Inc. の商標です。",
  },
  source: { en: "Source code", ja: "ソースコード" },
  license: { en: "MIT License", ja: "MIT ライセンス" },
  shareAlt: {
    en: "Livenest: a list of streaming PC settings joined by one line, with one amber mark.",
    ja: "Livenest：配信PCの設定の一覧が1本の線でつながり、アンバーの印が1つある。",
  },
} as const;

export function t(words: Words, lang: Lang): string {
  return words[lang];
}
