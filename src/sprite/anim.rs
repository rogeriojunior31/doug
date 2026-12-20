// Clips: named lists of frames. A frame poses the region grid with rig operations before the style
// runs (so every frame is shaded as one whole drawing and nothing smears), then places the body on
// the clip's canvas with drawn items around it:
//
//   view    -> drawing ─ops (move, cut, set)─► posed grid ─style─► body pixels ─floor, dissolve─►
//   canvas: under items, back items (outlined), the body at its shift, over items (outlined), fx items
//
// Rig operations pick cells with a selection (chars, rows, columns, a named group) and either move
// them by whole pixels, cut them out, set them to another region char, or turn them about a pivot
// with a pixel-art rotation (`rotate`), optionally leaving a smear along the arc they swept.
//
// Motion beyond single frames is settled when a clip is read (`finish`): a frame with `tween=N`
// becomes N frames easing from the previous frame's pose to its own, and a `follow` line makes a
// part (a cape, a plume) repeat its parent's motion some frames late. After that a clip is a plain
// list of frames. Everything here is general; the app a character came from lives only in its data.

use super::draw::{self, Canvas, Item, Library};
use super::draw::js_round;
use super::grid::{Grid, EMPTY};
use super::rotate;
use super::{style, Frame, Lamp, Region, Rgb, Sprite};
use std::collections::HashMap;

/// Which cells an operation takes. Every given test must hold; a cell that is empty never matches.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sel {
    /// A named group (`group NAME ...` line) the cell must also be in.
    pub group: Option<String>,
    /// Only these region chars.
    pub chars: Option<String>,
    /// Not these region chars.
    pub not: Option<String>,
    /// Rows y0..=y1 and columns x0..=x1, inclusive.
    pub rows: Option<(i32, i32)>,
    pub cols: Option<(i32, i32)>,
}

/// What a cell a moved or cut part leaves behind becomes.
#[derive(Clone, Debug, PartialEq)]
pub enum Fill {
    /// Empty.
    None,
    /// The neighbouring cell below, else left, else right (a head lifted off a neck).
    Below,
    /// The neighbouring cell left, else right, else below (gear lifted off a body).
    Side,
    /// This region char (the body under a limb).
    With(char),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// Moves the selected cells by (dx, dy) whole pixels.
    Move { sel: Sel, dx: i32, dy: i32, fill: Fill },
    /// Takes the selected cells away.
    Cut { sel: Sel, fill: Fill },
    /// Turns the selected cells into region char `to` (`.` empties them): a blink, a dropped part.
    Set { sel: Sel, to: char },
    /// Turns the selected cells `angle` degrees (clockwise, as drawn) about `about` with a
    /// pixel-art rotation; with a smear, the arc the part swept since the previous frame is drawn
    /// in the smear's region char behind it. `behind` puts the turned cells only where the grid
    /// is empty, so the part passes behind the body (a sword raised behind the head).
    Turn { sel: Sel, about: (f64, f64), angle: f64, fill: Fill, smear: Option<Smear>, behind: bool },
}

/// The arc a turning part leaves: empty cells it swept since the previous frame (from `from`
/// degrees), out to its reach and `depth` of the way in at its leading edge, tapering to its
/// trailing edge. `from` is filled in when the clip is read.
#[derive(Clone, Debug, PartialEq)]
pub struct Smear {
    pub ch: char,
    pub depth: f64,
    pub from: f64,
}

/// How in-between frames move from one key pose to the next: `t` in 0..1 to a fraction of the way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Ease {
    #[default]
    Linear,
    /// Slow start, fast end (a swing gathering speed).
    In,
    /// Fast start, slow end (settling).
    Out,
    /// Slow at both ends.
    InOut,
    /// Stays on the previous pose and jumps on the last frame.
    Hold,
}

impl Ease {
    /// The eased fraction; 0 and 1 map exactly to 0 and 1.
    pub fn at(self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Ease::Linear => t,
            Ease::In => t * t,
            Ease::Out => 1.0 - (1.0 - t) * (1.0 - t),
            Ease::InOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - 2.0 * (1.0 - t) * (1.0 - t)
                }
            }
            Ease::Hold => {
                if t >= 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }
}

/// Secondary motion: the cells of `sel` move as the parent `to` (a group whose `move`s count, or
/// `body`, the whole-body shift) moved `lag` frames earlier, smoothed by `drag` (0 none, toward 1
/// slower), filling what they leave with `fill`.
#[derive(Clone, Debug, PartialEq)]
pub struct Follow {
    pub sel: Sel,
    pub to: String,
    pub lag: usize,
    pub drag: f64,
    pub fill: Fill,
}

