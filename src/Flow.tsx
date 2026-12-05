// 変える前の確かめ・結果・記録・元に戻す前の確かめ（見本 N3・N6〜N9）。中核が決めたことを描くだけ。
import { useState } from "react";
import { Arrow, Button, Detail, Frame, Pill, Step, Steps, Switch } from "./Frame";
import { fateText, flowWords, otherPlanText, refusalText, restartNote, stoppedText, when } from "./flowWords";
import type { MarkKind } from "./Mark";
import type { ConfirmView, Fate, PutBackRow, PutBackView, RecordView, ResultView, SessionRow } from "./look";
import { t, type Lang } from "./words";

type Head = { pc: string | null; os: string | null; lang: Lang };

const OsName = ({ os }: { os: string | null }) => (os ? <span className="text-[14px] text-mute">{os}</span> : null);

/** 変える前の確かめ（見本 N6）。 */
export function Confirm({
  head,
  view,
  busy,
  onBack,
  onChange,
}: {
  head: Head;
  view: ConfirmView;
  busy: boolean;
  onBack: () => void;
  onChange: () => void;
}) {
  const { lang } = head;
  const w = flowWords[lang];
  const n = view.rows.length;
  const admin = view.rows.filter((r) => r.needsAdmin).length;
  type Line = { kind: "change"; row: ConfirmView["rows"][number] } | { kind: "refused"; row: ConfirmView["refused"][number] };
  const lines: Line[] = [
    ...view.rows.map((row) => ({ kind: "change" as const, row })),
    ...view.refused.map((row) => ({ kind: "refused" as const, row })),
  ];
  return (
    <Frame
      pc={head.pc}
      corner={<OsName os={head.os} />}
      headline={n === 0 ? w.nothingToChange : w.confirmHead(n)}
      sub={n === 0 ? w.nothingToChangeSub : w.confirmSub(admin, n)}
      footNote={n === 0 ? undefined : restartNote(view.restart, lang)}
      buttons={
        <>
          <Button main={n === 0} disabled={busy} onClick={onBack}>
            {w.back}
          </Button>
          {n > 0 && (
            <Button main disabled={busy} onClick={onChange}>
              {busy ? w.changing : w.changeThese(n)}
            </Button>
          )}
        </>
      }
    >
      <Steps
        items={lines}
        mark={() => "wait"}
        render={(l, line) =>
          l.kind === "change" ? (
            <Step
              key={l.row.id}
              mark="wait"
              line={line}
              title={t(l.row.title, lang)}
              right={
                <>
                  <Pill text={t(l.row.now, lang)} />
                  <Arrow />
                  <Pill text={t(l.row.after, lang)} want />
                </>
              }
            >
              <Detail>{t(l.row.risk, lang)}</Detail>
              {l.row.needsAdmin && <Detail ink>{w.adminLine}</Detail>}
            </Step>
          ) : (
            <Step key={l.row.id} mark="wait" line={line} title={t(l.row.title, lang)}>
              <Detail>{w.refusedLine(refusalText(l.row.why, lang))}</Detail>
            </Step>
          )
        }
      />
    </Frame>
  );
}

function fateMark(fate: Fate, stopped: boolean): MarkKind {
  if (stopped) return "warn";
  if (fate.kind === "done" || fate.kind === "alreadyThere") return "ok";
  if (fate.kind === "failed") return "stop";
  return "wait";
}

