// Lint: artist quality checks on rendered frames, at 1x.
//
// Each rule names a habit pixel artists avoid (a lone pixel, a doubled corner in a line, a jaggy
// curve, tone bands running beside the outline, pillow shading, a speckled fill, a gap in the
// outline, a muddy ramp, a pixel that flickers in a loop). A rule gives a count and the cells it
// found, and a value compared with its warn and fail levels. The levels were set by measuring the
// hand-drawn reference warriors (docs/sprites.md, Lint), so hand-made art passes; the reasons and
// sources of every rule are in skills/doug-sprites/reference/quality.md.
//
// The rules read colours only, plus what the sprite says about them: which colours are ramp steps
// (a material and its tone), the ink, the light's side, and the colours the style places on purpose
// (glints, sparks, flicker), which never count as stray pixels.

use super::style::Pass;
use super::{luma, Frame, Region, Rgb, Sprite};
use std::collections::{HashMap, HashSet};

/// How bad a value is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    Ok,
    Warn,
    Fail,
}

impl Grade {
    pub fn word(self) -> &'static str {
        match self {
            Grade::Ok => "ok",
            Grade::Warn => "warn",
            Grade::Fail => "fail",
        }
    }
}

/// A rule: its name, what its value measures, and the levels. `low`: a value under the levels is
/// bad (a minimum), otherwise over them.
pub struct Rule {
    pub name: &'static str,
    pub unit: &'static str,
    pub warn: f64,
    pub fail: f64,
    pub low: bool,
}

/// Every rule with its levels. Rates are per 1000 ink pixels of the frame (`/k`), shares are
/// percentages of its ink pixels; a value over the warn level warns, over the fail level fails
/// (`tones` is a minimum: under). The frame rules' fail levels sit above the worst of the 112
/// hand-drawn reference drawings and their warn levels near the 90th percentile (docs/sprites.md,
/// Lint), so hand-made art passes; `specks` and `stipple` warn at 0.15 and
/// 0.25 % of the frame. The clip rules come from the motion literature, not from the reference
/// clips (which the app made by program): no lone flicker in a loop, no jump of the figure's box,
/// a looping idle never still for more than a third of a second. A fast attack may make its box
/// jump on a few frames (the weapon flung out); an idle or a walk should not.
pub const RULES: &[Rule] = &[
    Rule { name: "orphans", unit: "/k", warn: 92.0, fail: 180.0, low: false },
    Rule { name: "specks", unit: "%", warn: 0.15, fail: 0.4, low: false },
    Rule { name: "stipple", unit: "%", warn: 0.25, fail: 0.5, low: false },
    Rule { name: "speckle", unit: "%", warn: 0.7, fail: 2.0, low: false },
    Rule { name: "jaggies", unit: "/k", warn: 4.0, fail: 12.0, low: false },
    Rule { name: "doubles", unit: "/k", warn: 4.0, fail: 7.0, low: false },
    Rule { name: "banding", unit: "/k", warn: 7.0, fail: 100.0, low: false },
    Rule { name: "pillow", unit: "masses", warn: 1.0, fail: 2.0, low: false },
    Rule { name: "gaps", unit: "/k", warn: 17.0, fail: 25.0, low: false },
    Rule { name: "flat", unit: "masses", warn: 3.0, fail: 6.0, low: false },
    Rule { name: "tones", unit: "tones", warn: 8.0, fail: 4.0, low: true },
    Rule { name: "colours", unit: "colours", warn: 50.0, fail: 64.0, low: false },
    Rule { name: "head", unit: "px", warn: 7.0, fail: 5.0, low: true },
    Rule { name: "silhouette", unit: "%", warn: 93.0, fail: 97.0, low: false },
    Rule { name: "ground", unit: "%", warn: 35.0, fail: 70.0, low: false },
    Rule { name: "boil", unit: "/k", warn: 1.0, fail: 3.0, low: false },
    Rule { name: "pop", unit: "steps", warn: 2.0, fail: 6.0, low: false },
    Rule { name: "still", unit: "ms", warn: 333.0, fail: 1000.0, low: false },
    Rule { name: "wrap", unit: "x", warn: 1.5, fail: 3.0, low: false },
];

pub fn rule(name: &str) -> &'static Rule {
    RULES.iter().find(|r| r.name == name).expect("known rule")
}

pub fn grade(name: &str, v: f64) -> Grade {
    let r = rule(name);
    let past = |lvl: f64| if r.low { v < lvl - 1e-9 } else { v > lvl + 1e-9 };
    if past(r.fail) {
        Grade::Fail
    } else if past(r.warn) {
        Grade::Warn
    } else {
        Grade::Ok
    }
}

/// One rule's result on a frame or a clip.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub rule: &'static str,
    pub count: usize,
    pub value: f64,
    pub cells: Vec<(i32, i32)>,
}

impl Finding {
    pub fn grade(&self) -> Grade {
        grade(self.rule, self.value)
    }
}

/// What the rules know about a sprite's colours.
pub struct Ctx {
    pub ink: Rgb,
    /// Colours the style places on purpose: glints, sparks, flicker.
    pub skip: HashSet<Rgb>,
    /// Ramp colours: (ramp index, step).
    pub tone: HashMap<Rgb, (usize, usize)>,
    /// Light from the top right (else the top left).
    pub right: bool,
    /// The background the sprite is shown on (`doug lint --ground`): the `ground` rule runs when set.
    pub ground: Option<Rgb>,
    /// Colours that give light (`glow`): they light what is near them in a relit preview.
    pub glow: HashSet<Rgb>,
    /// Drawn from a model: lit from one side by construction.
    pub model: bool,
}

impl Ctx {
    pub fn of(s: &Sprite) -> Ctx {
        let mut skip = HashSet::new();
        let mut right = false;
        for p in &s.style.passes {
            match p {
                Pass::Glints { color } | Pass::Sparks { color } => {
                    skip.insert(*color);
                }
                Pass::Shade { right: r, .. } => right = *r,
                _ => {}
            }
        }
        skip.extend(s.flicker.values().copied());
        skip.extend(s.glow.iter().copied());
        // Ramps in a stable order: the ones regions use, by name.
        let mut names: Vec<&String> = s.ramps.keys().collect();
        names.sort();
        let mut tone = HashMap::new();
        for (k, n) in names.iter().enumerate() {
            let used = s.regions.values().any(|r| matches!(r, Region::Ramp(m) | Region::Tone(m, _) if m == *n));
            if !used {
                continue;
            }
            for (j, c) in s.ramps[*n].iter().enumerate() {
                tone.entry(*c).or_insert((k, j));
            }
        }
        Ctx { ink: s.style.ink, skip, tone, right, ground: None, glow: s.glow.iter().copied().collect(), model: s.owners.is_some() }
    }
}

