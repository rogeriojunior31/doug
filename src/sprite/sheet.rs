// Angle sheets: a held item (a bone with `angles=N`) drawn once at each of N angles, then reused
// every frame, snapped to the nearest approved angle (never rotated live).
//
// The item's pixels at rest are styled once (the drawing as the style shades it), and every angle
// is made from those colours, so the turned item keeps its tones (a blade's light edge stays its
// light edge) and makes no new colour:
//
// - A straight item (a sword, a halberd's shaft: every slice across its axis one run, the axis
//   drawn along a pixel axis) is REDRAWN per angle from its measured parts. The slices group into
//   segments of one width (pommel, grip, guard, blade, tip); a long segment is drawn as parallel
//   lines, one per lane across it, each an 8-connected line from its start to its end, the lanes
//   one pixel apart along the minor axis, so the width stays constant and the edges are clean
//   pixel lines; a wide segment (a guard) is drawn as lines across the axis. Each pixel takes the
//   colour its slice and lane had at rest.
// - Any other item is turned with cleanEdge (`rotate`) on its colours, then lone pixels are dropped.
//
// An approved `angle BONE DEG at=X,Y KEY=COLOUR ...` block in the .char replaces the generated
// entry for that angle (the artist's fix); a `pose BONE NAME angle=DEG ...` block adds a drawn
// entry of its own (a pose sheet for a limb: a fist raised, an arm foreshortened), which frames
// snap to near its angle or take by name. With `light=key` a turned entry keeps its lit side toward
// the light: where the turn put the item's lit side away from it, its tones are mirrored across
// its axis (`relight`). `measure` checks an entry against the item at rest:
// length, width, guard, colours and loose pixels.

use super::rotate::{self, Cell, Method};
use super::Rgb;
use std::collections::{HashMap, HashSet};

/// A cell of an entry: position in the drawing (as if the bone were at rest) and its colour.
pub type Px = (i32, i32, Rgb);

/// A run of slices of one width along the item's axis.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    /// Slices a0..=a1 along the axis, lanes o0..=o1 across it (item coordinates).
    pub a0: i32,
    pub a1: i32,
    pub o0: i32,
    pub o1: i32,
}

impl Segment {
    pub fn len(&self) -> i32 {
        self.a1 - self.a0 + 1
    }
    pub fn width(&self) -> i32 {
        self.o1 - self.o0 + 1
    }
    /// Longer along the axis than across it (a blade, a grip); otherwise wide (a guard).
    pub fn long(&self) -> bool {
        self.len() >= self.width()
    }
}

/// The item measured at rest: its axis and its segments, and each (slice, lane) colour.
#[derive(Clone, Debug)]
pub struct Straight {
    /// The axis as drawn, a unit vector along a pixel axis, and the across vector (the axis turned
    /// a quarter clockwise).
    pub u0: (f64, f64),
    pub v0: (f64, f64),
    pub segments: Vec<Segment>,
    pub colour: HashMap<(i32, i32), Rgb>,
}

/// The item's sheet: `n` entries, entry k at k * 360 / n degrees (clockwise on screen).
#[derive(Clone, Debug)]
pub struct Sheet {
    pub n: usize,
    pub entries: Vec<Vec<Px>>,
    /// Which entries come from approved `angle` blocks.
    pub approved: Vec<bool>,
    pub straight: Option<Straight>,
    /// The item at rest.
    pub rest: Vec<Px>,
    pub pivot: (f64, f64),
    /// Every entry's angle: the `n` generated ones (k * 360 / n), then the drawn poses'.
    pub angles: Vec<f64>,
    /// The names of the drawn poses (entries `n..`).
    pub names: Vec<String>,
}

impl Sheet {
    /// The entry nearest an angle: the nearest generated one, unless a drawn pose is as near.
    pub fn pick(&self, angle: f64) -> usize {
        let g = index(self.n, angle);
        if self.angles.len() == self.n {
            return g;
        }
        let gap = |e: usize| ((angle - self.angles[e] + 180.0).rem_euclid(360.0) - 180.0).abs();
        let mut best = (g, gap(g));
        for e in self.n..self.angles.len() {
            if gap(e) <= best.1 + 1e-9 {
                best = (e, gap(e));
            }
        }
        best.0
    }

