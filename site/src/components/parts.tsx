// Parts of the landing page. Drawn while the page is built; nothing here runs in the browser.
import appPackage from "../../../package.json";
import { w, type Lang, type Pair } from "../words";

export const RELEASES = "https://github.com/kajisho5/Livenest/releases";
export const SOURCE = "https://github.com/kajisho5/Livenest";
export const ITEMS_WINDOWS = "https://github.com/kajisho5/Livenest/tree/main/items/windows";
export const ITEMS_MAC = "https://github.com/kajisho5/Livenest/tree/main/items/macos";
export const RECORDS = "https://github.com/kajisho5/Livenest/tree/main/docs/verification";
export const APPLE_HELP: Record<Lang, string> = {
  en: "https://support.apple.com/guide/mac-help/mh40616/mac",
  ja: "https://support.apple.com/ja-jp/guide/mac-help/mh40616/mac",
};

/** The versions released before the Mac app was signed and notarized (docs/design.ja.md 4 章「配布」). */
const UNSIGNED_MAC = ["0.1.0", "0.2.0", "0.3.0"];
/** True when the newest version in the repository was released with a notarized Mac app. */
export const macNotarized = !UNSIGNED_MAC.includes(appPackage.version);

/** A picture of the app's window (tests/look-only, made-up values). 1000×760, taken at 2×. */
export function Screen({ base, name, lang, alt, eager }: { base: string; name: "list" | "confirm" | "record"; lang: Lang; alt: string; eager?: boolean }) {
  return (
    <img
      className="screen"
      src={`${base}screens/${name}-${lang}.webp`}
      width={1000}
      height={760}
      alt={alt}
      loading={eager ? "eager" : "lazy"}
      decoding="async"
    />
  );
}

export function Download({ lang, small, light }: { lang: Lang; small?: boolean; light?: boolean }) {
  const main = light ? "press-main bg-panel text-ink border-panel" : "press-main bg-ink text-panel border-ink";
  const line = light ? "press-line text-panel border-[#B9B6AE]" : "press-line text-ink border-faint";
  const one = (label: string, sub: string, look: string) => (
    <a href={RELEASES} className={`press inline-flex min-h-12 flex-col justify-center rounded-full border-[1.5px] px-6 py-2 no-underline ${look}`}>
      <span className="text-[15px] font-semibold whitespace-nowrap">{label}</span>
      {!small && <span className="text-xs opacity-75">{sub}</span>}
    </a>
  );
  return (
    <div className="flex flex-wrap gap-3">
      {one(w.windows[lang], w.windowsSub[lang], main)}
      {one(w.mac[lang], w.macSub[lang], line)}
    </div>
  );
}

export function Pairs({ items, lang, numbered, strong = "text-ink" }: { items: readonly Pair[]; lang: Lang; numbered?: boolean; strong?: string }) {
  const List = numbered ? "ol" : "ul";
  return (
    <List className="m-0 flex list-none flex-col gap-4 p-0">
      {items.map((item, i) => (
        <li key={item.en[0]} className="flex gap-4">
          {numbered && <span className={`w-5 shrink-0 tabular-nums ${strong}`}>{i + 1}</span>}
          <span>
            <span className={`font-semibold ${strong}`}>{item[lang][0]}</span>
            <br />
            {item[lang][1]}
          </span>
        </li>
      ))}
    </List>
  );
}

export function ItemsTable({ lang, strong = "text-ink", rule = "border-edge" }: { lang: Lang; strong?: string; rule?: string }) {
  const head = w.itemsHead[lang];
  return (
    <table className="w-full border-collapse text-left text-[15px]">
      <thead>
        <tr className={`border-b ${rule}`}>
          {head.map((h, i) => (
            <th key={h || "kind"} scope="col" className={`py-2 font-medium ${i === 0 ? "" : "w-[22%] text-right"}`}>
              {h}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {w.itemsRows.map((r) => (
          <tr key={r.en} className={`border-b ${rule}`}>
            <th scope="row" className="py-2.5 pr-4 font-normal">
              {r[lang]}
            </th>
            <td className={`py-2.5 text-right font-[family-name:var(--font-condensed)] text-[20px] font-semibold tabular-nums ${strong}`}>{r.windows}</td>
            <td className={`py-2.5 text-right font-[family-name:var(--font-condensed)] text-[20px] font-semibold tabular-nums ${strong}`}>{r.mac}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

export function TextLink({ href, children, look = "text-ink" }: { href: string; children: string; look?: string }) {
  return (
    <a href={href} className={`underline underline-offset-2 ${look}`}>
      {children}
    </a>
  );
}

export function Install({ lang, strong = "text-ink", light }: { lang: Lang; strong?: string; light?: boolean }) {
  return (
    <>
      <p className="m-0">{w.install[lang]}</p>
      <p className="m-0">{w.installWindows[lang]}</p>
      <p className="m-0">{macNotarized ? w.installMacSigned[lang] : w.installMacUnsigned[lang]}</p>
      {!macNotarized && (
        <p className="m-0">
          <TextLink href={APPLE_HELP[lang]} look={strong}>
            {w.appleHelp[lang]}
          </TextLink>
        </p>
      )}
      <Download lang={lang} small light={light} />
    </>
  );
}

export function Footer({ lang, rule = "border-edge", look = "text-mute" }: { lang: Lang; rule?: string; look?: string }) {
  return (
    <footer className={`mx-auto flex max-w-[1120px] flex-col gap-3 border-t px-5 py-8 text-[13px] leading-relaxed md:px-8 ${rule} ${look}`}>
      <p className="m-0 max-w-[720px]">{w.family[lang]}</p>
      <p className="m-0 max-w-[720px]">{w.notAffiliated[lang]}</p>
      <div className="flex flex-wrap gap-x-6 gap-y-1">
        <TextLink href={SOURCE} look={look}>
          {w.source[lang]}
        </TextLink>
        <span>{w.license[lang]}</span>
        <span>© 2026 SEVENTHWELL</span>
      </div>
    </footer>
  );
}
