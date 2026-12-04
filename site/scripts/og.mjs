// The pictures shown when the page is shared on social sites: 1200×630, English and Japanese, in
// site/public/og-<lang>.png. Drawn from the built page (its fonts and colours), with the logo, the
// title and the app's window. Take them again when the title or the window changes:
//
//   npm run build && node scripts/og.mjs && npm run build      (in site/)
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, resolve } from "node:path";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright");
const dist = resolve(import.meta.dirname, "../dist");
const out = resolve(import.meta.dirname, "../public");
const types = { ".html": "text/html", ".css": "text/css", ".svg": "image/svg+xml", ".png": "image/png", ".webp": "image/webp", ".woff2": "font/woff2", ".woff": "font/woff" };
const server = createServer(async (req, res) => {
  let path = decodeURIComponent(new URL(req.url, "http://x").pathname).replace(/^\/Livenest/, "");
  if (path.endsWith("/")) path += "index.html";
  try {
    res.writeHead(200, { "content-type": types[extname(path)] ?? "application/octet-stream" });
    res.end(await readFile(join(dist, path)));
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
const root = `http://127.0.0.1:${server.address().port}/Livenest/`;
const browser = await chromium.launch();
for (const lang of ["en", "ja"]) {
  const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
  await page.goto(root + (lang === "ja" ? "ja/" : ""), { waitUntil: "networkidle" });
  await page.evaluate(() => {
    const logo = document.querySelector("header img").outerHTML;
    const title = document.querySelector("h1").textContent;
    const shot = document.querySelector("figure img").getAttribute("src");
    document.body.innerHTML = `
      <div style="width:1200px;height:630px;display:grid;grid-template-columns:440px 1fr;gap:48px;align-items:center;padding:0 56px 0 72px;box-sizing:border-box;overflow:hidden;background:var(--color-panel)">
        <div style="display:flex;flex-direction:column;gap:36px">
          <div style="height:36px">${logo.replace('class="h-7 w-auto"', 'style="height:36px;width:auto"')}</div>
          <h1 style="margin:0;font-size:48px;line-height:1.15;font-weight:600;letter-spacing:-0.02em">${title}</h1>
          <p style="margin:0;font-size:20px;color:var(--color-mute)">kajisho5.github.io/Livenest</p>
        </div>
        <img src="${shot}" style="width:100%;height:auto;border-radius:12px;box-shadow:0 0 0 1px var(--color-edge)">
      </div>`;
  });
  await page.waitForLoadState("networkidle");
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: join(out, `og-${lang}.png`) });
  console.log(join(out, `og-${lang}.png`));
}
await browser.close();
server.close();
