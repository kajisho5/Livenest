// The app screens on the page are pictures of the real window, taken with the made-up samples of
// tests/look-only (the names in them are made up too). When the window changes, take them again:
//
//   npm run build && node tests/look-only/shot.mjs <shots>     (in the repository's root)
//   node site/scripts/screens.mjs <shots>
//
// It turns the chosen pictures into WebP in site/public/screens. Needs ffmpeg.
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";

const shots = resolve(process.argv[2] ?? "screens");
const out = resolve(import.meta.dirname, "../public/screens");
mkdirSync(out, { recursive: true });
// list: the list with three switches on. confirm: what will change. record: what Livenest changed.
const chosen = { list: "change-chosen", confirm: "change-confirm", record: "record" };
for (const [name, shot] of Object.entries(chosen)) {
  for (const lang of ["en", "ja"]) {
    const from = join(shots, `${shot}-${lang}.png`);
    const to = join(out, `${name}-${lang}.webp`);
    execFileSync("ffmpeg", ["-hide_banner", "-loglevel", "error", "-y", "-i", from, "-c:v", "libwebp", "-quality", "88", to]);
    console.log(to);
  }
}
