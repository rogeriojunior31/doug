// Styles: the ordered passes that turn a region grid into pixels.
//
// Each pass reads and writes two layers over the grid: `tone` (the ramp step a shaded pixel took,
// -1 for empty, flat and fixed-tone pixels) and `col` (its colour). A pass a style does not list
// does not run.

use super::grid::{Grid, EMPTY};
use super::{luma, mix, Frame, Lamp, Region, Rgb, Sprite};

#[derive(Clone, Debug, PartialEq)]
pub enum Pass {
    /// Shades each connected mass from its ramp, lit from the top left (or top right):
    /// three bands across the mass's box by position (`wx` across, `wy` down, split at `cuts`),
    /// edges facing the light a step up, facing away a step down, the lit corner the top step.
    /// Masses under 3 cells across take the small-mass rules.
    Shade { wx: f64, wy: f64, cuts: (f64, f64), right: bool },
    /// A tone with no neighbour of its own takes the tone most of its neighbours have, `times`
    /// passes: clusters, not speckle.
    Despeckle { times: usize },
    /// The sprite's lamp: edges facing it within `near` of its radius take the top step mixed
    /// `mix` (`mix_odd` on odd frames) toward its colour; farther ones the next step, `far`.
    Lamp { near: f64, mix: f64, mix_odd: f64, far: f64 },
    /// A shaded edge pixel darker than `below` (luma) climbs one step, to hold off a dark backdrop.
    LiftDark { below: f64 },
    /// The sprite's glints, in `color`.
    Glints { color: Rgb },
    /// The sprite's sparks, in `color`.
    Sparks { color: Rgb },
    /// A rim of light: the edge of the silhouette on one side (`side`, a unit step: right for a
    /// back light against a top-left key, top for the catch light on plate), `depth` pixels in,
    /// climbs `steps` steps of its ramp (fixed-tone and shaded regions; flat colours keep theirs).
    /// `ramps`, when not empty: only regions of those ramps (polished metal, not cloth).
    Rim { steps: i32, side: (i32, i32), depth: i32, ramps: Vec<String> },
    /// One pixel of ink around the ink. Selective: under or left of a shaded material whose
    /// darkest step is at least `soften` luma, the line is that darkest step instead.
    /// `tones`: fixed-tone regions (hand-toned clusters) soften the line like shaded ones.
    Outline { selective: bool, soften: f64, tones: bool },
    /// Selective anti-aliasing: an outline pixel at the elbow of a stair in the silhouette (the
    /// drawing on two sides at a right angle, line or nothing on the other two, both legs two or
    /// more long) takes the step of the
    /// neighbours' ramps nearest its colour mixed `mix` toward the drawing beside it (no new colour), so curves read round and not stepped. Run after
    /// `outline`.
    Aa { mix: f64 },
    /// Clean-up of the cells a free turn put on the grid (`clean`): runs on the region grid when
    /// a frame is posed, before the other passes, wherever the line stands.
    Clean(super::clean::Opts),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub ink: Rgb,
    pub passes: Vec<Pass>,
}

impl Default for Style {
    fn default() -> Style {
        Style { ink: [0x15, 0x14, 0x1a], passes: Vec::new() }
    }
}

const MAGENTA: Rgb = [255, 0, 255];

struct Layers<'a> {
    s: &'a Sprite,
    g: &'a Grid,
    comp: Vec<i32>,
    boxes: Vec<[i32; 4]>,
    tone: Vec<i32>,
    col: Vec<Option<Rgb>>,
    /// Each char's region and ramp, looked up once per frame (chars under 256; others go through
    /// the sprite's maps).
    regs: Vec<Option<&'a Region>>,
    rmps: Vec<Option<&'a Vec<Rgb>>>,
    over: &'a [(char, Region)],
    lamp: Option<&'a Lamp>,
}

impl<'a> Layers<'a> {
    fn region(&self, ch: char) -> Option<&'a Region> {
        match self.regs.get(ch as usize) {
            Some(r) => *r,
            None => self.over.iter().rfind(|(c, _)| *c == ch).map(|(_, r)| r).or_else(|| self.s.regions.get(&ch)),
        }
    }

    fn ramp(&self, ch: char) -> Option<&'a Vec<Rgb>> {
        match self.rmps.get(ch as usize) {
            Some(r) => *r,
            None => match self.region(ch) {
                Some(Region::Ramp(n)) | Some(Region::Tone(n, _)) => self.s.ramps.get(n),
                _ => None,
            },
        }
    }

    /// Step `t` of the region's ramp, clamped to the ramp's length.
    fn step(&self, ch: char, t: i32) -> Option<Rgb> {
        self.ramp(ch).map(|r| r[(t.max(0) as usize).min(r.len() - 1)])
    }

    fn top(&self, ch: char) -> i32 {
        self.ramp(ch).map_or(3, |r| r.len() as i32 - 1)
    }
}

