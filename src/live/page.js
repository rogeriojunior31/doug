// The live page: follows the files `doug live` watches, plays their clips, compares versions and
// keeps the notes a person leaves on a pixel.
"use strict";
const $ = (id) => document.getElementById(id);
const TOKEN = document.querySelector("meta[name=doug]").content;
const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;

let files = { files: [], latest: null };
let file = null; // the file shown
let rev = null; // its revision shown
let state = null; // its answer from /api/state
let old = null; // the version compared with
let at = { key: null, frame: 0 }; // the strip shown, and its frame
let pin = null; // what a note is about: { key, frame, to, cells: Set of "x,y", strokes }
let hover = null; // the pixel under the brush
let playing = !calm, left = 0, last = 0, zoom = 0; // zoom 0 fits
let shown = 8; // the enlargement in use
let win = { x: 0, y: 0, w: 1, h: 1 }; // the part of the canvas on the stage

const key = (s) => (s.drawing ? "d:" : "c:") + s.name;
const strips = () => state?.drawn?.strips ?? [];
const strip = () => strips().find((s) => key(s) === at.key);
const el = (tag, set = {}, ...kids) => { const e = Object.assign(document.createElement(tag), set); e.append(...kids); return e; };
const icon = (name) => {
  const ns = "http://www.w3.org/2000/svg", s = document.createElementNS(ns, "svg"), u = document.createElementNS(ns, "use");
  u.setAttribute("href", "#i-" + name); s.append(u); return s;
};
const clock = (ms) => new Date(ms).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
const waiting = () => (state?.notes ?? []).filter((n) => !n.answer);
const last_ = (n) => n.to ?? n.frame;
const here = (n) => (n.drawing ? "d:" : "c:") + n.strip === at.key && n.frame <= at.frame && at.frame <= last_(n);
const count = (n) => (n.area ?? []).reduce((t, r) => t + r[2] - r[1] + 1, 0);
const place = (n) => (n.drawing ? `Drawing ${n.strip}` : last_(n) > n.frame ? `${n.strip}, frames ${n.frame} to ${last_(n)}` : `${n.strip}, frame ${n.frame}`) + (count(n) ? `, ${count(n)} ${count(n) === 1 ? "pixel" : "pixels"}` : "");

async function ask(path, body) {
  const r = await fetch(path, body ? { method: "POST", headers: { "X-Doug": TOKEN }, body: JSON.stringify(body) } : {});
  const j = await r.json();
  if (!r.ok) throw new Error(j.error || r.statusText);
  return j;
}

// Decodes every strip's sheet, so that a frame is a copy of a part of it.
async function decode(s) {
  await Promise.all((s?.drawn?.strips ?? []).map(async (t) => { t.img = new Image(); t.img.src = t.png; await t.img.decode(); t.box = box(t); }));
  return s;
}
// The part of its pictures a strip ever draws on: small pictures show only that.
function box(t) {
  const c = el("canvas", { width: t.w, height: t.h }).getContext("2d", { willReadFrequently: true });
  for (let k = 0; k < t.frames.length; k++) paint(c, t, k);
  const p = c.getImageData(0, 0, t.w, t.h).data;
  let x0 = t.w, y0 = t.h, x1 = -1, y1 = -1;
  for (let y = 0; y < t.h; y++) for (let x = 0; x < t.w; x++) if (p[(y * t.w + x) * 4 + 3]) { x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = y; }
  return x1 < 0 ? [0, 0, t.w, t.h] : [x0, y0, x1 - x0 + 1, y1 - y0 + 1];
}
function paint(c, s, k, alpha = 1) {
  c.globalAlpha = alpha;
  c.drawImage(s.img, (k % s.cols) * s.w, Math.floor(k / s.cols) * s.h, s.w, s.h, 0, 0, s.w, s.h);
  c.globalAlpha = 1;
}
function thumb(s, k = 0) {
  const [x, y, w, h] = s.box, e = el("canvas", { width: w, height: h }), c = e.getContext("2d");
  c.translate(-x, -y);
  paint(c, s, k);
  return e;
}

// ---- following the files