/// One frame of a clip.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipFrame {
    pub ms: f64,
    /// The drawing it starts from: a named view, or the main drawing.
    pub view: Option<String>,
    pub ops: Vec<Op>,
    /// The whole body moved on the canvas by whole pixels.
    pub shift: (i32, i32),
    /// Regions drawn in one flat colour for this frame.
    pub recolor: Vec<(char, Rgb)>,
    /// The frame's lamp: None keeps the sprite's, Some(None) turns it off.
    pub lamp: Option<Option<Lamp>>,
    /// Burns the body away: pixels whose noise is under `k` vanish, the next 0.12 take `edge`.
    pub dissolve: Option<(f64, Option<Rgb>)>,
    /// Items beneath the body, unoutlined, fixed on the canvas.
    pub under: Vec<Item>,
    /// Items beneath the body, outlined, moving with the shift.
    pub back: Vec<Item>,
    /// Items over the body, outlined, moving with the shift.
    pub over: Vec<Item>,
    /// Items over everything, unoutlined, fixed on the canvas (light, smears, dust).
    pub fx: Vec<Item>,
    /// As written: reach this frame's pose over `tween` frames from the previous one (0 or 1: at
    /// once), eased by `ease`. `finish` expands it.
    pub tween: usize,
    pub ease: Ease,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clip {
    pub name: String,
    /// The frame size; the sprite's size when None.
    pub canvas: Option<(usize, usize)>,
    /// Where the sprite's top-left pixel sits on the canvas.
    pub origin: (i32, i32),
    /// A body shifted down past the sprite's bottom presses onto its feet instead of leaving it.
    pub floor: bool,
    pub looped: bool,
    /// Empty cells added round the drawing (left, top, right, bottom) so a part can move or turn
    /// out past it (a sword swung out in front). Coordinates stay the drawing's.
    pub room: (i32, i32, i32, i32),
    /// Parts that follow others' motion, applied by `finish`.
    pub follows: Vec<Follow>,
    pub frames: Vec<ClipFrame>,
}

/// A piece of the drawing a frame can place again, turned (a held weapon): the cells of `chars`
/// (within `rows`, `cols`) as the main drawing shades them, turning about `pivot`, pointing at
/// `angle` degrees as drawn. `fill` (x, y0, y1, char) adds cells the drawing hides, in that
/// region's colour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PieceDef {
    pub chars: String,
    pub rows: Option<(i32, i32)>,
    pub cols: Option<(i32, i32)>,
    pub pivot: (f64, f64),
    pub angle: f64,
    pub fill: Option<(i32, i32, i32, char)>,
}

fn within(v: i32, r: Option<(i32, i32)>) -> bool {
    r.map_or(true, |(a, b)| v >= a && v <= b)
}

fn matches(s: &Sprite, sel: &Sel, x: i32, y: i32, ch: char, depth: usize) -> bool {
    if ch == EMPTY || depth > 8 {
        return false;
    }
    if let Some(g) = &sel.group {
        match s.groups.get(g) {
            Some(gs) if matches(s, gs, x, y, ch, depth + 1) => {}
            _ => return false,
        }
    }
    sel.chars.as_ref().map_or(true, |c| c.contains(ch))
        && sel.not.as_ref().map_or(true, |c| !c.contains(ch))
        && within(y, sel.rows)
        && within(x, sel.cols)
}

/// Moves (or with `by` None, takes away) the cells `pick` selects; each cell left behind is filled.
fn shift_cells(g: &mut Grid, pick: impl Fn(i32, i32, char) -> bool, by: Option<(i32, i32)>, fill: &Fill) {
    let (w, h) = (g.w as i32, g.h as i32);
    let src = g.cells.clone();
    let mut hole = vec![false; src.len()];
    let mut taken = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if src[i] != EMPTY && pick(x, y, src[i]) {
                taken.push((x, y, src[i]));
                hole[i] = true;
            }
        }
    }
    let free = |x: i32, y: i32| x >= 0 && x < w && y >= 0 && y < h && !hole[(y * w + x) as usize] && src[(y * w + x) as usize] != EMPTY;
    for &(x, y, _) in &taken {
        let order: [(i32, i32); 3] = if *fill == Fill::Below { [(0, 1), (-1, 0), (1, 0)] } else { [(-1, 0), (1, 0), (0, 1)] };
        g.cells[(y * w + x) as usize] = match fill {
            Fill::None => EMPTY,
            Fill::With(c) => *c,
            Fill::Below | Fill::Side => order
                .iter()
                .find(|(ox, oy)| free(x + ox, y + oy))
                .map_or(EMPTY, |(ox, oy)| src[((y + oy) * w + x + ox) as usize]),
        };
    }
    if let Some((dx, dy)) = by {
        for (x, y, ch) in taken {
            let (nx, ny) = (x + dx, y + dy);
            if nx >= 0 && nx < w && ny >= 0 && ny < h {
                g.cells[(ny * w + nx) as usize] = ch;
            }
        }
    }
}

