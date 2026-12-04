// 項目の1行。中核が決めた状態を描くだけで、ここでは判断しない。
import { useState } from "react";
import { Switch } from "./Frame";
import { Mark, markOf } from "./Mark";
import { openSource, type Device, type Row, type State, type Text } from "./look";
import { reasonText, t, words, type Lang } from "./words";

const isDim = (s: State) => s === "notApplicable" || s === "byHand";

function Pill({ text, want = false }: { text: string; want?: boolean }) {
  return <span className={want ? "pill pill-want" : "pill"}>{text}</span>;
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

function Right({ row, lang }: { row: Row; lang: Lang }) {
  const w = words[lang];
  if (row.state === "byHand") return <span className="note">{w.byHand}</span>;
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
  next,
  first,
  lang,
  select,
}: {
  row: Row;
  next: Row | null;
  first: boolean;
  lang: Lang;
  /** 選んで変えられる行だけに渡す。スイッチは最初は切ってある（選ばれた項目だけを変える） */
  select?: { on: boolean; label: string; onChange: (on: boolean) => void };
}) {
  const [open, setOpen] = useState(false);
  const w = words[lang];
  const dim = isDim(row.state);
  return (
    <li className="relative pl-10">
      {/* 印をつなぐ線：値を読む項目の間は白い実線、手で行う・当てはまらない項目に入るところから灰色 */}
      {!first && <span className={dim ? "joint joint-faint top-0 h-[15.5px]" : "joint top-0 h-[15.5px]"} />}
      {next && <span className={isDim(next.state) ? "joint joint-faint top-[41.5px] bottom-0" : "joint top-[41.5px] bottom-0"} />}
      <span className="absolute left-0 top-[15.5px]">
        <Mark kind={markOf(row.state)} />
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
            <Right row={row} lang={lang} />
          </span>
        </button>
        {select && (
          <span className="shrink-0 pt-[15.5px] pl-5">
            <Switch on={select.on} label={select.label} onChange={select.onChange} />
          </span>
        )}
      </div>
      {row.devices.length > 0 && (
        <ul className="-mt-2.5 pb-2">
          {row.devices.map((d) => (
            <DeviceLine key={d.key} device={d} lang={lang} />
          ))}
        </ul>
      )}
      {open && (
        <div className="-mt-2 pb-3.5 text-[14px]">
          <p className="mb-2.5 max-w-[760px] leading-[1.6] text-mute">{t(row.why, lang)}</p>
          <ul>
            {row.sources.map((s) => (
              <li key={s.url} className="mb-2">
                <div className="flex items-baseline gap-3.5 leading-[1.6]">
                  <button type="button" className="source-link" onClick={() => void openSource(s.url)}>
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
        </div>
      )}
    </li>
  );
}