let busy = false, again = false;
async function refresh() {
  if (busy) { again = true; return; }
  busy = true;
  try {
    do {
      again = false;
      const was = files.latest;
      files = await ask("/api/files");
      const has = (f) => files.files.some((x) => x.file === f);
      $("empty").hidden = files.files.length > 0;
      document.querySelector("header").classList.toggle("bare", !files.files.length);
      $("work").hidden = files.files.length === 0;
      $("dir").textContent = files.dir;
      list();
      // A draft is not left behind.
      const free = !$("said").value.trim() && !old;
      if (!has(file) || ($("follow").checked && free && files.latest !== was && files.latest !== file)) await open(files.latest);
      else await load();
    } while (again);
    link(true);
  } catch (e) {
    if (e instanceof TypeError) link(false); else problem(e.message);
  } finally { busy = false; }
}
function link(ok) {
  $("link").textContent = ok ? "Live" : "Disconnected. Start doug live again, or ask your agent for the page.";
  $("link").classList.toggle("off", !ok);
}
function list() {
  $("file").replaceChildren(...files.files.map((f) => el("option", { value: f.file, textContent: f.file })));
  $("file").value = file ?? "";
}
async function open(f) {
  if (!f) return;
  file = f; rev = null; state = null; old = null; pin = null; at = { key: null, frame: 0 };
  $("file").value = f;
  await load();
}
async function load() {
  const f = file, now = files.files.find((x) => x.file === f);
  if (!now) return;
  if (now.rev !== rev) $("link").textContent = "Drawing";
  const next = await decode(await ask(`/api/state?file=${encodeURIComponent(f)}`));
  if (file !== f) return;
  const before = state;
  // A file that does not read keeps its last picture.
  if (!next.drawn && before) next.drawn = before.drawn;
  state = next; rev = now.rev;
  link(true);
  settle(before);
  draw();
}
// Chooses what to show after a change: stays, unless something else is what changed.
function settle(before) {
  const png = (s, k) => s?.drawn?.strips.find((t) => key(t) === k)?.png;
  const all = strips();
  for (const t of all) { t.fresh = !!before && png(before, key(t)) !== t.png; t.born = t.fresh && !png(before, key(t)); }
  const clips = all.filter((t) => !t.drawing);
  const changed = clips.find((t) => t.born) ?? (strip()?.fresh ? null : clips.find((t) => t.fresh) ?? all.find((t) => t.fresh));
  const free = $("follow").checked && !pin && !$("said").value.trim();
  if (!strip()) at = { key: null, frame: 0 };
  if (!at.key && all.length) at.key = key(clips[0] ?? all[0]);
  else if (changed && free) at = { key: key(changed), frame: 0 };
  at.frame = Math.min(at.frame, Math.max(0, (strip()?.frames.length ?? 1) - 1));
}

// ---- drawing the page

function draw() {
  problem(state.error ? `${file} does not read right now${state.drawn ? "; this is how it was" : ""}.\n${state.error}` : state.notesError);
  document.title = `${state.drawn?.name ?? file} - doug live`;
  nav(); frames(); notes(); fix(); versions(); stage();
}
function problem(t) { $("error").hidden = !t; $("error").textContent = t || ""; }