/// Runs the sprite's style over a grid.
pub fn apply(s: &Sprite, g: &Grid, odd: bool) -> Frame {
    apply_with(s, g, odd, &[], s.lamp.as_ref())
}

/// `apply` with some regions replaced (a frame's `recolor`, as flat colours) and the lamp given,
/// without copying the sprite.
pub fn apply_with(s: &Sprite, g: &Grid, odd: bool, over: &[(char, Region)], lit: Option<&Lamp>) -> Frame {
    let (comp, boxes) = g.masses();
    let n = g.w * g.h;
    let mut regs: Vec<Option<&Region>> = vec![None; 256];
    let mut rmps: Vec<Option<&Vec<Rgb>>> = vec![None; 256];
    for (&ch, r) in s.regions.iter().chain(over.iter().map(|(c, r)| (c, r))) {
        if (ch as usize) < 256 {
            regs[ch as usize] = Some(r);
            rmps[ch as usize] = match r {
                Region::Ramp(m) | Region::Tone(m, _) => s.ramps.get(m),
                _ => None,
            };
        }
    }
    let mut l = Layers { s, g, comp, boxes, tone: vec![-1; n], col: vec![None; n], regs, rmps, over, lamp: lit };
    base_colours(&mut l, odd);
    for p in &s.style.passes {
        match *p {
            Pass::Shade { wx, wy, cuts, right } => shade(&mut l, wx, wy, cuts, right),
            Pass::Despeckle { times } => despeckle(&mut l, times),
            Pass::Lamp { near, mix, mix_odd, far } => lamp(&mut l, near, if odd { mix_odd } else { mix }, far),
            Pass::LiftDark { below } => lift_dark(&mut l, below),
            Pass::Glints { color } => glints(&mut l, color),
            Pass::Sparks { color } => sparks(&mut l, color, odd),
            Pass::Rim { steps, side, depth, ref ramps } => rim(&mut l, steps, side, depth, ramps),
            Pass::Outline { selective, soften, tones } => outline(&mut l, s.style.ink, selective, soften, tones),
            Pass::Aa { mix } => aa(&mut l, mix),
            Pass::Clean(_) => {}
        }
    }
    Frame { w: g.w, h: g.h, px: l.col }
}

/// Flat and fixed-tone regions; shaded regions start at their mid step (a style without `shade`
/// still shows them). An unknown char is magenta, so it shows.
fn base_colours(l: &mut Layers, odd: bool) {
    for i in 0..l.col.len() {
        let ch = l.g.cells[i];
        if ch == EMPTY {
            continue;
        }
        l.col[i] = match l.region(ch) {
            None => Some(MAGENTA),
            Some(Region::Flat(c)) => Some(if odd { *l.s.flicker.get(&ch).unwrap_or(c) } else { *c }),
            Some(Region::Tone(_, t)) => l.step(ch, *t as i32).or(Some(MAGENTA)),
            Some(Region::Ramp(_)) => l.step(ch, 1).or(Some(MAGENTA)),
        };
    }
}

fn shade(l: &mut Layers, wx: f64, wy: f64, cuts: (f64, f64), right: bool) {
    let (w, h) = (l.g.w as i32, l.g.h as i32);
    // Mirrored for a light from the top right: "left" is the lit side.
    let side = if right { 1 } else { -1 };
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let ch = l.g.cells[i];
            if ch == EMPTY || !matches!(l.region(ch), Some(Region::Ramp(_))) || l.ramp(ch).is_none() {
                continue;
            }
            let b = l.boxes[l.comp[i] as usize];
            let (bw, bh) = (b[2] - b[0], b[3] - b[1]);
            let up = l.g.at(x, y - 1) != ch;
            let dn = l.g.at(x, y + 1) != ch;
            let lf = l.g.at(x + side, y) != ch;
            let rt = l.g.at(x - side, y) != ch;
            let top = l.top(ch);
            let t = if bw >= 3 && bh >= 3 {
                let across = if right { b[2] - x } else { x - b[0] };
                let s = (across as f64 / bw as f64) * wx + ((y - b[1]) as f64 / bh as f64) * wy;
                let t = if s < cuts.0 { 2 } else if s < cuts.1 { 1 } else { 0 };
                if up && lf && !dn && !rt {
                    top
                } else if (up || lf) && !dn && !rt {
                    (t + 1).min(top)
                } else if (dn || rt) && !up && !lf {
                    (t - 1).max(0)
                } else {
                    t
                }
            } else if (dn || rt) && !up && !lf {
                0
            } else if up && lf && !dn && !rt {
                top
            } else if (up || lf) && !dn {
                2
            } else {
                1
            };
            l.tone[i] = t;
            l.col[i] = l.step(ch, t);
        }
    }
}

