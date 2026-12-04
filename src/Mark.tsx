// 状態の印（DESIGN.md 6 章）。直径 26px の丸。形で状態を伝え、色は「見てほしい」にだけ使う。
import type { State } from "./look";

export function Mark({ state }: { state: State }) {
  if (state === "set") {
    return (
      <svg className="mark" viewBox="0 0 26 26" aria-hidden="true">
        <circle cx="13" cy="13" r="11.75" fill="none" stroke="var(--color-ink)" strokeWidth="2" />
        <path d="M8.2 13.4l3.2 3.3 6.4-7" fill="none" stroke="var(--color-ink)" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" />
      </svg>
    );
  }
  if (state === "shouldChange") {
    return (
      <svg className="mark" viewBox="0 0 26 26" aria-hidden="true">
        <circle cx="13" cy="13" r="13" fill="var(--color-amber)" />
        <path d="M13 7.2v7.6" stroke="var(--color-on-amber)" strokeWidth="2.6" strokeLinecap="round" />
        <circle cx="13" cy="18.8" r="1.6" fill="var(--color-on-amber)" />
      </svg>
    );
  }
  // 分からない・当てはまらない・手で行う：破線の輪（「設定済み」の印では出さない）
  return (
    <svg className="mark" viewBox="0 0 26 26" aria-hidden="true">
      <circle cx="13" cy="13" r="12" fill="none" stroke="var(--color-faint)" strokeWidth="2" strokeDasharray="3.2 3.2" />
    </svg>
  );
}