    /// The entry kept for each of a run of angles (`hold`), with drawn poses among the entries;
    /// `forced` names an entry for a frame (a `use=` pose), which the run then holds from.
    pub fn hold(&self, angles: &[f64], forced: &[Option<usize>]) -> Vec<usize> {
        if self.angles.len() == self.n && forced.iter().all(|f| f.is_none()) {
            return hold(self.n, angles);
        }
        let step = 360.0 / self.n as f64;
        let mut out = Vec::with_capacity(angles.len());
        let mut cur: Option<usize> = None;
        for (i, &a) in angles.iter().enumerate() {
            let k = match (forced.get(i).copied().flatten(), cur) {
                (Some(f), _) => f,
                (None, Some(k)) => {
                    let d = (a - self.angles[k] + 180.0).rem_euclid(360.0) - 180.0;
                    if d.abs() > 0.6 * step {
                        self.pick(a)
                    } else {
                        k
                    }
                }
                (None, None) => self.pick(a),
            };
            cur = Some(k);
            out.push(k);
        }
        out
    }
}

/// The direction toward the light (the shade pass's lit corner): top left, or top right.
pub fn light_dir(right: bool) -> (f64, f64) {
    let r = std::f64::consts::FRAC_1_SQRT_2;
    (if right { r } else { -r }, -r)
}

/// Whether an item turned `angle` degrees faces the light the other way across its axis than at
/// rest; if so, its across direction now (else None). An axis drawn within 12 degrees of a pixel
/// axis is that pixel axis (as `straight` takes it).
pub fn flips(pivot: (f64, f64), tip: (f64, f64), angle: f64, light: (f64, f64)) -> Option<(f64, f64)> {
    let d = (tip.0 - pivot.0, tip.1 - pivot.1);
    if d.0.hypot(d.1) < 1e-9 {
        return None;
    }
    let a0 = d.1.atan2(d.0).to_degrees();
    let q = (a0 / 90.0).round() * 90.0;
    let a0 = if (a0 - q).abs() <= 12.0 { q } else { a0 };
    let u0 = (a0.to_radians().cos(), a0.to_radians().sin());
    let v0 = (-u0.1, u0.0);
    let (f0, v) = (dot(v0, light), rot(v0, angle));
    let f1 = dot(v, light);
    (f0 * f1 < 0.0 && f1.abs() >= 0.15 && f0.abs() >= 0.15).then_some(v)
}

/// A straight item with its lanes mirrored across each segment (the light lane to the other side).
pub fn mirrored(st: &Straight) -> Straight {
    let mut m = st.clone();
    m.colour.clear();
    for (&(a, o), &c) in &st.colour {
        let s = st.segments.iter().find(|s| (s.a0..=s.a1).contains(&a)).map_or((o, o), |s| (s.o0, s.o1));
        m.colour.insert((a, s.0 + s.1 - o), c);
    }
    m
}

/// An entry relit from the key side: an item turned `angle` degrees about `pivot` (its axis at rest
/// from the pivot to `tip`) whose across direction now faces the light the other way than at rest
/// has its tones mirrored across its axis (the line through the item's middle across), so the side
/// toward the light keeps the light tones (an arm raised overhead stays lit from above, not from
/// below). Each pixel takes the colour of the entry pixel at its mirror image, when there is one;
/// the silhouette is kept as it is.
pub fn relight(entry: &[Px], rest: &[Px], pivot: (f64, f64), tip: (f64, f64), angle: f64, light: (f64, f64)) -> Vec<Px> {
    let Some(v) = flips(pivot, tip, angle, light) else { return entry.to_vec() };
    if rest.is_empty() {
        return entry.to_vec();
    }
    // The axis across the entry's middle: the mean of its cells across.
    let c0 = entry.iter().map(|&(x, y, _)| dot((x as f64 + 0.5 - pivot.0, y as f64 + 0.5 - pivot.1), v)).sum::<f64>() / entry.len().max(1) as f64;
    let p = (pivot.0 + c0 * v.0, pivot.1 + c0 * v.1);
    let at: HashMap<(i32, i32), Rgb> = entry.iter().map(|&(x, y, c)| ((x, y), c)).collect();
    entry
        .iter()
        .map(|&(x, y, c)| {
            let q = (x as f64 + 0.5, y as f64 + 0.5);
            let k = dot((q.0 - p.0, q.1 - p.1), v);
            let m = ((q.0 - 2.0 * k * v.0).floor() as i32, (q.1 - 2.0 * k * v.1).floor() as i32);
            (x, y, at.get(&m).copied().unwrap_or(c))
        })
        .collect()
}

fn rot((x, y): (f64, f64), deg: f64) -> (f64, f64) {
    let t = deg.to_radians();
    (x * t.cos() - y * t.sin(), x * t.sin() + y * t.cos())
}

