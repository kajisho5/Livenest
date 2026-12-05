// 項目の1行。中核が決めた状態を描くだけで、ここでは判断しない。
import { useState } from "react";
import { Button, Switch } from "./Frame";
import { Mark, markOf } from "./Mark";
import { openSource, type Device, type Row, type State, type Text, type Use } from "./look";
import { when } from "./flowWords";
import { reasonText, t, words, type Lang } from "./words";

/** 薄く出す行：当てはまらない項目と、用途に入らない項目。用途を選んでいないときは、手で行う項目も薄く出す。 */
export function isDim(row: Row, use: Use | null): boolean {
  if (row.state === "notApplicable") return true;
  if (use) return !row.uses.includes(use);
  return row.state === "byHand";
}

/** 2つの行の印をつなぐ線を灰色にするか：値を読む項目の間は白い実線。手で行う項目と薄い行に出入りするところは灰色。 */
export function faintBetween(a: Row, b: Row, use: Use | null): boolean {
  return isDim(a, use) || isDim(b, use) || a.state === "byHand";
}

function Pill({ text, want = false }: { text: string; want?: boolean }) {
  return <span className={want ? "pill pill-want" : "pill"} title={text}>
      {text}
    </span>;
}

/** いまの値（変えたほうがよいときは、配信向けの値まで）。 */
function Values({ state, value, want, lang }: { state: State; value: Text | null; want: Text | null; lang: Lang }) {
  if (!value) return null;
  return (
    <>
      <Pill text={t(value, lang)} />
      {state === "shouldChange" && want && (
        <>
          <span className="arrow" aria-hidden="true">
            →
          </span>
          <Pill text={t(want, lang)} want />
        </>
      )}
    </>
  );
}

function Right({ row, lang, inUse }: { row: Row; lang: Lang; inUse: boolean | null }) {
  const w = words[lang];
  if (inUse === false) return <span className="note">{w.notInUse}</span>;
  if (row.state === "byHand") return <span className={inUse ? "note text-ink" : "note"}>{w.byHand}</span>;
  if (row.state === "notApplicable") return <span className="note">{w.notApplicable}</span>;
  if (row.state === "unknown" && row.reason) {
    const text = reasonText(row.reason, lang);
    return (
      <span className="note truncate max-w-[420px]" title={text}>
        {text}
      </span>
    );
  }
  if (row.devices.length > 0) return null;
  return (
    <>
      {row.managed && <span className="note">{w.managed}</span>}
      <Values state={row.state} value={row.value} want={row.want} lang={lang} />
    </>
  );
}

function DeviceLine({ device, lang }: { device: Device; lang: Lang }) {
  const w = words[lang];
  let right;
  if (device.state === "unknown" && device.reason) {
    const text = reasonText(device.reason, lang);
    right = (
      <span className="note truncate max-w-[420px]" title={text}>
        {text}
      </span>
    );
  } else if (device.state === "notApplicable") {
    right = <span className="note">{w.notApplicable}</span>;
  } else {
    right = <Values state={device.state} value={device.value} want={device.want} lang={lang} />;
  }
  return (
    <li className="flex h-[34px] items-center gap-6">
      <span className="min-w-0 truncate text-[14px] text-mute" title={device.label}>
        {device.label}
      </span>
      <span className="ml-auto flex shrink-0 items-center gap-2.5 whitespace-nowrap">{right}</span>
    </li>
  );
}