/// The frame's region grid: its drawing with `room` (left, top, right, bottom) empty cells round
/// it, then its operations in order. Operations use the drawing's coordinates.
pub fn pose(s: &Sprite, f: &ClipFrame, room: (i32, i32, i32, i32)) -> Result<Grid, String> {
    let base = s.grid(f.view.as_deref())?;
    let (l, t, r, b) = room;
    let mut g = if room == (0, 0, 0, 0) {
        base
    } else {
        let (w, h) = ((base.w as i32 + l + r).max(1) as usize, (base.h as i32 + t + b).max(1) as usize);
        let mut g = Grid::empty(w, h);
        for y in 0..base.h as i32 {
            for x in 0..base.w as i32 {
                let (nx, ny) = (x + l, y + t);
                if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                    g.cells[ny as usize * w + nx as usize] = base.cells[y as usize * base.w + x as usize];
                }
            }
        }
        g
    };
    for op in &f.ops {
        match op {
            Op::Move { sel, dx, dy, fill } => shift_cells(&mut g, |x, y, ch| matches(s, sel, x - l, y - t, ch, 0), Some((*dx, *dy)), fill),
            Op::Cut { sel, fill } => shift_cells(&mut g, |x, y, ch| matches(s, sel, x - l, y - t, ch, 0), None, fill),
            Op::Set { sel, to } => {
                let w = g.w as i32;
                for i in 0..g.cells.len() {
                    let (x, y) = (i as i32 % w, i as i32 / w);
                    if matches(s, sel, x - l, y - t, g.cells[i], 0) {
                        g.cells[i] = *to;
                    }
                }
            }
            Op::Turn { sel, about, angle, fill, smear, behind } => {
                let w = g.w as i32;
                let cells: Vec<rotate::Cell> = (0..g.cells.len())
                    .filter_map(|i| {
                        let (x, y, ch) = (i as i32 % w, i as i32 / w, g.cells[i]);
                        matches(s, sel, x - l, y - t, ch, 0).then_some((x, y, ch))
                    })
                    .collect();
                shift_cells(&mut g, |x, y, ch| matches(s, sel, x - l, y - t, ch, 0), None, fill);
                let pivot = (about.0 + l as f64, about.1 + t as f64);
                if let Some(sm) = smear {
                    smear_cells(&mut g, &cells, pivot, sm.from, *angle, sm.ch, sm.depth);
                }
                for (x, y, ch) in rotate::rotate(&cells, pivot, *angle) {
                    if x >= 0 && y >= 0 && x < w && (y as usize) < g.h && !(*behind && g.cells[(y * w + x) as usize] != EMPTY) {
                        g.cells[(y * w + x) as usize] = ch;
                    }
                }
            }
        }
    }
    Ok(g)
}

/// Fills the empty cells a part swept turning from `from` to `to` degrees about `pivot` with `ch`:
/// a crescent out to the part's reach, `depth` of the reach thick at the leading edge (where the
/// part is now) and thinning to a line at the trailing edge.
fn smear_cells(g: &mut Grid, cells: &[rotate::Cell], (px, py): (f64, f64), from: f64, to: f64, ch: char, depth: f64) {
    let span = (to - from).clamp(-360.0, 360.0);
    if span.abs() < 1e-9 || cells.is_empty() {
        return;
    }
    // The part's tip: the cell centre farthest from the pivot, and where it points as drawn.
    let (mut reach, mut dir) = (0.0f64, 0.0f64);
    for &(x, y, _) in cells {
        let (dx, dy) = (x as f64 + 0.5 - px, y as f64 + 0.5 - py);
        let d = dx.hypot(dy);
        if d > reach {
            reach = d;
            dir = dy.atan2(dx).to_degrees();
        }
    }
    let start = dir + from;
    let inner = reach * (1.0 - depth.clamp(0.0, 1.0));
    let (w, h) = (g.w as i32, g.h as i32);
    let r = reach.ceil() as i32 + 1;
    for y in (py.floor() as i32 - r).max(0)..=(py.floor() as i32 + r).min(h - 1) {
        for x in (px.floor() as i32 - r).max(0)..=(px.floor() as i32 + r).min(w - 1) {
            let i = (y * w + x) as usize;
            if g.cells[i] != EMPTY {
                continue;
            }
            let (dx, dy) = (x as f64 + 0.5 - px, y as f64 + 0.5 - py);
            let d = dx.hypot(dy);
            if d > reach + 0.5 {
                continue;
            }
            let th = dy.atan2(dx).to_degrees();
            let rel = if span > 0.0 { (th - start).rem_euclid(360.0) } else { (start - th).rem_euclid(360.0) };
            if rel > span.abs() {
                continue;
            }
            // 0 at the trailing edge, 1 at the leading one.
            let u = rel / span.abs();
            if d >= reach - (reach - inner) * u - 0.5 {
                g.cells[i] = ch;
            }
        }
    }
}