fn dot(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

/// The step of a sheet of `n` angles, and the entry nearest an angle.
pub fn index(n: usize, angle: f64) -> usize {
    let step = 360.0 / n as f64;
    ((angle.rem_euclid(360.0) / step).round() as usize) % n
}

/// The entry kept for each of a run of angles (a clip's frames): the entry changes only when the
/// angle is more than 0.6 of a step from the kept entry's angle (hysteresis, as pixelcore turns a
/// held prop), so an angle wavering near a step's middle does not flip between two entries.
pub fn hold(n: usize, angles: &[f64]) -> Vec<usize> {
    let step = 360.0 / n as f64;
    let mut out = Vec::with_capacity(angles.len());
    let mut cur: Option<usize> = None;
    for &a in angles {
        let k = match cur {
            Some(k) => {
                let d = (a - k as f64 * step + 180.0).rem_euclid(360.0) - 180.0;
                if d.abs() > 0.6 * step {
                    index(n, a)
                } else {
                    k
                }
            }
            None => index(n, a),
        };
        cur = Some(k);
        out.push(k);
    }
    out
}

/// Measures an item at rest as a straight item: its axis (pivot to tip) must lie within 12 degrees
/// of a pixel axis and every slice across it must be one run. None otherwise.
pub fn straight(rest: &[Px], pivot: (f64, f64), tip: (f64, f64)) -> Option<Straight> {
    if rest.len() < 3 {
        return None;
    }
    let d = (tip.0 - pivot.0, tip.1 - pivot.1);
    let ang = d.1.atan2(d.0).to_degrees();
    let q = (ang / 90.0).round();
    if (ang - q * 90.0).abs() > 12.0 {
        return None;
    }
    let u0 = match (q as i32).rem_euclid(4) {
        0 => (1.0, 0.0),
        1 => (0.0, 1.0),
        2 => (-1.0, 0.0),
        _ => (0.0, -1.0),
    };
    let v0 = (-u0.1, u0.0);
    let mut colour = HashMap::new();
    let mut slices: HashMap<i32, Vec<i32>> = HashMap::new();
    for &(x, y, c) in rest {
        let p = (x as f64 + 0.5 - pivot.0, y as f64 + 0.5 - pivot.1);
        // Slice a covers a..a+1 along the axis from the pivot, lane o covers o..o+1 across it.
        let (a, o) = (dot(p, u0).floor() as i32, dot(p, v0).floor() as i32);
        colour.insert((a, o), c);
        slices.entry(a).or_default().push(o);
    }
    let mut keys: Vec<i32> = slices.keys().copied().collect();
    keys.sort();
    // Slices must be consecutive and each one run.
    if keys.windows(2).any(|w| w[1] != w[0] + 1) {
        return None;
    }
    let mut segments: Vec<Segment> = Vec::new();
    for a in keys {
        let mut os = slices[&a].clone();
        os.sort();
        if os.windows(2).any(|w| w[1] != w[0] + 1) {
            return None;
        }
        let (o0, o1) = (os[0], *os.last().unwrap_or(&os[0]));
        match segments.last_mut() {
            Some(s) if s.o0 == o0 && s.o1 == o1 && s.a1 + 1 == a => s.a1 = a,
            _ => segments.push(Segment { a0: a, a1: a, o0, o1 }),
        }
    }
    Some(Straight { u0, v0, segments, colour })
}

/// The cells of an 8-connected line from cell a to cell b (Bresenham): no doubled corner.
pub fn line(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (dx, dy) = ((b.0 - a.0).abs(), -(b.1 - a.1).abs());
    let (sx, sy) = (if a.0 < b.0 { 1 } else { -1 }, if a.1 < b.1 { 1 } else { -1 });
    let (mut x, mut y, mut err) = (a.0, a.1, dx + dy);
    let mut out = vec![(x, y)];
    while (x, y) != b {
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
        out.push((x, y));
    }
    out
}

/// A straight item redrawn at `angle` degrees about `pivot`. One 8-connected axis line runs from
/// the first slice to the last along the reference lane (the longest segment's first lane); every
/// long segment's lanes are that line moved by whole pixels along its minor axis, one pixel per
/// lane, so all lanes are parallel, adjacent and the width constant; a wide segment (a guard) is a
/// line across, through the axis pixel at its slice. Each pixel takes its slice's and lane's colour.
pub fn redraw(st: &Straight, pivot: (f64, f64), angle: f64) -> Vec<Px> {
    let (u, v) = (rot(st.u0, angle), rot(st.v0, angle));
    let at = |a: f64, o: f64| (pivot.0 + a * u.0 + o * v.0, pivot.1 + a * u.1 + o * v.1);
    let cell = |p: (f64, f64)| (p.0.floor() as i32, p.1.floor() as i32);
    let amin = st.segments.iter().map(|s| s.a0).min().unwrap_or(0);
    let amax = st.segments.iter().map(|s| s.a1).max().unwrap_or(0);
    let oref = st.segments.iter().filter(|s| s.long()).max_by_key(|s| s.len()).map_or(0, |s| s.o0);
    let axis = line(cell(at(amin as f64 + 0.5, oref as f64 + 0.5)), cell(at(amax as f64 + 0.5, oref as f64 + 0.5)));
    let n = (axis.len() - 1).max(1) as f64;
    let span = (amax - amin).max(1) as f64;
    // The slice each axis pixel stands for, and the axis pixel nearest a slice.
    let slice_of = |i: usize| amin + ((i as f64 / n) * span).round() as i32;
    let pixel_of = |a: i32| (((a - amin) as f64 / span) * n).round() as usize;
    // One pixel along the minor axis of the blade, toward +v.
    let m: (i32, i32) = if u.0.abs() >= u.1.abs() - 1e-9 { (0, if v.1 >= 0.0 { 1 } else { -1 }) } else { (if v.0 >= 0.0 { 1 } else { -1 }, 0) };
    let mut out: HashMap<(i32, i32), Rgb> = HashMap::new();
    // Runs of consecutive wide segments make one part (a head whose width changes slice by slice).
    let mut parts: Vec<Segment> = Vec::new();
    for s in st.segments.iter().filter(|s| !s.long()) {
        match parts.last_mut() {
            Some(p) if p.a1 + 1 == s.a0 => {
                p.a1 = s.a1;
                p.o0 = p.o0.min(s.o0);
                p.o1 = p.o1.max(s.o1);
            }
            _ => parts.push(s.clone()),
        }
    }
    // A head takes in a short end beyond it (a spike on an axe head), so the two stay joined.
    let heads: Vec<Segment> = parts
        .into_iter()
        .filter(|p| p.len() >= 3)
        .map(|mut p| {
            if amax - p.a1 <= 4 {
                p.a1 = amax;
            }
            if p.a0 - amin <= 4 {
                p.a0 = amin;
            }
            for t in st.segments.iter().filter(|t| t.a0 >= p.a0 && t.a1 <= p.a1) {
                p.o0 = p.o0.min(t.o0);
                p.o1 = p.o1.max(t.o1);
            }
            p
        })
        .collect();
    for s in st.segments.iter().filter(|s| s.long()) {
        // A long segment inside a head (a spike) is drawn with the head.
        if heads.iter().any(|h| h.a0 <= s.a0 && s.a1 <= h.a1) {
            continue;
        }
        // The axis pixels of this segment (at least one: the one nearest its middle slice).
        let mut px: Vec<usize> = (0..axis.len()).filter(|&i| (s.a0..=s.a1).contains(&slice_of(i))).collect();
        if px.is_empty() {
            px.push(pixel_of((s.a0 + s.a1) / 2).min(axis.len() - 1));
        }
        for i in px {
            let sl = slice_of(i).clamp(s.a0, s.a1);
            for o in s.o0..=s.o1 {
                if let Some(&c) = st.colour.get(&(sl, o)) {
                    let k = o - oref;
                    out.insert((axis[i].0 + k * m.0, axis[i].1 + k * m.1), c);
                }
            }
        }
    }
    // A wide segment is centred on the blade's centre line at its slice: the axis pixel's centre
    // moved half the blade's lanes along the minor axis, then out along the across vector.
    let blade = st.segments.iter().filter(|s| s.long()).max_by_key(|s| s.len()).cloned().unwrap_or(Segment { a0: 0, a1: 0, o0: 0, o1: 0 });
    let bmid = (blade.o0 + blade.o1 + 1) as f64 / 2.0;
    for s in heads.iter().chain(st.segments.iter().filter(|s| !s.long() && !heads.iter().any(|h| h.a0 <= s.a0 && s.a1 <= h.a1))) {
        if heads.iter().any(|h| h == s) {
            // A head (an axe, a mace): sampled back, every pixel near it taking the colour of the
            // slice and lane it falls on, the frame anchored on the axis pixel of its middle
            // slice; nearest sampling leaves no hole, and the head stays on the shaft.
            let am = (s.a0 + s.a1) / 2;
            let base = axis[pixel_of(am).min(axis.len() - 1)];
            let off = bmid - oref as f64 - 0.5;
            let c0 = (base.0 as f64 + 0.5 + off * m.0 as f64, base.1 as f64 + 0.5 + off * m.1 as f64);
            let r = (s.len() + s.width()) as i32 + 2;
            for y in (c0.1 as i32 - r)..=(c0.1 as i32 + r) {
                for x in (c0.0 as i32 - r)..=(c0.0 as i32 + r) {
                    let d = (x as f64 + 0.5 - c0.0, y as f64 + 0.5 - c0.1);
                    let a = (am as f64 + 0.5 + dot(d, u)).floor() as i32;
                    let o = (bmid + dot(d, v)).floor() as i32;
                    if (s.a0..=s.a1).contains(&a) {
                        if let Some(&c) = st.colour.get(&(a, o)) {
                            out.insert((x, y), c);
                        }
                    }
                }
            }
            continue;
        }
        for a in s.a0..=s.a1 {
            let base = axis[pixel_of(a).min(axis.len() - 1)];
            let off = bmid - oref as f64 - 0.5;
            let c0 = (base.0 as f64 + 0.5 + off * m.0 as f64, base.1 as f64 + 0.5 + off * m.1 as f64);
            // Lane centres relative to the blade's centre line.
            let from = s.o0 as f64 + 0.5 - bmid;
            let to = s.o1 as f64 + 0.5 - bmid;
            let p = cell((c0.0 + from * v.0, c0.1 + from * v.1));
            let q = cell((c0.0 + to * v.0, c0.1 + to * v.1));
            let across = line(p, q);
            let k = (across.len() - 1).max(1) as f64;
            for (i, &(x, y)) in across.iter().enumerate() {
                let lane = s.o0 + ((i as f64 / k) * (s.width() - 1) as f64).round() as i32;
                if let Some(&c) = st.colour.get(&(a, lane)) {
                    out.insert((x, y), c);
                }
            }
        }
    }
    let mut v: Vec<Px> = out.into_iter().map(|((x, y), c)| (x, y, c)).collect();
    v.sort_by_key(|p| (p.1, p.0));
    v
}

/// The item turned with a rotation `method` on its colours (each colour a symbol, so no new one).
pub fn turned(rest: &[Px], pivot: (f64, f64), angle: f64, method: Method) -> Vec<Px> {
    let mut sym: HashMap<Rgb, char> = HashMap::new();
    let mut back: HashMap<char, Rgb> = HashMap::new();
    let cells: Vec<Cell> = rest
        .iter()
        .map(|&(x, y, c)| {
            let n = sym.len() as u32;
            let ch = *sym.entry(c).or_insert_with(|| char::from_u32(0xE000 + n).unwrap_or('?'));
            back.insert(ch, c);
            (x, y, ch)
        })
        .collect();
    let mut v: Vec<Px> = rotate::rotate_with(&cells, pivot, angle, method).into_iter().filter_map(|(x, y, ch)| back.get(&ch).map(|&c| (x, y, c))).collect();
    v.sort_by_key(|p| (p.1, p.0));
    v
}

/// Builds a sheet of `n` angles for an item at rest. Entry 0 is the item at rest. With `light`
/// (the direction toward the light), turned entries are relit from the key side (`relight`).
pub fn build(rest: &[Px], pivot: (f64, f64), tip: (f64, f64), n: usize, light: Option<(f64, f64)>) -> Sheet {
    let st = straight(rest, pivot, tip);
    let mut entries = Vec::with_capacity(n);
    for k in 0..n {
        let a = k as f64 * 360.0 / n as f64;
        entries.push(if k == 0 {
            let mut r = rest.to_vec();
            r.sort_by_key(|p| (p.1, p.0));
            r
        } else {
            let flip = light.map_or(false, |l| flips(pivot, tip, a, l).is_some());
            match (&st, light) {
                // A straight item is redrawn with its lanes mirrored: exact, the parts kept apart.
                (Some(s), _) if flip => redraw(&mirrored(s), pivot, a),
                (Some(s), _) => redraw(s, pivot, a),
                (None, Some(l)) => relight(&turned(rest, pivot, a, Method::CleanEdge), rest, pivot, tip, a, l),
                (None, None) => turned(rest, pivot, a, Method::CleanEdge),
            }
        });
    }
    let angles = (0..n).map(|k| k as f64 * 360.0 / n as f64).collect();
    Sheet { n, entries, approved: vec![false; n], straight: st, rest: rest.to_vec(), pivot, angles, names: Vec::new() }
}

/// The item measured, when redrawing it is faithful at every one of 32 angles; else None, and it is
/// better turned with cleanEdge. One answer for the item, so a clip never mixes the two ways.
pub fn redraws(rest: &[Px], pivot: (f64, f64), tip: (f64, f64)) -> Option<Straight> {
    let sh = build(rest, pivot, tip, 32, None);
    sh.straight.as_ref()?;
    let ok = (0..sh.n).all(|k| measure(&sh, &sh.entries[k], sh.angles[k]).problems(true).is_empty());
    ok.then_some(sh.straight).flatten()
}

/// How an entry keeps the item: per segment of a straight item, its length along the axis and its
/// widths across it; the colours it lost or added; loose pixels (no 8-neighbour in the item) and
/// the number of 8-connected pieces.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fidelity {
    /// The longest segment (the blade or shaft): its drawn length and the entry's.
    pub length: (i32, i32),
    /// Its drawn width and the widths across it in the entry, end lines left out (min, max).
    pub width: (i32, i32, i32),
    /// The widest wide segment (a guard): drawn width, the entry's extent across, its pieces.
    pub guard: Option<(i32, i32, usize)>,
    pub lost: usize,
    pub added: usize,
    pub loose: usize,
    pub pieces: usize,
    pub cells: (usize, usize),
}

