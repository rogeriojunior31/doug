// Usage: node tools/vults/convert.mjs examples/vults tests/sprites/vults   (needs the Vults checkout: ../Vults beside
// Doug, or the folder named by VULTS_DIR)
// Reads the Vults warriors app sources (read only, never written) and writes, for each warrior, a Doug .char file and
// the expected pixel text of its base drawing (and of its views), plus every clip the app plays (clipSetOf) as Doug
// clips and the expected pixel text of each clip's frames, rendered by the app over the whole canvas (as export.mjs
// renders them before it crops; the island's marks, `fx`, are left out as export.mjs leaves them out).
// A frame using something the conversion does not know is listed at the end, not guessed.
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const VULTS = resolve(process.env.VULTS_DIR || "../Vults");
const { load, LOOP, CLIPS, EXTRA } = await import(pathToFileURL(`${VULTS}/design/mascots/warriors/v3/load.mjs`).href);
// The app's frame field for the upper body rising a few rows, read by its key.
const RISE = String.fromCharCode(98, 111, 98);
const outDir = process.argv[2], expDir = process.argv[3];
mkdirSync(outDir, { recursive: true }); mkdirSync(expDir, { recursive: true });
// Every file may add ramps: read the table the page ends up with.
const V = load((f, t) => f === "core" ? t.replace("const RAMPS = {", "const RAMPS = globalThis.__R = {") : t);
const RAMPS = V.render.constructor("return globalThis.__R")();
writeFileSync(`${outDir}/ramps.txt`, "# Material ramps, dark to light.\n" + Object.entries(RAMPS).map(([k, v]) => `ramp ${k.padEnd(8)} ${v.join(" ")}`).join("\n") + "\n");
// A drawing's rows written out, as the app reads them.
const cellsOf = V.render.constructor("return cells")();
const KEYS = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!$%&()*+,-/:;<=>?@[]^_{|}~";
function pixelText(px, cw, W, H) {
  const key = new Map(); let rows = "";
  for (let y = 0; y < H; y++) { for (let x = 0; x < W; x++) { const c = px[(y + V.M) * cw + x + V.PADX]; if (!c) { rows += "."; continue; } if (!key.has(c)) key.set(c, KEYS[key.size]); rows += key.get(c); } rows += "\n"; }
  return `size ${W}x${H}\n` + [...key].map(([c, k]) => `color ${k} ${c}\n`).join("") + "rows\n" + rows + "end\n";
}
const q = (r) => JSON.stringify(r);
mkdirSync(`${expDir}/clips`, { recursive: true });
const unsupported = [];
const HEX = /^#[0-9a-f]{6}$/;

// The view a loose gear makes: its cells of the main drawing, moved, over the frame's own view (the hands stay the
// view's). Named by its place, kept once.
function looseView(war, a, f, loose) {
  const [dx, dy] = f.loose, g = a.gear, name = `${f.side}-loose${dx}${dy < 0 ? "" : "+"}${dy}`;
  if (!loose.has(name)) {
    const rows = cellsOf(war, f.side).map((r) => r.split("")), inside = (v, r) => !r || (v >= r[0] && v <= r[1]);
    cellsOf(war).forEach((r, y) => [...r].forEach((c, x) => {
      if (g.chars.includes(c) && !(g.hands ?? "").includes(c) && inside(y, g.rows) && inside(x, g.cols) && rows[y + dy]?.[x + dx] !== undefined) rows[y + dy][x + dx] = c;
    }));
    loose.set(name, [`view ${name}`, ...rows.map((r) => q(r.join(""))), `end`].join("\n"));
  }
  return name;
}

