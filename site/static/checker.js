// Checks a network plan in this browser with the fibreplan WebAssembly module.
//
// Nothing is sent: the module imports nothing, so it cannot reach the network, and the page's policy forbids
// connections to other servers. Report text is only ever inserted as text (textContent), never as HTML.
"use strict";

const form = document.getElementById("checker");
const drop = document.getElementById("drop");
const input = form.elements.files;
const beforeInput = form.elements.before;
const result = document.getElementById("result");
// The page's language decides the report's: 0 German, 1 English. Findings come rendered from the module; only the
// words around them are here.
const english = document.documentElement.lang === "en";
const WORDS = english
  ? { error: "Error", warning: "Warning", object: "object", at: "at", more: (n) => ` and ${n} more`,
      unreadable: "Not readable", choose: "Choose an edition, a phase and at least one file.",
      failed: "Check failed", checking: "Checking …" }
  : { error: "Fehler", warning: "Hinweis", object: "Objekt", at: "bei", more: (n) => ` und ${n} weitere`,
      unreadable: "Nicht lesbar", choose: "Bitte Version, Phase und mindestens eine Datei wählen.",
      failed: "Prüfung nicht möglich", checking: "Prüfe …" };
let loading = null;
let files = [];
let before = [];

// The module's exports, fetched once; a failed fetch is tried again on the next check.
function load() {
  loading ??= (async () => {
    const response = await fetch(form.dataset.wasm);
    if (!response.ok) throw new Error(`fibreplan.wasm: ${response.status}`);
    const { instance } = await WebAssembly.instantiate(await response.arrayBuffer(), {});
    return instance.exports;
  })().catch((error) => {
    loading = null;
    throw error;
  });
  return loading;
}

// Copies bytes into the module's memory; the view is made after alloc, which may grow the memory.
function write(m, bytes) {
  const ptr = m.alloc(bytes.length);
  new Uint8Array(m.memory.buffer, ptr, bytes.length).set(bytes);
  return ptr;
}

// Adds each file to a slot (0 the plan, 1 the previous submission). Of a point cloud, mesh or photo only the head the
// module asks for is read, with the true size: a scan of gigabytes is checked in moments.
async function add(m, slot, list) {
  for (const file of list) {
    const name = new TextEncoder().encode(file.name);
    const namePtr = write(m, name);
    const head = m.head_len(namePtr, name.length);
    const data = new Uint8Array(await (head ? file.slice(0, head) : file).arrayBuffer());
    const dataPtr = write(m, data);
    m.add(slot, namePtr, name.length, dataPtr, data.length, BigInt(file.size));
    m.dealloc(namePtr, name.length);
    m.dealloc(dataPtr, data.length);
  }
}

// Every check starts afresh, the previous submission included: nothing of an earlier check is left in the module.
async function check(edition, phase) {
  const m = await load();
  m.reset();
  await add(m, 0, files);
  await add(m, 1, before);
  const json = take(m, m.check(edition, phase, english ? 1 : 0));
  return { json, geojson: take(m, m.geojson()) };
}

// Reads a string the module hands over as ptr << 32 | len, and frees it.
function take(m, packed) {
  const ptr = Number(packed >> 32n);
  const len = Number(packed & 0xffffffffn);
  const text = new TextDecoder().decode(new Uint8Array(m.memory.buffer, ptr, len).slice());
  m.dealloc(ptr, len);
  return text;
}

function element(tag, text, className) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (className) node.className = className;
  return node;
}

// Findings about a place show where each object is; the same rules as `Rule::is_about_place`.
const PLACES = new Set([
  "LooseEnd", "SeveralConnectionPoints", "HousingMissing", "NotAlongRoute", "NoDuct", "TrenchOverExistingDuct", "OutsideGermany",
  "IdChanged", "NoConnectionPoint",
]);

function place([x, y]) {
  const digits = Math.abs(x) <= 180 && Math.abs(y) <= 90 ? 6 : 2;
  return `${x.toFixed(digits)}, ${y.toFixed(digits)}`;
}

// A download made in this tab: the data never leaves the browser.
function offer(link, text, type) {
  if (link.href) URL.revokeObjectURL(link.href);
  link.href = URL.createObjectURL(new Blob([text], { type }));
}

const counts = element("p", undefined, "counts");
counts.hidden = true;