fn lerp(a: f64, b: f64, e: f64) -> f64 {
    if e >= 1.0 {
        b
    } else if e <= 0.0 {
        a
    } else {
        a + (b - a) * e
    }
}

fn lerp_px(a: i32, b: i32, e: f64) -> i32 {
    js_round(lerp(a as f64, b as f64, e)) as i32
}

/// The amount of a tweened operation: a move's offset, a turn's angle (as a pair, the second 0).
fn amount(op: &Op) -> Option<(f64, f64)> {
    match op {
        Op::Move { dx, dy, .. } => Some((*dx as f64, *dy as f64)),
        Op::Turn { angle, .. } => Some((*angle, 0.0)),
        _ => None,
    }
}

/// The same tweened operation (a move of the same cells, a turn of the same cells about the same
/// pivot) in another frame.
fn same(a: &Op, b: &Op) -> bool {
    match (a, b) {
        (Op::Move { sel: s1, .. }, Op::Move { sel: s2, .. }) => s1 == s2,
        (Op::Turn { sel: s1, about: a1, .. }, Op::Turn { sel: s2, about: a2, .. }) => s1 == s2 && a1 == a2,
        _ => false,
    }
}

fn with_amount(op: &Op, (u, v): (f64, f64), e: f64, from: (f64, f64)) -> Op {
    let mut op = op.clone();
    match &mut op {
        Op::Move { dx, dy, .. } => {
            *dx = js_round(lerp(from.0, u, e)) as i32;
            *dy = js_round(lerp(from.1, v, e)) as i32;
        }
        Op::Turn { angle, .. } => *angle = lerp(from.0, u, e),
        _ => {}
    }
    op
}

/// The in-between frame `e` of the way from pose `a` to pose `b`: `b`'s lines, with its moves,
/// turns and shift eased from `a`'s (from rest when `a` has none); `a`'s moves and turns that `b`
/// lacks ease back to rest.
pub fn tween(a: &ClipFrame, b: &ClipFrame, e: f64) -> ClipFrame {
    let mut f = b.clone();
    f.tween = 1;
    if e >= 1.0 {
        return f;
    }
    f.shift = (lerp_px(a.shift.0, b.shift.0, e), lerp_px(a.shift.1, b.shift.1, e));
    f.ops = b
        .ops
        .iter()
        .map(|op| match amount(op) {
            None => op.clone(),
            Some(to) => {
                let from = a.ops.iter().find(|o| same(o, op)).and_then(amount).unwrap_or((0.0, 0.0));
                with_amount(op, to, e, from)
            }
        })
        .collect();
    for op in &a.ops {
        if let Some(from) = amount(op) {
            if !b.ops.iter().any(|o| same(o, op)) {
                f.ops.push(with_amount(op, (0.0, 0.0), e, from));
            }
        }
    }
    f
}

/// Settles a clip as read: tweens become frames, smears learn where their part turned from, and
/// followers get their moves.
pub fn finish(clip: &mut Clip) {
    // Tweens: a frame with tween=N becomes N frames from the previous frame's pose (the last one's
    // in a loop; its own for a first frame) to its own.
    let keys = std::mem::take(&mut clip.frames);
    let n = keys.len();
    for (i, k) in keys.iter().enumerate() {
        let steps = k.tween.max(1);
        let prev = if i > 0 { &keys[i - 1] } else if clip.looped { &keys[n - 1] } else { k };
        for j in 1..=steps {
            clip.frames.push(tween(prev, k, k.ease.at(j as f64 / steps as f64)));
        }
    }
    // Smears turn from the same turn's angle in the frame before (the last one's in a loop), or
    // from the drawing.
    let n = clip.frames.len();
    for i in 0..n {
        let before = if i > 0 { Some(i - 1) } else if clip.looped && n > 1 { Some(n - 1) } else { None };
        let prev_ops = before.map(|p| clip.frames[p].ops.clone()).unwrap_or_default();
        for op in clip.frames[i].ops.iter_mut() {
            let found = prev_ops.iter().find(|o| same(o, op)).and_then(amount).map_or(0.0, |a| a.0);
            if let Op::Turn { smear: Some(sm), .. } = op {
                sm.from = found;
            }
        }
    }
    // Followers: each frame, the parent's offset some frames back, smoothed.
    for fo in clip.follows.clone() {
        let parent: Vec<(f64, f64)> = clip
            .frames
            .iter()
            .map(|f| {
                if fo.to == "body" {
                    (f.shift.0 as f64, f.shift.1 as f64)
                } else {
                    f.ops.iter().fold((0.0, 0.0), |acc, op| match op {
                        Op::Move { sel, dx, dy, .. } if sel.group.as_deref() == Some(fo.to.as_str()) => (acc.0 + *dx as f64, acc.1 + *dy as f64),
                        _ => acc,
                    })
                }
            })
            .collect();
        let offsets = follow_offsets(&parent, fo.lag, fo.drag, clip.looped);
        for (i, f) in clip.frames.iter_mut().enumerate() {
            // A follower of the body is carried by the shift already: it trails by the difference.
            let (mut dx, mut dy) = offsets[i];
            if fo.to == "body" {
                dx -= parent[i].0 as i32;
                dy -= parent[i].1 as i32;
            }
            if (dx, dy) != (0, 0) {
                f.ops.push(Op::Move { sel: fo.sel.clone(), dx, dy, fill: fo.fill.clone() });
            }
        }
    }
}

