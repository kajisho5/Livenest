// 窓の中身。項目の一覧（見本 N1・N4・N5）から、選んだ項目を確かめて変え（N6〜N8）、記録から元に戻す（N3・N9）。
// 判断は中核がする。ここは画面を切り替えて、アプリ本体に頼むだけ。
import { useCallback, useEffect, useRef, useState } from "react";
import symbol from "../assets/logo/symbol-white.svg";
import { Button } from "./Frame";
import { Confirm, PutBack, RecordScreen, Result } from "./Flow";
import { flowWords } from "./flowWords";
import { faintBetween, ItemRow } from "./ItemRow";
import {
  change,
  exportReport,
  look,
  prepareChange,
  preparePutBack,
  putBack,
  record,
  type ConfirmView,
  type Look,
  type PutBackView,
  type RecordView,
  type ResultView,
  type SessionRow,
  type Use,
} from "./look";
import { headline, pickLang, subline, t, USES, words } from "./words";

type Screen =
  | { kind: "list" }
  | { kind: "confirm"; view: ConfirmView }
  | { kind: "result"; view: ResultView; at: Date }
  | { kind: "record"; view: RecordView }
  | { kind: "putBack"; view: PutBackView }
  | { kind: "failed"; detail: string };

export function App() {
  const [lang] = useState(pickLang);
  const [result, setResult] = useState<Look | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  const [chosen, setChosen] = useState<Set<string>>(new Set());
  const [screen, setScreen] = useState<Screen>({ kind: "list" });
  const [busy, setBusy] = useState(false);
  const [use, setUse] = useState<Use | null>(null);
  const [rereading, setRereading] = useState(false);
  /** 報告を書き出した結果（帯に出す） */
  const [reportNote, setReportNote] = useState<{ ok: boolean; text: string } | null>(null);
  const w = words[lang];
  const f = flowWords[lang];

  const reload = useCallback(() => {
    setResult(null);
    setFailure(null);
    look().then(setResult, (e: unknown) => setFailure(String(e)));
  }, []);

  useEffect(() => {
    document.documentElement.lang = lang;
    reload();
  }, [lang, reload]);

  // 画面が替わったら、新しい画面の見出しへ移る（押したボタンが消えて、どこにいるか分からなくならないように。
  // 読み上げでも新しい画面が伝わる）。最初に開いたときは移さない
  const firstScreen = useRef(true);
  useEffect(() => {
    if (firstScreen.current) {
      firstScreen.current = false;
      return;
    }
    const heading = document.querySelector<HTMLElement>("main h1");
    if (heading) {
      heading.tabIndex = -1;
      heading.focus({ preventScroll: true });
    }
  }, [screen]);

  /** アプリ本体に頼み、終わったら次の画面へ。頼みごとが失敗したら、その理由を出す。 */
  const ask = <T,>(work: Promise<T>, next: (value: T) => Screen) => {
    setBusy(true);
    work.then(
      (value) => setScreen(next(value)),
      (e: unknown) => setScreen({ kind: "failed", detail: String(e) }),
    ).finally(() => setBusy(false));
  };

  const toList = (fresh: boolean) => {
    setScreen({ kind: "list" });
    if (fresh) {
      setChosen(new Set());
      setUse(null);
      reload();
    }
  };

  /** 手で行ったあとに読み直す。一覧は出したまま、用途と選んだ項目はそのまま（選べなくなった項目だけ外す）。
   *  読めなかったら、ほかの頼みごとと同じく理由を出し、一覧へ戻るボタンを置く。 */
  const readAgain = () => {
    setRereading(true);
    look()
      .then(
        (fresh) => {
          setResult(fresh);
          setChosen((old) => new Set(fresh.rows.filter((r) => r.canChange && old.has(r.id)).map((r) => r.id)));
        },
        (e: unknown) => setScreen({ kind: "failed", detail: String(e) }),
      )
      .finally(() => setRereading(false));
  };
  const openRecord = () => ask(record(), (view) => ({ kind: "record", view }));
  /** 報告を書き出す。保存の画面でやめたら何も出さない。 */
  const writeReport = () => {
    setBusy(true);
    setReportNote(null);
    exportReport(lang, -new Date().getTimezoneOffset())
      .then(
        (path) => setReportNote(path === null ? null : { ok: true, text: f.reportSaved(path) }),
        (e: unknown) => setReportNote({ ok: false, text: f.reportFailed(String(e)) }),
      )
      .finally(() => setBusy(false));
  };
  const head = { pc: result?.pc ?? null, os: result?.os ?? null, lang };

  if (screen.kind === "confirm")
    return (
      <Confirm
        head={head}
        view={screen.view}
        busy={busy}
        onBack={() => toList(false)}
        onChange={() =>
          ask(change(screen.view.rows.map((r) => ({ item: r.id, seen: r.seen }))), (view) => ({ kind: "result", view, at: new Date() }))
        }
      />
    );
  if (screen.kind === "result")
    return <Result head={head} view={screen.view} at={screen.at} busy={busy} onRecord={openRecord} onList={() => toList(true)} />;
  if (screen.kind === "record")
    return (
      <RecordScreen
        head={head}
        view={screen.view}
        busy={busy}
        onBack={() => toList(true)}
        onPutBack={(s: SessionRow) => ask(preparePutBack(s.place, s.id), (view) => ({ kind: "putBack", view }))}
      />
    );
  if (screen.kind === "putBack")
    return (
      <PutBack
        head={head}
        view={screen.view}
        busy={busy}
        onBack={openRecord}
        onPutBack={(picked, confirmed) =>
          ask(putBack(screen.view.place, screen.view.session, picked, confirmed), (view) => ({ kind: "result", view, at: new Date() }))
        }
      />
    );

  const problem = screen.kind === "failed" ? screen.detail : (failure ?? result?.problem ?? null);
  const changes = result?.changes === true && !problem;
  const n = chosen.size;
  /** 用途を選ぶ：中核が決めた項目のスイッチを入れるだけ。値は何も変えない。 */
  const pickUse = (next: Use | null) => {
    setUse(next);
    setChosen(new Set(next && result ? result.rows.filter((r) => r.picks.includes(next)).map((r) => r.id) : []));
  };
  const useByHand = use && result ? result.rows.filter((r) => r.state === "byHand" && r.uses.includes(use)).length : null;
  const choose = (id: string, on: boolean) => {
    const next = new Set(chosen);
    if (on) next.add(id);
    else next.delete(id);
    setChosen(next);
  };

  return (
    <main className="flex h-full flex-col bg-panel px-7">
      <header className="mt-6 flex h-7 shrink-0 items-center">
        <img src={symbol} alt="" className="mr-3.5 size-6" />
        <span className="mr-3 text-[15px] font-semibold">Livenest</span>
        {result?.pc && <span className="text-[15px] text-mute">{result.pc}</span>}
        {result?.os && <span className="ml-auto text-[14px] text-mute">{result.os}</span>}
      </header>

      {problem ? (
        <section className="mt-9 flex-1">
          <h1 className="text-[27px] font-semibold tracking-[-0.2px]">{screen.kind === "failed" ? f.failedHead : w.problem}</h1>
          <p className="mt-2 whitespace-pre-wrap text-[14px] text-mute">{problem}</p>
        </section>
      ) : !result ? (
        <section className="mt-9 flex-1">
          <h1 className="text-[27px] font-semibold tracking-[-0.2px] text-mute">{w.reading}</h1>
        </section>
      ) : (
        <>
          <section className="mt-9 shrink-0">
            <h1 className="text-[27px] leading-[35px] font-semibold tracking-[-0.2px]">{headline(result.summary, lang)}</h1>
            <p className="mt-2 text-[14px] text-mute">{subline(result.summary, lang, result.changes, useByHand)}</p>
          </section>
          {changes && (
            <div className="mt-3.5 flex shrink-0 items-center gap-2" role="group" aria-label={w.use}>
              <span className="mr-1.5 text-[13.5px] text-mute">{w.use}</span>
              {[null, ...USES].map((u) => (
                <button
                  key={u ?? "none"}
                  type="button"
                  className={u === use ? "chip chip-on" : "chip"}
                  aria-pressed={u === use}
                  onClick={() => pickUse(u)}
                >
                  {w.uses[u ?? "none"]}
                </button>
              ))}
              <span className="ml-auto text-[13px] text-mute">{w.useHint}</span>
            </div>
          )}
          <div className="relative mt-3 min-h-0 flex-1">
            <ul className="list-scroll h-full overflow-y-auto pb-10">
              {result.rows.map((row, i) => (
                <ItemRow
                  key={row.id}
                  row={row}
                  up={i === 0 ? null : faintBetween(result.rows[i - 1], row, use)}
                  down={i === result.rows.length - 1 ? null : faintBetween(row, result.rows[i + 1], use)}
                  use={use}
                  lang={lang}
                  readAgain={row.steps && row.canCheck ? { busy: rereading, onClick: readAgain } : undefined}
                  select={
                    changes && row.canChange && (!use || row.uses.includes(use))
                      ? {
                          on: chosen.has(row.id),
                          label: t(row.title, lang),
                          onChange: (on) => choose(row.id, on),
                        }
                      : undefined
                  }
                />
              ))}
            </ul>
            {/* 続きがあることを見せる、下端のぼかし（見本 N4） */}
            <div className="list-fade" aria-hidden="true" />
          </div>
        </>
      )}

      {screen.kind === "failed" ? (
        <footer className="flex h-[92px] shrink-0 items-center justify-end">
          <Button main onClick={() => toList(true)}>
            {f.backToList}
          </Button>
        </footer>
      ) : changes ? (
        <footer className="flex h-[92px] shrink-0 items-center gap-3">
          <span
            role="status"
            className={`mr-auto line-clamp-2 min-w-0 text-[13px] ${reportNote && !reportNote.ok ? "text-amber" : "text-mute"}`}
            title={reportNote?.text}
          >
            {reportNote?.text ?? f.listNote}
          </span>
          <Button disabled={busy || rereading} onClick={writeReport}>
            {f.report}
          </Button>
          <Button disabled={busy || rereading} onClick={openRecord}>
            {f.record}
          </Button>
          <Button
            main
            disabled={busy || rereading || n === 0}
            onClick={() => ask(prepareChange([...chosen]), (view) => ({ kind: "confirm", view }))}
          >
            {n === 0 ? f.choose : f.changeThese(n)}
          </Button>
        </footer>
      ) : (
        <footer className="flex h-[92px] shrink-0 items-center gap-3">
          {/* 「見るだけ」の知らせは、読めて、変えられない OS のときだけ（読んでいる途中や、読めなかったときは出さない） */}
          <span
            role="status"
            className={`mr-auto line-clamp-2 min-w-0 text-[13px] ${reportNote && !reportNote.ok ? "text-amber" : "text-mute"}`}
            title={reportNote?.text}
          >
            {reportNote?.text ?? (result && !problem && !result.changes ? w.footer : "")}
          </span>
          {result && !problem && (
            <Button disabled={busy} onClick={writeReport}>
              {f.report}
            </Button>
          )}
        </footer>
      )}
    </main>
  );
}
