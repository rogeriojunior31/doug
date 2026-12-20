// Usage: node tools/vults/sheets.mjs [SHEETS_DIR]   (from Doug's root, after cargo build --release)
// Checks Doug's app sheet adapter against the app's own sheets (read only, never written; by default the Vults
// checkout beside Doug). For every sheet:
//   1. import, then export: the sheet comes back byte for byte;
//   2. import, then `doug sprite --clip` on every clip: each frame's pixels and ms are the sheet's, decoded here;
//   3. the converted warrior (examples/vults/ID.char) exported with the app's clip order and `--fit-top -1`: the
//      same as the app's sheet cut down to what Doug makes (no takeoff/land, no small, no bird, no species fields,
//      name = id), byte for byte, which means pixel for pixel.
// Scratch files go to a temporary folder.
import { readFileSync, readdirSync, mkdtempSync, rmSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";
const W = process.argv[2] ?? "../Vults/ui/src/character/casts/warriors";
const exe = ["target/release/doug.exe", "target/release/doug"].find((f) => { try { readFileSync(f); return true; } catch { return false; } });
if (!exe) throw new Error("build first: cargo build --release");
const T = mkdtempSync(join(tmpdir(), "doug-sheets-"));
const doug = (...a) => execFileSync(exe, a, { encoding: "utf8" });
let roundTrip = 0, clips = 0, frames = 0, renderBad = 0, native = 0;
const fails = [];
try {
  for (const file of readdirSync(W).filter((f) => f.endsWith(".json") && f !== "cast.json" && f !== "pack.json").sort()) {
    const id = file.slice(0, -5), text = readFileSync(join(W, file), "utf8"), sheet = JSON.parse(text);
    // 1. Round trip.
    const chr = join(T, `${id}.char`);
    doug("import", join(W, file), "-o", chr);
    doug("export", chr, "--format", "app", "-o", join(T, "rt.json"));
    if (readFileSync(join(T, "rt.json"), "utf8") === text) roundTrip++; else fails.push(`${id}: import + export is not byte-identical`);
    // 2. Rendering the imported file.
    const src = readFileSync(chr, "utf8");
    for (const [name, clip] of Object.entries(sheet.clips)) {
      const at = src.match(new RegExp(`^clip ${name} canvas=\\d+x\\d+ at=(-?\\d+),(-?\\d+)`, "m")).slice(1).map(Number);
      doug("sprite", chr, "--clip", name, "-o", join(T, "c.txt"));
      const blocks = readFileSync(join(T, "c.txt"), "utf8").split(/^frame /m).slice(1);
      clips++;
      if (blocks.length !== clip.frames.length) { renderBad++; fails.push(`${id} ${name}: ${blocks.length} frames rendered, ${clip.frames.length} in the sheet`); continue; }
      clip.frames.forEach((f, i) => {
        frames++;
        const want = new Map();
        for (const [p, lx, ly] of f.layers) sheet.parts[p].forEach((row, r) => [...row].forEach((c, x) => { if (c !== ".") want.set(`${lx + x + f.dx},${ly + r + f.dy}`, sheet.palette[c]); }));
        const b = blocks[i].split("\n"), ms = Number(b[0].split("ms=")[1]);
        const col = Object.fromEntries(b.filter((l) => l.startsWith("color ")).map((l) => l.split(" ").slice(1)));
        const got = new Map();
        b.slice(b.indexOf("rows") + 1, b.indexOf("end")).forEach((row, y) => [...row].forEach((c, x) => { if (c !== ".") got.set(`${x - at[0]},${y - at[1]}`, col[c]); }));
        if (!(ms === f.ms && got.size === want.size && [...want].every(([k, v]) => got.get(k) === v))) { renderBad++; fails.push(`${id} ${name} frame ${i}: rendered pixels differ`); }
      });
    }
    // 3. The converted warrior's own export.
    const own = Object.keys(sheet.clips).filter((c) => c !== "takeoff" && c !== "land");
    doug("export", `examples/vults/${id}.char`, "--format", "app", "--clips", own.join(","), "--fit-top", "-1", "-o", join(T, "nat.json"));
    const parts = Object.fromEntries(Object.entries(sheet.parts).filter(([k]) => own.some((c) => sheet.clips[c].frames.some((f) => f.layers.some((l) => l[0] === k)))));
    const letters = new Set(Object.values(parts).flat().join(""));
    const cut = JSON.stringify({
      id: sheet.id, name: sheet.id, size: sheet.size, perch: sheet.perch,
      palette: Object.fromEntries(Object.entries(sheet.palette).filter(([k]) => letters.has(k))),
      parts, clips: Object.fromEntries(own.map((c) => [c, sheet.clips[c]])),
    }) + "\n";
    if (readFileSync(join(T, "nat.json"), "utf8") === cut) native++; else fails.push(`${id}: the converted warrior's export differs from the app's sheet (see doug diff)`);
  }
} finally {
  rmSync(T, { recursive: true, force: true });
}
console.log(`round trip byte-identical: ${roundTrip} sheets`);
console.log(`imported and rendered: ${clips} clips, ${frames} frames, ${renderBad} differ`);
console.log(`converted warriors exported as the app's sheets (cut down), byte-identical: ${native}`);
if (fails.length) { console.log(fails.slice(0, 20).join("\n")); process.exit(1); }