fn despeckle(l: &mut Layers, times: usize) {
    let (w, h) = (l.g.w, l.g.h);
    for _ in 0..times {
        for y in 1..h.saturating_sub(1) {
            for x in 1..w.saturating_sub(1) {
                let i = y * w + x;
                let t = l.tone[i];
                if t < 0 {
                    continue;
                }
                let nb: Vec<usize> = [i - 1, i + 1, i - w, i + w].into_iter().filter(|&j| l.comp[j] == l.comp[i]).collect();
                if nb.is_empty() || nb.iter().any(|&j| l.tone[j] == t) {
                    continue;
                }
                let mut count = [0usize; 4];
                for &j in &nb {
                    count[(l.tone[j] as usize).min(3)] += 1;
                }
                let most = *count.iter().max().unwrap_or(&0);
                let mut best = count.iter().position(|&c| c == most).unwrap_or(0) as i32;
                if most < 2 {
                    // No majority: the neighbour's tone nearest its own (the first such, in
                    // left, right, up, down order).
                    let mut tones: Vec<i32> = nb.iter().map(|&j| l.tone[j]).collect();
                    tones.sort_by_key(|&a| (a - t).abs());
                    best = tones[0];
                }
                l.tone[i] = best;
                l.col[i] = l.step(l.g.cells[i], best);
            }
        }
    }
}

fn lamp(l: &mut Layers, near: f64, near_mix: f64, far: f64) {
    let Some(lp) = l.lamp.cloned() else { return };
    let (w, h) = (l.g.w as i32, l.g.h as i32);
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if l.tone[i] < 0 {
                continue;
            }
            let (dx, dy) = (lp.x - x as f64, lp.y - y as f64);
            let d = dx.hypot(dy);
            if d > lp.r || d < 1.0 {
                continue;
            }
            // The neighbour toward the lamp, along its main axis: only an edge facing it lights.
            let sgn = |v: f64| if v > 0.0 { 1 } else if v < 0.0 { -1 } else { 0 };
            let (sx, sy) = if dx.abs() >= dy.abs() { (sgn(dx), 0) } else { (0, sgn(dy)) };
            let ch = l.g.cells[i];
            if l.g.at(x + sx, y + sy) == ch {
                continue;
            }
            // Two strengths only, near and far, so the lit edge is a run of one colour.
            let close = d < lp.r * near;
            let top = l.top(ch);
            if let Some(c) = l.step(ch, if close { top } else { top - 1 }) {
                l.col[i] = Some(mix(c, lp.c, if close { near_mix } else { far }));
            }
        }
    }
}

fn lift_dark(l: &mut Layers, below: f64) {
    let (w, h) = (l.g.w as i32, l.g.h as i32);
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let ch = l.g.cells[i];
            if l.tone[i] < 0 || l.tone[i] >= l.top(ch) {
                continue;
            }
            let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| l.g.at(x + dx, y + dy) == EMPTY);
            if !edge || l.col[i].map_or(true, |c| luma(c) >= below) {
                continue;
            }
            l.col[i] = l.step(ch, l.tone[i] + 1);
        }
    }
}

fn glints(l: &mut Layers, color: Rgb) {
    let w = l.g.w as i32;
    for gl in &l.s.glints {
        for x in [gl.x, gl.x + 1] {
            let i = gl.y * w + x;
            if x < 0 || x >= w || i < 0 || i as usize >= l.col.len() || l.col[i as usize].is_none() {
                continue;
            }
            if gl.on.as_ref().map_or(true, |on| on.contains(l.g.cells[i as usize])) {
                l.col[i as usize] = Some(color);
            }
        }
    }
}

fn sparks(l: &mut Layers, color: Rgb, odd: bool) {
    if let Some(need) = l.s.spark_need {
        if !l.g.cells.contains(&need) {
            return;
        }
    }
    let (w, h) = (l.g.w as i32, l.g.h as i32);
    for &(x, y) in &l.s.sparks[odd as usize] {
        if x >= 0 && y >= 0 && x < w && y < h {
            l.col[(y * w + x) as usize] = Some(color);
        }
    }
}