const N8: [(i32, i32); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
const N4: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn at(f: &Frame, x: i32, y: i32) -> Option<Rgb> {
    if x < 0 || y < 0 || x as usize >= f.w || y as usize >= f.h {
        None
    } else {
        f.px[y as usize * f.w + x as usize]
    }
}

fn per_k(count: usize, ink: usize) -> f64 {
    if ink == 0 {
        0.0
    } else {
        count as f64 * 1000.0 / ink as f64
    }
}

fn share(count: usize, ink: usize) -> f64 {
    if ink == 0 {
        0.0
    } else {
        count as f64 * 100.0 / ink as f64
    }
}

fn found(rule: &'static str, cells: Vec<(i32, i32)>, value: f64) -> Finding {
    Finding { rule, count: cells.len(), value, cells }
}

/// The frame rules, in the order of `RULES`.
pub fn frame(f: &Frame, cx: &Ctx) -> Vec<Finding> {
    let ink = f.px.iter().filter(|p| p.is_some()).count();
    let mut out = Vec::new();
    let all = || (0..f.h as i32).flat_map(move |y| (0..f.w as i32).map(move |x| (x, y)));
    // Orphans: no equal 8-neighbour (empty counts as different).
    let orphans: Vec<(i32, i32)> = all()
        .filter(|&(x, y)| match at(f, x, y) {
            Some(c) if !cx.skip.contains(&c) => N8.iter().all(|&(dx, dy)| at(f, x + dx, y + dy) != Some(c)),
            _ => false,
        })
        .collect();
    out.push(found("orphans", orphans.clone(), per_k(orphans.len(), ink)));
    // Specks: an orphan whose 8 neighbours are all one colour (a dot in a flat field).
    let specks: Vec<(i32, i32)> = orphans
        .iter()
        .copied()
        .filter(|&(x, y)| {
            let n0 = at(f, x - 1, y - 1);
            n0.is_some() && N8.iter().all(|&(dx, dy)| at(f, x + dx, y + dy) == n0)
        })
        .collect();
    let v = share(specks.len(), ink);
    out.push(found("specks", specks, v));
    // Stipple: the centre of a full 3x3 checker of two colours.
    let stipple: Vec<(i32, i32)> = all()
        .filter(|&(x, y)| {
            let (a, b) = (at(f, x, y), at(f, x + 1, y));
            a.is_some() && b.is_some() && a != b && N8.iter().chain([(0, 0)].iter()).all(|&(dx, dy)| at(f, x + dx, y + dy) == if (dx + dy) % 2 == 0 { a } else { b })
        })
        .collect();
    let v = share(stipple.len(), ink);
    out.push(found("stipple", stipple, v));
    // Speckle: a tone cluster under 2 pixels inside a material (its 4 neighbours the same ramp).
    let speckle: Vec<(i32, i32)> = all()
        .filter(|&(x, y)| {
            let Some(c) = at(f, x, y) else { return false };
            if cx.skip.contains(&c) {
                return false;
            }
            let Some(&(r, _)) = cx.tone.get(&c) else { return false };
            N4.iter().all(|&(dx, dy)| match at(f, x + dx, y + dy) {
                Some(n) => n != c && cx.tone.get(&n).map_or(false, |t| t.0 == r),
                None => false,
            })
        })
        .collect();
    let v = share(speckle.len(), ink);
    out.push(found("speckle", speckle, v));
    let j = jaggies(f);
    let v = per_k(j.len(), ink);
    out.push(found("jaggies", j, v));
    let d = doubles(f);
    let v = per_k(d.len(), ink);
    out.push(found("doubles", d, v));
    let b = banding(f);
    let v = per_k(b.len(), ink);
    out.push(found("banding", b, v));
    let (n, cells) = pillow(f, cx);
    // A model's tones come from one light: a mass dark all round is in the shade of what hangs over
    // it, worth a look but never a fail.
    let v = if cx.model { n.min(rule("pillow").fail as usize) } else { n };
    out.push(Finding { rule: "pillow", count: n, value: v as f64, cells });
    let g = gaps(f, cx);
    let v = per_k(g.len(), ink);
    out.push(found("gaps", g, v));
    let (n, cells) = flat_parts(f, cx);
    out.push(Finding { rule: "flat", count: n, value: n as f64, cells });
    // Tones: a figure 24 pixels tall or more needs at least 4 tones besides the ink.
    let mut cols: HashSet<Rgb> = f.px.iter().flatten().copied().collect();
    let (y0, y1) = (0..f.h).filter(|&y| (0..f.w).any(|x| f.px[y * f.w + x].is_some())).fold((usize::MAX, 0), |(a, b), y| (a.min(y), b.max(y)));
    let tall = if y0 == usize::MAX { 0 } else { y1 - y0 + 1 };
    let colours = cols.len();
    cols.remove(&cx.ink);
    let tones = if tall >= 24 { cols.len() as f64 } else { 99.0 };
    out.push(Finding { rule: "tones", count: cols.len(), value: tones, cells: Vec::new() });
    out.push(Finding { rule: "colours", count: colours, value: colours as f64, cells: Vec::new() });
    out.push(Finding { rule: "silhouette", count: ink, value: solidity(f), cells: Vec::new() });
    if let Some(g) = cx.ground {
        let lost = ground(f, g);
        let edge = (0..f.h as i32).flat_map(|y| (0..f.w as i32).map(move |x| (x, y))).filter(|&(x, y)| on_edge(f, x, y)).count();
        let v = share(lost.len(), edge);
        out.push(found("ground", lost, v));
    }
    out
}

/// Silhouette: the figure's ink as a share of its convex hull. A figure whose limbs, weapon and
/// cloth stand out of its mass reads at 1x filled black; one that fills its hull is a blob.
pub fn solidity(f: &Frame) -> f64 {
    // Only each row's outermost pixel corners can be on the hull: the corners between them lie
    // on the segment joining them, so the hull (and its area) is the same.
    let mut pts: Vec<(i64, i64)> = Vec::new();
    let mut ink = 0usize;
    for y in 0..f.h {
        let row = &f.px[y * f.w..(y + 1) * f.w];
        let n = row.iter().filter(|p| p.is_some()).count();
        if n == 0 {
            continue;
        }
        ink += n;
        let x0 = row.iter().position(|p| p.is_some()).unwrap() as i64;
        let x1 = row.iter().rposition(|p| p.is_some()).unwrap() as i64 + 1;
        let y = y as i64;
        pts.extend_from_slice(&[(x0, y), (x1, y), (x0, y + 1), (x1, y + 1)]);
    }
    if ink == 0 {
        return 0.0;
    }
    pts.sort();
    pts.dedup();
    let cross = |o: (i64, i64), a: (i64, i64), b: (i64, i64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut hull: Vec<(i64, i64)> = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        let it: Box<dyn Iterator<Item = &(i64, i64)>> = if pass == 0 { Box::new(pts.iter()) } else { Box::new(pts.iter().rev()) };
        for &p in it {
            while hull.len() >= start + 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0 {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    let n = hull.len();
    let area2: i64 = (0..n).map(|i| { let (a, b) = (hull[i], hull[(i + 1) % n]); a.0 * b.1 - b.0 * a.1 }).sum();
    let area = area2.abs() as f64 / 2.0;
    if area <= 0.0 { 0.0 } else { 100.0 * ink as f64 / area }
}

fn on_edge(f: &Frame, x: i32, y: i32) -> bool {
    at(f, x, y).is_some() && N4.iter().any(|&(dx, dy)| at(f, x + dx, y + dy).is_none())
}

/// Ground: an edge pixel of the figure is lost on the background when neither it nor any pixel
/// beside it differs from the ground by 0.1 in Oklab lightness: there the silhouette melts away.
pub fn ground(f: &Frame, g: Rgb) -> Vec<(i32, i32)> {
    let gl = oklab(g).0;
    let mut lost = Vec::new();
    for y in 0..f.h as i32 {
        for x in 0..f.w as i32 {
            if !on_edge(f, x, y) {
                continue;
            }
            let best = std::iter::once((0, 0)).chain(N8.iter().copied())
                .filter_map(|(dx, dy)| at(f, x + dx, y + dy))
                .map(|c| (oklab(c).0 - gl).abs())
                .fold(0.0f64, f64::max);
            if best < 0.1 {
                lost.push((x, y));
            }
        }
    }
    lost
}

/// Head: the smaller side of the head's box in the main drawing (the `head` group, else the
/// `head` bone's cells), when the sprite names one. Under 7 pixels a face cannot hold an eye, a
/// brow and a nose.
pub fn head(s: &Sprite) -> Option<Finding> {
    let sel = s.groups.get("head").cloned().or_else(|| s.bones.iter().find(|b| b.name == "head").map(|b| b.sel.clone()))?;
    let g = s.grid(None).ok()?;
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for y in 0..g.h as i32 {
        for x in 0..g.w as i32 {
            let ch = g.at(x, y);
            if ch != super::grid::EMPTY && super::anim::matches(s, &sel, x, y, ch, 0) {
                x0 = x0.min(x); y0 = y0.min(y); x1 = x1.max(x); y1 = y1.max(y);
            }
        }
    }
    if x0 == i32::MAX {
        return None;
    }
    let side = (x1 - x0 + 1).min(y1 - y0 + 1);
    Some(Finding { rule: "head", count: 1, value: side as f64, cells: vec![(x0, y0), (x1, y1)] })
}

/// The silhouette's four profiles (left and right edge per row, top and bottom per column): in a
/// stretch of steps one way by one pixel, the run lengths must change steadily (1,1,2,2,3); a run
/// longer or shorter than both its neighbours by 3 or more in all (1,3,1) is a jaggy. Runs over 4
/// long are straight edges (the shape's corners), not jaggies.
fn jaggies(f: &Frame) -> Vec<(i32, i32)> {
    let filled = |x: i32, y: i32| at(f, x, y).is_some();
    let (w, h) = (f.w as i32, f.h as i32);
    let mut out = HashSet::new();
    // Each profile: (index along it, edge position) for the indices that have ink, and how to map
    // (index, position) back to a cell.
    let mut profiles: Vec<(Vec<(i32, i32)>, bool)> = Vec::new();
    let rows = |from_end: bool| -> Vec<(i32, i32)> {
        (0..h)
            .filter_map(|y| {
                let xs: Vec<i32> = (0..w).filter(|&x| filled(x, y)).collect();
                if xs.is_empty() {
                    None
                } else {
                    Some((y, if from_end { *xs.last().unwrap() } else { xs[0] }))
                }
            })
            .collect()
    };
    let cols = |from_end: bool| -> Vec<(i32, i32)> {
        (0..w)
            .filter_map(|x| {
                let ys: Vec<i32> = (0..h).filter(|&y| filled(x, y)).collect();
                if ys.is_empty() {
                    None
                } else {
                    Some((x, if from_end { *ys.last().unwrap() } else { ys[0] }))
                }
            })
            .collect()
    };
    profiles.push((rows(false), true));
    profiles.push((rows(true), true));
    profiles.push((cols(false), false));
    profiles.push((cols(true), false));
    for (p, by_row) in profiles {
        // Runs of equal position over consecutive indices: (position, start index, length).
        let mut runs: Vec<(i32, i32, i32)> = Vec::new();
        for &(i, v) in &p {
            match runs.last_mut() {
                Some(r) if r.0 == v && r.1 + r.2 == i => r.2 += 1,
                _ => runs.push((v, i, 1)),
            }
        }
        // Stretches: consecutive runs stepping by exactly one, the same way, with no gap.
        let mut k = 0;
        while k < runs.len() {
            let mut e = k;
            let mut dir = 0;
            while e + 1 < runs.len() {
                let (a, b) = (runs[e], runs[e + 1]);
                let d = b.0 - a.0;
                if b.1 != a.1 + a.2 || d.abs() != 1 || (dir != 0 && d != dir) {
                    break;
                }
                dir = d;
                e += 1;
            }
            // Interior runs only (the stretch's first and last runs are cut by its ends).
            if e >= k + 4 {
                for i in k + 2..=e - 2 {
                    let (l0, l1, l2) = (runs[i - 1].2, runs[i].2, runs[i + 1].2);
                    // A long run is a straight edge between two slopes (a corner of the shape), not a
                    // jaggy: only runs up to 4 long count.
                    let peak = (l1 > l0 && l1 > l2 && l1 <= 4) || (l1 < l0 && l1 < l2 && l0.max(l2) <= 4);
                    if peak && (l1 - l0).abs() + (l1 - l2).abs() >= 3 {
                        let r = runs[i];
                        for j in r.1..r.1 + r.2 {
                            out.insert(if by_row { (r.0, j) } else { (j, r.0) });
                        }
                    }
                }
            }
            k = if e > k { e } else { k + 1 };
        }
    }
    let mut v: Vec<(i32, i32)> = out.into_iter().collect();
    v.sort_by_key(|&(x, y)| (y, x));
    v
}

/// The silhouette's rim: ink pixels with an empty 4-neighbour (or the frame's edge).
fn rim(f: &Frame) -> Vec<bool> {
    let mut r = vec![false; f.w * f.h];
    for y in 0..f.h as i32 {
        for x in 0..f.w as i32 {
            if at(f, x, y).is_some() && N4.iter().any(|&(dx, dy)| at(f, x + dx, y + dy).is_none()) {
                r[y as usize * f.w + x as usize] = true;
            }
        }
    }
    r
}

/// Doubles (the pixel-perfect rule): a pixel of the outline (the rim) that joins one horizontal and
/// one vertical neighbour of the rim into an L, where the line would stay joined without it, and
/// at least one arm turns at once (a stair, not a square corner).
fn doubles(f: &Frame) -> Vec<(i32, i32)> {
    let r = rim(f);
    let (w, h) = (f.w as i32, f.h as i32);
    let on = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && r[(y * w + x) as usize];
    let mut out = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if !on(x, y) {
                continue;
            }
            let hs: Vec<i32> = [-1, 1].into_iter().filter(|&d| on(x + d, y)).collect();
            let vs: Vec<i32> = [-1, 1].into_iter().filter(|&d| on(x, y + d)).collect();
            if hs.len() != 1 || vs.len() != 1 {
                continue;
            }
            let (a, b) = ((x + hs[0], y), (x, y + vs[0]));
            // Not a 2x2 block.
            if on(x + hs[0], y + vs[0]) {
                continue;
            }
            // Every other rim neighbour touches a or b, so the line stays joined without this one.
            let near = |p: (i32, i32), q: (i32, i32)| (p.0 - q.0).abs() <= 1 && (p.1 - q.1).abs() <= 1;
            let ok = N8.iter().all(|&(dx, dy)| {
                let q = (x + dx, y + dy);
                q == a || q == b || !on(q.0, q.1) || near(q, a) || near(q, b)
            });
            if !ok {
                continue;
            }
            // A square corner: both arms run straight on.
            let straight_a = on(a.0 + hs[0], a.1);
            let straight_b = on(b.0, b.1 + vs[0]);
            if straight_a && straight_b {
                continue;
            }
            out.push((x, y));
        }
    }
    out
}

/// Banding: a thin band of one tone (1 to 2 pixels) between two other colours whose two edges step
/// together, parallel, for 3 steps or more: tones following each other instead of the form.
fn banding(f: &Frame) -> Vec<(i32, i32)> {
    let mut cells: HashSet<(i32, i32)> = HashSet::new();
    for transpose in [false, true] {
        let (w, h) = if transpose { (f.h as i32, f.w as i32) } else { (f.w as i32, f.h as i32) };
        let get = |x: i32, y: i32| if transpose { at(f, y, x) } else { at(f, x, y) };
        // Each line's segments: (colour, start, length).
        let segs: Vec<Vec<(Option<Rgb>, i32, i32)>> = (0..h)
            .map(|y| {
                let mut v: Vec<(Option<Rgb>, i32, i32)> = Vec::new();
                for x in 0..w {
                    let c = get(x, y);
                    match v.last_mut() {
                        Some(s) if s.0 == c => s.2 += 1,
                        _ => v.push((c, x, 1)),
                    }
                }
                v
            })
            .collect();
        // Bands: (left colour, band colour, right colour, start, length).
        let bands: Vec<Vec<(Rgb, Rgb, Rgb, i32, i32)>> = segs
            .iter()
            .map(|v| {
                (1..v.len().saturating_sub(1))
                    .filter_map(|i| match (v[i - 1].0, v[i].0, v[i + 1].0) {
                        (Some(a), Some(b), Some(c)) if v[i].2 <= 2 && a != c => Some((a, b, c, v[i].1, v[i].2)),
                        _ => None,
                    })
                    .collect()
            })
            .collect();
        let mut used: HashSet<(i32, i32)> = HashSet::new();
        for y in 0..h {
            for b in &bands[y as usize] {
                if used.contains(&(y, b.3)) {
                    continue;
                }
                // Follow the band down, line by line.
                let mut chain = vec![(y, b.3, b.4)];
                let (mut cur, mut steps, mut dir) = (*b, 0, 0);
                let mut yy = y + 1;
                while yy < h {
                    let next = bands[yy as usize].iter().find(|n| n.0 == cur.0 && n.1 == cur.1 && n.2 == cur.2 && n.4 == cur.4 && (n.3 - cur.3).abs() <= 1 && (dir == 0 || n.3 - cur.3 == 0 || n.3 - cur.3 == dir));
                    let Some(n) = next else { break };
                    if n.3 != cur.3 {
                        dir = n.3 - cur.3;
                        steps += 1;
                    }
                    chain.push((yy, n.3, n.4));
                    cur = *n;
                    yy += 1;
                }
                for &(cy, s, _) in &chain {
                    used.insert((cy, s));
                }
                if steps >= 3 {
                    for (cy, s, l) in chain {
                        for x in s..s + l {
                            cells.insert(if transpose { (cy, x) } else { (x, cy) });
                        }
                    }
                }
            }
        }
    }
    let mut v: Vec<(i32, i32)> = cells.into_iter().collect();
    v.sort_by_key(|&(x, y)| (y, x));
    v
}

/// Connected masses of one material (4-neighbours whose colours are steps of the same ramp).
fn materials(f: &Frame, cx: &Ctx) -> Vec<Vec<(i32, i32)>> {
    let mut seen = vec![false; f.w * f.h];
    let mut out = Vec::new();
    for y in 0..f.h as i32 {
        for x in 0..f.w as i32 {
            let i = y as usize * f.w + x as usize;
            let Some(c) = f.px[i] else { continue };
            if seen[i] || c == cx.ink {
                continue;
            }
            let Some(&(r, _)) = cx.tone.get(&c) else { continue };
            let mut mass = Vec::new();
            let mut stack = vec![(x, y)];
            seen[i] = true;
            while let Some((px, py)) = stack.pop() {
                mass.push((px, py));
                for (dx, dy) in N4 {
                    let (nx, ny) = (px + dx, py + dy);
                    if let Some(n) = at(f, nx, ny) {
                        let j = ny as usize * f.w + nx as usize;
                        if !seen[j] && n != cx.ink && cx.tone.get(&n).map_or(false, |t| t.0 == r) {
                            seen[j] = true;
                            stack.push((nx, ny));
                        }
                    }
                }
            }
            out.push(mass);
        }
    }
    out
}

/// Pillow shading: a material mass (16 pixels or more, 4 across) whose edges on all four sides are
/// darker than its inside by half a step or more, evenly (the lit sides no lighter than the dark
/// ones): shaded from the outline inward instead of from a light.
fn pillow(f: &Frame, cx: &Ctx) -> (usize, Vec<(i32, i32)>) {
    let mut n = 0;
    let mut cells = Vec::new();
    let step0 = |p: &(i32, i32)| at(f, p.0, p.1).and_then(|c| cx.tone.get(&c)).map_or(false, |t| t.1 == 0);
    for m in materials(f, cx) {
        // A selective outline in the material's darkest step is a line, not shading: the rim's
        // darkest-step pixels are left out.
        // Only on the lit sides (up, and left or right with the light), where a selective outline
        // puts it, and only next to empty space.
        let side = if cx.right { 1 } else { -1 };
        let empty = |x: i32, y: i32| at(f, x, y).is_none();
        let m: Vec<(i32, i32)> = m.iter().copied().filter(|p| !(step0(p) && (empty(p.0, p.1 - 1) || empty(p.0 + side, p.1)))).collect();
        if m.len() < 16 {
            continue;
        }
        let (x0, x1) = (m.iter().map(|p| p.0).min().unwrap_or(0), m.iter().map(|p| p.0).max().unwrap_or(0));
        let (y0, y1) = (m.iter().map(|p| p.1).min().unwrap_or(0), m.iter().map(|p| p.1).max().unwrap_or(0));
        if x1 - x0 < 3 || y1 - y0 < 3 {
            continue;
        }
        let set: HashSet<(i32, i32)> = m.iter().copied().collect();
        let step = |p: (i32, i32)| at(f, p.0, p.1).and_then(|c| cx.tone.get(&c)).map_or(0.0, |t| t.1 as f64);
        let mut sides = [(0.0, 0usize); 4];
        let mut inner = (0.0, 0usize);
        let mut edge = Vec::new();
        for &p in &m {
            let mut on_edge = false;
            for (k, (dx, dy)) in N4.iter().enumerate() {
                if !set.contains(&(p.0 + dx, p.1 + dy)) {
                    sides[k].0 += step(p);
                    sides[k].1 += 1;
                    on_edge = true;
                }
            }
            if on_edge {
                edge.push(p);
            } else {
                inner.0 += step(p);
                inner.1 += 1;
            }
        }
        if inner.1 < 4 || sides.iter().any(|s| s.1 == 0) {
            continue;
        }
        let mean = inner.0 / inner.1 as f64;
        let sm: Vec<f64> = sides.iter().map(|s| s.0 / s.1 as f64).collect();
        let darker = sm.iter().all(|&v| v <= mean - 0.5);
        // N4 order: right, left, down, up. The lit sides are up and left (or right).
        let lit = (sm[3] + if cx.right { sm[0] } else { sm[1] }) / 2.0;
        let dark = (sm[2] + if cx.right { sm[1] } else { sm[0] }) / 2.0;
        if darker && lit <= dark + 0.5 {
            n += 1;
            cells.extend(edge);
        }
    }
    (n, cells)
}

/// A colour that closes an outline: the ink, a ramp's darkest step, or anything darker than 0.2.
fn closes(c: Rgb, cx: &Ctx) -> bool {
    c == cx.ink || cx.tone.get(&c).map_or(false, |t| t.1 == 0) || luma(c) < 0.2
}

/// Outline gaps: rim pixels that do not close the outline on the side away from the light (a
/// selective outline may open on the lit side; the shadow side stays closed).
fn gaps(f: &Frame, cx: &Ctx) -> Vec<(i32, i32)> {
    let r = rim(f);
    let mut out = Vec::new();
    for y in 0..f.h as i32 {
        for x in 0..f.w as i32 {
            if !r[y as usize * f.w + x as usize] {
                continue;
            }
            let Some(c) = at(f, x, y) else { continue };
            if closes(c, cx) || cx.skip.contains(&c) {
                continue;
            }
            let empty = |dx: i32, dy: i32| at(f, x + dx, y + dy).is_none();
            let lit_side = empty(0, -1) || if cx.right { empty(1, 0) } else { empty(-1, 0) };
            if !lit_side {
                out.push((x, y));
            }
        }
    }
    out
}

/// Flat parts: a material mass of 12 pixels or more in a single tone (no form).
fn flat_parts(f: &Frame, cx: &Ctx) -> (usize, Vec<(i32, i32)>) {
    let mut n = 0;
    let mut cells = Vec::new();
    for m in materials(f, cx) {
        if m.len() < 12 {
            continue;
        }
        let first = at(f, m[0].0, m[0].1);
        if m.iter().all(|p| at(f, p.0, p.1) == first) {
            n += 1;
            cells.extend(m);
        }
    }
    (n, cells)
}

/// The clip rules over a clip's frames: boil (in a loop, a lone pixel that changes and comes back
/// within 2 frames while nothing round it moves), pop (a step where the figure's box jumps: width
/// by more than 4, height by more than 3), still (in a looping idle, the longest time nothing
/// changes, in ms; only ramp tones boil: a flat colour or the ink changing is a blink or a
/// detail) and wrap (in a loop, how much bigger the step from the last frame back to the
/// first is than the biggest step inside the clip).
pub fn clip(frames: &[(f64, Frame)], looped: bool, idle: bool, cx: &Ctx) -> Vec<Finding> {
    let n = frames.len();
    let mut out = Vec::new();
    let ink = frames.first().map_or(0, |f| f.1.px.iter().filter(|p| p.is_some()).count());
    // Boil.
    let mut boil = Vec::new();
    if looped && n >= 3 {
        let f = |i: usize| &frames[i % n].1;
        for i in 0..n {
            let (a, b) = (f(i), f(i + 1));
            if a.w != b.w || a.h != b.h {
                continue;
            }
            let changed: Vec<bool> = (0..a.px.len()).map(|j| a.px[j] != b.px[j]).collect();
            for j in 0..a.px.len() {
                if !changed[j] {
                    continue;
                }
                let (x, y) = ((j % a.w) as i32, (j / a.w) as i32);
                // Boil is a shaded pixel (a ramp tone) flickering: a flat colour (an eye that blinks,
                // a gem), the ink and the colours the style places change on purpose.
                if [a.px[j], b.px[j]].iter().flatten().any(|c| cx.skip.contains(c) || !cx.tone.contains_key(c)) {
                    continue;
                }
                // Only where nothing within 2 pixels changes: a still part flickering. A pixel on
                // a turning limb or a moving edge changes with its neighbours, and is motion.
                let around = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dx, dy))).filter(|&(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    (dx, dy) != (0, 0) && nx >= 0 && ny >= 0 && (nx as usize) < a.w && (ny as usize) < a.h && changed[ny as usize * a.w + nx as usize]
                });
                if around.count() > 0 {
                    continue;
                }
                let back = (2..=3).any(|k| f(i + k).px.get(j) == Some(&a.px[j]) && (2..k).all(|m| f(i + m).px.get(j) != Some(&a.px[j])));
                if back {
                    boil.push((x, y));
                }
            }
        }
    }
    let v = per_k(boil.len(), ink);
    out.push(found("boil", boil, v));
    // Pop and wrap.
    // The figure's box, limbs and props left out: the frame's pixels eroded three times (a held
    // shaft, an arm, a thin smear, each with its outline, is gone; the trunk stays) and only the
    // largest piece left kept (a weapon's head cut off from its shaft is dropped), so a weapon or
    // an arm swinging out is not a pop, the body jumping or changing size is.
    let bbox = trunk;
    let diff = |a: &Frame, b: &Frame| if a.w == b.w && a.h == b.h { (0..a.px.len()).filter(|&j| a.px[j] != b.px[j]).count() } else { a.px.len() };
    let mut pops = Vec::new();
    let steps = if looped { n } else { n.saturating_sub(1) };
    for i in 0..steps {
        let (a, b) = (bbox(&frames[i].1), bbox(&frames[(i + 1) % n].1));
        if a.0 == i32::MAX || b.0 == i32::MAX {
            continue;
        }
        let (wa, wb) = (a.2 - a.0, b.2 - b.0);
        let (ha, hb) = (a.3 - a.1, b.3 - b.1);
        if (wa - wb).abs() > 4 || (ha - hb).abs() > 3 {
            pops.push((i as i32, ((i + 1) % n) as i32));
        }
    }
    out.push(Finding { rule: "pop", count: pops.len(), value: pops.len() as f64, cells: pops });
    // Still: the longest run of unchanged frames in a looping idle.
    let mut still = 0.0f64;
    if looped && idle && n > 0 {
        for start in 0..n {
            let mut t = frames[start].0;
            let mut k = 1;
            while k < n && diff(&frames[(start + k - 1) % n].1, &frames[(start + k) % n].1) == 0 {
                t += frames[(start + k) % n].0;
                k += 1;
            }
            still = still.max(t);
        }
    }
    out.push(Finding { rule: "still", count: 0, value: still, cells: Vec::new() });
    let mut wrap = 0.0;
    if looped && n >= 3 {
        let inner = (0..n - 1).map(|i| diff(&frames[i].1, &frames[i + 1].1)).max().unwrap_or(0).max(1);
        wrap = diff(&frames[n - 1].1, &frames[0].1) as f64 / inner as f64;
    }
    out.push(Finding { rule: "wrap", count: 0, value: wrap, cells: Vec::new() });
    out
}