/** 結果（見本 N7・N8）。 */
export function Result({
  head,
  view,
  at,
  busy,
  onRecord,
  onList,
}: {
  head: Head;
  view: ResultView;
  /** 終えた時刻 */
  at: Date;
  busy: boolean;
  onRecord: () => void;
  onList: () => void;
}) {
  const { lang } = head;
  const w = flowWords[lang];
  const change = view.action === "change";
  const count = (k: Fate["kind"]) => view.rows.filter((r) => r.fate.kind === k).length;
  const done = count("done");
  const ok = done + count("alreadyThere");
  const failed = count("failed");
  const unknown = count("unknown");
  const skipped = count("skipped");
  const total = view.rows.length - skipped;
  const hm = `${String(at.getHours()).padStart(2, "0")}:${String(at.getMinutes()).padStart(2, "0")}`;

  let headline: string;
  let sub: string;
  if (view.stopped) {
    headline = change ? w.nothingChanged : w.nothingBack;
    sub = stoppedText(view.stopped, view.action, view.rows.length, lang);
  } else {
    if (total === 0) headline = change ? w.nothingChanged : w.nothingBack;
    else if (failed === 0 && unknown === 0) headline = change ? w.allSet(total) : w.allBack(total);
    else headline = change ? w.someChanged(ok, total, failed, unknown) : w.someBack(ok, total, failed, unknown);
    sub = (change ? w.finished(hm, done > 0) : w.finishedBack(hm, done > 0)) + (skipped > 0 ? w.leftAsIs(skipped) : "");
  }
  const stopped = view.stopped !== null;
  return (
    <Frame
      pc={head.pc}
      corner={<OsName os={head.os} />}
      headline={headline}
      sub={sub}
      footNote={done > 0 ? restartNote(view.restart, lang) : undefined}
      buttons={
        <>
          {done > 0 && (
            <Button disabled={busy} onClick={onRecord}>
              {w.openRecord}
            </Button>
          )}
          <Button main disabled={busy} onClick={onList}>
            {w.backToList}
          </Button>
        </>
      }
    >
      <Steps
        items={view.rows}
        mark={(r) => fateMark(r.fate, stopped)}
        render={(r, line) => {
          const text = stopped ? null : fateText(r.fate, view.action, r.now, lang);
          const right =
            r.fate.kind === "done" && r.before && r.now ? (
              <>
                <span className="was">{t(r.before, lang)}</span>
                <Arrow />
                <Pill text={t(r.now, lang)} />
              </>
            ) : r.now ? (
              <Pill text={t(r.now, lang)} />
            ) : null;
          return (
            <Step key={r.id} mark={fateMark(r.fate, stopped)} line={line} title={t(r.title, lang)} right={right}>
              {text && <Detail ink={r.fate.kind === "failed"}>{text}</Detail>}
            </Step>
          );
        }}
      />
    </Frame>
  );
}

function sessionMark(s: SessionRow): MarkKind {
  return s.items.length > 0 && s.items.every((i) => i.result === "changed") ? "ok" : "warn";
}

/** 変えた記録（見本 N3）。 */
export function RecordScreen({
  head,
  view,
  busy,
  onBack,
  onPutBack,
}: {
  head: Head;
  view: RecordView;
  busy: boolean;
  onBack: () => void;
  onPutBack: (s: SessionRow) => void;
}) {
  const { lang } = head;
  const w = flowWords[lang];
  const empty = view.sessions.length === 0 && view.problems.length === 0;
  return (
    <Frame
      pc={head.pc}
      corner={
        <Button disabled={busy} onClick={onBack}>
          {w.back}
        </Button>
      }
      headline={empty ? w.recordEmpty : w.recordHead}
      sub={
        <>
          {!empty && <p>{w.recordSub}</p>}
          {view.problems.map((p) => (
            <p key={p.place} className="text-ink">
              {w.recordProblem(p.place === "machine", p.detail)}
            </p>
          ))}
        </>
      }
    >
      <Steps
        items={view.sessions}
        mark={sessionMark}
        render={(s, line) => {
          const changed = s.items.filter((i) => i.result === "changed").length;
          const summary =
            s.action === "revert" ? w.putBackN(changed) : changed > 0 ? w.changedN(changed) : w.triedN(s.items.length);
          return (
            <Step
              key={`${s.place}-${s.id}`}
              mark={sessionMark(s)}
              line={line}
              title={when(s.time, lang)}
              right={
                s.canPutBack ? (
                  <Button disabled={busy} label={`${w.putTheseBack} (${when(s.time, lang)})`} onClick={() => onPutBack(s)}>
                    {w.putTheseBack}
                  </Button>
                ) : undefined
              }
            >
              <p className="-mt-1 text-[13.5px] text-mute">{summary}</p>
              <ul className="mt-2">
                {s.items.map((i) => (
                  <li key={i.id} className="flex min-h-[41px] items-center gap-6 border-t border-edge py-1.5">
                    <span className="min-w-0 flex-1 text-[14.5px]">{t(i.title, lang)}</span>
                    <span className="flex shrink-0 items-center gap-2.5 whitespace-nowrap">
                      {i.result !== "changed" && <span className="note">{w.result[i.result ?? "none"]}</span>}
                      <Pill text={t(i.before, lang)} />
                      <Arrow />
                      <Pill text={t(i.after, lang)} />
                    </span>
                  </li>
                ))}
              </ul>
            </Step>
          );
        }}
      />
    </Frame>
  );
}

function putBackMark(r: PutBackRow): MarkKind {
  if (r.state === "conflict") return "warn";
  if (r.state === "alreadyBack" || r.state === "alreadyReverted") return "ok";
  return "wait";
}