function nav() {
  const group = (title, all) => all.length === 0 ? [] : [el("h2", { textContent: title }), el("ul", {}, ...all.map((s) => {
    const b = el("button", { onclick: () => go(key(s), 0) }, thumb(s, Math.floor(s.frames.length / 2)), el("span", { textContent: s.name }));
    // When all of them changed, saying so on each says nothing.
    if (s.fresh && !strips().every((t) => t.fresh)) b.append(el("em", { textContent: s.born ? "New" : "Changed" }));
    b.dataset.key = key(s);
    return el("li", {}, b);
  }))];
  const top = $("strips").scrollTop;
  $("strips").replaceChildren(...group("Clips", strips().filter((s) => !s.drawing)), ...group("Drawings", strips().filter((s) => s.drawing)));
  $("strips").scrollTop = top;
  current();
}
function current() {
  for (const b of $("strips").querySelectorAll("button")) b.setAttribute("aria-current", b.dataset.key === at.key);
  [...$("frames").children].forEach((li, i) => {
    li.firstChild.setAttribute("aria-current", i === at.frame);
    li.firstChild.classList.toggle("in", !!pin && pin.key === at.key && pin.to > pin.frame && pin.frame <= i && i <= pin.to);
  });
}
function frames() {
  const s = strip(), many = !!s && s.frames.length > 1;
  $("frames").hidden = $("transport").hidden = $("onionl").hidden = !many;
  if (!many) { $("frames").replaceChildren(); return; }
  $("frames").replaceChildren(...s.frames.map((f, i) => {
    const b = el("button", { onclick: (e) => { stop(); if (e.shiftKey) span(i); step(i); }, ariaLabel: `Frame ${i}, ${Math.round(f.ms)} ms${f.faults.length ? ", has faults" : ""}` }, thumb(s, i), el("b", { textContent: i }), el("small", { textContent: Math.round(f.ms) }));
    // As wide as it lasts.
    b.style.width = Math.max(46, Math.min(150, f.ms * 0.32)) + "px";
    if (f.faults.length) b.append(el("i", { className: f.faults.some((x) => x.grade === "fail") ? "fail" : "" }));
    if (waiting().some((n) => !n.drawing && n.strip === s.name && n.frame <= i && i <= last_(n))) b.append(el("i", { className: "note" }));
    return el("li", {}, b);
  }));
  current();
}
// The part of the canvas on the stage: what the strip draws on, and a little room.
function part(s, then) {
  const same = then && then.w === s.w && then.h === s.h ? [s, then] : [s], m = 3;
  const x = Math.max(0, Math.min(...same.map((t) => t.box[0])) - m), y = Math.max(0, Math.min(...same.map((t) => t.box[1])) - m);
  return { x, y, w: Math.min(s.w, Math.max(...same.map((t) => t.box[0] + t.box[2])) + m) - x, h: Math.min(s.h, Math.max(...same.map((t) => t.box[1] + t.box[3])) + m) - y };
}
function fits(s, two) {
  const v = $("view"), w = (v.clientWidth - 32 - (two ? 24 : 0)) / (two ? 2 : 1), h = v.clientHeight - 32 - (two ? 28 : 0);
  return Math.max(1, Math.floor(Math.min(w / s.w, h / s.h, 16)));
}
function stage() {
  const s = strip(), then = old?.drawn?.strips.find((t) => key(t) === at.key);
  $("old").hidden = !old;
  $("now").firstElementChild.hidden = !old;
  $("now").hidden = !s;
  if (!s) return;
  win = part(s, then);
  const was = then && (then.w === s.w && then.h === s.h ? win : part(then));
  shown = zoom || Math.min(fits(win, !!old), was ? fits(was, true) : 16);
  $("fit").textContent = shown + "x";
  const size = (c, t) => { c.width = t.w; c.height = t.h; c.style.width = t.w * shown + "px"; c.style.height = t.h * shown + "px"; c.getContext("2d").translate(-t.x, -t.y); };
  const art = $("now").querySelector(".art"), c = (size(art, win), art.getContext("2d"));
  if ($("onion").checked && at.frame > 0) paint(c, s, at.frame - 1, 0.35);
  paint(c, s, at.frame);
  if (old) {
    const a = $("old").querySelector(".art");
    $("old").firstElementChild.textContent = then ? `Version ${old.version}` : `Version ${old.version}: no ${s.name} yet`;
    size(a, was ?? win);
    if (then) paint(a.getContext("2d"), then, Math.min(at.frame, then.frames.length - 1));
  }
  over(s);
  const f = s.frames[at.frame];
  $("where").textContent = s.drawing ? `Drawing ${s.name}, ${s.w} by ${s.h}` : `${s.name}, frame ${at.frame} (0-${s.frames.length - 1}), ${Math.round(f.ms)} ms`;
  aim();
}
// Faults, notes and the pin, over the picture at the screen's own pixels.
function over(s) {
  const o = $("now").querySelector(".over"), d = devicePixelRatio || 1, z = shown * d;
  o.width = win.w * z; o.height = win.h * z; o.style.width = win.w * shown + "px"; o.style.height = win.h * shown + "px";
  const c = o.getContext("2d"), X0 = win.x * z, Y0 = win.y * z;
  c.translate(-X0, -Y0);
  const box = (x, y, color, grow = 0) => {
    const r = [x * z - grow * d, y * z - grow * d, z + 2 * grow * d, z + 2 * grow * d];
    c.lineWidth = 3 * d; c.strokeStyle = "#000"; c.strokeRect(...r);
    c.lineWidth = 1.5 * d; c.strokeStyle = color; c.strokeRect(...r);
  };
  if ($("marks").checked && !playing) for (const f of s.frames[at.frame].faults) for (const [x, y] of f.cells) box(x, y, f.grade === "fail" ? "#ff6b5e" : "#ffd15c");
  // An area: a light tint, and a line where it ends.
  const area = (cells, color) => {
    const line = new Path2D();
    c.fillStyle = color + "40";
    for (const p of cells) {
      const [x, y] = p.split(",").map(Number), has = (dx, dy) => cells.has(`${x + dx},${y + dy}`), X = x * z, Y = y * z;
      c.fillRect(X, Y, z, z);
      if (!has(0, -1)) { line.moveTo(X, Y); line.lineTo(X + z, Y); }
      if (!has(0, 1)) { line.moveTo(X, Y + z); line.lineTo(X + z, Y + z); }
      if (!has(-1, 0)) { line.moveTo(X, Y); line.lineTo(X, Y + z); }
      if (!has(1, 0)) { line.moveTo(X + z, Y); line.lineTo(X + z, Y + z); }
    }
    c.lineCap = "square";
    c.lineWidth = 4 * d; c.strokeStyle = "#000"; c.stroke(line);
    c.lineWidth = 2 * d; c.strokeStyle = color; c.stroke(line);
  };
  for (const n of waiting().filter((n) => here(n) && count(n))) {
    area(new Set(n.area.flatMap(([y, a, b]) => Array.from({ length: b - a + 1 }, (_, i) => `${a + i},${y}`))), "#63e6c0");
    const top = n.area.reduce((a, r) => (r[0] < a[0] || (r[0] === a[0] && r[2] > a[2]) ? r : a));
    const r = 9 * d, x = Math.min(X0 + o.width - r - 1, (top[2] + 1) * z + r), y = Math.max(Y0 + r + 1, top[0] * z - r);
    c.fillStyle = "#0d3b30"; c.beginPath(); c.arc(x, y, r, 0, 7); c.fill();
    c.fillStyle = "#fff"; c.font = `600 ${11 * d}px system-ui`; c.textAlign = "center"; c.textBaseline = "middle"; c.fillText(n.id, x, y + d * 0.5);
  }
  if (pin && pin.key === at.key && pin.frame <= at.frame && at.frame <= pin.to) area(pin.cells, "#ffffff");
  if (hover && !stroke) area(new Set(dab(hover[0], hover[1], s)), "#ffffff");
}