// A frame's pose, items and settings as Doug clip lines, in the order the app's pose() applies them.
function frameLines(war, a, f, pics, why, loose) {
  const L = [`frame ${f.ms}`];
  const sel = (o, chars = true) => [chars && o.chars ? `chars=${o.chars}` : "", o.rows ? `rows=${o.rows[0]}-${o.rows[1]}` : "", o.cols ? `cols=${o.cols[0]}-${o.cols[1]}` : ""].filter(Boolean).join(" ");
  const ch = (c) => (c === "#" || c === '"' ? `"${c}"` : c);
  const col = (c) => { if (!HEX.test(c)) why.add(`colour ${c}`); return c; };
  for (const k of Object.keys(f)) if (!["ms", "side", "legs", "moves", "hem", "lift", RISE, "head", "gear", "loose", "sink", "band", "lean", "blink", "hide", "drop", "dx", "dy", "recolor", "glow", "lamp", "dissolve", "under", "behind", "draw", "vfx", "fx", "vfx2"].includes(k)) why.add(`frame key ${k}`);
  // The gear laid loose over a view without it is a view of its own.
  if (f.loose) L.push(`view ${looseView(war, a, f, loose)}`);
  else if (f.side) {
    const v = typeof f.side === "string" ? (war.views?.[f.side] ? f.side : null) : war.side ? "side" : null;
    if (v) L.push(`view ${v}`);
  }
  const by = (dx, dy) => `by=${dx ?? 0},${dy ?? 0}`;
  for (const l of f.legs ?? []) L.push(`move ${sel(l)} ${by(l.dx, l.dy)}`.replace("  ", " "));
  for (const m of f.moves ?? []) L.push(`move ${sel(m)} ${by(m.dx, m.dy)}${m.to ? ` fill=${ch(m.to)}` : ""}`.replace("  ", " "));
  if (f.hem) L.push(`move ${sel({ rows: f.hem.rows })} ${by(f.hem.dx, 0)} fill=side`);
  if (f.lift) L.push(`move chars=${f.lift.chars}${f.lift.rows ? ` rows=${f.lift.rows[0]}-${f.lift.rows[1]}` : ""} ${by(f.lift.dx, f.lift.dy)} fill=below`);
  if (f[RISE]) L.push(`move rows=0-${f[RISE].above - 1} ${by(0, -f[RISE].by)} fill=below`);
  if (f.head) L.push(`move head ${by(f.head[0], f.head[1])} fill=below`);
  if (f.gear) L.push(`move gear ${by(f.gear[0], f.gear[1])} fill=side`);
  if (f.sink) {
    const k = f.sink.keep ?? "";
    L.push(`move rows=0-${(f.sink.above ?? 26) - 1}${k ? ` not=${k}` : ""} ${by(0, f.sink.by)}`);
    if (k) L.push(`move chars=${k} ${by(0, f.sink.carry ?? 0)}`);
  }
  if (f.band || f.lean) L.push(`move upper ${by(f.lean ?? 0, f.band ?? 0)} fill=below`);
  if (f.blink) L.push(`set eyes to=${ch(a.eyes.to)}`);
  if (f.hide) L.push(`cut chars=${f.hide} fill=side`);
  for (const d0 of f.drop ? [].concat(f.drop) : []) {
    const d = typeof d0 === "string" ? { chars: d0 } : d0;
    L.push(`set ${sel(d)} to=${d.to ? ch(d.to) : "."}`);
  }
  if (f.dx || f.dy) L.push(`shift ${f.dx ?? 0},${f.dy ?? 0}`);
  const recolor = { ...(f.glow ? a.glow : {}), ...(f.recolor ?? {}) };
  for (const [c, v] of Object.entries(recolor)) L.push(`recolor ${ch(c)} ${col(v)}`);
  if ("lamp" in f) L.push(f.lamp ? `lamp ${f.lamp.x},${f.lamp.y} r=${f.lamp.r} ${col(f.lamp.c)}` : `lamp none`);
  if (f.dissolve) L.push(`dissolve ${f.dissolve[0]}${f.dissolve[1] ? ` edge=${col(f.dissolve[1])}` : ""}`);
  const vfx = (layer, it, dx = 0, dy = 0) => {
    const [kind, ...v] = it;
    if (kind === "dots") { const xy = v.slice(1); if (xy.length) L.push(`${layer} dots ${col(v[0])} ${xy.reduce((o, n, i) => (i % 2 ? o : [...o, `${n + dx},${xy[i + 1] + dy}`]), []).join(" ")}`); }
    else if (kind === "arc") L.push(`${layer} arc ${v[0]},${v[1]} r=${v[2]} from=${v[3]} to=${v[4]} ${col(v[5])} width=${v[6]} inner=#bcc6d2`);
    else if (kind === "ring") L.push(`${layer} ring ${v[0]},${v[1]} r=${v[2]},${v[3]} ${col(v[4])}${v[5] ? " dotted" : ""}`);
    else if (kind === "pillar") L.push(`${layer} pillar ${v[0]},${v[2]} ${v[1]},${v[3]} #fff6c8 edge=#f2d98a`);
    else if (kind === "trail") L.push(`${layer} line ${v[0]},${v[1]} ${v[2]},${v[3]} ${col(v[4])} every=2`);
    else if (kind === "burst") L.push(`${layer} burst ${v[0]},${v[1]} r=${v[2]} ${col(v[3])} tip=#fff1a8 core=#ffffff`);
    else if (kind === "puff") L.push(`${layer} puff ${v[0]},${v[1]} r=${v[2]} #55545f inner=#7c7b86`);
    else why.add(`effect ${kind}`);
  };
  // Pictures beneath the body move with it: dots carry the shift, as the app moves them.
  for (const it of f.under ?? []) vfx("under", it, it[0] === "dots" ? f.dx ?? 0 : 0, it[0] === "dots" ? f.dy ?? 0 : 0);
  const layer = f.behind ? "back" : "over";
  const pic = (name, rows, keys) => { pics.set(name, `pic ${name} ${Object.entries(keys).map(([k, v]) => `${k}=${v}`).join(" ")}\n${rows.join("\n")}\nend`); return name; };
  for (const it of f.draw ?? []) {
    const [kind, ...v] = it;
    if (kind === "weapon") L.push(`${layer} piece weapon ${v[0]},${v[1]} angle=${v[2]}`);
    else if (kind === "arm") L.push(`${layer} line ${v[0]},${v[1]} ${v[2]},${v[3]} ${v[4]}:1 beside=${v[4]}:0`);
    else if (kind === "sleeve") {
      const [sx, sy, hx, hy, ramp, cuff, wide] = v, Lg = 10, d = Math.hypot(hx - sx, hy - sy) || 1;
      const mx = (sx + hx) / 2, my = (sy + hy) / 2, h = d < Lg ? Math.min(4, Math.sqrt((Lg / 2) ** 2 - (d / 2) ** 2)) : 0;
      let px = -(hy - sy) / d, py = (hx - sx) / d;
      if (py < 0 || (py === 0 && px * (mx - 14) < 0)) { px = -px; py = -py; }
      const ex = Math.round(mx + px * h), ey = Math.round(my + py * h);
      L.push(`${layer} line ${sx},${sy} ${ex},${ey} ${ramp}:3 beside=${ramp}:1`, `${layer} line ${ex},${ey} ${hx},${hy} ${ramp}:3 beside=${ramp}:1`);
      if (wide) L.push(`${layer} line ${sx},${sy} ${ex},${ey} ${ramp}:0 offset=2`, `${layer} line ${ex},${ey} ${hx},${hy} ${ramp}:0 offset=2`);
      if (cuff) { const n = Math.hypot(hx - ex, hy - ey) || 1; L.push(`${layer} dots ${cuff}:2 ${Math.round(hx - (hx - ex) / n)},${Math.round(hy - (hy - ey) / n)}`); }
    } else if (kind === "glove") {
      const [hx, hy, ramp, up] = v;
      const name = pic(`glove${up ? "-up" : ""}-${ramp}`, up ? ["g.g", "GGg", "gGg"] : [".Gg", "GGg", "gg."], { G: `${ramp}:3`, g: `${ramp}:1` });
      L.push(`${layer} pic ${name} ${hx - 1},${hy - 1}`);
    } else if (kind === "fist") {
      const [hx, hy, ramp] = v;
      const name = pic(`fist-${ramp}`, [".gg.", "gGGg", "gGgg", ".gg."], { G: `${ramp}:2`, g: `${ramp}:1` });
      L.push(`${layer} pic ${name} ${Math.floor(hx) - 2},${Math.floor(hy) - 2}`);
    } else if (kind === "hand") {
      const [hx, hy, ramp] = v;
      const name = pic(`hand-${ramp}`, ["ab", "bc"], { a: `${ramp}:2`, b: `${ramp}:1`, c: `${ramp}:0` });
      L.push(`${layer} pic ${name} ${hx},${hy}`);
    } else if (kind === "limb") {
      const [sx, sy, hx, hy, w, upper, lower] = v;
      const lanes = (p) => Array.from({ length: Math.ceil(w) }, (_, k) => p === "chain" ? (k === 0 || k === w - 1 ? "iron:0" : "iron:2/steel:2") : k === 0 ? `${p}:0` : k === w - 1 || k === 1 ? `${p}:2` : `${p}:1`).join(",");
      L.push(`${layer} strip ${sx},${sy} ${hx},${hy} width=${w} lanes=${lanes(upper)} lanes2=${lanes(lower)}`);
    } else if (kind === "ball") L.push(`${layer} disc ${v[0]},${v[1]} r=${v[2]} pad=0.35 colours=#fff1a8,#fbb43a,#ec6a1e,#a8261a stops=0.24,0.52,0.78`);
    else why.add(`gear ${kind}`);
  }
  for (const it of f.vfx ?? []) vfx("fx", it);
  return L;
}

