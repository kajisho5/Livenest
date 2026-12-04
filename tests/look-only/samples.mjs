// 撮影に使う、見本用の架空の結果。製品には入らない（CI で dist に架空の名前がないことを確かめている）。
// 形は src-tauri/src/look.rs の Look と同じ。題・理由・根拠は items/windows の定義から取り、値と状態だけを架空にする。
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";

const PC = "Streaming PC 01";

async function loadItems(root) {
  const dir = join(root, "items/windows");
  const items = new Map();
  for (const name of (await readdir(dir)).filter((n) => n.endsWith(".json"))) {
    const item = JSON.parse(await readFile(join(dir, name), "utf8"));
    items.set(item.id, item);
  }
  return items;
}

/** 定義の labels と unit で値の文を作る（中核の display.rs と同じ決め方を、見本のためにだけ書いたもの）。 */
function text(item, value) {
  const label = item.read.labels?.[String(value)];
  if (label) return label;
  const unit = item.read.unit;
  if (typeof value === "number" && unit) return { en: `${value}${unit.en}`, ja: `${value}${unit.ja}` };
  return { en: String(value), ja: String(value) };
}

function want(item) {
  const v = item.want.value;
  if (v === null || (typeof v === "object" && v !== null)) return null;
  return text(item, v);
}

function row(item, spec) {
  const base = {
    id: item.id,
    title: item.title,
    why: item.why,
    state: spec.state,
    reason: spec.reason ?? null,
    value: null,
    want: null,
    managed: spec.managed ?? false,
    devices: [],
    sources: item.source.map((s) => ({ url: s.url, checked: s.checked, says: s.says })),
  };
  if (spec.name) base.value = { en: spec.name, ja: spec.name };
  else if ("value" in spec) base.value = text(item, spec.value);
  if (item.apply.kind !== "manual" || item.want.value !== null) base.want = want(item);
  if (spec.devices) {
    base.devices = spec.devices.map((d) => ({
      key: d.key,
      label: d.label,
      state: d.state,
      reason: d.reason ?? null,
      value: "value" in d ? text(item, d.value) : null,
      want: want(item),
    }));
  }
  return base;
}

function summarize(rows) {
  const s = { total: 0, shouldChange: 0, unknown: 0, byHand: 0, notApplicable: 0 };
  for (const r of rows) {
    if (r.state === "byHand") s.byHand++;
    else if (r.state === "notApplicable") s.notApplicable++;
    else {
      s.total++;
      if (r.state === "shouldChange") s.shouldChange++;
      if (r.state === "unknown") s.unknown++;
    }
  }
  return s;
}

/** 並びは look.rs と同じ（値を読む項目 → 当てはまらない → 手で行う。その中は id の順）。 */
function build(items, specs) {
  const group = (s) => (s === "notApplicable" ? 1 : s === "byHand" ? 2 : 0);
  const rows = [...items.values()].map((item) => row(item, specs[item.id] ?? { state: "byHand" }));
  rows.sort((a, b) => group(a.state) - group(b.state) || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
  return { pc: PC, os: "Windows 11", summary: summarize(rows), rows, problem: null };
}

const allSet = {
  "win.audio.enhancements-off": { state: "set", devices: [{ key: "{0.0.1.00000000}.{sample-1}", label: "Delta Capture 4K", state: "set", value: 1 }] },
  "win.network.adapter-power-saving-off": { state: "set", devices: [{ key: "sample-nic-1", label: "Ethernet", state: "set", value: 1 }] },
  "win.power.disk-never-off-ac": { state: "set", value: 0 },
  "win.power.display-never-off-ac": { state: "set", value: 0 },
  "win.power.fast-startup-off": { state: "set", value: 0 },
  "win.power.hibernate-off": { state: "set", value: false },
  "win.power.plan-high-performance": { state: "set", name: "高パフォーマンス" },
  "win.power.sleep-never-ac": { state: "set", value: 0 },
  "win.power.usb-selective-suspend": { state: "set", value: 0 },
  "win.screen.scale-100": {
    state: "set",
    devices: [
      { key: "\\\\.\\DISPLAY1", label: "\\\\.\\DISPLAY1", state: "set", value: 100 },
      { key: "\\\\.\\DISPLAY2", label: "\\\\.\\DISPLAY2", state: "set", value: 100 },
    ],
  },
  "win.screen.screen-saver-off": { state: "set", value: false },
  "win.startup.automatic-sign-in": { state: "set", value: "1" },
  "win.time.sync-source": { state: "set", value: "NTP" },
};

const shouldChange = {
  ...allSet,
  "win.audio.enhancements-off": { state: "notApplicable", devices: [] },
  // 権限がないときは、機材の一覧を作らずに1つの「分からない」で返る（crates/os-windows の読む口と同じ）
  "win.network.adapter-power-saving-off": { state: "unknown", reason: { kind: "needsAdmin" } },
  "win.power.display-never-off-ac": { state: "shouldChange", value: 600 },
  "win.power.fast-startup-off": { state: "unknown", reason: { kind: "noValue" } },
  "win.power.sleep-never-ac": { state: "set", value: 0, managed: true },
  "win.power.usb-selective-suspend": { state: "shouldChange", value: 1 },
  "win.screen.scale-100": {
    state: "shouldChange",
    devices: [
      { key: "\\\\.\\DISPLAY1", label: "\\\\.\\DISPLAY1", state: "set", value: 100 },
      { key: "\\\\.\\DISPLAY2", label: "\\\\.\\DISPLAY2", state: "shouldChange", value: 125 },
    ],
  },
};

const someUnknown = {
  ...allSet,
  "win.network.adapter-power-saving-off": shouldChange["win.network.adapter-power-saving-off"],
  "win.startup.automatic-sign-in": { state: "unknown", reason: { kind: "error", detail: "the registry key could not be opened (sample)" } },
};

export async function samples(root) {
  const items = await loadItems(root);
  const usb = items.get("win.power.usb-selective-suspend").title;
  return [
    { name: "should-change", look: build(items, shouldChange) },
    { name: "should-change-open", look: build(items, shouldChange), open: usb },
    { name: "all-set", look: build(items, allSet) },
    { name: "some-unknown", look: build(items, someUnknown) },
    {
      name: "problem",
      look: { pc: PC, os: "Windows 11", summary: { total: 0, shouldChange: 0, unknown: 0, byHand: 0, notApplicable: 0 }, rows: [], problem: "the item definitions break the rules:\nsample.json: not JSON (sample)" },
    },
  ];
}