// ---- playing

function stop() { if (playing) { playing = false; buttons(); stage(); } }
function buttons() {
  $("play").replaceChildren(icon(playing ? "pause" : "play"));
  $("play").ariaLabel = playing ? "Pause" : "Play";
}
function step(i) {
  const n = strip()?.frames.length ?? 1;
  at.frame = (i + n) % n; left = strip()?.frames[at.frame].ms ?? 0;
  // A mark stays while other frames are looked at; an empty one follows along.
  if (pin && !pin.cells.size && pin.to === pin.frame) pin.frame = pin.to = at.frame;
  stage(); current();
}
function go(k, frame) { at = { key: k, frame }; left = 0; pin = null; frames(); stage(); current(); }
function tick(t) {
  const past = Math.min(t - last, 100) * Number($("speed").value); last = t;
  const s = strip();
  if (playing && s && s.frames.length > 1 && !document.hidden) {
    left -= past;
    let i = at.frame, turns = 0;
    while (left <= 0 && turns++ < 200) {
      i++;
      // A clip that ends rests before it plays again.
      if (i >= s.frames.length) { i = 0; if (!s.loop) left += 500; }
      left += Math.max(10, s.frames[i].ms);
    }
    if (i !== at.frame) { at.frame = i; stage(); current(); }
  }
  requestAnimationFrame(tick);
}

