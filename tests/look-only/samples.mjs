// 撮影に使う、見本用の架空の結果。製品には入らない（CI で dist に架空の名前がないことを確かめている）。
// 形は src-tauri/src/look.rs の Look と同じ。題・理由・根拠は items/windows の定義から取り、値と状態だけを架空にする。
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";

const PC = "Streaming PC 01";
/** 窓で使う組の名前と、定義の profiles の名前 */
const USES = [
  ["streamer", "streamer"],
  ["videoPlayout", "video-playout"],
  ["audioPlayout", "audio-playout"],
];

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
    // 選んで変えられるか（look.rs と同じ決め方：変えたほうがよく、自動で変える項目で、会社の管理でなく、機材ごとでない）
    canChange: spec.state === "shouldChange" && item.apply.kind !== "manual" && !spec.managed && !spec.devices,
    devices: [],
    sources: item.source.map((s) => ({ url: s.url, checked: s.checked, says: s.says })),
    steps: item.apply.kind === "manual" ? item.apply.steps : null,
    canCheck: item.read.kind !== "none",
    // 組の値が null でない組（look.rs と同じ）
    uses: USES.filter(([, key]) => item.want.profiles[key] !== null).map(([use]) => use),
    picks: [],
    // Livenest が変えたあとで、配信向けでなくなった（設計書 6.1）
    drift: spec.drift ? { time: spec.drift.time, after: text(item, spec.drift.after) } : null,
  };
  // 組を選んだときにスイッチを入れる組（中核の chosen_for_use と同じ決め方：組に入り、選んで変えられる）
  base.picks = base.canChange ? base.uses : [];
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
  return { pc: PC, os: "Windows 11", summary: summarize(rows), rows, problem: null, changes: true };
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
  "win.service.print-spooler-off": { state: "set", value: "disabled" },
  "win.service.search-indexing-off": { state: "set", value: "disabled" },
  "win.service.telemetry-off": { state: "set", value: "disabled" },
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
  "win.service.print-spooler-off": { state: "shouldChange", value: "automatic" },
  "win.service.search-indexing-off": { state: "shouldChange", value: "automatic-delayed" },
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

// ---- 変える・記録・元に戻す（イシュー #11。見本 N3・N6〜N9） ----

const SLEEP = "win.power.sleep-never-ac";
const FAST = "win.power.fast-startup-off";
const SAVER = "win.screen.screen-saver-off";
const USB = "win.power.usb-selective-suspend";

const toChange = {
  ...allSet,
  [USB]: { state: "shouldChange", value: 1 },
  [SLEEP]: { state: "shouldChange", value: 1800 },
  [FAST]: { state: "shouldChange", value: 1 },
  [SAVER]: { state: "shouldChange", value: true },
};

/** 確かめの画面（change.rs の ConfirmView と同じ形）。 */
function confirmView(items, ids, now) {
  return {
    rows: ids.map((id) => {
      const item = items.get(id);
      return {
        id,
        title: item.title,
        now: text(item, now[id]),
        after: text(item, item.want.value),
        risk: item.risk,
        restart: item.needs.restart === "none" ? "none" : item.needs.restart === "sign-out" ? "signOut" : "restart",
        needsAdmin: item.needs.admin.apply,
        seen: now[id],
      };
    }),
    refused: [],
    restart: "none",
  };
}

function resultRow(items, id, fate, before, now) {
  const item = items.get(id);
  return { id, title: item.title, fate, before: before === undefined ? null : text(item, before), now: now === undefined ? null : text(item, now) };
}

function sessionItem(items, id, before, after, result) {
  const item = items.get(id);
  return { id, title: item.title, before: text(item, before), after: text(item, after), result };
}

/** 記録の時刻。今日の 10:12 と、11 月 12 日の 16:40（その PC の時刻）を、協定世界時で書く。 */
function at(month, day, hour, minute, today = false) {
  const now = new Date();
  const d = today ? new Date(now.getFullYear(), now.getMonth(), now.getDate(), hour, minute) : new Date(now.getFullYear(), month - 1, day, hour, minute);
  return d.toISOString();
}