/// A follower's whole-pixel offset each frame: the parent's offset `lag` frames back (wrapping in a
/// loop, else holding the first frame's), then each frame moving only `1 - drag` of the way there.
/// A loop runs twice so its first frames start from where its end left them.
pub fn follow_offsets(parent: &[(f64, f64)], lag: usize, drag: f64, looped: bool) -> Vec<(i32, i32)> {
    let n = parent.len();
    if n == 0 {
        return Vec::new();
    }
    let target = |i: usize| {
        if looped {
            parent[(i + n * (lag / n + 1) - lag) % n]
        } else {
            parent[i.saturating_sub(lag)]
        }
    };
    let k = 1.0 - drag.clamp(0.0, 0.99);
    let mut at = target(0);
    let mut out = vec![(0, 0); n];
    for pass in 0..if looped { 2 } else { 1 } {
        for i in 0..n {
            let t = target(i);
            if i == 0 && pass == 0 {
                at = t;
            } else {
                at = (at.0 + (t.0 - at.0) * k, at.1 + (t.1 - at.1) * k);
            }
            out[i] = (js_round(at.0) as i32, js_round(at.1) as i32);
        }
    }
    out
}

/// Two clips side by side (`a` left, `gap` empty pixels, `b`), on one timeline: each loops on its
/// own and a frame lasts until either side changes.
pub fn beside(a: &[(f64, Frame)], b: &[(f64, Frame)], gap: usize) -> Vec<(f64, Frame)> {
    if a.is_empty() || b.is_empty() {
        return a.to_vec();
    }
    let total = |c: &[(f64, Frame)]| c.iter().map(|f| f.0).sum::<f64>().max(1.0);
    let (ta, tb) = (total(a), total(b));
    let end = ta.max(tb);
    let mut cuts = vec![0.0, end];
    for (c, t) in [(a, ta), (b, tb)] {
        let mut at = 0.0;
        'outer: loop {
            for f in c {
                at += f.0.max(1.0);
                if at >= end {
                    break 'outer;
                }
                cuts.push(at);
            }
            if t <= 0.0 {
                break;
            }
        }
    }
    cuts.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    cuts.dedup();
    let pick = |c: &[(f64, Frame)], t: f64, total: f64| -> usize {
        let mut at = t % total;
        for (i, f) in c.iter().enumerate() {
            if at < f.0.max(1.0) {
                return i;
            }
            at -= f.0.max(1.0);
        }
        c.len() - 1
    };
    let (wa, wb) = (a[0].1.w, b[0].1.w);
    let h = a[0].1.h.max(b[0].1.h);
    let w = wa + gap + wb;
    let mut out = Vec::new();
    for k in 0..cuts.len() - 1 {
        let t = cuts[k];
        let (fa, fb) = (&a[pick(a, t, ta)].1, &b[pick(b, t, tb)].1);
        let mut px = vec![None; w * h];
        for (f, ox) in [(fa, 0), (fb, wa + gap)] {
            for y in 0..f.h {
                for x in 0..f.w {
                    px[y * w + ox + x] = f.px[y * f.w + x];
                }
            }
        }
        out.push((cuts[k + 1] - t, Frame { w, h, px }));
    }
    out
}

/// A stable noise in 0..1 per pixel: the order a dissolving body burns away in.
pub fn noise(x: i32, y: i32) -> f64 {
    let s = (x as f64 * 12.9898 + y as f64 * 78.233).sin() * 43758.5453;
    s - s.floor()
}

/// The sprite's pieces, cut out of its main drawing as the style shades it.
fn pieces(s: &Sprite) -> Result<HashMap<String, (Vec<(i32, i32, Rgb)>, (f64, f64), f64)>, String> {
    let mut out = HashMap::new();
    if s.pieces.is_empty() {
        return Ok(out);
    }
    let g = s.grid(None)?;
    let base = style::apply(s, &g, false);
    for (name, p) in &s.pieces {
        let mut cells = Vec::new();
        for y in 0..g.h as i32 {
            for x in 0..g.w as i32 {
                let i = (y * g.w as i32 + x) as usize;
                let ch = g.cells[i];
                if ch != EMPTY && p.chars.contains(ch) && within(y, p.rows) && within(x, p.cols) {
                    if let Some(c) = base.px[i] {
                        cells.push((x, y, c));
                    }
                }
            }
        }
        if let Some((fx, y0, y1, ch)) = p.fill {
            let at = (0..g.cells.len()).find(|&i| g.cells[i] == ch && base.px[i].is_some()).and_then(|i| base.px[i]);
            if let Some(c) = at {
                for y in y0..=y1 {
                    if !cells.iter().any(|&(x, yy, _)| x == fx && yy == y) {
                        cells.push((fx, y, c));
                    }
                }
            }
        }
        out.insert(name.clone(), (cells, p.pivot, p.angle));
    }
    Ok(out)
}