/// The trunk's box (x0, y0, x1, y1): the frame's pixels eroded three times (a held shaft, an arm,
/// a thin smear, each with its outline, is gone), the largest piece left; x0 is i32::MAX when
/// nothing is left.
pub fn trunk(f: &Frame) -> (i32, i32, i32, i32) {
    trunk_of(f, None)
}

/// The trunk's box as [`trunk`], or with `share` the box of every eroded piece at least that
/// share of the largest (a body the erosion cut at a thin waist or knee stays whole).
pub fn trunk_of(f: &Frame, share: Option<f64>) -> (i32, i32, i32, i32) {
    let (w, h) = (f.w as i32, f.h as i32);
    let mut on: Vec<bool> = f.px.iter().map(|p| p.is_some()).collect();
    for _ in 0..3 {
        let prev = on.clone();
        let at = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && prev[(y * w + x) as usize];
        for y in 0..h {
            for x in 0..w {
                on[(y * w + x) as usize] = at(x, y) && at(x + 1, y) && at(x - 1, y) && at(x, y + 1) && at(x, y - 1);
            }
        }
    }
    let mut label = vec![usize::MAX; on.len()];
    let mut sizes: Vec<usize> = Vec::new();
    for start in 0..on.len() {
        if !on[start] || label[start] != usize::MAX {
            continue;
        }
        let id = sizes.len();
        let mut stack = vec![start];
        label[start] = id;
        let mut n = 0;
        while let Some(j) = stack.pop() {
            n += 1;
            let (x, y) = (j as i32 % w, j as i32 / w);
            for (dx, dy) in N4 {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && ny >= 0 && nx < w && ny < h {
                    let k = (ny * w + nx) as usize;
                    if on[k] && label[k] == usize::MAX {
                        label[k] = id;
                        stack.push(k);
                    }
                }
            }
        }
        sizes.push(n);
    }
    let big = (0..sizes.len()).max_by_key(|&i| sizes[i]);
    let mut b = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for j in 0..f.px.len() {
        let keep = match share {
            None => Some(label[j]) == big,
            Some(sh) => label[j] != usize::MAX && big.map_or(false, |b| sizes[label[j]] as f64 >= sh * sizes[b] as f64),
        };
        if on[j] && keep {
            let (x, y) = ((j % f.w) as i32, (j / f.w) as i32);
            b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
        }
    }
    b
}