function recordView(items) {
  return {
    problems: [],
    sessions: [
      {
        place: "user",
        id: "change-sample-2",
        time: at(0, 0, 10, 12, true),
        action: "change",
        canPutBack: true,
        items: [sessionItem(items, USB, 1, 0, "changed"), sessionItem(items, SLEEP, 1800, 0, "changed"), sessionItem(items, SAVER, true, false, "changed")],
      },
      {
        place: "machine",
        id: "change-sample-1",
        time: at(11, 12, 16, 40),
        action: "change",
        canPutBack: true,
        items: [sessionItem(items, "win.power.display-never-off-ac", 600, 0, "changed"), sessionItem(items, FAST, 1, 0, "changed")],
      },
    ],
  };
}

function putBackView(items, sleepState = "conflict") {
  const row = (id, state, after, before, now, plan = null) => {
    const item = items.get(id);
    return { id, title: item.title, state, after: text(item, after), before: text(item, before), now: now === null ? null : text(item, now), seen: now, plan };
  };
  const sleep =
    sleepState === "otherPlan"
      ? row(SLEEP, "otherPlan", 0, 1800, null, { recorded: "バランス", now: "高パフォーマンス" })
      : row(SLEEP, "conflict", 0, 1800, 3600);
  return {
    place: "user",
    session: "change-sample-2",
    time: at(0, 0, 10, 12, true),
    rows: [row(USB, "ready", 0, 1, 0), sleep, row(SAVER, "ready", false, true, false)],
  };
}

// ---- 用途の組と手で行う項目（イシュー #12。見本 N10〜N12） ----

const DISPLAY = "win.power.display-never-off-ac";
const SCALE = "win.screen.scale-100";
const HOURS = "win.update.active-hours";

const forUse = {
  ...allSet,
  [DISPLAY]: { state: "shouldChange", value: 600 },
  [SLEEP]: { state: "shouldChange", value: 1800 },
  [SAVER]: { state: "shouldChange", value: true },
  [SCALE]: { state: "set", devices: [{ key: "\\\\.\\DISPLAY1", label: "\\\\.\\DISPLAY1", state: "set", value: 100 }] },
};

const scaleToFix = {
  ...forUse,
  [SCALE]: shouldChange[SCALE],
};

const L = (en, ja) => ({ en, ja });
const pick = (ids) => ids.map((id) => ({ switch: id }));

