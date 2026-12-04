// 窓の中身。項目の一覧（見本 N1・N4・N5）から、選んだ項目を確かめて変え（N6〜N8）、記録から元に戻す（N3・N9）。
// 判断は中核がする。ここは画面を切り替えて、アプリ本体に頼むだけ。
import { useCallback, useEffect, useState } from "react";
import symbol from "../assets/logo/symbol-white.svg";
import { Button } from "./Frame";
import { Confirm, PutBack, RecordScreen, Result } from "./Flow";
import { flowWords } from "./flowWords";
import { ItemRow } from "./ItemRow";
import {
  change,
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
} from "./look";
import { headline, pickLang, subline, t, words } from "./words";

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
      reload();
    }
  };
  const openRecord = () => ask(record(), (view) => ({ kind: "record", view }));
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
    return <Result head={head} view={screen.view} at={screen.at} onRecord={openRecord} onList={() => toList(true)} />;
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
        onPutBack={(confirmed) =>
          ask(putBack(screen.view.place, screen.view.session, confirmed), (view) => ({ kind: "result", view, at: new Date() }))
        }
      />
    );

  const problem = screen.kind === "failed" ? screen.detail : (failure ?? result?.problem ?? null);
  const changes = result?.changes === true && !problem;
  const n = chosen.size;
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
            <p className="mt-2 text-[14px] text-mute">{subline(result.summary, lang, result.changes)}</p>
          </section>
          <div className="relative mt-3 min-h-0 flex-1">
            <ul className="list-scroll h-full overflow-y-auto pb-10">
              {result.rows.map((row, i) => (
                <ItemRow
                  key={row.id}
                  row={row}
                  first={i === 0}
                  next={result.rows[i + 1] ?? null}
                  lang={lang}
                  select={
                    changes && row.canChange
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
          <span className="mr-auto text-[13px] text-mute">{f.listNote}</span>
          <Button disabled={busy} onClick={openRecord}>
            {f.record}
          </Button>
          <Button main disabled={busy || n === 0} onClick={() => ask(prepareChange([...chosen]), (view) => ({ kind: "confirm", view }))}>
            {n === 0 ? f.choose : f.changeThese(n)}
          </Button>
        </footer>
      ) : (
        <footer className="flex h-[76px] shrink-0 items-center text-[13px] text-mute">{w.footer}</footer>
      )}
    </main>
  );
}