export function ItemRow({
  row,
  up,
  down,
  use,
  lang,
  select,
  readAgain,
}: {
  row: Row;
  /** 前の行の印からこの行の印までの線（`null` は線なし）。`true` なら灰色 */
  up: boolean | null;
  /** この行の印から次の行の印までの線 */
  down: boolean | null;
  /** 選んでいる用途。選んでいなければ `null` */
  use: Use | null;
  lang: Lang;
  /** 選んで変えられる行だけに渡す。スイッチは最初は切ってある（選ばれた項目だけを変える） */
  select?: { on: boolean; label: string; onChange: (on: boolean) => void };
  /** 手で行ったあとに読み直す（値を読める手で行う項目だけ） */
  readAgain?: { busy: boolean; onClick: () => void };
}) {
  const [open, setOpen] = useState(false);
  const [sourceError, setSourceError] = useState<string | null>(null);
  const w = words[lang];
  const dim = isDim(row, use);
  const inUse = use ? row.uses.includes(use) : null;
  /** 一覧では切れて見える、読めなかった理由。開いたときに全文を出す */
  const reasons = [
    ...(row.state === "unknown" && row.reason ? [reasonText(row.reason, lang)] : []),
    ...(inUse !== false
      ? row.devices.flatMap((d) => (d.state === "unknown" && d.reason ? [`${d.label}: ${reasonText(d.reason, lang)}`] : []))
      : []),
  ];
  return (
    <li className="relative pl-10">
      {up !== null && <span className={up ? "joint joint-faint top-0 h-[15.5px]" : "joint top-0 h-[15.5px]"} />}
      {down !== null && <span className={down ? "joint joint-faint top-[41.5px] bottom-0" : "joint top-[41.5px] bottom-0"} />}
      <span className="absolute left-0 top-[15.5px]">
        <Mark kind={inUse === false ? "wait" : markOf(row.state)} />
      </span>
      <div className="flex items-start">
        <button
          type="button"
          className="row-button"
          aria-expanded={open}
          title={open ? w.close : w.open}
          onClick={() => setOpen(!open)}
        >
          <span className={dim ? "row-title text-mute" : "row-title"}>
            {t(row.title, lang)}
            <span className="chevron" aria-hidden="true">
              {open ? "⌄" : "›"}
            </span>
          </span>
          <span className="row-right">
            <Right row={row} lang={lang} inUse={inUse} />
          </span>
        </button>
        {select && (
          <span className="shrink-0 pt-[15.5px] pl-5">
            <Switch on={select.on} label={select.label} onChange={select.onChange} />
          </span>
        )}
      </div>
      {row.drift && inUse !== false && (
        <p className="-mt-2 max-w-[760px] pb-2.5 text-[13.5px] leading-[1.5] text-amber">
          {w.wentBack(when(row.drift.time, lang), t(row.drift.after, lang))}
        </p>
      )}
      {row.devices.length > 0 && inUse !== false && (
        <ul className="-mt-2.5 pb-2">
          {row.devices.map((d) => (
            <DeviceLine key={d.key} device={d} lang={lang} />
          ))}
        </ul>
      )}
      {open && (
        <div className="-mt-2 pb-3.5 text-[14px]">
          {row.steps && (
            <>
              <h2 className={`mb-1.5 text-[13px] font-semibold ${row.devices.length > 0 && inUse !== false ? "mt-4" : ""}`}>{w.steps}</h2>
              <p className="mb-2 max-w-[760px] leading-[1.6]">{t(row.steps, lang)}</p>
              <p className="mb-3.5 max-w-[760px] text-[13.5px] leading-[1.55] text-mute">
                {row.canCheck ? w.canRead : w.cannotRead}
              </p>
              {readAgain && (
                <div className="mt-0.5 mb-3.5">
                  <Button disabled={readAgain.busy} onClick={readAgain.onClick}>
                    {readAgain.busy ? w.readingAgain : w.readAgain}
                  </Button>
                </div>
              )}
            </>
          )}
          {reasons.map((r) => (
            <p key={r} className="mb-2.5 max-w-[760px] leading-[1.6]">
              {r}
            </p>
          ))}
          <p className="mb-2.5 max-w-[760px] leading-[1.6] text-mute">{t(row.why, lang)}</p>
          <ul>
            {row.sources.map((s) => (
              <li key={s.url} className="mb-2">
                <div className="flex items-baseline gap-3.5 leading-[1.6]">
                  <button
                    type="button"
                    className="source-link"
                    onClick={() => {
                      setSourceError(null);
                      openSource(s.url).catch((e: unknown) => setSourceError(w.sourceFailed(String(e))));
                    }}
                  >
                    {s.url}
                  </button>
                  <span className="whitespace-nowrap text-[13px] text-mute">
                    {w.checked} {s.checked}
                  </span>
                </div>
                <p className="max-w-[820px] text-[13px] leading-[1.55] text-mute">{t(s.says, lang)}</p>
              </li>
            ))}
          </ul>
          {sourceError && (
            <p className="text-[13px] text-amber" role="status">
              {sourceError}
            </p>
          )}
        </div>
      )}
    </li>
  );
}