// ---- notes

const fresh = () => ({ key: at.key, frame: at.frame, to: at.frame, cells: new Set(), strokes: [] });
// A set of pixels as runs: row, first and last column.
function runs(cells) {
  const all = [...cells].map((p) => p.split(",").map(Number)).sort((a, b) => a[1] - b[1] || a[0] - b[0]), out = [];
  for (const [x, y] of all) { const r = out.at(-1); if (r && r[0] === y && r[2] === x - 1) r[2] = x; else out.push([y, x, x]); }
  return out;
}
function noted() {
  const s = strip(), p = pin ?? fresh();
  return { strip: s.name, drawing: s.drawing, frame: p.frame, ...(p.to > p.frame ? { to: p.to } : {}), ...(p.cells.size ? { area: runs(p.cells) } : {}) };
}
function aim() {
  const s = strip(), many = !!s && s.frames.length > 1;
  if (!s) return;
  $("undo").disabled = !pin?.strokes.length;
  $("clear").disabled = !pin?.cells.size;
  $("all").hidden = !many || !pin || (pin.frame === 0 && pin.to === s.frames.length - 1);
  $("one").hidden = !pin || pin.to === pin.frame;
  if (playing && many && !pin) $("pin").replaceChildren("Paint over what is wrong. The clip stops on that frame.");
  else $("pin").replaceChildren(el("b", { textContent: place(noted()) }), pin?.cells.size ? (many && pin.to === pin.frame ? ". Shift+click another frame to cover all between." : "") : ". Paint over what is wrong, or write about all of it.");
}
// The pixels a round brush covers.
function dab(x, y, s) {
  const n = Number($("brush").value), r = n / 2, c = n % 2 ? 0 : 0.5, out = [];
  for (let j = -Math.ceil(r); j <= Math.ceil(r); j++) for (let i = -Math.ceil(r); i <= Math.ceil(r); i++) {
    if (Math.hypot(i - c, j - c) > Math.max(0.1, r - 0.1)) continue;
    if (x + i >= 0 && y + j >= 0 && x + i < s.w && y + j < s.h) out.push(`${x + i},${y + j}`);
  }
  return out;
}
let stroke = null; // the pixels this stroke added, and where the brush was last
const board = $("now").querySelector(".over");
const pixel = (e) => { const r = board.getBoundingClientRect(); return [win.x + Math.floor((e.clientX - r.left) / shown), win.y + Math.floor((e.clientY - r.top) / shown)]; };
function brushTo([x, y]) {
  const s = strip(), [px, py] = stroke.at ?? [x, y], n = Math.max(1, Math.abs(x - px), Math.abs(y - py));
  // A quick hand leaves no gaps.
  for (let k = 0; k <= n; k++) for (const c of dab(Math.round(px + ((x - px) * k) / n), Math.round(py + ((y - py) * k) / n), s)) if (!pin.cells.has(c)) { pin.cells.add(c); stroke.cells.push(c); }
  stroke.at = [x, y];
}
board.onpointerdown = (e) => {
  if (e.button !== 0 || !strip()) return;
  e.preventDefault();
  playing = false; buttons();
  if (pin?.key !== at.key) pin = null;
  pin ??= fresh();
  // Painting on another frame: the note is about both, and those between.
  span(at.frame);
  board.setPointerCapture(e.pointerId);
  stroke = { cells: [], at: null };
  brushTo(pixel(e)); stage(); current();
};
board.onpointermove = (e) => {
  if (stroke) for (const p of e.getCoalescedEvents?.() ?? [e]) brushTo(pixel(p));
  hover = e.pointerType === "touch" ? null : pixel(e);
  if (strip() && (stroke || !playing)) { over(strip()); if (stroke) aim(); }
};
board.onpointerup = board.onpointercancel = () => {
  if (!stroke) return;
  if (stroke.cells.length) pin.strokes.push(stroke.cells);
  stroke = null; stage();
  if (innerWidth > 1000) $("said").focus({ preventScroll: true });
};
board.onpointerleave = () => { hover = null; if (!stroke && strip()) over(strip()); };
// The note covers from its frame to this one.
function span(i) {
  if (pin?.key !== at.key) pin = null;
  pin ??= fresh();
  pin.frame = Math.min(pin.frame, i); pin.to = Math.max(pin.to, i);
}
$("undo").onclick = () => { for (const c of pin.strokes.pop() ?? []) pin.cells.delete(c); stage(); };
$("clear").onclick = () => { pin.cells.clear(); pin.strokes = []; stage(); };
$("all").onclick = () => { stop(); pin ??= fresh(); pin.frame = 0; pin.to = strip().frames.length - 1; stage(); current(); };
$("one").onclick = () => { pin.frame = pin.to = at.frame; stage(); current(); };
$("said").onfocus = () => { if (!pin) { stop(); pin = fresh(); aim(); } };
$("said").onkeydown = (e) => { if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) $("write").requestSubmit(); };
$("write").onsubmit = async (e) => {
  e.preventDefault();
  const said = $("said").value.trim(), s = strip();
  if (!said || !s) { $("said").focus(); return; }
  $("save").disabled = true;
  await act(() => ask("/api/note", { file, ...noted(), text: said, ...(state.current ? { version: state.current } : {}) })
    .then(() => { $("said").value = ""; $("said").blur(); pin = null; }));
  $("save").disabled = false;
};
async function act(what) {
  try { await what(); $("writeerr").hidden = true; await refresh(); }
  catch (e) { $("writeerr").hidden = false; $("writeerr").textContent = e instanceof TypeError ? "Not saved: the page is disconnected. Your text is still here." : `Not saved: ${e.message}.`; }
}
function notes() {
  const all = [...waiting(), ...(state.notes ?? []).filter((n) => n.answer).reverse()];
  $("notes").replaceChildren(...all.map((n) => {
    const li = el("li", {},
      el("button", { className: "jump", type: "button", textContent: place(n), onclick: () => { stop(); if (strips().some((s) => key(s) === (n.drawing ? "d:" : "c:") + n.strip)) { go((n.drawing ? "d:" : "c:") + n.strip, 0); step(n.frame); } } }),
      el("button", { className: "icon", type: "button", ariaLabel: `Remove note ${n.id}`, title: "Remove", onclick: () => act(() => ask("/api/forget", { file, id: n.id })) }, icon("close")),
      el("p", { textContent: n.text }));
    if (n.answer) li.append(el("p", { className: "reply", textContent: `Agent: ${n.answer}` }));
    return li;
  }));
  const w = waiting().length;
  $("tell").hidden = w === 0;
  $("copy").textContent = `Copy: Do my ${w === 1 ? "note" : "notes"} on ${file}`;
}
async function copy(b, t) {
  const was = b.textContent;
  try { await navigator.clipboard.writeText(t); b.textContent = "Copied"; } catch { b.textContent = t; return; }
  setTimeout(() => { if (b.textContent === "Copied") b.textContent = was; }, 1500);
}
$("copy").onclick = (e) => copy(e.target, `Do my ${waiting().length === 1 ? "note" : "notes"} on ${files.dir}/${file} (doug_notes, or doug notes)`);
$("ask").onclick = (e) => copy(e.target, "Draw me a fox in pixel art with doug");