/// The colours some frames use together, and of them the pairs nearest each other (in Oklab, the
/// `most` nearest, nearest first): the ones to make one when there are too many.
pub fn colours_used(frames: &[&Frame], most: usize) -> (Vec<Rgb>, Vec<(Rgb, Rgb, f64)>) {
    let mut all: Vec<Rgb> = frames.iter().flat_map(|f| f.px.iter().flatten().copied()).collect();
    all.sort();
    all.dedup();
    let lab: Vec<(f64, f64, f64)> = all.iter().map(|c| oklab(*c)).collect();
    let mut pairs: Vec<(Rgb, Rgb, f64)> = Vec::new();
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            let (p, q) = (lab[i], lab[j]);
            pairs.push((all[i], all[j], ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2) + (p.2 - q.2).powi(2)).sqrt()));
        }
    }
    pairs.sort_by(|a, b| a.2.total_cmp(&b.2));
    pairs.truncate(most);
    (all, pairs)
}

/// A palette cut to `most` colours: the nearest two (in Oklab, hue and chroma counted three times
/// lightness, so a ramp gives up its steps before a blue turns grey) made one, again and again, the
/// one fewer pixels use taking the other's colour. Returns what each colour becomes (only those
/// that change). `counts`: each colour and how many pixels use it.
pub fn reduce(counts: &[(Rgb, usize)], most: usize) -> HashMap<Rgb, Rgb> {
    // Each group: its colour (the most used of it), its pixels and the colours in it.
    let mut groups: Vec<(Rgb, usize, Vec<Rgb>)> = counts.iter().map(|(c, n)| (*c, *n, vec![*c])).collect();
    groups.sort();
    while groups.len() > most.max(1) {
        let lab: Vec<(f64, f64, f64)> = groups.iter().map(|g| oklab(g.0)).collect();
        let mut best = (0, 1, f64::MAX);
        for i in 0..groups.len() {
            for j in i + 1..groups.len() {
                let (p, q) = (lab[i], lab[j]);
                let d = (p.0 - q.0).powi(2) + 9.0 * ((p.1 - q.1).powi(2) + (p.2 - q.2).powi(2));
                if d < best.2 {
                    best = (i, j, d);
                }
            }
        }
        let (i, j, _) = best;
        let gone = groups.remove(j);
        let keep = &mut groups[i];
        if gone.1 > keep.1 {
            keep.0 = gone.0;
        }
        keep.1 += gone.1;
        keep.2.extend(gone.2);
    }
    groups.into_iter().flat_map(|(to, _, from)| from.into_iter().filter(move |c| *c != to).map(move |c| (c, to))).collect()
}

