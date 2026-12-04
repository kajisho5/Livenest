// Open the built page (site/dist) in Chrome with JavaScript off, and take full-page pictures at
// 1280 and 390 wide, in English and Japanese. Fails when the page is wider than the window.
//
//   npm run build && node scripts/shoot.mjs <out> [path ...]      (in site/)
//
// Paths default to "" (English) and "ja/". Needs Playwright with Chromium.
import { createServer } from "node:http";
import { readFile, mkdir } from "node:fs/promises";
import { extname, join, resolve } from "node:path";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright");
const dist = resolve(import.meta.dirname, "../dist");
const out = resolve(process.argv[2] ?? "shots");
const paths = process.argv.length > 3 ? process.argv.slice(3) : ["", "ja/"];
const types = { ".html": "text/html", ".css": "text/css", ".svg": "image/svg+xml", ".png": "image/png", ".webp": "image/webp", ".woff2": "font/woff2", ".woff": "font/woff" };

const server = createServer(async (req, res) => {
  let path = decodeURIComponent(new URL(req.url, "http://x").pathname).replace(/^\/Livenest/, "");
  if (path.endsWith("/")) path += "index.html";
  try {
    const body = await readFile(join(dist, path));
    res.writeHead(200, { "content-type": types[extname(path)] ?? "application/octet-stream" });
    res.end(body);
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
const root = `http://127.0.0.1:${server.address().port}/Livenest/`;
await mkdir(out, { recursive: true });
const browser = await chromium.launch();
const problems = [];
for (const path of paths) {
  for (const width of [1280, 390]) {
    const page = await browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: 1, javaScriptEnabled: false });
    await page.goto(root + path, { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    // Pictures further down load when they come near: scroll through the page first.
    for (let y = 0; y < (await page.evaluate(() => document.body.scrollHeight)); y += 700) {
      await page.evaluate((top) => window.scrollTo(0, top), y);
      await page.waitForTimeout(60);
    }
    await page.evaluate(() => window.scrollTo(0, 0));
    await page.waitForLoadState("networkidle");
    const wide = await page.evaluate(() => document.documentElement.scrollWidth);
    if (wide > width) problems.push(`${path || "en"} at ${width}: the page is ${wide}px wide`);
    const name = `${(path || "en/").replace(/\//g, "-")}${width}.png`.replace(/^-/, "");
    await page.screenshot({ path: join(out, name), fullPage: true });
    console.log(join(out, name));
    await page.close();
  }
}
await browser.close();
server.close();
if (problems.length) {
  console.error(problems.join("\n"));
  process.exit(1);
}
