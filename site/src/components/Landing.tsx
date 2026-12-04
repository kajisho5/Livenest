// The landing page, plan A of docs/design.ja.md chapter 12: the page is the app's list. Every part is
// a stop on one line, with the app's own state marks. Drawn while the page is built; nothing here
// runs in the browser.
import type { ReactNode } from "react";
import logo from "../../../assets/logo/logo-on-dark.svg";
import { Mark, type MarkKind } from "../../../src/Mark";
import { w, type Lang } from "../words";
import { Download, Footer, Install, ITEMS_MAC, ITEMS_WINDOWS, ItemsTable, Pairs, RECORDS, Screen, TextLink } from "./parts";

function Stop({ mark, title, line, children }: { mark: MarkKind; title: string; line: "solid" | "dotted" | null; children: ReactNode }) {
  return (
    <section className="relative pl-12">
      {line && <span className={line === "solid" ? "stop-line" : "stop-line stop-line-dotted"} aria-hidden="true" />}
      <span className="absolute top-[3px] left-0">
        <Mark kind={mark} />
      </span>
      <h2 className="m-0 text-[22px] leading-snug font-semibold">{title}</h2>
      <div className="flex flex-col gap-4 pt-3 pb-14 text-[15px] leading-relaxed text-mute">{children}</div>
    </section>
  );
}

export function Landing({ lang, base, otherHref }: { lang: Lang; base: string; otherHref: string }) {
  return (
    <div className="min-h-full bg-panel">
      <header className="mx-auto flex h-16 max-w-[1120px] items-center justify-between px-5 md:px-8">
        <img src={logo.src} alt="Livenest" width={97} height={28} className="h-7 w-auto" />
        <a href={otherHref} lang={lang === "ja" ? "en" : "ja"} className="text-sm text-ink underline underline-offset-2">
          {w.other[lang]}
        </a>
      </header>

      <main>
        <section className="mx-auto flex max-w-[1120px] flex-col gap-6 px-5 pt-10 md:px-8 md:pt-16">
          <h1 className="m-0 max-w-[820px] text-[36px] leading-[1.15] font-semibold tracking-[-0.02em] md:text-[56px]">{w.title[lang]}</h1>
          <p className="m-0 max-w-[640px] text-[17px] leading-relaxed text-mute">{w.lead[lang]}</p>
          <p className="m-0 max-w-[640px] text-[15px] leading-relaxed text-ink">{w.free[lang]}</p>
          <Download lang={lang} />
          <p className="m-0 max-w-[640px] text-sm leading-relaxed text-mute">{w.early[lang]}</p>
        </section>

        <figure className="mx-auto mt-12 mb-20 max-w-[1120px] px-5 md:px-8">
          <Screen base={base} name="list" lang={lang} alt={w.listAlt[lang]} eager />
          <figcaption className="mt-3 text-[13px] text-mute">{w.sample[lang]}</figcaption>
        </figure>

        <div className="mx-auto max-w-[820px] px-5 pb-12 md:px-8">
          <Stop mark="ok" title={w.whenTitle[lang]} line="solid">
            <Pairs items={w.when} lang={lang} />
          </Stop>
          <Stop mark="ok" title={w.howTitle[lang]} line="solid">
            <Pairs items={w.how} lang={lang} numbered />
            <div className="grid gap-4 pt-2 sm:grid-cols-2">
              <Screen base={base} name="confirm" lang={lang} alt={w.confirmAlt[lang]} />
              <Screen base={base} name="record" lang={lang} alt={w.recordAlt[lang]} />
            </div>
          </Stop>
          <Stop mark="ok" title={w.neverTitle[lang]} line="solid">
            <Pairs items={w.never} lang={lang} />
          </Stop>
          <Stop mark="ok" title={w.itemsTitle[lang]} line="solid">
            <p className="m-0">{w.itemsLead[lang]}</p>
            <ItemsTable lang={lang} />
            <p className="m-0 flex flex-wrap gap-x-6">
              <TextLink href={ITEMS_WINDOWS}>{w.itemsWindowsLink[lang]}</TextLink>
              <TextLink href={ITEMS_MAC}>{w.itemsMacLink[lang]}</TextLink>
            </p>
          </Stop>
          <Stop mark="wait" title={w.checkedTitle[lang]} line="dotted">
            <p className="m-0">{w.checked[lang]}</p>
            <p className="m-0 text-ink">{w.notChecked[lang]}</p>
            <p className="m-0">
              <TextLink href={RECORDS}>{w.records[lang]}</TextLink>
            </p>
          </Stop>
          <Stop mark="ok" title={w.installTitle[lang]} line={null}>
            <Install lang={lang} />
          </Stop>
        </div>
      </main>

      <Footer lang={lang} />
    </div>
  );
}
