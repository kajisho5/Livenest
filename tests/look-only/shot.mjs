// 「見る」の画面を、見本用の架空の結果で開いて撮影する（イシュー #8 で確かめるため）。
// 製品には入らない。窓の中身（dist）を開き、アプリ本体への問い合わせだけをここで差し替える。
//
//   npm run build && node tests/look-only/shot.mjs <出力先>
//
// 架空の値は、このフォルダの samples.mjs にだけ書く。項目の題・理由・根拠は items/windows の定義から取る。
import { createServer } from "node:http";
import { readFile, mkdir } from "node:fs/promises";
import { extname, join, resolve } from "node:path";
import { createRequire } from "node:module";
import { samples } from "./samples.mjs";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright");

const root = resolve(import.meta.dirname, "../..");
const dist = join(root, "dist");
const out = resolve(process.argv[2] ?? "screens");
const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".woff": "font/woff" };

const server = createServer(async (req, res) => {
  const url = new URL(req.url, "http://x").pathname;
  const path = url === "/" ? "/index.html" : url;
  try {
    const body = await readFile(join(dist, path));
    res.writeHead(200, { "content-type": types[extname(path)] ?? "application/octet-stream" });
    res.end(body);
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
const base = `http://127.0.0.1:${server.address().port}/`;

await mkdir(out, { recursive: true });
const browser = await chromium.launch();
const problems = [];
for (const sample of await samples(root)) {
  for (const lang of ["ja", "en"]) {
    const page = await browser.newPage({ viewport: { width: 1000, height: 760 }, deviceScaleFactor: 2, locale: lang === "ja" ? "ja-JP" : "en-US" });
    page.on("pageerror", (e) => problems.push(`${sample.name}-${lang}: ${e.message}`));
    await page.addInitScript((look) => {
      window.__TAURI_INTERNALS__ = {
        invoke: async (cmd) => {
          if (cmd === "look") return look;
          if (cmd === "open_source") return null;
          throw new Error(`unexpected command ${cmd}`);
        },
        transformCallback: () => 0,
      };
    }, sample.look);
    await page.goto(base);
    await page.waitForSelector("h1");
    await page.evaluate(() => document.fonts.ready);
    if (sample.open) {
      const row = page.getByRole("button", { name: sample.open[lang] });
      await row.click();
      // 開いた行を一覧のいちばん上に送ってから撮る
      await row.evaluate((e) => e.closest("li").scrollIntoView({ block: "start" }));
    }
    // 文字のはみ出し：行の右側が窓の幅を超えていないこと
    const overflow = await page.evaluate(() =>
      [...document.querySelectorAll(".row-right, h1, footer")].filter((e) => e.getBoundingClientRect().right > window.innerWidth - 20).map((e) => e.textContent),
    );
    if (overflow.length) problems.push(`${sample.name}-${lang}: overflows: ${overflow.join(" / ")}`);
    await page.screenshot({ path: join(out, `${sample.name}-${lang}.png`) });
    await page.close();
  }
}
await browser.close();
server.close();
if (problems.length) {
  console.error(problems.join("\n"));
  process.exit(1);
}
console.log(`saved to ${out}`);