/// Oklab (L, a, b) of an sRGB colour (Björn Ottosson's matrices).
pub fn oklab(c: Rgb) -> (f64, f64, f64) {
    let lin = |v: u8| {
        let v = v as f64 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (lin(c[0]), lin(c[1]), lin(c[2]));
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    (
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    )
}

/// sRGB from Oklab, clamped to the gamut.
pub fn from_oklab((l, a, b): (f64, f64, f64)) -> Rgb {
    let l_ = l + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = l - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = l - 0.0894841775 * a - 1.2914855480 * b;
    let (l3, m3, s3) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    let r = 4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3;
    let g = -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3;
    let bb = -0.0041960863 * l3 - 0.7034186147 * m3 + 1.7076147010 * s3;
    let enc = |v: f64| {
        let v = v.clamp(0.0, 1.0);
        let e = if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (e * 255.0 + 0.5).floor().clamp(0.0, 255.0) as u8
    };
    [enc(r), enc(g), enc(bb)]
}

/// Hue in degrees (0 red, 60 yellow, 240 blue) and saturation (HSV) of a colour.
pub fn hue_sat(c: Rgb) -> (f64, f64) {
    let (r, g, b) = (c[0] as f64 / 255.0, c[1] as f64 / 255.0, c[2] as f64 / 255.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let d = mx - mn;
    let s = if mx <= 0.0 { 0.0 } else { d / mx };
    if d <= 1e-9 {
        return (0.0, s);
    }
    let h = if mx == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if mx == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    (h, s)
}

/// Warmth: 180 at yellow-orange (60 degrees), 0 at blue (240).
pub fn warmth(c: Rgb) -> f64 {
    let (h, _) = hue_sat(c);
    let d = (h - 60.0).rem_euclid(360.0);
    180.0 - d.min(360.0 - d)
}

/// The first step of a ramp whose Oklab hue turns more than 8 degrees against the ramp's overall
/// turn, among steps with chroma 0.025 or more (below that the hue is noise).
pub fn hue_turns_back(r: &[Rgb]) -> Option<usize> {
    let hs: Vec<(usize, f64)> = r
        .iter()
        .enumerate()
        .filter_map(|(k, c)| {
            let (_, a, b) = oklab(*c);
            ((a * a + b * b).sqrt() >= 0.025).then(|| (k, b.atan2(a).to_degrees()))
        })
        .collect();
    let d: Vec<(usize, f64)> = hs.windows(2).map(|w| (w[1].0, (w[1].1 - w[0].1 + 540.0).rem_euclid(360.0) - 180.0)).collect();
    let total: f64 = d.iter().map(|x| x.1).sum();
    d.iter().find(|x| x.1 * total.signum() < -8.0).map(|x| x.0)
}

/// One ramp's report: steps, Oklab lightness steps, hue shift (warmth of the lightest step minus
/// the darkest's, in degrees: positive when lights are warmer), whether it is neutral (grey, the
/// hue rule does not apply), where its saturation peaks.
#[derive(Clone, Debug)]
pub struct RampReport {
    pub name: String,
    pub steps: usize,
    pub dl: Vec<f64>,
    pub shift: f64,
    pub neutral: bool,
    pub peak: usize,
    /// Problems, each a short phrase; empty when the ramp is fine.
    pub warn: Vec<String>,
    /// The reason given by a `lint allow hue RAMP because ...` line.
    pub allowed: Option<String>,
}

/// The palette rules on the ramps a sprite uses: 4 to 10 steps; Oklab lightness steps of 0.06 to
/// 0.15 (closer steps read as one tone, wider ones as a jump); lights warmer than darks unless the
/// ramp is grey; saturation highest between the ends. Problems are warnings: a ramp may break a
/// rule for a reason (`lint allow hue RAMP because ...`).
pub fn ramps(s: &Sprite) -> Vec<RampReport> {
    let mut names: Vec<&String> = s.ramps.keys().filter(|n| s.regions.values().any(|r| matches!(r, Region::Ramp(m) | Region::Tone(m, _) if m == *n))).collect();
    names.sort();
    names
        .into_iter()
        .map(|n| {
            let r = &s.ramps[n];
            let dl: Vec<f64> = r.windows(2).map(|w| oklab(w[1]).0 - oklab(w[0]).0).collect();
            let sats: Vec<f64> = r.iter().map(|c| hue_sat(*c).1).collect();
            let neutral = sats.iter().sum::<f64>() / sats.len() as f64 <= 0.12;
            let shift = warmth(r[r.len() - 1]) - warmth(r[0]);
            let peak = (0..r.len()).max_by(|&a, &b| sats[a].partial_cmp(&sats[b]).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(0);
            let allowed = s.lint_allow.iter().find(|(rule, what, _)| rule == "hue" && what == n).map(|a| a.2.clone());
            let mut warn = Vec::new();
            if !(4..=10).contains(&r.len()) {
                warn.push(format!("{} steps (4 to 10)", r.len()));
            }
            if let Some(m) = dl.iter().cloned().fold(None, |a: Option<f64>, v| Some(a.map_or(v, |a| a.min(v)))) {
                if m < 0.06 {
                    warn.push(format!("lightness step {:.3} under 0.06", m));
                }
            }
            if let Some(m) = dl.iter().cloned().fold(None, |a: Option<f64>, v| Some(a.map_or(v, |a| a.max(v)))) {
                if m > 0.15 {
                    warn.push(format!("lightness step {:.3} over 0.15", m));
                }
            }
            if !neutral && allowed.is_none() {
                if shift < 3.0 {
                    warn.push(format!("hue shift {:+.0} (lights should be warmer)", shift));
                }
                // The hue turns one way along the ramp (Oklab hue, steps with colour enough to
                // have one): a step turning back against the rest reads as a stray material.
                if let Some(k) = hue_turns_back(r) {
                    warn.push(format!("hue turns back at step {}", k));
                }
                if r.len() >= 4 && (peak == 0 || peak == r.len() - 1) {
                    warn.push("saturation peaks at an end".to_string());
                }
            }
            RampReport { name: n.clone(), steps: r.len(), dl, shift, neutral, peak, warn, allowed }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Rgb = [10, 10, 10];
    const B: Rgb = [200, 200, 200];

    fn frame(rows: &[&str], key: &[(char, Rgb)]) -> Frame {
        let w = rows[0].len();
        let px = rows.concat().chars().map(|c| key.iter().find(|k| k.0 == c).map(|k| k.1)).collect();
        Frame { w, h: rows.len(), px }
    }

    fn ctx() -> Ctx {
        Ctx { ink: A, skip: HashSet::new(), tone: HashMap::new(), right: false, ground: None, glow: HashSet::new(), model: false }
    }

    #[test]
    fn a_ramp_whose_hue_turns_back_is_caught() {
        let even = crate::sprite::ramp::generate([0x5e, 0x22, 0x28], 6, 30.0, 0.5, Some(0.6));
        assert_eq!(hue_turns_back(&even), None);
        let mut bad = even.clone();
        bad[3] = [0x30, 0x60, 0x40];
        assert!(hue_turns_back(&bad).is_some());
    }

    #[test]
    fn a_blob_fills_its_hull_and_a_figure_with_limbs_does_not() {
        let square = frame(&["aaaa", "aaaa", "aaaa", "aaaa"], &[('a', A)]);
        assert!((solidity(&square) - 100.0).abs() < 1e-9);
        let figure = frame(&["a...a", ".a.a.", "..a..", "..a..", ".a.a."], &[('a', A)]);
        assert!(solidity(&figure) < 60.0, "{}", solidity(&figure));
    }

    #[test]
    fn an_edge_as_dark_as_the_ground_is_lost_and_a_lit_one_is_not() {
        let dark = frame(&["aaa", "aaa", "aaa"], &[('a', A)]);
        assert_eq!(ground(&dark, [12, 12, 12]).len(), 8);
        let lit = frame(&["bbb", "bbb", "bbb"], &[('b', B)]);
        assert!(ground(&lit, [12, 12, 12]).is_empty());
    }

    #[test]
    fn the_head_rule_measures_the_head_groups_smaller_side() {
        let text = "sprite t 8x8\nregion h #c08060\nregion b #404040\nrows\n.\n. 4h\n. 4h\n. 4h\n. 6b\n. 6b\nend\ngroup head chars=h\n";
        let s = super::super::format::parse(text, &|_| Err(String::new())).unwrap();
        let f = head(&s).unwrap();
        assert_eq!(f.value, 3.0);
        assert_eq!(f.grade(), Grade::Fail);
    }

    fn count(f: &Frame, rule: &str) -> usize {
        super::frame(f, &ctx()).into_iter().find(|x| x.rule == rule).map_or(0, |x| x.count)
    }

    #[test]
    fn an_orphan_and_a_speck() {
        let f = frame(&["aaaaa", "aaaaa", "aabaa", "aaaaa"], &[('a', A), ('b', B)]);
        assert_eq!(count(&f, "orphans"), 1);
        assert_eq!(count(&f, "specks"), 1);
        let f = frame(&["aaaaa", "aabba", "aaaaa"], &[('a', A), ('b', B)]);
        assert_eq!(count(&f, "orphans"), 0);
    }

    #[test]
    fn a_one_three_one_stair_is_a_jaggy_and_a_steady_curve_is_not() {
        // Left edge positions per row: runs 1,1,3,1,1 stepping one way: the 3 is a jaggy.
        let rows = ["......aaaa", ".....aaaaa", "....aaaaaa", "....aaaaaa", "....aaaaaa", "...aaaaaaa", "..aaaaaaaa", ".aaaaaaaaa", "aaaaaaaaaa"];
        let f = frame(&rows, &[('a', A)]);
        assert!(jaggies(&f).iter().any(|&(x, _)| x == 4), "{:?}", jaggies(&f));
        // Runs 1,1,2,2,3: steady.
        let rows = ["........aa", ".......aaa", "......aaaa", "......aaaa", ".....aaaaa", ".....aaaaa", "....aaaaaa", "....aaaaaa", "....aaaaaa", "...aaaaaaa"];
        let f = frame(&rows, &[('a', A)]);
        assert!(!jaggies(&f).iter().any(|&(x, y)| x >= 3 && y < 9 && x < 9), "{:?}", jaggies(&f));
    }

    #[test]
    fn an_l_corner_in_a_line_is_a_double() {
        // A 1-pixel diagonal line with one doubled step.
        let rows = ["a....", ".a...", ".aa..", "...a."];
        let f = frame(&rows, &[('a', A)]);
        assert_eq!(doubles(&f).len(), 1, "{:?}", doubles(&f));
        // A clean diagonal and a square corner have none.
        let f = frame(&["a...", ".a..", "..a.", "...a"], &[('a', A)]);
        assert!(doubles(&f).is_empty());
        let f = frame(&["aaaa", "a...", "a...", "a..."], &[('a', A)]);
        assert!(doubles(&f).is_empty());
    }

    #[test]
    fn parallel_stair_bands_are_banding() {
        // A one-pixel band of b between a and c, stepping right each row for 5 rows.
        let rows = ["abcccccc", "aabccccc", "aaabcccc", "aaaabccc", "aaaaabcc"];
        let c: Rgb = [90, 90, 90];
        let f = frame(&rows, &[('a', A), ('b', B), ('c', c)]);
        assert_eq!(banding(&f).len(), 5);
        // A straight vertical stripe never steps: not banding.
        let rows = ["abccc", "abccc", "abccc", "abccc"];
        let f = frame(&rows, &[('a', A), ('b', B), ('c', c)]);
        assert!(banding(&f).is_empty());
    }

    #[test]
    fn oklab_round_trips() {
        for c in [[0u8, 0, 0], [255, 255, 255], [200, 30, 90], [17, 140, 230]] {
            assert_eq!(from_oklab(oklab(c)), c);
        }
        assert!((oklab([255, 255, 255]).0 - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_pixel_that_flickers_in_a_loop_is_boil() {
        let a = frame(&["aaaa", "aaaa", "aaaa"], &[('a', B)]);
        let mut b = a.clone();
        b.px[5] = Some(A);
        let frames = vec![(100.0, a.clone()), (100.0, b), (100.0, a.clone()), (100.0, a)];
        let mut cx = ctx();
        cx.tone.insert(A, (0, 0));
        cx.tone.insert(B, (0, 1));
        let r = clip(&frames, true, true, &cx);
        assert_eq!(r.iter().find(|x| x.rule == "boil").unwrap().count, 1);
        assert_eq!(r.iter().find(|x| x.rule == "still").unwrap().value, 300.0);
    }
}
