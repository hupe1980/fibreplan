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
      failed: "Check failed", checking: "Checking …", show: "on the map",
      rest: (n) => `show ${n} more of this kind` }
  : { error: "Fehler", warning: "Hinweis", object: "Objekt", at: "bei", more: (n) => ` und ${n} weitere`,
      unreadable: "Nicht lesbar", choose: "Bitte Version, Phase und mindestens eine Datei wählen.",
      failed: "Prüfung nicht möglich", checking: "Prüfe …", show: "auf der Karte",
      rest: (n) => `${n} weitere dieser Art zeigen` };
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
  for (const { file, path } of list) {
    const name = new TextEncoder().encode(path);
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
  return { json, geojson: take(m, m.geojson()), drawing: bytes(m, m.map()) };
}

function take(m, packed) {
  return new TextDecoder().decode(bytes(m, packed));
}

// Copies out what the module hands over as ptr << 32 | len, and frees it.
function bytes(m, packed) {
  const ptr = Number(packed >> 32n);
  const len = Number(packed & 0xffffffffn);
  const copy = new Uint8Array(m.memory.buffer, ptr, len).slice();
  m.dealloc(ptr, len);
  return copy;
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

// How many findings of one key, layer and field are listed before a button shows the rest, as in the text report.
const SHOWN_OF_A_KIND = 10;

function finding(f, number) {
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
  if (map.has(number)) {
    const button = element("button", WORDS.show);
    button.type = "button";
    button.addEventListener("click", () => map.show(number));
    item.append(button);
  }
  return item;
}

// The findings in their order, ten of a kind; `items` holds the element of each finding once it is listed.
let items = [];
function listFindings(list, findings) {
  items = [];
  const kinds = new Map();
  findings.forEach((f, number) => {
    const key = JSON.stringify([f.key, f.layer, f.field]);
    const kind = kinds.get(key) ?? { shown: 0, rest: [], more: null };
    kinds.set(key, kind);
    if (kind.shown < SHOWN_OF_A_KIND) {
      kind.shown += 1;
      items[number] = finding(f, number);
      list.append(items[number]);
      return;
    }
    if (!kind.more) {
      kind.more = element("li", undefined, f.severity);
      const button = element("button");
      button.type = "button";
      kind.open = () => {
        kind.more.replaceWith(...kind.rest.map((n) => (items[n] = finding(findings[n], n))));
      };
      button.addEventListener("click", kind.open);
      kind.more.append(button);
      list.append(kind.more);
    }
    kind.rest.push(number);
    items[number] = kind;
    kind.more.firstChild.textContent = WORDS.rest(kind.rest.length);
  });
}

// Shows a finding in the list, unfolding its kind when it is folded.
function reveal(number) {
  if (items[number].open) items[number].open();
  for (const item of document.querySelectorAll(".findings .chosen")) item.classList.remove("chosen");
  items[number].classList.add("chosen");
  items[number].scrollIntoView({ block: "center" });
}

// The plan and the places of the findings on a canvas, drawn here from the module's numbers: no map service is asked.
const map = (() => {
  const figure = document.getElementById("map");
  const canvas = figure.querySelector("canvas");
  const context = canvas.getContext("2d");
  const NAMES = ["--site", "--trench", "--duct", "--connection", "--line"];
  // x is scaled by the cosine of the latitude, so distances look the same in both directions.
  let paths, marks, placed, corner, squeeze, all, view, chosen;

  const flat = ([x, y]) => [(x - corner[0]) * squeeze, y - corner[1]];
  const box = (points) => {
    const b = [Infinity, Infinity, -Infinity, -Infinity];
    for (const [x, y] of points) {
      b[0] = Math.min(b[0], x); b[1] = Math.min(b[1], y); b[2] = Math.max(b[2], x); b[3] = Math.max(b[3], y);
    }
    return b;
  };

  // The view that holds a box: its middle and the pixels per unit, no closer than about 50 m across.
  function fit([x0, y0, x1, y1]) {
    const room = 0.8 * Math.min(canvas.clientWidth / Math.max(x1 - x0, all.least),
                                canvas.clientHeight / Math.max(y1 - y0, all.least));
    view = { x: (x0 + x1) / 2, y: (y0 + y1) / 2, scale: room };
    draw();
  }

  function draw() {
    if (!view || figure.hidden) return;
    const ratio = window.devicePixelRatio || 1;
    const [w, h] = [canvas.clientWidth, canvas.clientHeight];
    if (canvas.width !== Math.round(w * ratio) || canvas.height !== Math.round(h * ratio)) {
      canvas.width = Math.round(w * ratio);
      canvas.height = Math.round(h * ratio);
    }
    const style = getComputedStyle(figure);
    const colour = (name) => style.getPropertyValue(name).trim();
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.clearRect(0, 0, canvas.width, canvas.height);
    const s = view.scale * ratio;
    context.setTransform(s, 0, 0, -s, canvas.width / 2 - view.x * s, canvas.height / 2 + view.y * s);
    context.lineCap = context.lineJoin = "round";
    // Trenches widest and lowest, cables thinnest on top, so layers on one line are all seen.
    for (const [kind, width] of [[4, 1.5], [1, 7], [2, 4], [3, 1.5], [0, 6]]) {
      context.strokeStyle = colour(NAMES[kind]);
      context.lineWidth = width / view.scale;
      context.stroke(paths[kind]);
    }
    context.setTransform(ratio, 0, 0, ratio, 0, 0);
    for (const mark of marks) {
      const [x, y] = screen(mark.at);
      if (x < -20 || y < -20 || x > w + 20 || y > h + 20) continue;
      context.beginPath();
      context.arc(x, y, mark.number === chosen ? 12 : 8, 0, 2 * Math.PI);
      context.strokeStyle = colour(mark.error ? "--err" : "--warn");
      context.lineWidth = mark.number === chosen ? 4 : 2.5;
      context.stroke();
    }
  }

  const screen = ([x, y]) => [
    canvas.clientWidth / 2 + (x - view.x) * view.scale, canvas.clientHeight / 2 - (y - view.y) * view.scale,
  ];

  // Zooms by a factor around a place on the canvas, its middle by default.
  function zoom(factor, px = canvas.clientWidth / 2, py = canvas.clientHeight / 2) {
    const scale = Math.min(Math.max(view.scale * factor, all.scale / 8), 5000 / all.least);
    const [dx, dy] = [px - canvas.clientWidth / 2, py - canvas.clientHeight / 2];
    view.x += dx / view.scale - dx / scale;
    view.y -= dy / view.scale - dy / scale;
    view.scale = scale;
    draw();
  }

  function load(bytes, findings) {
    view = undefined;
    marks = [];
    placed = new Set();
    figure.hidden = bytes.length === 0;
    if (figure.hidden) return;
    const data = new DataView(bytes.buffer);
    corner = [data.getFloat64(0, true), data.getFloat64(8, true)];
    const degrees = Math.abs(corner[0]) <= 180 && Math.abs(corner[1]) <= 90;
    squeeze = degrees ? Math.cos((corner[1] * Math.PI) / 180) : 1;
    paths = NAMES.map(() => new Path2D());
    // A stray position far off, such as 0, 0, must not shrink the plan to a dot: the view holds what lies in Germany.
    const [near, any] = [[Infinity, Infinity, -Infinity, -Infinity], [Infinity, Infinity, -Infinity, -Infinity]];
    const grow = (b, x, y) => {
      if (x < b[0]) b[0] = x;
      if (y < b[1]) b[1] = y;
      if (x > b[2]) b[2] = x;
      if (y > b[3]) b[3] = y;
    };
    for (let at = 16; at < bytes.length; ) {
      const [kind, n] = [data.getUint32(at, true), data.getUint32(at + 4, true)];
      at += 8;
      const path = paths[kind];
      for (let i = 0; i < n; i++, at += 8) {
        const [dx, y] = [data.getFloat32(at, true), data.getFloat32(at + 4, true)];
        const x = dx * squeeze;
        const [lon, lat] = [corner[0] + dx, corner[1] + y];
        grow(any, x, y);
        if (lon > 5 && lon < 16 && lat > 47 && lat < 56) grow(near, x, y);
        if (kind === 0 || i === 0) path.moveTo(x, y);
        if (kind === 0 || i > 0) path.lineTo(x, y);
      }
    }
    findings.forEach((f, number) => {
      for (const r of f.features) {
        if (!r.position) continue;
        marks.push({ number, at: flat(r.position), error: f.severity === "error" });
        placed.add(number);
      }
    });
    chosen = undefined;
    all = { box: near[0] <= near[2] ? near : any, least: degrees ? 0.0005 : 50, scale: 1 };
    fit(all.box);
    all.scale = view.scale;
  }

  // Dragging moves the map, two fingers zoom it, and a click on a mark chooses its finding.
  const pointers = new Map();
  let moved = 0;
  canvas.addEventListener("pointerdown", (e) => {
    canvas.setPointerCapture(e.pointerId);
    pointers.set(e.pointerId, [e.offsetX, e.offsetY]);
    if (pointers.size === 1) moved = 0;
  });
  canvas.addEventListener("pointermove", (e) => {
    const last = pointers.get(e.pointerId);
    if (!last) return;
    const now = [e.offsetX, e.offsetY];
    const other = [...pointers].find(([id]) => id !== e.pointerId)?.[1];
    pointers.set(e.pointerId, now);
    moved += Math.hypot(now[0] - last[0], now[1] - last[1]);
    view.x -= (now[0] - last[0]) / view.scale / pointers.size;
    view.y += (now[1] - last[1]) / view.scale / pointers.size;
    if (other) {
      const apart = (p) => Math.max(Math.hypot(p[0] - other[0], p[1] - other[1]), 1);
      zoom(apart(now) / apart(last), (now[0] + other[0]) / 2, (now[1] + other[1]) / 2);
    } else {
      draw();
    }
  });
  canvas.addEventListener("pointercancel", (e) => pointers.delete(e.pointerId));
  canvas.addEventListener("pointerup", (e) => {
    const single = pointers.size === 1;
    if (!pointers.delete(e.pointerId) || !single || moved > 5) return;
    const away = (m) => {
      const [x, y] = screen(m.at);
      return Math.hypot(x - e.offsetX, y - e.offsetY);
    };
    let [best, least] = [undefined, 14];
    for (const mark of marks) if (away(mark) < least) [best, least] = [mark, away(mark)];
    if (!best) return;
    chosen = best.number;
    draw();
    reveal(chosen);
  });
  // The wheel scrolls the page unless the map has the focus or Ctrl is held, as a pinch on a touchpad reports.
  canvas.addEventListener("wheel", (e) => {
    if (!e.ctrlKey && document.activeElement !== canvas) return;
    e.preventDefault();
    zoom(Math.exp(-e.deltaY * (e.ctrlKey ? 0.01 : 0.002)), e.offsetX, e.offsetY);
  }, { passive: false });
  canvas.addEventListener("keydown", (e) => {
    const step = { ArrowLeft: [-60, 0], ArrowRight: [60, 0], ArrowUp: [0, 60], ArrowDown: [0, -60] }[e.key];
    const factor = { "+": 1.6, "=": 1.6, "-": 0.625 }[e.key];
    if (!step && !factor) return;
    e.preventDefault();
    if (factor) return zoom(factor);
    view.x += step[0] / view.scale;
    view.y += step[1] / view.scale;
    draw();
  });
  for (const button of figure.querySelectorAll("[data-zoom]")) {
    const factor = Number(button.dataset.zoom);
    button.addEventListener("click", () => (factor ? zoom(factor) : fit(all.box)));
  }
  new ResizeObserver(draw).observe(canvas);
  window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", draw);

  return {
    load,
    has: (number) => placed.has(number),
    show(number) {
      chosen = number;
      fit(box(marks.filter((m) => m.number === number).map((m) => m.at)));
      canvas.scrollIntoView({ block: "center" });
    },
  };
})();

function render(json, geojson, drawing = new Uint8Array()) {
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
    map.load(drawing, []);
    list.append(element("li", report.error, "error"));
    return;
  }
  summary.textContent = report.summary;
  if (report.countsLine) list.before(counts);
  counts.textContent = report.countsLine ?? "";
  counts.hidden = !report.countsLine;
  map.load(drawing, report.findings);
  listFindings(list, report.findings);
  offer(download, json, "application/json");
  if (!points.hidden) offer(points, geojson, "application/geo+json");
}

function show(id, list) {
  const names = list.map(({ file }) => file.name);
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
  if (!entries.length) return chosen(transfer.files);
  const out = [];
  const walk = async (entry) => {
    if (entry.isFile) {
      // The path tells the parts of two Shapefiles of the same name apart.
      out.push({ file: await new Promise((resolve, reject) => entry.file(resolve, reject)), path: entry.fullPath });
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
  return out.sort((a, b) => a.path.localeCompare(b.path));
}

const chosen = (list) => Array.from(list, (file) => ({ file, path: file.name }));

// Loaded at once, so a check works even when the network is gone after the page opened.
load().catch(() => {});

input.addEventListener("change", () => choose(chosen(input.files)));
beforeInput.addEventListener("change", () => {
  before = chosen(beforeInput.files);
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
    const { json, geojson, drawing } = await check(edition, phase);
    render(json, geojson, drawing);
  } catch (error) {
    render(JSON.stringify({ error: `${WORDS.failed}: ${error.message}` }));
  } finally {
    button.disabled = false;
    button.textContent = label;
  }
});