function fix() {
  const all = state.drawn?.todo ?? [];
  $("fix").replaceChildren(...(all.length === 0 ? [el("li", { className: "none", textContent: "Nothing to fix. How it looks is for you to say." })] : all.map((t) => {
    const some = t.where.length ? t.where : t.notes, w = some.slice(0, 3).join("; ") + (some.length > 3 ? `; ${some.length - 3} more` : "");
    const li = el("li", {}, el("b", { className: t.grade, textContent: t.grade === "fail" ? "Fix: " : "Look: " }), el("span", { textContent: t.what }), el("p", { textContent: w + (t.on.length ? ` (${t.on.join(", ")})` : "") }));
    if (t.go) li.append(el("button", { className: "jump", type: "button", textContent: "Show it", onclick: () => { stop(); $("marks").checked = true; go((t.go.drawing ? "d:" : "c:") + t.go.strip, 0); step(t.go.frame); } }));
    return li;
  })));
}

// ---- versions

// `at` keeps the browser from showing a kept picture of another folder's file of the same name.
function versions() {
  const all = state.versions, ol = $("versions"), end = ol.scrollLeft + ol.clientWidth >= ol.scrollWidth - 8;
  const has = new Map([...ol.children].map((li) => [li.dataset.id, li]));
  ol.replaceChildren(...all.map((v) => {
    const id = `${file}\n${v.n}`;
    let li = has.get(id);
    if (!li) {
      li = el("li", {}, el("button", { onclick: () => compare(v.n), title: `Version ${v.n}, ${clock(v.at)}: ${v.what}` }, el("img", { src: `/api/small?file=${encodeURIComponent(file)}&version=${v.n}&at=${v.at}`, alt: `Version ${v.n}`, loading: "lazy" }), el("b", { textContent: v.what }), clock(v.at)));
      li.dataset.id = id;
    }
    li.firstChild.setAttribute("aria-current", old ? old.version === v.n : state.current === v.n);
    return li;
  }));
  if (end) ol.scrollLeft = ol.scrollWidth;
  $("seen").textContent = old ? `Version ${old.version} beside the one of now` : all.length ? "Pick one to compare it with now" : "Each change is kept here from now on";
  $("oldtools").hidden = !old;
}
async function compare(n) {
  if (n === state.current || old?.version === n) { old = null; draw(); return; }
  const f = file;
  try {
    const o = await decode(await ask(`/api/state?file=${encodeURIComponent(f)}&version=${n}`));
    if (file !== f) return;
    if (!o.drawn) throw new Error(o.error);
    old = o; draw();
  } catch (e) { problem(`Version ${n} does not draw: ${e.message}`); }
}
$("same").onclick = () => { old = null; draw(); };
$("restore").onclick = async () => {
  $("restore").disabled = true;
  try { await ask("/api/restore", { file, version: old.version }); old = null; draw(); }
  catch (e) { problem(`Not changed: ${e.message}`); }
  $("restore").disabled = false;
};

