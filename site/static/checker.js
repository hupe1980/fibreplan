// Checks a network plan in this browser with the fibreplan WebAssembly module.
//
// Nothing is sent: the module imports nothing, so it cannot reach the network, and the page's policy forbids
// connections to other servers. Report text is only ever inserted as text (textContent), never as HTML.
"use strict";

const form = document.getElementById("checker");
const drop = document.getElementById("drop");
const input = form.elements.files;
const result = document.getElementById("result");
let loading = null;
let files = [];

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

async function check(edition, phase) {
  const m = await load();
  m.reset();
  for (const file of files) {
    const name = new TextEncoder().encode(file.name);
    const data = new Uint8Array(await file.arrayBuffer());
    const namePtr = write(m, name);
    const dataPtr = write(m, data);
    m.add(namePtr, name.length, dataPtr, data.length);
    m.dealloc(namePtr, name.length);
    m.dealloc(dataPtr, data.length);
  }
  const json = take(m, m.check(edition, phase));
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

const PHASES = ["Markterkundung", "Planung", "Zwischennachweis", "Verwendungsnachweis"];
// Findings about a place show where each object is; the same rules as `Rule::is_about_place`.
const PLACES = new Set([
  "LooseEnd", "SeveralConnectionPoints", "HousingMissing", "NotAlongRoute", "NoDuct", "TrenchOverExistingDuct", "OutsideGermany",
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
    summary.textContent = "Nicht lesbar";
    list.append(element("li", report.error, "error"));
    return;
  }
  const hints = report.warnings === 1 ? "Hinweis" : "Hinweise";
  summary.textContent =
    `GIS-NB ${report.edition}, Phase ${report.phase} (${PHASES[report.phase - 1]}): ` +
    `${report.errors} Fehler, ${report.warnings} ${hints}`;
  for (const f of report.findings) {
    const item = element("li", undefined, f.severity);
    item.append(element("strong", f.severity === "error" ? "Fehler" : "Hinweis"));
    if (f.layer) {
      const where = [f.layer.section, f.layer.title].filter(Boolean).join(" ");
      const file = f.layer.file && f.layer.file !== where ? ` (${f.layer.file})` : "";
      item.append(element("span", ` in ${where || f.layer.file}${file}`, "where"));
    }
    if (f.field) item.append(element("code", f.field));
    item.append(element("p", f.message));
    if (f.features.length) {
      const where = (r) => (PLACES.has(f.rule) && r.position ? ` bei ${place(r.position)}` : "");
      const shown = f.features
        .slice(0, 20)
        .map((r) => `Objekt ${r.index + 1}${r.id ? ` (id ${r.id})` : ""}${where(r)}`);
      const more = f.features.length > 20 ? ` und ${f.features.length - 20} weitere` : "";
      item.append(element("p", shown.join(", ") + more, "objects"));
    }
    list.append(item);
  }
  offer(download, json, "application/json");
  if (!points.hidden) offer(points, geojson, "application/geo+json");
}

function choose(list) {
  files = Array.from(list);
  document.getElementById("files").textContent = files.map((f) => f.name).join(", ");
}

// Loaded at once, so a check works even when the network is gone after the page opened.
load().catch(() => {});

input.addEventListener("change", () => choose(input.files));
for (const type of ["dragenter", "dragover"]) {
  drop.addEventListener(type, (e) => {
    e.preventDefault();
    drop.classList.add("over");
  });
}
for (const type of ["dragleave", "drop"]) {
  drop.addEventListener(type, () => drop.classList.remove("over"));
}
drop.addEventListener("drop", (e) => {
  e.preventDefault();
  choose(e.dataTransfer.files);
});

form.addEventListener("submit", async (e) => {
  e.preventDefault();
  const edition = Number(form.elements.edition.value);
  const phase = Number(form.elements.phase.value);
  if (!edition || !phase || !files.length) {
    render(JSON.stringify({ error: "Bitte Version, Phase und mindestens eine Datei wählen." }));
    return;
  }
  const button = form.querySelector("button");
  button.disabled = true;
  button.textContent = "Prüfe …";
  try {
    const { json, geojson } = await check(edition, phase);
    render(json, geojson);
  } catch (error) {
    render(JSON.stringify({ error: `Prüfung nicht möglich: ${error.message}` }));
  } finally {
    button.disabled = false;
    button.textContent = "Prüfen";
  }
});