function render(json, geojson) {
  const summary = document.getElementById("summary");
  const list = document.getElementById("findings");
  list.replaceChildren();
  const report = JSON.parse(json);
  result.hidden = false;
  const download = document.getElementById("download");
  const points = document.getElementById("download-geojson");
  download.hidden = Boolean(report.error);
  points.hidden = Boolean(report.error) || !geojson || JSON.parse(geojson).features.length === 0;
  if (report.error) {
    counts.hidden = true;
    summary.textContent = WORDS.unreadable;
    list.append(element("li", report.error, "error"));
    return;
  }
  summary.textContent = report.summary;
  if (report.countsLine) list.before(counts);
  counts.textContent = report.countsLine ?? "";
  counts.hidden = !report.countsLine;
  for (const f of report.findings) {
    const item = element("li", undefined, f.severity);
    item.append(element("strong", f.severity === "error" ? WORDS.error : WORDS.warning));
    if (f.layer) {
      const where = [f.layer.section, f.layer.title].filter(Boolean).join(" ");
      const file = f.layer.file && f.layer.file !== where ? ` (${f.layer.file})` : "";
      item.append(element("span", ` in ${where || f.layer.file}${file}`, "where"));
    }
    if (f.field) item.append(element("code", f.field));
    item.append(element("p", f.message));
    if (f.features.length) {
      const where = (r) => (PLACES.has(f.rule) && r.position ? ` ${WORDS.at} ${place(r.position)}` : "");
      const shown = f.features
        .slice(0, 20)
        .map((r) => `${WORDS.object} ${r.index + 1}${r.id ? ` (id ${r.id})` : ""}${where(r)}`);
      const more = f.features.length > 20 ? WORDS.more(f.features.length - 20) : "";
      item.append(element("p", shown.join(", ") + more, "objects"));
    }
    list.append(item);
  }
  offer(download, json, "application/json");
  if (!points.hidden) offer(points, geojson, "application/geo+json");
}

function show(id, list) {
  const names = list.map((f) => f.name);
  document.getElementById(id).textContent =
    names.length > 12 ? names.slice(0, 12).join(", ") + WORDS.more(names.length - 12) : names.join(", ");
}

function choose(list) {
  files = list;
  show("files", files);
}

// The files of a drop, folders opened: a dBÜ delivery is often one folder of a scan.
async function dropped(transfer) {
  const entries = Array.from(transfer.items ?? [], (item) => item.webkitGetAsEntry?.()).filter(Boolean);
  if (!entries.length) return Array.from(transfer.files);
  const out = [];
  const walk = async (entry) => {
    if (entry.isFile) {
      out.push(await new Promise((resolve, reject) => entry.file(resolve, reject)));
    } else if (entry.isDirectory) {
      const reader = entry.createReader();
      for (;;) {
        const batch = await new Promise((resolve, reject) => reader.readEntries(resolve, reject));
        if (!batch.length) break;
        for (const child of batch) await walk(child);
      }
    }
  };
  for (const entry of entries) await walk(entry);
  return out.sort((a, b) => a.name.localeCompare(b.name));
}

// Loaded at once, so a check works even when the network is gone after the page opened.
load().catch(() => {});

input.addEventListener("change", () => choose(Array.from(input.files)));
beforeInput.addEventListener("change", () => {
  before = Array.from(beforeInput.files);
  show("before-files", before);
});
for (const type of ["dragenter", "dragover"]) {
  drop.addEventListener(type, (e) => {
    e.preventDefault();
    drop.classList.add("over");
  });
}
for (const type of ["dragleave", "drop"]) {
  drop.addEventListener(type, () => drop.classList.remove("over"));
}
drop.addEventListener("drop", async (e) => {
  e.preventDefault();
  choose(await dropped(e.dataTransfer));
});

form.addEventListener("submit", async (e) => {
  e.preventDefault();
  const edition = Number(form.elements.edition.value);
  const phase = Number(form.elements.phase.value);
  if (!edition || !phase || !files.length) {
    render(JSON.stringify({ error: WORDS.choose }));
    return;
  }
  const button = form.querySelector("button");
  const label = button.textContent;
  button.disabled = true;
  button.textContent = WORDS.checking;
  try {
    const { json, geojson } = await check(edition, phase);
    render(json, geojson);
  } catch (error) {
    render(JSON.stringify({ error: `${WORDS.failed}: ${error.message}` }));
  } finally {
    button.disabled = false;
    button.textContent = label;
  }
});