function pixelTextFull(px, cw) {
  const key = new Map(), H = px.length / cw; let rows = "";
  for (let y = 0; y < H; y++) { for (let x = 0; x < cw; x++) { const c = px[y * cw + x]; if (!c) { rows += "."; continue; } if (!key.has(c)) key.set(c, KEYS[key.size]); rows += key.get(c); } rows += "\n"; }
  return `size ${cw}x${H}\n` + [...key].map(([c, k]) => `color ${k} ${c}\n`).join("") + "rows\n" + rows + "end\n";
}

// The warrior's rig (head, gear, upper body, eyes, held weapon), pictures and clips, as .char lines; writes the
// expected frames of each clip beside the other expected pixel text.
function clipsOf(war, W, H) {
  const a = V.ANIM[war.name], wp = V.WEAPONS[war.name], set = V.clipSetOf(war), pics = new Map(), loose = new Map(), body = [];
  const r = (v) => `${v[0]}-${v[1]}`;
  const out = [``, `# The rig the clips move: named selections of cells.`];
  out.push(`group head chars=${a.head.chars}${a.head.rows ? ` rows=${r(a.head.rows)}` : ""}${a.head.cols ? ` cols=${r(a.head.cols)}` : ""}`);
  out.push(`group gear chars=${a.gear.chars}${a.gear.rows ? ` rows=${r(a.gear.rows)}` : ""}${a.gear.cols ? ` cols=${r(a.gear.cols)}` : ""}`);
  out.push(`group upper rows=0-${war.waist - 1}`, `group eyes chars=${a.eyes.chars}`);
  if (wp) out.push(`piece weapon chars=${wp.chars}${wp.cols ? ` cols=${r(wp.cols)}` : ""} pivot=${wp.pivot[0]},${wp.pivot[1]} angle=${wp.angle}${wp.fill ? ` fill=${wp.fill[0]},${wp.fill[1]}-${wp.fill[2]},${wp.fill[3]}` : ""}`);
  for (const [name, clip] of Object.entries(set)) {
    const cw = clip.cw ?? W + 6, CH = H + V.M, why = new Set();
    V.useSize(war);
    // A clip the app's sheets hold loops as the app plays it (its list), which may differ from the design page's.
    const loops = [...CLIPS, ...EXTRA].includes(name) ? LOOP.has(name) : clip.loop;
    body.push(``, `clip ${name} canvas=${cw}x${CH} at=${V.PADX},${V.M} floor${loops ? " loop" : ""}`);
    let exp = `clip ${name} frames=${clip.frames.length}\n`;
    clip.frames.forEach((f0, i) => {
      body.push(...frameLines(war, a, f0, pics, why, loose).map((l, j) => (j ? "  " + l : l)));
      exp += `frame ${i} ms=${f0.ms}\n` + pixelTextFull(V.render(war, { ...f0, fx: [] }, i % 2, cw), cw);
    });
    body.push(`end`);
    writeFileSync(`${expDir}/clips/${war.id}.${name}.txt`, exp);
    if (why.size) unsupported.push(`${war.id}.${name}: ${[...why].join(", ")}`);
  }
  return [...out, ...(loose.size ? [``, `# The gear loose over a view without it.`, ...loose.values()] : []), ...(pics.size ? [``, `# Small pictures the clips place (hands, gloves).`, ...pics.values()] : []), ...body];
}
const list = [];
for (const war of V.WARRIORS) {
  V.useSize(war);
  const W = war.size?.[0] ?? 30, H = war.size?.[1] ?? 36, L = [];
  L.push(`# ${war.name}, ${war.species}. Converted from the app's warrior sources.`);
  L.push(`sprite ${war.id} ${W}x${H}`, `style vults.style`, `include ramps.txt`, ``);
  for (const [ch0, r] of Object.entries(war.regions)) {
    const ch = ch0 === "#" || ch0 === '"' ? `"${ch0}"` : ch0;
    if (typeof r !== "string" && !r.c && !r.ramp) continue; // an empty region the drawing never uses
    if (typeof r === "string") L.push(`region ${ch} ${r}`);
    else if (r.c) L.push(`region ${ch} ${r.c}`);
    else L.push(`region ${ch} ${r.ramp}${r.tone !== undefined ? ` tone=${r.tone}` : ""}`);
  }
  for (const [x0, y0, x1, y1, ch] of war.marks ?? []) L.push(`mark ${x0},${y0} ${x1},${y1} ${ch}`);
  for (const [x, y, on] of war.glints ?? []) L.push(`glint ${x},${y}${on ? ` on=${on}` : ""}`);
  if (war.lamp) L.push(`lamp ${war.lamp.x},${war.lamp.y} r=${war.lamp.r} ${war.lamp.c}`);
  for (const [ch, c] of Object.entries(war.flicker ?? {})) L.push(`flicker ${ch} ${c}`);
  (war.sparks ?? []).forEach((s, f) => s.forEach(([x, y]) => L.push(`spark ${f} ${x},${y}`)));
  if (war.sparks) L.push(`sparks-need W`);
  L.push(``, `rows`, ...war.rows.map(q), `end`);
  const views = { ...(war.views ?? {}), ...(war.side ? { side: war.side } : {}) };
  for (const [v, rows] of Object.entries(views)) L.push(``, `view ${v}`, ...rows.map(q), `end`);
  const clipLines = clipsOf(war, W, H);
  L.push(...clipLines);
  writeFileSync(`${outDir}/${war.id}.char`, L.join("\n") + "\n");
  const cw = W + 6;
  for (const odd of [0, 1]) writeFileSync(`${expDir}/${war.id}${odd ? ".odd" : ""}.txt`, pixelText(V.render(war, {}, odd, cw), cw, W, H));
  for (const v of Object.keys(views)) writeFileSync(`${expDir}/${war.id}.${v}.txt`, pixelText(V.render(war, { side: v === "side" ? 1 : v }, 0, cw), cw, W, H));
  list.push(`${war.id}:${Object.keys(views).join(",")}`);
}
console.log(list.join(" "));
if (unsupported.length) console.log("not converted:\n" + unsupported.join("\n"));