export async function samples(root) {
  const items = await loadItems(root);
  const usb = items.get("win.power.usb-selective-suspend").title;
  const titleOf = (id) => items.get(id).title;
  const chosen = [SLEEP, FAST, SAVER];
  const look = build(items, toChange);
  const answers = {
    look,
    prepare_change: confirmView(items, chosen, { [SLEEP]: 1800, [FAST]: 1, [SAVER]: true }),
    record: recordView(items),
    prepare_put_back: putBackView(items),
  };
  const toConfirm = [...pick(chosen), { click: L("Change these 3", "この 3 つを変える") }];
  const toChangeRun = [...toConfirm, { click: L("Change these 3", "この 3 つを変える") }];
  const toRecord = [{ click: L("What Livenest changed", "変えた記録") }];
  const toPutBack = [...toRecord, { click: L("Put these back", "これらを元に戻す"), nth: 0, loose: true }];
  const flow = [
    { name: "change-chosen", answers, steps: pick(chosen) },
    { name: "change-confirm", answers, steps: toConfirm },
    {
      name: "change-result-partial",
      answers: {
        ...answers,
        change: {
          action: "change",
          rows: [
            resultRow(items, SLEEP, { kind: "failed", failure: { kind: "notChanged", detail: "Access is denied. (os error 5)" } }, 1800, 1800),
            resultRow(items, FAST, { kind: "done" }, 1, 0),
            resultRow(items, SAVER, { kind: "done" }, true, false),
          ],
          stopped: null,
          restart: "none",
        },
      },
      steps: toChangeRun,
    },
    {
      name: "change-result-declined",
      answers: {
        ...answers,
        change: {
          action: "change",
          rows: [
            resultRow(items, SLEEP, { kind: "failed", failure: { kind: "stopped" } }, 1800, 1800),
            resultRow(items, FAST, { kind: "failed", failure: { kind: "permissionNotGiven", code: 1223 } }, 1, 1),
            resultRow(items, SAVER, { kind: "failed", failure: { kind: "stopped" } }, true, true),
          ],
          stopped: { kind: "permissionNotGiven", code: 1223 },
          restart: "none",
        },
      },
      steps: toChangeRun,
    },
    {
      name: "report-saved",
      answers: { ...answers, export_report: "C:\\Users\\Sample\\Documents\\Livenest-report-Streaming-PC-01-20261204.html" },
      steps: [{ click: L("Write a report", "報告を書き出す") }],
    },
    { name: "record", answers, steps: toRecord },
    { name: "record-empty", answers: { ...answers, record: { problems: [], sessions: [] } }, steps: toRecord },
    { name: "put-back-conflict", answers, steps: toPutBack },
    {
      name: "put-back-result",
      answers: {
        ...answers,
        put_back: {
          action: "putBack",
          rows: [
            resultRow(items, USB, { kind: "done" }, 0, 1),
            resultRow(items, SLEEP, { kind: "done" }, 3600, 1800),
            resultRow(items, SAVER, { kind: "done" }, false, true),
          ],
          stopped: null,
          restart: "none",
        },
      },
      steps: [...toPutBack, { switch: SLEEP }, { click: L("Put back 3", "3 つを元に戻す") }],
    },
    // 1項目ずつ戻す（設計書 6.4）：戻せる項目のスイッチを切ると、その項目は戻さない
    { name: "put-back-pick", answers, steps: [...toPutBack, { switch: USB, on: false }] },
    {
      name: "put-back-result-pick",
      answers: {
        ...answers,
        put_back: {
          action: "putBack",
          rows: [
            resultRow(items, USB, { kind: "skipped", why: "notChosen" }, 0, 0),
            resultRow(items, SLEEP, { kind: "skipped", why: "conflictKept" }, 3600, 3600),
            resultRow(items, SAVER, { kind: "done" }, false, true),
          ],
          stopped: null,
          restart: "none",
        },
      },
      steps: [...toPutBack, { switch: USB, on: false }, { click: L("Put back this one", "1 つを元に戻す") }],
    },
    // 変えたときと別の電源プランが有効なとき（イシュー #50）。その項目は戻さない
    { name: "put-back-other-plan", answers: { ...answers, prepare_put_back: putBackView(items, "otherPlan") }, steps: toPutBack },
    {
      name: "put-back-result-other-plan",
      answers: {
        ...answers,
        prepare_put_back: putBackView(items, "otherPlan"),
        put_back: {
          action: "putBack",
          rows: [
            resultRow(items, USB, { kind: "done" }, 0, 1),
            resultRow(items, SLEEP, { kind: "failed", failure: { kind: "otherPlan", recorded: "バランス", now: "高パフォーマンス" } }),
            resultRow(items, SAVER, { kind: "done" }, false, true),
          ],
          stopped: null,
          restart: "none",
        },
      },
      steps: [...toPutBack, { click: L("Put back 2", "2 つを元に戻す") }],
    },
  ];
  const video = { click: L("Video playback", "映像送出機") };
  const useLook = build(items, forUse);
  const uses = [
    { name: "use-chosen", answers: { look: useLook }, steps: [video, { switch: SAVER, on: false }] },
    { name: "use-steps", answers: { look: useLook }, steps: [video], open: items.get(HOURS).title },
    { name: "use-steps-check", answers: { look: build(items, scaleToFix) }, steps: [video], open: items.get(SCALE).title },
  ];
  return [
    ...flow,
    ...uses,
    { name: "should-change", look: build(items, shouldChange) },
    { name: "should-change-open", look: build(items, shouldChange), open: usb },
    // サービスの項目（開始の種類を変える。設計書 5.2）と、出力の RGB の範囲（手で行う）
    { name: "service-open", look: build(items, shouldChange), open: titleOf("win.service.print-spooler-off") },
    { name: "rgb-range-open", look: build(items, shouldChange), open: titleOf("win.screen.output-range-matches-display") },
    { name: "all-set", look: build(items, allSet) },
    // Livenest が変えたあとで戻った項目（Windows の更新などで。理由は Livenest には分からない）
    {
      name: "went-back",
      look: build(items, {
        ...allSet,
        [DISPLAY]: { state: "shouldChange", value: 600, drift: { time: at(11, 28, 21, 40), after: 0 } },
        [SLEEP]: { state: "shouldChange", value: 1800, drift: { time: at(11, 28, 21, 40), after: 0 } },
      }),
    },
    { name: "some-unknown", look: build(items, someUnknown) },
    {
      name: "problem",
      look: { pc: PC, os: "Windows 11", summary: { total: 0, shouldChange: 0, unknown: 0, byHand: 0, notApplicable: 0 }, rows: [], problem: "the item definitions break the rules:\nsample.json: not JSON (sample)", changes: false },
    },
  ];
}
