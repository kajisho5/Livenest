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
  devices: Device[];
  sources: Source[];
};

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
};

/** いまの PC を見る。読むだけで、何も変えない。 */
export function look(): Promise<Look> {
  return invoke<Look>("look");
}

/** 根拠の URL を OS のブラウザで開く。定義にある URL だけが開く（アプリの側で確かめる）。 */
export function openSource(url: string): Promise<void> {
  return invoke<void>("open_source", { url });
}