impl Fidelity {
    /// Problems, each a short phrase; empty when the entry is faithful: blade length within 1,
    /// constant width equal to the drawn one, a whole guard (one piece, its span within 1), no
    /// colour lost or added, no loose pixel, one piece.
    pub fn problems(&self, straight: bool) -> Vec<String> {
        let mut p = Vec::new();
        if straight {
            // Within 1 pixel; a long shaft through a head is measured on a diagonal to about 5%
            // (the shaft inside the head counts with it), so within that.
            let tol = 1.max((self.length.0 as f64 * 0.05).round() as i32);
            if (self.length.0 - self.length.1).abs() > tol {
                p.push(format!("length {} (drawn {})", self.length.1, self.length.0));
            }
            if self.width.1 != self.width.0 || self.width.2 != self.width.0 {
                p.push(format!("width {}-{} (drawn {})", self.width.1, self.width.2, self.width.0));
            }
            if let Some((w, e, pieces)) = self.guard {
                if (w - e).abs() > 1 || pieces != 1 {
                    p.push(format!("guard {} wide in {} pieces (drawn {})", e, pieces, w));
                }
            }
        } else {
            let (a, b) = self.cells;
            if (b as f64) < a as f64 * 0.8 || (b as f64) > a as f64 * 1.2 {
                p.push(format!("{} cells (drawn {})", b, a));
            }
        }
        if self.lost > 0 {
            p.push(format!("{} colours lost", self.lost));
        }
        if self.added > 0 {
            p.push(format!("{} new colours", self.added));
        }
        if self.loose > 0 {
            p.push(format!("{} loose pixels", self.loose));
        }
        if self.pieces != 1 {
            p.push(format!("{} pieces", self.pieces));
        }
        p
    }
}

