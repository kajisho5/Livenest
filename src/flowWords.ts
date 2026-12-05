// 変える・記録・元に戻す画面の文言（英語と日本語。見本 N3・N6〜N9）。数と結果は中核が決めたものをそのまま使う。
import type { Failure, Fate, Restart, ResultView, Text } from "./look";
import { t, type Lang } from "./words";

type Action = ResultView["action"];

/** 時刻（その PC の時刻）。今日なら「今日 10:12」、ほかは日付つき。 */
export function when(iso: string, lang: Lang, now: Date = new Date()): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  const hm = `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
  const today = d.toDateString() === now.toDateString();
  const sameYear = d.getFullYear() === now.getFullYear();
  if (lang === "ja") {
    if (today) return `今日 ${hm}`;
    return `${sameYear ? "" : `${d.getFullYear()}年`}${d.getMonth() + 1}月${d.getDate()}日 ${hm}`;
  }
  if (today) return `Today, ${hm}`;
  const day = d.toLocaleDateString("en-GB", { day: "numeric", month: "long", ...(sameYear ? {} : { year: "numeric" }) });
  return `${day}, ${hm}`;
}

const s = (n: number, one: string, many: string) => (n === 1 ? one : many);

export function restartNote(restart: Restart, lang: Lang): string {
  const ja = lang === "ja";
  if (restart === "restart") return ja ? "変更を効かせるにはPCを再起動してください。" : "Restart the PC for these changes to take effect.";
  if (restart === "signOut")
    return ja ? "変更を効かせるにはサインアウトして、サインインし直してください。" : "Sign out and sign back in for these changes to take effect.";
  return ja ? "どれも再起動は要りません。" : "None of these changes needs a restart.";
}

/** 計画に入らなかった理由（中核の Refusal）。 */
export function refusalText(why: string, lang: Lang): string {
  const ja = lang === "ja";
  switch (why) {
    case "byHand":
      return ja ? "手で行う項目なので、Livenest は変えない" : "This one is set by hand, so Livenest does not change it";
    case "managed":
      return ja ? "会社の管理で決められているので、Livenest は変えない" : "Your organization sets this one, so Livenest does not change it";
    case "notRead":
      return ja ? "いまの値を読めないので、Livenest は変えない" : "Livenest cannot read the value, so it does not change it";
    case "notApplicable":
      return ja ? "このPCには当てはまらない" : "This one does not apply to this PC";
    case "alreadySet":
      return ja ? "もう配信向けになっている" : "This one is already set for streaming";
    case "device":
      return ja ? "機材ごとの項目なので、まだ Livenest は変えない" : "This one is set per device, and Livenest does not change it yet";
    case "noSingleValue":
      return ja ? "配信向けの値が1つに決まっていないので、Livenest は変えない" : "There is no single value to set, so Livenest does not change it";
    case "duplicate":
      return ja ? "同じ項目が2回選ばれた" : "This one was chosen twice";
    default:
      return ja ? "Livenest が知らない項目" : "Livenest does not know this setting";
  }
}

/** 項目ごとの失敗の理由。`now` は終わったあとに読み直した値。 */
export function failureText(f: Failure, action: Action, now: Text | null, lang: Lang): string {
  const ja = lang === "ja";
  const not = action === "change" ? (ja ? "変えていない。" : "Not changed.") : ja ? "戻していない。" : "Not put back.";
  const still = now ? (ja ? `値は ${t(now, lang)} のまま。` : ` The value is still ${t(now, lang)}.`) : "";
  const isNow = now ? (ja ? `いまの値は ${t(now, lang)}。` : ` The value is now ${t(now, lang)}.`) : "";
  const detail = (d: string | null) => (d ? (ja ? `（${d}）` : ` (${d})`) : "");
  switch (f.kind) {
    case "permissionNotGiven":
      return ja
        ? `${not}Windows が管理者の権限を与えなかった（エラー ${f.code}）。`
        : `${not} Windows did not give administrator permission (error ${f.code}).`;
    case "helperNotStarted":
      return ja
        ? `${not}管理者の権限で変える部分を起動できなかった（エラー ${f.code}）。`
        : `${not} Livenest could not start the part that changes settings with administrator rights (error ${f.code}).`;
    case "helperRefused":
      return ja
        ? `${not}管理者の権限で変える部分が、計画を受け付けなかった（コード ${f.code}）。`
        : `${not} The part with administrator rights did not accept the plan (code ${f.code}).`;
    case "stopped":
      return ja ? `${not}この項目の前で止めた。` : `${not} Livenest stopped before this one.`;
    case "notPlanned":
      return ja ? `${not}${refusalText(f.why, lang)}。` : `${not} ${refusalText(f.why, lang)}.`;
    case "movedSinceShown":
      return ja
        ? `${not}確かめの画面を出したあとに、値が ${t(f.now, lang)} に変わった。`
        : `${not} The value changed to ${t(f.now, lang)} after the confirm screen was shown.`;
    case "cannotRead":
      return ja ? `${not}直前に値を読めなかった${detail(f.detail)}。` : `${not} Livenest could not read the value just before${detail(f.detail)}.`;
    case "notRecorded":
      return ja
        ? `${not}前の値を記録に書けなかった${detail(f.detail)}。`
        : `${not} Livenest could not write the earlier value down${detail(f.detail)}.`;
    case "notChanged":
      return f.detail
        ? ja
          ? `${not}値を書けなかった（${f.detail}）。${still}`
          : `${not} Writing the value failed: ${f.detail}.${still}`
        : ja
          ? `${not}値が狙った値にならなかった。${still}`
          : `${not} The value did not become the one Livenest set.${still}`;
    case "rolledBack":
      return ja
        ? `狙った値にならなかったので、前の値に戻した${detail(f.detail)}。`
        : `The value did not become the one Livenest set, so Livenest put the earlier value back${detail(f.detail)}.`;
    case "leftDifferent":
      return ja
        ? `狙った値にも前の値にもならなかった${detail(f.detail)}。${isNow}手で確かめてください。`
        : `The value became neither the one Livenest set nor the earlier one${detail(f.detail)}.${isNow} Check it by hand.`;
    case "notTouched":
      return ja ? `${not}管理者の権限で変える部分は、この項目に手をつけずに終わった。` : `${not} The part with administrator rights finished without touching this one.`;
    case "recordUnusable":
      return ja ? `${not}記録が使えない${detail(f.detail)}。` : `${not} The record cannot be used${detail(f.detail)}.`;
    case "deviceMissing":
      return ja ? `${not}機材がつながっていない。` : `${not} The device is not connected.`;
    case "noDefinition":
      return ja ? `${not}このバージョンの Livenest が知らない項目。` : `${not} This version of Livenest does not know this setting.`;
    case "conflictMoved":
      return ja ? `${not}確かめたあとに、値がまた変わった。` : `${not} The value changed again after you checked it.`;
    case "otherPlan":
      return `${not}${ja ? "" : " "}${otherPlanText(f.recorded, f.now, lang, false)}`;
  }
}

/**
 * 変えたときの電源プランが、いまは有効でないとき（設計書 6.4）。Livenest はプランを切り替えない。
 * `withSkip` は戻す前の確かめの画面用：戻さないことと、その理由も書く（結果の画面では「戻していない」が先に付く）。
 */
export function otherPlanText(recorded: string, now: string | null, lang: Lang, withSkip: boolean): string {
  if (lang === "ja") {
    const nowPart = now ? `（いまは「${now}」）` : "";
    const skip = withSkip ? "別のプランに書かないように、この項目は戻さない。" : "";
    return `変えたときの電源プラン「${recorded}」が、いまは有効ではない${nowPart}。${skip}「${recorded}」に切り替えてから戻してください。`;
  }
  const nowPart = now ? ` (now: "${now}")` : "";
  const skip = withSkip ? " Livenest does not put this one back, so that it does not write into another plan." : "";
  return `The power plan that was changed, "${recorded}", is not active now${nowPart}.${skip} Switch to "${recorded}" first, then put it back.`;
}

/** 結果の行の補足。済んだ行は何も書かない。 */
export function fateText(fate: Fate, action: Action, now: Text | null, lang: Lang): string | null {
  const ja = lang === "ja";
  switch (fate.kind) {
    case "done":
      return null;
    case "alreadyThere":
      return action === "change"
        ? ja
          ? "もともと配信向けの値だったので、書いていない。"
          : "It already had this value, so Livenest did not write it."
        : ja
          ? "もともと変える前の値だったので、書いていない。"
          : "It already had the value from before the change, so Livenest did not write it.";
    case "skipped":
      if (fate.why === "nothingChanged")
        return ja ? "このときは変えていないので、戻すものがない。" : "Livenest did not change this one then, so there is nothing to put back.";
      if (fate.why === "alreadyReverted") return ja ? "前に戻してある。" : "This one was put back before.";
      if (fate.why === "notChosen") return ja ? "戻す項目に選ばなかったので、そのままにした。" : "Left as it is, because it was not chosen to be put back.";
      return ja ? "Livenest が変えたあとに値が変わっていたので、そのままにした。" : "Left as it is, because it was changed after Livenest changed it.";
    case "failed":
      return failureText(fate.failure, action, now, lang);
    case "unknown":
      return ja ? `変わったかどうか分からない（${fate.detail}）。` : `Livenest cannot tell whether this one changed (${fate.detail}).`;
  }
}

/** 止まったときの補足（見本 N8）。 */
export function stoppedText(f: Failure, action: Action, count: number, lang: Lang): string {
  const ja = lang === "ja";
  const change = action === "change";
  const asWere = ja
    ? `${count} つの設定は前のまま。`
    : ` The ${count} ${s(count, "setting is", "settings are")} as ${s(count, "it was", "they were")}.`;
  const stoppedJa = change ? "Livenest は何も変えずに止めた。" : "Livenest は何も戻さずに止めた。";
  const stoppedEn = change ? "Livenest stopped before changing anything." : "Livenest stopped before putting anything back.";
  switch (f.kind) {
    case "permissionNotGiven":
      return ja
        ? `Windows が管理者の権限を与えなかったので、${stoppedJa}${asWere}`
        : `Windows did not give administrator permission, so ${stoppedEn}${asWere}`;
    case "helperNotStarted":
      return ja
        ? `管理者の権限で変える部分を起動できなかった（エラー ${f.code}）ので、${stoppedJa}${asWere}`
        : `Livenest could not start the part with administrator rights (error ${f.code}), so ${stoppedEn}${asWere}`;
    case "helperRefused":
      return ja
        ? `管理者の権限で変える部分が計画を受け付けなかった（コード ${f.code}）ので、${stoppedJa}${asWere}`
        : `The part with administrator rights did not accept the plan (code ${f.code}), so ${stoppedEn}${asWere}`;
    default:
      return ja ? `${stoppedJa}${asWere}` : `${stoppedEn}${asWere}`;
  }
}

export const flowWords = {
  en: {
    choose: "Choose what to change",
    changeThese: (n: number) => (n === 1 ? "Change this one" : `Change these ${n}`),
    record: "What Livenest changed",
    listNote: "Every change is written down first, so you can put it back.",
    report: "Write a report",
    reportSaved: (path: string) => `Report written: ${path}`,
    reportFailed: (detail: string) => `The report could not be written (${detail}).`,
    back: "Back",
    backToList: "Back to the list",
    openRecord: "Open the record",
    confirmHead: (n: number) => (n === 1 ? "Change this setting?" : `Change these ${n} settings?`),
    nothingToChange: "There is nothing to change",
    nothingToChangeSub: "The values may have changed since the list was shown.",
    confirmSub: (admin: number, total: number) =>
      "Livenest writes down each value before changing it, so you can put it back." +
      (admin === 0
        ? ""
        : admin === total && total === 1
          ? " Windows asks for administrator permission next."
          : ` For ${admin} of them, Windows asks for administrator permission next.`),
    adminLine: "Windows asks for administrator permission for this one.",
    refusedLine: (why: string) => `${why}.`,
    changing: "Changing…",
    puttingBack: "Putting back…",
    allSet: (n: number) => (n === 1 ? "It is now set for streaming" : `All ${n} are now set for streaming`),
    someChanged: (ok: number, total: number, failed: number, unknown: number) =>
      [`${ok} of ${total} changed`, failed ? `${failed} could not be changed` : "", unknown ? `${unknown} could not be confirmed` : ""]
        .filter(Boolean)
        .join(". "),
    nothingChanged: "Nothing was changed",
    finished: (at: string, wrote: boolean) =>
      `Finished at ${at} today.${wrote ? " Each change is in the record, with the value from before it." : ""}`,
    finishedBack: (at: string, wrote: boolean) =>
      `Finished at ${at} today.${wrote ? " Each setting put back is in the record, with the value from before it was put back." : ""}`,
    allBack: (n: number) => (n === 1 ? "It is back to the value from before" : `All ${n} are back to the values from before`),
    someBack: (ok: number, total: number, failed: number, unknown: number) =>
      [`${ok} of ${total} put back`, failed ? `${failed} could not be put back` : "", unknown ? `${unknown} could not be confirmed` : ""]
        .filter(Boolean)
        .join(". "),
    nothingBack: "Nothing was put back",
    leftAsIs: (n: number) => ` ${n} ${s(n, "was", "were")} left as ${s(n, "it was", "they were")}.`,
    recordHead: "What Livenest changed on this PC",
    recordSub: "Newest first. Putting a change back restores the value written down before it.",
    recordEmpty: "Livenest has not changed anything on this PC yet",
    recordProblem: (machine: boolean, detail: string) =>
      `${machine ? "The record of settings for the whole PC" : "Your record of settings"} cannot be read (${detail}). Livenest does not put anything back from it.`,
    changedN: (n: number) => `Changed ${n} ${s(n, "setting", "settings")}`,
    putBackN: (n: number) => `Put back ${n} ${s(n, "setting", "settings")}`,
    triedN: (n: number) => `Tried ${n} ${s(n, "setting", "settings")}`,
    putTheseBack: "Put these back",
    result: {
      notChanged: "Not changed",
      rolledBack: "Put back to the earlier value",
      leftDifferent: "Neither value",
      none: "No result written",
    },
    putBackHead: (n: number) => (n === 1 ? "Put this setting back?" : `Put these ${n} settings back?`),
    conflictHead: (c: number, total: number) => `${c} of ${total} ${s(c, "was", "were")} changed after Livenest changed ${s(c, "it", "them")}`,
    putBackSub: (at: string) => `Putting back the changes from ${at.charAt(0).toLowerCase()}${at.slice(1)}.`,
    putBackPick: " To leave one as it is, turn its switch off.",
    putBackNote: "Each value is written down before it is put back.",
    putBackN2: (n: number) => (n === 1 ? "Put back this one" : `Put back ${n}`),
    nothingToPutBack: "There is nothing to put back",
    alsoPutBack: "Put this one back too",
    putThisBack: "Put back",
    conflictNote: "Someone changed this after Livenest did. Livenest does not overwrite it unless you turn this on.",
    changedTo: "Livenest changed it to",
    nowIs: "Now",
    writtenBefore: "Written down before the change",
    state: {
      alreadyBack: "It already has the value from before the change.",
      alreadyReverted: "This one was put back before.",
      nothingChanged: "Livenest did not change this one then, so there is nothing to put back.",
      cannotRead: "Livenest cannot read the value now, so it does not put this one back.",
      deviceMissing: "The device is not connected, so Livenest does not put this one back.",
      noDefinition: "This version of Livenest does not know this setting, so it does not put it back.",
    },
    failedHead: "Livenest could not do this",
  },
  ja: {
    choose: "変える項目を選ぶ",
    changeThese: (n: number) => `この ${n} つを変える`,
    record: "変えた記録",
    listNote: "変える前の値を記録に書くので、元に戻せます。",
    report: "報告を書き出す",
    reportSaved: (path: string) => `報告を書き出しました：${path}`,
    reportFailed: (detail: string) => `報告を書き出せませんでした（${detail}）。`,
    back: "戻る",
    backToList: "一覧に戻る",
    openRecord: "記録を見る",
    confirmHead: (n: number) => `この ${n} つを変えますか`,
    nothingToChange: "変える項目がない",
    nothingToChangeSub: "一覧を出したあとに、値が変わったのかもしれません。",
    confirmSub: (admin: number, _total: number) =>
      "変える前の値を記録に書いてから変えるので、元に戻せます。" +
      (admin === 0 ? "" : `${admin} つは、次に Windows が管理者の権限を確かめます。`),
    adminLine: "この項目は、Windows が管理者の権限を確かめる。",
    refusedLine: (why: string) => `${why}。`,
    changing: "変えています…",
    puttingBack: "戻しています…",
    allSet: (n: number) => (n === 1 ? "配信向けになった" : `${n} つすべてが配信向けになった`),
    someChanged: (ok: number, total: number, failed: number, unknown: number) =>
      [`${total} つのうち ${ok} つを変えた`, failed ? `${failed} つは変えられなかった` : "", unknown ? `${unknown} つは変わったか分からない` : ""]
        .filter(Boolean)
        .join("。"),
    nothingChanged: "何も変えていない",
    finished: (at: string, wrote: boolean) =>
      `今日 ${at} に終えた。${wrote ? "変えた項目は、変える前の値と一緒に記録にある。" : ""}`,
    finishedBack: (at: string, wrote: boolean) =>
      `今日 ${at} に終えた。${wrote ? "戻した項目は、戻す前の値と一緒に記録にある。" : ""}`,
    allBack: (n: number) => (n === 1 ? "変える前の値に戻した" : `${n} つすべてを、変える前の値に戻した`),
    someBack: (ok: number, total: number, failed: number, unknown: number) =>
      [`${total} つのうち ${ok} つを戻した`, failed ? `${failed} つは戻せなかった` : "", unknown ? `${unknown} つは戻ったか分からない` : ""]
        .filter(Boolean)
        .join("。"),
    nothingBack: "何も戻していない",
    leftAsIs: (n: number) => `${n} つはそのままにした。`,
    recordHead: "Livenest がこのPCで変えたこと",
    recordSub: "新しい順。元に戻すと、変える前に記録した値に戻ります。",
    recordEmpty: "Livenest はこのPCをまだ何も変えていない",
    recordProblem: (machine: boolean, detail: string) =>
      `${machine ? "PC全体の設定の記録" : "利用者ごとの設定の記録"}を読めない（${detail}）。この記録からは何も戻しません。`,
    changedN: (n: number) => `${n} つを変えた`,
    putBackN: (n: number) => `${n} つを元に戻した`,
    triedN: (n: number) => `${n} つを変えようとした`,
    putTheseBack: "これらを元に戻す",
    result: {
      notChanged: "変わらなかった",
      rolledBack: "前の値に戻した",
      leftDifferent: "どちらの値でもない",
      none: "結果が書かれていない",
    },
    putBackHead: (n: number) => `この ${n} つを元に戻しますか`,
    conflictHead: (c: number, total: number) => `${total} つのうち ${c} つは、Livenest が変えたあとに値が変わっている`,
    putBackSub: (at: string) => `${at} に変えたものを元に戻します。`,
    putBackPick: "そのままにしたい項目はスイッチを切ってください。",
    putBackNote: "戻す前の値も記録に書きます。",
    putBackN2: (n: number) => `${n} つを元に戻す`,
    nothingToPutBack: "戻す項目がない",
    alsoPutBack: "これも戻す",
    putThisBack: "戻す",
    conflictNote: "Livenest が変えたあとに、誰かがこの値を変えた。「これも戻す」を入れない限り、Livenest は上書きしない。",
    changedTo: "Livenest が変えた値",
    nowIs: "いまの値",
    writtenBefore: "変える前に記録した値",
    state: {
      alreadyBack: "もう変える前の値になっている。",
      alreadyReverted: "前に戻してある。",
      nothingChanged: "このときは変えていないので、戻すものがない。",
      cannotRead: "いまの値を読めないので、この項目は戻さない。",
      deviceMissing: "機材がつながっていないので、この項目は戻さない。",
      noDefinition: "このバージョンの Livenest が知らない項目なので、戻さない。",
    },
    failedHead: "この操作をできなかった",
  },
};
