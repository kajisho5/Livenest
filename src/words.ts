// 画面の文言（英語と日本語）。数は中核が数えたものをそのまま使う。
import type { Reason, Summary, Text } from "./look";

export type Lang = "en" | "ja";

/** OS の言語が日本語なら日本語、ほかは英語。 */
export function pickLang(): Lang {
  return navigator.language.toLowerCase().startsWith("ja") ? "ja" : "en";
}

export function t(text: Text, lang: Lang): string {
  return text[lang];
}

const plural = (n: number, one: string, many: string) => (n === 1 ? one : many);

/** いちばん上の1文。 */
export function headline(s: Summary, lang: Lang): string {
  const set = s.total - s.shouldChange - s.unknown;
  if (lang === "ja") {
    if (s.shouldChange > 0) return `${s.total} のうち ${s.shouldChange} つが配信向けになっていない`;
    if (s.unknown === 0) return `${s.total} すべてが配信向けになっている`;
    return `${s.total} のうち ${set} つが配信向けになっている`;
  }
  if (s.shouldChange > 0)
    return `${s.shouldChange} of ${s.total} ${plural(s.shouldChange, "is", "are")} not set for streaming`;
  if (s.unknown === 0) return `All ${s.total} are set for streaming`;
  return `${set} of ${s.total} ${plural(set, "is", "are")} set for streaming`;
}

/** 1文の下の補足。`changes` は、この OS で Livenest が設定を変えられるか。 */
export function subline(s: Summary, lang: Lang, changes: boolean): string {
  if (lang === "ja") {
    const parts = [changes ? "Livenest は、選んだ項目だけを変えます。" : "この OS では、このバージョンは見るだけで、何も変えません。"];
    if (s.unknown > 0) parts.push(`${s.unknown} つは読めませんでした。`);
    if (s.notApplicable > 0) parts.push(`${s.notApplicable} つはこのPCには当てはまりません。`);
    if (s.byHand > 0) parts.push(`ほかに ${s.byHand} つは手で行う項目で、Livenest では確かめられません。`);
    return parts.join("");
  }
  const parts = [changes ? "Livenest changes only the settings you choose." : "On this OS, this version only looks and changes nothing."];
  if (s.unknown > 0) parts.push(`${s.unknown} could not be read.`);
  if (s.notApplicable > 0)
    parts.push(`${s.notApplicable} ${plural(s.notApplicable, "does", "do")} not apply to this PC.`);
  if (s.byHand > 0)
    parts.push(
      `${s.byHand} more ${plural(s.byHand, "is", "are")} set by hand, and Livenest cannot check ${plural(s.byHand, "it", "them")}.`,
    );
  return parts.join(" ");
}

export function reasonText(reason: Reason, lang: Lang): string {
  const ja = lang === "ja";
  switch (reason.kind) {
    case "needsAdmin":
      return ja ? "読めない（管理者の権限が要る）" : "Could not read: needs administrator rights";
    case "noValue":
      return ja ? "読めない（値が入っていない）" : "Could not read: the value is not there";
    case "outOfRange":
      return ja ? "読めない（このバージョンの OS では確かめていない）" : "Could not read: not checked on this OS version";
    case "error":
      return ja ? `読めない（${reason.detail}）` : `Could not read: ${reason.detail}`;
  }
}

export const words = {
  en: {
    managed: "Set by your organization",
    notApplicable: "Does not apply to this PC",
    byHand: "By hand",
    checked: "checked",
    footer: "On this OS, this version only looks. Nothing on this PC has been changed.",
    reading: "Reading the settings of this PC",
    noDevice: "No device",
    problem: "Livenest could not make the list",
    open: "Show why and the sources",
    close: "Hide why and the sources",
  },
  ja: {
    managed: "会社の管理で決められている",
    notApplicable: "このPCには当てはまらない",
    byHand: "手で行う",
    checked: "確認",
    footer: "この OS では、このバージョンは見るだけです。このPCの設定は何も変えていません。",
    reading: "このPCの設定を読んでいます",
    noDevice: "機材がない",
    problem: "一覧を作れませんでした",
    open: "理由と根拠を開く",
    close: "理由と根拠を閉じる",
  },
} as const;