/** 元に戻す前の確かめ（見本 N9）。食い違いは、利用者が「これも戻す」を入れたものだけ戻す。 */
export function PutBack({
  head,
  view,
  busy,
  onBack,
  onPutBack,
}: {
  head: Head;
  view: PutBackView;
  busy: boolean;
  onBack: () => void;
  onPutBack: (picked: string[], confirmed: { item: string; seen: unknown }[]) => void;
}) {
  const { lang } = head;
  const w = flowWords[lang];
  const readyRows = view.rows.filter((r) => r.state === "ready");
  // 戻せる項目は、はじめはすべて選んである（記録の1回分を戻す）。1項目ずつ外せる（設計書 6.4）
  const [picked, setPicked] = useState<Set<string>>(() => new Set(readyRows.map((r) => r.id)));
  const [also, setAlso] = useState<Set<string>>(new Set());
  const conflicts = view.rows.filter((r) => r.state === "conflict");
  const count = readyRows.filter((r) => picked.has(r.id)).length + conflicts.filter((r) => also.has(r.id)).length;
  const open = readyRows.length + conflicts.length;
  const headline =
    conflicts.length > 0 ? w.conflictHead(conflicts.length, open) : open === 0 ? w.nothingToPutBack : w.putBackHead(open);
  const flip = (set: Set<string>, save: (s: Set<string>) => void) => (id: string, on: boolean) => {
    const next = new Set(set);
    if (on) next.add(id);
    else next.delete(id);
    save(next);
  };
  const toggle = flip(also, setAlso);
  const pick = flip(picked, setPicked);
  return (
    <Frame
      pc={head.pc}
      corner={<OsName os={head.os} />}
      headline={headline}
      sub={w.putBackSub(when(view.time, lang)) + (readyRows.length > 1 ? w.putBackPick : "")}
      footNote={w.putBackNote}
      buttons={
        <>
          <Button disabled={busy} onClick={onBack}>
            {w.back}
          </Button>
          <Button
            main
            disabled={busy || count === 0}
            onClick={() =>
              onPutBack(
                readyRows.filter((r) => picked.has(r.id)).map((r) => r.id),
                conflicts.filter((r) => also.has(r.id)).map((r) => ({ item: r.id, seen: r.seen })),
              )
            }
          >
            {busy ? w.puttingBack : w.putBackN2(count)}
          </Button>
        </>
      }
    >
      <Steps
        items={view.rows}
        mark={putBackMark}
        render={(r, line) => {
          if (r.state === "conflict") {
            return (
              <Step
                key={r.id}
                mark="warn"
                line={line}
                title={t(r.title, lang)}
                right={
                  <label className="switch-area">
                    {w.alsoPutBack}
                    <Switch on={also.has(r.id)} label={`${w.alsoPutBack}: ${t(r.title, lang)}`} onChange={(on) => toggle(r.id, on)} />
                  </label>
                }
              >
                <Detail>{w.conflictNote}</Detail>
                <div className="mt-2.5 grid grid-cols-[max-content_max-content] items-center gap-x-[18px] gap-y-2">
                  <span className="text-[13.5px] text-mute">{w.changedTo}</span>
                  <span>
                    <Pill text={t(r.after, lang)} />
                  </span>
                  <span className="text-[13.5px] text-mute">{w.nowIs}</span>
                  <span>{r.now && <Pill text={t(r.now, lang)} />}</span>
                  <span className="text-[13.5px] text-mute">{w.writtenBefore}</span>
                  <span>
                    <Pill text={t(r.before, lang)} />
                  </span>
                </div>
              </Step>
            );
          }
          const right =
            r.state === "ready" ? (
              <>
                <Pill text={t(r.now ?? r.after, lang)} />
                <Arrow />
                <Pill text={t(r.before, lang)} want />
                <span className="ml-2 flex items-center">
                  <Switch on={picked.has(r.id)} label={`${w.putThisBack}: ${t(r.title, lang)}`} onChange={(on) => pick(r.id, on)} />
                </span>
              </>
            ) : r.now ? (
              <Pill text={t(r.now, lang)} />
            ) : null;
          return (
            <Step key={r.id} mark={putBackMark(r)} line={line} title={t(r.title, lang)} right={right}>
              {r.state === "otherPlan" && r.plan ? (
                <Detail>{otherPlanText(r.plan.recorded, r.plan.now, lang, true)}</Detail>
              ) : (
                r.state !== "ready" && r.state !== "otherPlan" && <Detail>{w.state[r.state]}</Detail>
              )}
            </Step>
          );
        }}
      />
    </Frame>
  );
}
