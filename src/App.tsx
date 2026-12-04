// 項目の一覧（見るだけ。イシュー #8）。見本：docs/design/screens/N1・N2・N4・N5。
// このバージョンでは「変える」ボタンも、選ぶためのスイッチも出さない（まだ作っていないことを画面で偽らない）。
import { useEffect, useState } from "react";
import symbol from "../assets/logo/symbol-white.svg";
import { ItemRow } from "./ItemRow";
import { look, type Look } from "./look";
import { headline, pickLang, subline, words } from "./words";

export function App() {
  const [lang] = useState(pickLang);
  const [result, setResult] = useState<Look | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  const w = words[lang];

  useEffect(() => {
    document.documentElement.lang = lang;
    look().then(setResult, (e: unknown) => setFailure(String(e)));
  }, [lang]);

  const problem = failure ?? result?.problem ?? null;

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
          <h1 className="text-[27px] font-semibold tracking-[-0.2px]">{w.problem}</h1>
          <p className="mt-2 whitespace-pre-wrap text-[14px] text-mute">{problem}</p>
        </section>
      ) : !result ? (
        <section className="mt-9 flex-1">
          <h1 className="text-[27px] font-semibold tracking-[-0.2px] text-mute">{w.reading}</h1>
        </section>
      ) : (
        <>
          <section className="mt-9 shrink-0">
            <h1 className="text-[27px] leading-[35px] font-semibold tracking-[-0.2px]">
              {headline(result.summary, lang)}
            </h1>
            <p className="mt-2 text-[14px] text-mute">{subline(result.summary, lang)}</p>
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
                />
              ))}
            </ul>
            {/* 続きがあることを見せる、下端のぼかし（見本 N4） */}
            <div className="list-fade" aria-hidden="true" />
          </div>
        </>
      )}

      <footer className="flex h-[76px] shrink-0 items-center text-[13px] text-mute">{w.footer}</footer>
    </main>
  );
}