/// Every frame of a clip, with its duration in ms.
pub fn render_clip(s: &Sprite, name: &str) -> Result<Vec<(f64, Frame)>, String> {
    let clip = s.clips.iter().find(|c| c.name == name).ok_or_else(|| {
        let names: Vec<&str> = s.clips.iter().map(|c| c.name.as_str()).collect();
        format!("{}: no clip '{}' (has: {})", s.name, name, names.join(", "))
    })?;
    let pieces = pieces(s)?;
    let lib = Library { pics: &s.pics, pieces: &pieces };
    // With room round the drawing, the style's own points (lamp, glints, sparks) move with it.
    let (l, t, _, _) = clip.room;
    let roomy;
    let look = if (l, t) == (0, 0) {
        s
    } else {
        let mut c = Sprite { clips: Vec::new(), ..s.clone() };
        if let Some(lp) = c.lamp.as_mut() {
            lp.x += l as f64;
            lp.y += t as f64;
        }
        for gl in c.glints.iter_mut() {
            gl.x += l;
            gl.y += t;
        }
        for sp in c.sparks.iter_mut() {
            for p in sp.iter_mut() {
                *p = (p.0 + l, p.1 + t);
            }
        }
        roomy = c;
        &roomy
    };
    let mut out = Vec::new();
    for (i, f) in clip.frames.iter().enumerate() {
        out.push((f.ms, render_frame(s, look, clip, f, i % 2 == 1, &lib)?));
    }
    Ok(out)
}