/// 8-connected pieces of a set of cells.
pub fn pieces(cells: &[(i32, i32)]) -> usize {
    let set: HashSet<(i32, i32)> = cells.iter().copied().collect();
    let mut seen: HashSet<(i32, i32)> = HashSet::new();
    let mut n = 0;
    for &c in cells {
        if seen.contains(&c) {
            continue;
        }
        n += 1;
        let mut stack = vec![c];
        seen.insert(c);
        while let Some((x, y)) = stack.pop() {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let q = (x + dx, y + dy);
                    if set.contains(&q) && seen.insert(q) {
                        stack.push(q);
                    }
                }
            }
        }
    }
    n
}

/// Measures an entry at `angle` against the item at rest.
pub fn measure(sh: &Sheet, entry: &[Px], angle: f64) -> Fidelity {
    let rest_cols: HashSet<Rgb> = sh.rest.iter().map(|p| p.2).collect();
    let cols: HashSet<Rgb> = entry.iter().map(|p| p.2).collect();
    let pos: Vec<(i32, i32)> = entry.iter().map(|p| (p.0, p.1)).collect();
    let set: HashSet<(i32, i32)> = pos.iter().copied().collect();
    let loose = pos.iter().filter(|&&(x, y)| !(-1..=1).any(|dy| (-1..=1).any(|dx| (dx, dy) != (0, 0) && set.contains(&(x + dx, y + dy))))).count();
    let mut f = Fidelity {
        lost: rest_cols.difference(&cols).count(),
        added: cols.difference(&rest_cols).count(),
        loose,
        pieces: pieces(&pos),
        cells: (sh.rest.len(), entry.len()),
        ..Fidelity::default()
    };
    let Some(st) = &sh.straight else { return f };
    let (u, v) = (rot(st.u0, angle), rot(st.v0, angle));
    // Each entry cell in item coordinates (turned back about the pivot).
    let back: Vec<(f64, f64, i32, i32)> = entry
        .iter()
        .map(|&(x, y, _)| {
            let p = (x as f64 + 0.5 - sh.pivot.0, y as f64 + 0.5 - sh.pivot.1);
            (dot(p, u), dot(p, v), x, y)
        })
        .collect();
    // A segment's cells in the entry: those of its colours that turn back to near its slices and
    // lanes (a pixel of a turned line sits up to about a pixel off its exact place).
    let of = |s: &Segment, pad_a: f64| -> Vec<(f64, f64, i32, i32)> {
        let cols: HashSet<Rgb> = st.colour.iter().filter(|((a, o), _)| (s.a0..=s.a1).contains(a) && (s.o0..=s.o1).contains(o)).map(|(_, c)| *c).collect();
        entry
            .iter()
            .zip(&back)
            .filter(|(p, b)| cols.contains(&p.2) && b.0 >= s.a0 as f64 - pad_a && b.0 < s.a1 as f64 + 1.0 + pad_a && b.1 >= s.o0 as f64 - 1.5 && b.1 < s.o1 as f64 + 2.5)
            .map(|(_, b)| *b)
            .collect()
    };
    if let Some(blade) = st.segments.iter().filter(|s| s.long()).max_by_key(|s| s.len()) {
        // The blade's own cells, the tip past its end left out.
        let mine: Vec<(f64, f64, i32, i32)> = of(blade, 1.0).into_iter().filter(|b| b.0 < blade.a1 as f64 + 0.9).collect();
        if !mine.is_empty() {
            // Its length: the lines it spans along its major axis over that axis's share of it.
            let steep = u.1.abs() > u.0.abs() + 1e-9;
            let major: HashSet<i32> = mine.iter().map(|b| if steep { b.3 } else { b.2 }).collect();
            let share = u.0.abs().max(u.1.abs());
            f.length = (blade.len(), (major.len() as f64 / share).round() as i32);
            // Width across: cells per line along the minor axis (columns when the blade runs
            // more across than down), two lines at either end left out (the tip, the guard).
            let shallow = u.0.abs() >= u.1.abs() - 1e-9;
            let mut per: HashMap<i32, i32> = HashMap::new();
            for b in &mine {
                *per.entry(if shallow { b.2 } else { b.3 }).or_default() += 1;
            }
            let mut keys: Vec<i32> = per.keys().copied().collect();
            keys.sort();
            let mid: Vec<i32> = if keys.len() > 4 { keys[2..keys.len() - 2].iter().map(|k| per[k]).collect() } else { keys.iter().map(|k| per[k]).collect() };
            f.width = (blade.width(), mid.iter().copied().min().unwrap_or(0), mid.iter().copied().max().unwrap_or(0));
        }
    }
    if let Some(guard) = st.segments.iter().filter(|s| !s.long()).max_by_key(|s| s.width()) {
        let mine = of(guard, 1.5);
        if !mine.is_empty() {
            let (lo, hi) = mine.iter().fold((f64::MAX, f64::MIN), |(lo, hi), b| (lo.min(b.1), hi.max(b.1)));
            let cells: Vec<(i32, i32)> = mine.iter().map(|b| (b.2, b.3)).collect();
            f.guard = Some((guard.width(), (hi - lo).round() as i32 + 1, pieces(&cells)));
        }
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    const S0: Rgb = [90, 100, 120];
    const S1: Rgb = [200, 210, 220];
    const G: Rgb = [200, 160, 60];
    const Q: Rgb = [90, 60, 40];

    /// The knight's greatsword as drawn: pommel 2, grip 2x3, guard 6, blade 2x13 (a dark and a
    /// light lane), a 1-pixel tip; pointing down from the grip.
    fn sword() -> (Vec<Px>, (f64, f64), (f64, f64)) {
        let mut v = vec![(14, 16, G), (15, 16, G)];
        for y in 17..20 {
            v.push((14, y, Q));
            v.push((15, y, Q));
        }
        for x in 12..18 {
            v.push((x, 20, G));
        }
        for y in 21..34 {
            v.push((14, y, S1));
            v.push((15, y, S0));
        }
        v.push((14, 34, S1));
        (v, (15.0, 18.5), (14.5, 34.5))
    }

    #[test]
    fn the_sword_is_straight_with_its_parts() {
        let (rest, p, t) = sword();
        let st = straight(&rest, p, t).expect("straight");
        let w: Vec<(i32, i32)> = st.segments.iter().map(|s| (s.len(), s.width())).collect();
        // Pommel, grip (2 wide, 1 + 3 long: same lanes), guard (6 wide), blade (13), tip (1).
        assert_eq!(w, vec![(4, 2), (1, 6), (13, 2), (1, 1)]);
    }

    #[test]
    fn every_angle_of_a_redrawn_sword_is_faithful() {
        let (rest, p, t) = sword();
        for n in [16, 32] {
            let sh = build(&rest, p, t, n, None);
            for k in 0..n {
                let a = k as f64 * 360.0 / n as f64;
                let f = measure(&sh, &sh.entries[k], a);
                let pr = f.problems(true);
                assert!(pr.is_empty(), "{} of {}: {:?} {:?}", k, n, pr, f);
            }
        }
    }

    #[test]
    fn a_line_has_no_doubled_corner() {
        for b in [(7, 3), (3, 7), (-5, 2), (6, -6), (0, 5)] {
            let l = line((0, 0), b);
            assert_eq!(l.len() as i32, b.0.abs().max(b.1.abs()) + 1);
            for w in l.windows(3) {
                // Never an L: the cells two apart are not 4-adjacent... unless straight.
                let (dx, dy) = (w[2].0 - w[0].0, w[2].1 - w[0].1);
                assert!(!(dx.abs() == 1 && dy.abs() == 1 && (w[1].0 == w[0].0 || w[1].1 == w[0].1) && (w[1].0 != w[2].0 || w[1].1 != w[2].1) && !(w[1].0 - w[0].0 != 0 && w[1].1 - w[0].1 != 0)), "{:?}", l);
            }
        }
    }

    #[test]
    fn a_relit_blade_keeps_its_light_lane_toward_the_light() {
        // The sword points down; its light lane (S1) is on the left, toward the top-left light.
        let (rest, p, t) = sword();
        let l = light_dir(false);
        let sh = build(&rest, p, t, 16, Some(l));
        // Turned upside down (180 degrees) the light lane would be on the right: relit, it is on
        // the left again, on every blade row.
        let e = &sh.entries[8];
        let rows: std::collections::BTreeMap<i32, Vec<(i32, Rgb)>> = e.iter().filter(|p| p.2 == S0 || p.2 == S1).fold(Default::default(), |mut m, &(x, y, c)| {
            m.entry(y).or_insert_with(Vec::new).push((x, c));
            m
        });
        let mut checked = 0;
        for (_, mut r) in rows {
            if r.len() == 2 {
                r.sort();
                assert_eq!((r[0].1, r[1].1), (S1, S0));
                checked += 1;
            }
        }
        assert!(checked >= 10, "{}", checked);
        // Unlit (light=turn) it carries the light lane to the right.
        let plain = build(&rest, p, t, 16, None);
        let row: Vec<(i32, Rgb)> = plain.entries[8].iter().filter(|p| p.1 == 4 && (p.2 == S0 || p.2 == S1)).map(|p| (p.0, p.2)).collect();
        assert!(row.len() == 2 && row.iter().min().unwrap().1 == S0, "{:?}", row);
        // Every relit entry is still faithful (no colour added or lost, same shape).
        for k in 0..16 {
            let f = measure(&sh, &sh.entries[k], k as f64 * 22.5);
            assert!(f.problems(true).is_empty(), "{} {:?}", k, f.problems(true));
        }
    }

    #[test]
    fn a_drawn_pose_wins_near_its_angle_and_can_be_forced() {
        let (rest, p, t) = sword();
        let mut sh = build(&rest, p, t, 16, None);
        sh.entries.push(rest.clone());
        sh.angles.push(100.0);
        sh.names.push("fist".into());
        assert_eq!(sh.pick(95.0), 16);
        assert_eq!(sh.pick(90.0), 4);
        assert_eq!(sh.pick(0.0), 0);
        assert_eq!(sh.hold(&[0.0, 99.0, 98.0, 0.0], &[None, None, None, None]), vec![0, 16, 16, 0]);
        assert_eq!(sh.hold(&[0.0, 0.0, 3.0], &[None, Some(16), None]), vec![0, 16, 0]);
    }

    #[test]
    fn hold_changes_the_entry_only_past_six_tenths_of_a_step() {
        // 16 steps of 22.5: from 0, 12 stays (under 13.5), 14 moves to 22.5.
        assert_eq!(hold(16, &[0.0, 12.0, 13.0, 14.0, 20.0, 10.0]), vec![0, 0, 0, 1, 1, 1]);
        assert_eq!(index(16, -22.5), 15);
    }
}