fn rim(l: &mut Layers, steps: i32, (dx, dy): (i32, i32), depth: i32, ramps: &[String]) {
    let (w, h) = (l.g.w as i32, l.g.h as i32);
    // The edge cells first, then only those in a run of two or more along the edge: a lone lit
    // pixel on a stair of a diagonal edge is a speck, not a rim.
    let mut lit: Vec<Option<Rgb>> = vec![None; l.col.len()];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let ch = l.g.cells[i];
            if ch == EMPTY || l.col[i].is_none() {
                continue;
            }
            if !(1..=depth).any(|k| l.g.at(x + dx * k, y + dy * k) == EMPTY) {
                continue;
            }
            let (name, t) = match l.region(ch) {
                Some(Region::Tone(n, t)) => (n, *t as i32),
                Some(Region::Ramp(n)) if l.tone[i] >= 0 => (n, l.tone[i]),
                _ => continue,
            };
            if !ramps.is_empty() && !ramps.iter().any(|r| r == name) {
                continue;
            }
            lit[i] = l.step(ch, (t + steps).min(l.top(ch)));
        }
    }
    // Along the edge: up and down for a side light, left and right for a top or bottom one.
    let (ax, ay) = (dy.abs(), dx.abs());
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if lit[i].is_none() {
                continue;
            }
            let on = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && lit[(y * w + x) as usize].is_some();
            if on(x + ax, y + ay) || on(x - ax, y - ay) {
                l.col[i] = lit[i];
            }
        }
    }
}

fn aa(l: &mut Layers, m: f64) {
    let (w, h) = (l.g.w as i32, l.g.h as i32);
    let col = l.col.clone();
    let body = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && l.g.cells[(y * w + x) as usize] != EMPTY && col[(y * w + x) as usize].is_some();
    let bare = |x: i32, y: i32| !body(x, y);
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if l.g.cells[i] != EMPTY || col[i].is_none() {
                continue;
            }
            for (dx, dy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                // Both legs of the stair two or more long: a one-pixel step is a jag, not a curve.
                if body(x + dx, y) && body(x, y + dy) && bare(x - dx, y) && bare(x, y - dy)
                    && body(x + 2 * dx, y) && body(x, y + 2 * dy) && bare(x + dx, y - dy)
                {
                    let (ja, jb) = ((y * w + x + dx) as usize, ((y + dy) * w + x) as usize);
                    let want = mix(col[i].unwrap(), mix(col[ja].unwrap(), col[jb].unwrap(), 0.5), m);
                    // The nearest colour the sprite already has beside it: a step of either
                    // neighbour's ramp, so the pass adds no colour to the palette.
                    let mut options: Vec<Rgb> = Vec::new();
                    for j in [ja, jb] {
                        match l.ramp(l.g.cells[j]) {
                            Some(r) => options.extend(r.iter().copied()),
                            None => options.push(col[j].unwrap()),
                        }
                    }
                    let d = |c: Rgb| (0..3).map(|k| (c[k] as f64 - want[k] as f64).powi(2)).sum::<f64>();
                    let best = options.into_iter().min_by(|p, q| d(*p).partial_cmp(&d(*q)).unwrap());
                    l.col[i] = best.or(Some(want));
                    break;
                }
            }
        }
    }
}

fn outline(l: &mut Layers, ink: Rgb, selective: bool, soften: f64, tones: bool) {
    let (w, h) = (l.g.w as i32, l.g.h as i32);
    let col = l.col.clone();
    let regs = &l.regs;
    let (sr, ov) = (l.s, l.over);
    let region = |ch: char| match regs.get(ch as usize) {
        Some(r) => *r,
        None => ov.iter().rfind(|(c, _)| *c == ch).map(|(_, r)| r).or_else(|| sr.regions.get(&ch)),
    };
    let cells = l.g;
    let fixed = |j: usize| tones && matches!(region(cells.cells[j]), Some(Region::Tone(..)));
    let shaded = |j: usize| col[j].is_some() && (l.tone[j] >= 0 || fixed(j));
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if col[i].is_some() {
                continue;
            }
            if ![(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| l.g.at(x + dx, y + dy) != EMPTY) {
                continue;
            }
            let mut c = ink;
            let in_r = x + 1 < w && shaded(i + 1);
            let in_d = y + 1 < h && shaded(i + w as usize);
            if selective && (in_r || in_d) {
                let j = if in_d { i + w as usize } else { i + 1 };
                // Only a light material softens its line: a dark one's darkest step would vanish
                // into a dark backdrop.
                if let Some(d) = l.step(l.g.cells[j], 0) {
                    if luma(d) >= soften {
                        c = d;
                    }
                }
            }
            l.col[i] = Some(c);
        }
    }
}