// ---- controls

$("file").onchange = (e) => { $("follow").checked = false; open(e.target.value).catch((x) => problem(x.message)); };
$("play").onclick = () => { playing = !playing; if (playing) { if (!pin?.cells.size && pin?.to === pin?.frame) pin = null; left = strip()?.frames[at.frame].ms ?? 0; } buttons(); stage(); };
$("prev").onclick = () => { stop(); step(at.frame - 1); };
$("next").onclick = () => { stop(); step(at.frame + 1); };
$("onion").onchange = $("marks").onchange = () => stage();
$("ground").onchange = (e) => { document.body.dataset.ground = e.target.value; try { localStorage.ground = e.target.value; } catch {} };
const enlarge = (n) => { zoom = Math.max(1, Math.min(32, n)); stage(); };
$("in").onclick = () => enlarge(shown + 1);
$("out").onclick = () => enlarge(shown - 1);
$("fit").onclick = () => { zoom = 0; stage(); };
onkeydown = (e) => {
  if (e.ctrlKey || e.metaKey || e.altKey || /^(TEXTAREA|SELECT|INPUT)$/.test(e.target.tagName) || (e.key === " " && e.target.tagName === "BUTTON")) return;
  const b = { " ": "play", ArrowLeft: "prev", ArrowRight: "next", "+": "in", "=": "in", "-": "out", 0: "fit" }[e.key];
  if (b && !$(b).closest("[hidden]")) { e.preventDefault(); $(b).click(); }
};
new ResizeObserver(() => { if (state) stage(); }).observe($("view"));

let ground = "mid";
try { ground = localStorage.ground || ground; } catch {}
document.body.dataset.ground = $("ground").value = ground;
buttons();
requestAnimationFrame(tick);
const events = new EventSource("/api/events");
events.onmessage = refresh;
events.onerror = () => link(false);
