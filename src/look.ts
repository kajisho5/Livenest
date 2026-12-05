// 中核が決めた「見る」の結果の形（src-tauri/src/look.rs の Look と同じ）。画面はこれを描くだけで、状態を判断しない。
import { invoke } from "@tauri-apps/api/core";

export type Text = { en: string; ja: string };

export type State = "set" | "shouldChange" | "unknown" | "notApplicable" | "byHand";

export type Reason =
  | { kind: "needsAdmin" }
  | { kind: "noValue" }
  | { kind: "outOfRange" }
  | { kind: "error"; detail: string };

export type Source = { url: string; checked: string; says: Text };

export type Device = {
  key: string;
  label: string;
  state: State;
  reason: Reason | null;
  value: Text | null;
  want: Text | null;
};

export type Row = {
  id: string;
  title: Text;
  why: Text;
  state: State;
  reason: Reason | null;
  value: Text | null;
  want: Text | null;
  managed: boolean;
  /** 選んで変えられるか（中核の計画に入るか） */
  canChange: boolean;
  devices: Device[];
  sources: Source[];
  /** 手で行う項目の手順 */
  steps: Text | null;
  /** Livenest が値を読む項目か（手順だけの項目は読まない） */
  canCheck: boolean;
  /** この項目が入る用途の組 */
  uses: Use[];
  /** その組を選んだとき、最初からスイッチを入れる組（中核が決める） */
  picks: Use[];
  /** Livenest が変えたあとで、配信向けでなくなった（設計書 6.1）。変えた日時と、変えた値 */
  drift: { time: string; after: Text } | null;
};

/** 用途の組（設計書 5.4）：配信機・映像送出機・音響送出機 */
export type Use = "streamer" | "videoPlayout" | "audioPlayout";

export type Summary = {
  total: number;
  shouldChange: number;
  unknown: number;
  byHand: number;
  notApplicable: number;
};

export type Look = {
  pc: string | null;
  os: string | null;
  summary: Summary;
  rows: Row[];
  problem: string | null;
  /** この OS で、Livenest が設定を変えられるか（いまは Windows だけ） */
  changes: boolean;
};

/** いまの PC を見る。読むだけで、何も変えない。 */
export function look(): Promise<Look> {
  return invoke<Look>("look");
}

/** 根拠の URL を OS のブラウザで開く。定義にある URL だけが開く（アプリの側で確かめる）。 */
export function openSource(url: string): Promise<void> {
  return invoke<void>("open_source", { url });
}

/** 報告を書き出す（設計書 6.6）。OS の保存の画面で利用者が場所と名前を決める。やめたら null、書いたら書いた場所。
 * `offsetMinutes` は、この PC の時刻と協定世界時の差（東へ進むほど正）。外へは送らない。 */
export function exportReport(lang: "en" | "ja", offsetMinutes: number): Promise<string | null> {
  return invoke<string | null>("export_report", { lang, offsetMinutes });
}

// ---- 変える・記録・元に戻す（src-tauri/src/change.rs と同じ形。イシュー #11） ----

export type Restart = "none" | "signOut" | "restart";

export type ConfirmRow = {
  id: string;
  title: Text;
  now: Text;
  after: Text;
  risk: Text;
  restart: Restart;
  needsAdmin: boolean;
  seen: unknown;
};

export type ConfirmView = {
  rows: ConfirmRow[];
  refused: { id: string; title: Text; why: string }[];
  restart: Restart;
};

export type Failure =
  | { kind: "permissionNotGiven"; code: number }
  | { kind: "helperNotStarted"; code: number }
  | { kind: "helperRefused"; code: number }
  | { kind: "stopped" }
  | { kind: "notPlanned"; why: string }
  | { kind: "movedSinceShown"; now: Text }
  | { kind: "cannotRead"; detail: string }
  | { kind: "notRecorded"; detail: string }
  | { kind: "notChanged"; detail: string | null }
  | { kind: "rolledBack"; detail: string | null }
  | { kind: "leftDifferent"; detail: string | null }
  | { kind: "notTouched" }
  | { kind: "recordUnusable"; detail: string }
  | { kind: "deviceMissing" }
  | { kind: "noDefinition" }
  | { kind: "conflictMoved" }
  | { kind: "otherPlan"; recorded: string; now: string | null };

export type Fate =
  | { kind: "done" }
  | { kind: "alreadyThere" }
  | { kind: "skipped"; why: "nothingChanged" | "alreadyReverted" | "conflictKept" | "notChosen" }
  | { kind: "failed"; failure: Failure }
  | { kind: "unknown"; detail: string };

export type ResultRow = { id: string; title: Text; fate: Fate; before: Text | null; now: Text | null };

export type ResultView = {
  action: "change" | "putBack";
  rows: ResultRow[];
  stopped: Failure | null;
  restart: Restart;
};

export type Place = "machine" | "user";

export type SessionItem = {
  id: string;
  title: Text;
  before: Text;
  after: Text;
  result: "changed" | "notChanged" | "rolledBack" | "leftDifferent" | null;
};

export type SessionRow = {
  place: Place;
  id: string;
  time: string;
  action: "change" | "revert";
  canPutBack: boolean;
  items: SessionItem[];
};

export type RecordView = { problems: { place: Place; detail: string }[]; sessions: SessionRow[] };

export type PutBackState =
  | "ready"
  | "conflict"
  | "alreadyBack"
  | "alreadyReverted"
  | "nothingChanged"
  | "cannotRead"
  | "deviceMissing"
  | "noDefinition"
  | "otherPlan";

export type PutBackRow = {
  id: string;
  title: Text;
  state: PutBackState;
  after: Text;
  before: Text;
  now: Text | null;
  seen: unknown;
  /** "otherPlan" のときだけ：変えたときの電源プランと、いま有効なプラン */
  plan: { recorded: string; now: string | null } | null;
};

export type PutBackView = { place: Place; session: string; time: string; rows: PutBackRow[] };

/** 変える前の確かめ。読むだけで、何も変えない。 */
export function prepareChange(ids: string[]): Promise<ConfirmView> {
  return invoke<ConfirmView>("prepare_change", { ids });
}

/** 利用者が確かめた項目を変える。`seen` は確かめの画面で見せた値。 */
export function change(items: { item: string; seen: unknown }[]): Promise<ResultView> {
  return invoke<ResultView>("change", { items });
}

/** 変えた記録。読むだけ。 */
export function record(): Promise<RecordView> {
  return invoke<RecordView>("record");
}

/** 元に戻す前の確かめ。読むだけで、何も変えない。 */
export function preparePutBack(place: Place, session: string): Promise<PutBackView> {
  return invoke<PutBackView>("prepare_put_back", { place, session });
}

/**
 * 記録の1回分のうち、選んだ項目を元に戻す。`picked` は戻せる項目のうち選んだもの。
 * `confirmed` は、食い違いを確かめて「これも戻す」とした項目と、そのとき見た値。
 */
export function putBack(
  place: Place,
  session: string,
  picked: string[],
  confirmed: { item: string; seen: unknown }[],
): Promise<ResultView> {
  return invoke<ResultView>("put_back", { place, session, picked, confirmed });
}