/// One frame: `s` is the sprite as written (its groups and drawings), `look` the same sprite with
/// its style points moved by the clip's room.
fn render_frame(s: &Sprite, look: &Sprite, clip: &Clip, f: &ClipFrame, odd: bool, lib: &Library) -> Result<Frame, String> {
    let (rl, rt, _, _) = clip.room;
    let mut g = pose(s, f, clip.room)?;
    let s = look;
    // The frame's own colours and lamp, on a copy of the sprite only when it has any.
    let own;
    let sp = if f.recolor.is_empty() && f.lamp.is_none() {
        s
    } else {
        let mut c = s.clone();
        for &(ch, rgb) in &f.recolor {
            c.regions.insert(ch, Region::Flat(rgb));
        }
        if let Some(l) = &f.lamp {
            c.lamp = l.clone();
        }
        own = c;
        &own
    };
    let (w, h) = (g.w, g.h);
    let mut body = style::apply(sp, &g, odd);
    let (dx, mut dy) = f.shift;
    // The floor holds the feet: a body shifted past the sprite's bottom keeps its lowest rows and
    // everything above them comes down onto them, measured on the shaded body (with its outline).
    if clip.floor && dy > 0 {
        let low = (0..w * h).rev().find(|&i| body.px[i].is_some()).map_or(-1, |i| (i / w) as i32);
        // The ground is the drawing's bottom row, not the room below it.
        let ground = rt + s.h as i32 - 1;
        let over = dy.min(low + dy - ground);
        if over > 0 {
            let feet = (0..h).rev().find(|&y| g.cells[y * w..(y + 1) * w].iter().any(|&c| c != EMPTY)).map_or(-1, |y| y as i32);
            let mut p = g.cells.clone();
            let mut y = feet - over;
            while y >= 0 {
                for x in 0..w {
                    let ch = g.cells[y as usize * w + x];
                    if ch != EMPTY {
                        p[(y + over) as usize * w + x] = ch;
                        if y < over || g.cells[(y - over) as usize * w + x] == EMPTY {
                            p[y as usize * w + x] = EMPTY;
                        }
                    }
                }
                y -= 1;
            }
            g.cells = p;
            dy -= over;
            body = style::apply(sp, &g, odd);
        }
    }
    if let Some((k, edge)) = f.dissolve {
        for i in 0..w * h {
            if body.px[i].is_some() {
                let n = noise((i % w) as i32 - rl, (i / w) as i32 - rt);
                if n < k {
                    body.px[i] = None;
                } else if let Some(e) = edge {
                    if n < k + 0.12 {
                        body.px[i] = Some(e);
                    }
                }
            }
        }
    }
    let (cw, chh) = clip.canvas.unwrap_or((s.w, s.h));
    let mut cv = Canvas { w: cw, h: chh, origin: clip.origin, px: vec![None; cw * chh] };
    let ink = s.style.ink;
    draw::draw(&mut cv, &f.under, (0, 0), odd, lib);
    let inked = draw::draw(&mut cv, &f.back, f.shift, odd, lib);
    cv.outline(&inked, ink);
    for i in 0..w * h {
        if let Some(c) = body.px[i] {
            let x = (i % w) as i32 - rl + clip.origin.0 + dx;
            let y = (i / w) as i32 - rt + clip.origin.1 + dy;
            if x >= 0 && y >= 0 && (x as usize) < cw && (y as usize) < chh {
                cv.px[y as usize * cw + x as usize] = Some(c);
            }
        }
    }
    let inked = draw::draw(&mut cv, &f.over, f.shift, odd, lib);
    cv.outline(&inked, ink);
    draw::draw(&mut cv, &f.fx, (0, 0), odd, lib);
    Ok(Frame { w: cw, h: chh, px: cv.px })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Grid {
        let w = rows[0].len();
        Grid { w, h: rows.len(), cells: rows.concat().chars().collect() }
    }

    fn text(g: &Grid) -> String {
        g.cells.chunks(g.w).map(|r| r.iter().collect::<String>()).collect::<Vec<_>>().join("/")
    }

    #[test]
    fn a_moved_head_leaves_the_neck_below() {
        let mut g = grid(&[".h.", ".h.", ".b."]);
        shift_cells(&mut g, |_, _, c| c == 'h', Some((0, -1)), &Fill::Below);
        // The lower head cell is filled from below; the upper one falls off the top.
        assert_eq!(text(&g), ".h./.b./.b.");
    }

    #[test]
    fn a_cut_part_closes_from_the_side() {
        let mut g = grid(&["asb", "asb"]);
        shift_cells(&mut g, |_, _, c| c == 's', None, &Fill::Side);
        assert_eq!(text(&g), "aab/aab");
        let mut g = grid(&["asb"]);
        shift_cells(&mut g, |_, _, c| c == 's', None, &Fill::None);
        assert_eq!(text(&g), "a.b");
    }

    #[test]
    fn easing_hits_its_endpoints_exactly() {
        for e in [Ease::Linear, Ease::In, Ease::Out, Ease::InOut, Ease::Hold] {
            assert_eq!(e.at(0.0), 0.0, "{:?}", e);
            assert_eq!(e.at(1.0), 1.0, "{:?}", e);
        }
        assert_eq!(Ease::In.at(0.5), 0.25);
        assert_eq!(Ease::Out.at(0.5), 0.75);
        assert_eq!(Ease::InOut.at(0.5), 0.5);
        assert_eq!(Ease::Hold.at(0.99), 0.0);
        // In-out is symmetric and steady: never runs backwards.
        let mut last = 0.0;
        for k in 0..=100 {
            let v = Ease::InOut.at(k as f64 / 100.0);
            assert!(v >= last);
            assert!((v + Ease::InOut.at(1.0 - k as f64 / 100.0) - 1.0).abs() < 1e-12);
            last = v;
        }
    }

    fn turn(angle: f64) -> Op {
        Op::Turn { sel: Sel { chars: Some("s".into()), ..Sel::default() }, about: (1.0, 1.0), angle, fill: Fill::None, smear: None, behind: false }
    }

    fn angle_of(f: &ClipFrame) -> f64 {
        f.ops.iter().find_map(|o| match o {
            Op::Turn { angle, .. } => Some(*angle),
            _ => None,
        }).unwrap_or(f64::NAN)
    }

    #[test]
    fn a_tween_ends_exactly_on_its_key() {
        let a = ClipFrame { ms: 100.0, ops: vec![turn(-30.0), Op::Move { sel: Sel::default(), dx: 0, dy: 0, fill: Fill::None }], shift: (0, 0), ..ClipFrame::default() };
        let b = ClipFrame { ms: 50.0, ops: vec![turn(150.0)], shift: (3, -2), tween: 4, ease: Ease::In, ..ClipFrame::default() };
        let mut clip = Clip { frames: vec![a, b.clone()], ..Clip::default() };
        finish(&mut clip);
        assert_eq!(clip.frames.len(), 5);
        // The key frames are exact; the in-betweens ease in (small steps first).
        assert_eq!(angle_of(&clip.frames[0]), -30.0);
        assert_eq!(angle_of(&clip.frames[4]), 150.0);
        assert_eq!(clip.frames[4].shift, (3, -2));
        assert_eq!(clip.frames[4].ops, b.ops);
        let steps: Vec<f64> = (1..5).map(|i| angle_of(&clip.frames[i]) - angle_of(&clip.frames[i - 1])).collect();
        assert!(steps.windows(2).all(|w| w[1] > w[0]), "{:?}", steps);
        assert!(clip.frames[1..].iter().all(|f| f.ms == 50.0));
        // The move only `a` has eases back to rest and is gone by the key.
        assert_eq!(clip.frames[4].ops.len(), 1);
    }

    #[test]
    fn a_follower_lags_its_parent() {
        let parent = vec![(0.0, 0.0), (0.0, -1.0), (0.0, -1.0), (0.0, 0.0), (0.0, 0.0)];
        assert_eq!(follow_offsets(&parent, 0, 0.0, false), vec![(0, 0), (0, -1), (0, -1), (0, 0), (0, 0)]);
        assert_eq!(follow_offsets(&parent, 1, 0.0, false), vec![(0, 0), (0, 0), (0, -1), (0, -1), (0, 0)]);
        assert_eq!(follow_offsets(&parent, 2, 0.0, false), vec![(0, 0), (0, 0), (0, 0), (0, -1), (0, -1)]);
        // In a loop the lag wraps round: the first frame shows the end's motion.
        let p = vec![(4.0, 0.0), (0.0, 0.0), (0.0, 0.0)];
        assert_eq!(follow_offsets(&p, 1, 0.0, true), vec![(0, 0), (4, 0), (0, 0)]);
        // Drag slows the follower: it gets only part of the way each frame.
        let step = vec![(0.0, 0.0), (8.0, 0.0), (8.0, 0.0), (8.0, 0.0)];
        let d: Vec<i32> = follow_offsets(&step, 0, 0.5, false).iter().map(|o| o.0).collect();
        assert_eq!(d, vec![0, 4, 6, 7]);
    }

    #[test]
    fn a_body_follower_trails_the_shift() {
        let f = |dx: i32| ClipFrame { ms: 100.0, shift: (dx, 0), ..ClipFrame::default() };
        let cape = Sel { chars: Some("c".into()), ..Sel::default() };
        let mut clip = Clip { frames: vec![f(0), f(2), f(2)], follows: vec![Follow { sel: cape.clone(), to: "body".into(), lag: 1, drag: 0.0, fill: Fill::None }], ..Clip::default() };
        finish(&mut clip);
        // Frame 1: the body jumped 2 right, the cape still where the body was.
        assert_eq!(clip.frames[1].ops, vec![Op::Move { sel: cape, dx: -2, dy: 0, fill: Fill::None }]);
        assert!(clip.frames[0].ops.is_empty() && clip.frames[2].ops.is_empty());
    }

    #[test]
    fn a_smear_fills_the_swept_arc_behind_the_part() {
        // A blade of 6 cells pointing right from a pivot at (0.5, 6.5) on a 13x13 grid, swung from
        // pointing up (-90) to pointing right (0).
        let mut g = Grid::empty(13, 13);
        let cells: Vec<rotate::Cell> = (1..7).map(|x| (x, 6, 's')).collect();
        smear_cells(&mut g, &cells, (0.5, 6.5), -90.0, 0.0, 'z', 0.5);
        let z: Vec<(i32, i32)> = (0..g.cells.len()).filter(|&i| g.cells[i] == 'z').map(|i| ((i % 13) as i32, (i / 13) as i32)).collect();
        assert!(!z.is_empty());
        // Only in the swept quarter (up and right of the pivot), within the blade's reach.
        assert!(z.iter().all(|&(x, y)| x >= 0 && y <= 6 && ((x as f64 + 0.5 - 0.5).hypot(y as f64 + 0.5 - 6.5)) <= 6.5));
        // Thick at the leading edge (near where the blade is now), thin at the trailing one.
        let lead = z.iter().filter(|&&(_, y)| y == 5).count();
        let trail = z.iter().filter(|&&(x, _)| x == 0).count();
        assert!(lead >= 2 && trail <= 1, "lead {} trail {}", lead, trail);
        // It never covers a filled cell.
        let mut g = Grid::empty(13, 13);
        g.cells[3 * 13 + 3] = 'b';
        smear_cells(&mut g, &cells, (0.5, 6.5), -90.0, 0.0, 'z', 0.5);
        assert_eq!(g.cells[3 * 13 + 3], 'b');
    }

    #[test]
    fn beside_puts_two_clips_on_one_timeline() {
        let one = |w: usize, c: u8| Frame { w, h: 1, px: vec![Some([c, c, c]); w] };
        let a = vec![(100.0, one(1, 1)), (100.0, one(1, 2))];
        let b = vec![(150.0, one(2, 3))];
        let f = beside(&a, &b, 1);
        let ms: Vec<f64> = f.iter().map(|x| x.0).collect();
        assert_eq!(ms, vec![100.0, 50.0, 50.0]);
        assert_eq!(f[0].1.w, 4);
        assert_eq!(f[1].1.px, vec![Some([2, 2, 2]), None, Some([3, 3, 3]), Some([3, 3, 3])]);
        // At 150 ms `a` is still on its second frame and `b` (150 ms long) starts over; the whole
        // lasts as long as the longer clip.
        assert_eq!(f[2].1.px[0], Some([2, 2, 2]));
        assert_eq!(ms.iter().sum::<f64>(), 200.0);
    }
}
