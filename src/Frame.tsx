// 画面の枠と、変える・戻す画面で使う部品（見本 N3・N6〜N9）。描くだけで、ここでは判断しない。
import type { ReactNode } from "react";
import symbol from "../assets/logo/symbol-white.svg";
import { Mark, type MarkKind } from "./Mark";

/** 上の帯・1文・補足・中身・下の帯。 */
export function Frame({
  pc,
  corner,
  headline,
  sub,
  footNote,
  buttons,
  children,
}: {
  pc: string | null;
  /** 上の帯の右端（OS の名前か、戻るボタン） */
  corner: ReactNode;
  headline: string;
  sub?: ReactNode;
  footNote?: string;
  buttons?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <main className="flex h-full flex-col bg-panel px-7">
      <header className="mt-6 flex h-7 shrink-0 items-center">
        <img src={symbol} alt="" className="mr-3.5 size-6" />
        <span className="mr-3 text-[15px] font-semibold">Livenest</span>
        {pc && <span className="text-[15px] text-mute">{pc}</span>}
        <span className="ml-auto flex items-center">{corner}</span>
      </header>
      <section className="mt-9 shrink-0">
        <h1 className="text-[27px] leading-[35px] font-semibold tracking-[-0.2px]">{headline}</h1>
        {sub && <div className="mt-2 text-[14px] leading-[1.5] text-mute">{sub}</div>}
      </section>
      <div className="relative mt-[30px] min-h-0 flex-1">
        <div className="list-scroll h-full overflow-y-auto pb-10">{children}</div>
        <div className="list-fade" aria-hidden="true" />
      </div>
      <footer className="flex h-[92px] shrink-0 items-center gap-3">
        <span className="mr-auto text-[13px] text-mute">{footNote}</span>
        {buttons}
      </footer>
    </main>
  );
}

export function Button({
  main = false,
  disabled = false,
  label,
  onClick,
  children,
}: {
  main?: boolean;
  disabled?: boolean;
  /** 同じ文字のボタンが並ぶときに、読み上げで見分けるための名前 */
  label?: string;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button type="button" className={main ? "btn btn-main" : "btn"} disabled={disabled} aria-label={label} onClick={onClick}>
      {children}
    </button>
  );
}

export function Switch({ on, label, onChange }: { on: boolean; label: string; onChange: (on: boolean) => void }) {
  return (
    <button type="button" role="switch" aria-checked={on} aria-label={label} className="switch" onClick={() => onChange(!on)} />
  );
}

export function Pill({ text, want = false }: { text: string; want?: boolean }) {
  return <span className={want ? "pill pill-want" : "pill"} title={text}>
      {text}
    </span>;
}

export function Arrow() {
  return (
    <span className="arrow" aria-hidden="true">
      →
    </span>
  );
}

/** 印をつなぐ線の種類：白い実線（済んだ）、灰色の点線（まだ・見てほしい）、赤い破線（止まった） */
export type LineKind = "ink" | "dotted" | "red";

export function lineOf(kind: MarkKind): LineKind {
  if (kind === "ok") return "ink";
  if (kind === "stop") return "red";
  return "dotted";
}

/** 印のついた1行。`line` は、この行の印から次の行の印までの線。 */
export function Step({
  mark,
  line,
  title,
  right,
  children,
}: {
  mark: MarkKind;
  line: LineKind | null;
  title: string;
  right?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <li className="relative pb-[18px] pl-10">
      {line && <span className={`step-line step-line-${line}`} aria-hidden="true" />}
      <span className="absolute top-1 left-0">
        <Mark kind={mark} />
      </span>
      <div className="flex min-h-[34px] items-center">
        <span className="mr-6 min-w-0 flex-1 text-[17px] leading-[26px] font-semibold">{title}</span>
        {right && <span className="flex shrink-0 items-center gap-2.5 whitespace-nowrap">{right}</span>}
      </div>
      {children}
    </li>
  );
}

export function Detail({ ink = false, children }: { ink?: boolean; children: ReactNode }) {
  return <p className={`mt-1 max-w-[700px] text-[13.5px] leading-[1.55] ${ink ? "text-ink" : "text-mute"}`}>{children}</p>;
}

/** 印の行を並べる。線は、各行の印の種類から決める。 */
export function Steps<T>({ items, mark, render }: { items: T[]; mark: (x: T) => MarkKind; render: (x: T, line: LineKind | null) => ReactNode }) {
  return <ul>{items.map((x, i) => render(x, i < items.length - 1 ? lineOf(mark(x)) : null))}</ul>;
}
