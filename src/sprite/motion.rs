// Motion checks on a clip's rendered frames (`doug check --motion`): the rules an animator keeps
// so motion reads and never jitters. Each is measured frame to frame, on the canvas, without
// afterimages (a trail is an effect, not the body):
//
// - pop: the trunk's box (the frame eroded three times, its largest piece: arms, shafts and smears
//   left out; pieces a fifth of the largest or more kept with it) changes width by more than 4 px, or its top moves by more than 3 px, in one step
//   (height is read at the top: the trunk stands on the floor);
// - eye: the head (group `eyes`, else group or bone `head`) jumps more than 4 px in one step, the
//   whole body's travel (`shift`) left out;
// - prop: a piece of 4 pixels or more appears more than 5 px from everything of the frame before
//   (a prop popping in from nowhere);
// - torn: in a frame, most of a row of the drawing lands over 2 px across from the row under it: a
//   body cut in two at the belt, its torso moved over a skirt that stood still (`anim::torn`);
// all measured on the body alone: afterimages, smears and effects (`fx`) are left out.
// - still: a looping idle (a clip whose name has `idle`) holds one picture more than 350 ms (the
//   333 ms "never still" of the references, with a frame's rounding);
// - cadence: holds that alternate n and n+1 sixtieths of a second (n up to 5) over four steps,
//   the judder of an uneven in-between rhythm;
// - slide (measured, not yet a fault): of a model's planted feet (`steady` joints), the most one
//   drifts across while it stays within a pixel of its lowest place, frame after frame: a foot dragged on the ground;
// - dead (measured, not yet a fault): the longest the body holds one picture, in ms, hit-stop
//   holds and a one-shot clip's last frame left out: a pose with no life in it (a breath, a loose
//   joint, a settle gives it some);
// - wrap: in a loop, the step from the last frame back to the first changes over 1.1 times the pixels of the
//   biggest step inside it: the loop does not close.

use super::anim::{self, Clip};
use super::grid::EMPTY;
use super::{lint, Frame, Sprite};

/// What one clip measured, and its faults (each a short line).
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub pops: usize,
    pub eye: f64,
    pub props: usize,
    pub still: f64,
    pub cadence: bool,
    pub wrap: f64,
    pub torn: i32,
    /// The most a planted foot drifts across while on the ground, in px (models only).
    pub slide: f64,
    /// The longest one picture holds, in ms, hit-stop and a one-shot clip's last frame left out.
    pub dead: f64,
    pub faults: Vec<String>,
}

pub const POP_W: i32 = 4;
pub const POP_H: i32 = 3;
pub const EYE: f64 = 4.0;
pub const PROP: i32 = 5;
pub const TORN: i32 = 2;
pub const STILL: f64 = 350.0;
/// The last step may be this many times the biggest inside: a tenth more is pixel rounding.
pub const WRAP: f64 = 1.1;

/// The head's centre in each frame: the centroid of the cells of group `eyes`, else group `head`,
/// else bone `head`, as the frame poses them, without the whole body's `shift` (travel is not a
/// jump). None when the sprite has none of them.
fn heads(s: &Sprite, clip: &Clip) -> Result<Option<Vec<Option<(f64, f64)>>>, String> {
    let sel = match (s.groups.get("eyes"), s.groups.get("head"), s.bones.iter().find(|b| b.name == "head")) {
        (Some(g), _, _) | (None, Some(g), _) => g.clone(),
        (None, None, Some(b)) => b.sel.clone(),
        _ => return Ok(None),
    };
    let (l, t, _, _) = clip.room;
    let mut out = Vec::new();
    for f in &clip.frames {
        let g = anim::pose(s, f, clip.room)?;
        let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
        for (i, &ch) in g.cells.iter().enumerate() {
            let (x, y) = ((i % g.w) as i32, (i / g.w) as i32);
            if ch != EMPTY && anim::matches(s, &sel, x - l, y - t, ch, 0) {
                sx += (x - l + clip.origin.0) as f64 + 0.5;
                sy += (y - t + clip.origin.1) as f64 + 0.5;
                n += 1.0;
            }
        }
        out.push((n > 0.0).then(|| (sx / n, sy / n)));
    }
    Ok(Some(out))
}

/// Pieces (8-connected) of a frame's pixels, as pixel lists.
fn pieces(f: &Frame) -> Vec<Vec<(i32, i32)>> {
    let (w, h) = (f.w as i32, f.h as i32);
    let mut seen = vec![false; f.px.len()];
    let mut out = Vec::new();
    for start in 0..f.px.len() {
        if f.px[start].is_none() || seen[start] {
            continue;
        }
        seen[start] = true;
        let mut stack = vec![start];
        let mut piece = Vec::new();
        while let Some(j) = stack.pop() {
            let (x, y) = (j as i32 % w, j as i32 / w);
            piece.push((x, y));
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0 && ny >= 0 && nx < w && ny < h {
                        let k = (ny * w + nx) as usize;
                        if f.px[k].is_some() && !seen[k] {
                            seen[k] = true;
                            stack.push(k);
                        }
                    }
                }
            }
        }
        out.push(piece);
    }
    out
}

/// Whether a piece lies within `d` pixels (on each axis) of any pixel of `f`.
fn near(f: &Frame, piece: &[(i32, i32)], d: i32) -> bool {
    let (w, h) = (f.w as i32, f.h as i32);
    piece.iter().any(|&(x, y)| {
        (-d..=d).any(|dy| (-d..=d).any(|dx| {
            let (nx, ny) = (x + dx, y + dy);
            nx >= 0 && ny >= 0 && nx < w && ny < h && f.px[(ny * w + nx) as usize].is_some()
        }))
    })
}

/// Holds of the clip's pictures (equal frames in a row merged) in sixtieths of a second.
pub fn holds(frames: &[(f64, Frame)]) -> Vec<i64> {
    let mut out: Vec<(f64, &Frame)> = Vec::new();
    for (ms, f) in frames {
        match out.last_mut() {
            Some(last) if last.1 == f => last.0 += ms,
            _ => out.push((*ms, f)),
        }
    }
    out.iter().map(|(ms, _)| (ms * 60.0 / 1000.0).round() as i64).collect()
}

/// Whether holds alternate n and n+1 (n up to 5) over four in a row.
pub fn uneven(holds: &[i64]) -> bool {
    holds.windows(4).any(|w| {
        let (a, b) = (w[0], w[1]);
        (a - b).abs() == 1 && a.min(b) >= 1 && a.min(b) <= 5 && w[2] == a && w[3] == b
    })
}

/// Checks a clip's motion.
pub fn check(s: &Sprite, name: &str) -> Result<Report, String> {
    let clip = s.clips.iter().find(|c| c.name == name).ok_or_else(|| format!("{}: no clip '{}'", s.name, name))?;
    let frames = anim::render_clip_bare(s, name)?;
    let n = frames.len();
    let mut r = Report::default();
    let steps: Vec<(usize, usize)> = (0..if clip.looped { n } else { n.saturating_sub(1) }).map(|i| (i, (i + 1) % n)).filter(|(a, b)| a != b).collect();
    for &(a, b) in &steps {
        let (p, q) = (lint::trunk_of(&frames[a].1, Some(0.2)), lint::trunk_of(&frames[b].1, Some(0.2)));
        if std::env::var("DOUG_TRUNK").is_ok() { eprintln!("{} {:?}", a, p); }
        if p.0 != i32::MAX && q.0 != i32::MAX {
            // Height by the top edge: the trunk stands on the floor, and whether a boot joins it
            // after the erosion (a foot stepping off the coat's hem) is not the body changing size.
            let (dw, dh) = (((p.2 - p.0) - (q.2 - q.0)).abs(), (p.1 - q.1).abs());
            if dw > POP_W || dh > POP_H {
                r.pops += 1;
                r.faults.push(format!("pop: frame {} to {}: the trunk's box (the figure without its thin parts) changes {} wide, its top {} (at most {}, {})", a, b, dw, dh, POP_W, POP_H));
            }
        }
        // A piece appearing from nowhere.
        for piece in pieces(&frames[b].1) {
            if piece.len() >= 4 && !near(&frames[a].1, &piece, PROP) {
                r.props += 1;
                r.faults.push(format!("prop: frame {} to {}: {} pixels appear at {},{}, over {} px from the frame before", a, b, piece.len(), piece[0].0, piece[0].1, PROP));
            }
        }
    }
    // A body cut in two: said once, at its worst frame.
    let torn = clip.frames.iter().map(|f| anim::torn(s, f)).collect::<Result<Vec<_>, _>>()?;
    let bad = torn.iter().filter(|t| t.0 > TORN).count();
    if let Some((k, (px, row))) = torn.iter().enumerate().max_by_key(|(k, t)| (t.0, std::cmp::Reverse(*k))) {
        r.torn = *px;
        if bad > 0 {
            r.faults.push(format!("torn: frame {}: the body above row {} of the drawing slides {} px over the row under it (at most {}; {} frames do)", k, row, px, TORN, bad));
        }
    }
    if let Some(hs) = heads(s, clip)? {
        for &(a, b) in &steps {
            if let (Some(p), Some(q)) = (hs[a], hs[b]) {
                let d = (p.0 - q.0).hypot(p.1 - q.1);
                r.eye = r.eye.max(d);
                if d > EYE {
                    r.faults.push(format!("eye: frame {} to {}: the head jumps {:.1} px (at most {})", a, b, d, EYE));
                }
            }
        }
    }
    let lin = lint::clip(&frames, clip.looped, clip.looped && name.contains("idle"), &lint::Ctx::of(s));
    let get = |rule: &str| lin.iter().find(|f| f.rule == rule).map_or(0.0, |f| f.value);
    r.still = get("still");
    if r.still > STILL {
        r.faults.push(format!("still: the idle holds one picture {} ms (fails over {}; aim for 300)", r.still, STILL));
    }
    let h = holds(&frames);
    r.cadence = uneven(&h);
    if r.cadence {
        r.faults.push(format!("cadence: holds alternate n and n+1 sixtieths ({:?})", h));
    }
    if clip.looped && n >= 3 {
        let diff = |a: &Frame, b: &Frame| (0..a.px.len()).filter(|&j| a.px[j] != b.px[j]).count();
        let inner = (0..n - 1).map(|i| diff(&frames[i].1, &frames[i + 1].1)).max().unwrap_or(0).max(1);
        r.wrap = diff(&frames[n - 1].1, &frames[0].1) as f64 / inner as f64;
        if r.wrap > WRAP {
            r.faults.push(format!("wrap: the loop's last step changes {:.2} times the biggest step inside it (at most {})", r.wrap, WRAP));
        }
    }
    r.slide = slide(s, clip);
    let held: Vec<bool> = if clip.frames.len() == n { clip.frames.iter().map(|f| f.held).collect() } else { vec![false; n] };
    r.dead = dead(&frames, &held, clip.looped);
    Ok(r)
}

/// The longest run of one picture, in ms: hit-stop holds (`held`) left out of it, and a one-shot
/// clip's last frame, where it rests. In a loop a run goes on round the end into the start.
pub fn dead(frames: &[(f64, Frame)], held: &[bool], looped: bool) -> f64 {
    let n = frames.len();
    let last = if looped || n == 0 { n } else { n - 1 };
    let ms = |i: usize| if held.get(i) == Some(&true) || i >= last { 0.0 } else { frames[i].0 };
    let mut most: f64 = 0.0;
    let mut run = 0.0;
    let rounds = if looped { 2 * n } else { n };
    for k in 0..rounds {
        let i = k % n.max(1);
        if k > 0 && frames[i].1 == frames[(k - 1) % n].1 {
            run += ms(i);
        } else {
            run = ms(i);
        }
        most = most.max(run.min(frames.iter().map(|f| f.0).sum()));
    }
    most.round()
}

/// Of a model's planted feet, the most one drifts across, in px, over a run of frames in which it
/// stays within a pixel of its lowest place in the clip (on the canvas: the frame's shift in).
pub fn slide(s: &Sprite, clip: &Clip) -> f64 {
    let Some(m) = s.model.as_ref() else { return 0.0 };
    let mut most: f64 = 0.0;
    for j in m.joints.iter().filter(|j| j.steady) {
        let at: Vec<Option<(f64, f64)>> = clip
            .frames
            .iter()
            .map(|f| f.posed.as_ref().and_then(|(p, yaw)| m.point(&j.name, p, *yaw)).map(|(x, y)| (x + f.shift.0 as f64, y + f.shift.1 as f64)))
            .collect();
        let Some(low) = at.iter().flatten().map(|p| p.1).reduce(f64::max) else { continue };
        let mut run: f64 = 0.0;
        for w in at.windows(2) {
            match (w[0], w[1]) {
                (Some(a), Some(b)) if a.1 >= low - 1.0 && b.1 >= low - 1.0 => {
                    run += (b.0 - a.0).abs();
                    most = most.max(run);
                }
                _ => run = 0.0,
            }
        }
    }
    (most * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uneven_holds_are_found() {
        assert!(uneven(&[2, 3, 2, 3]));
        assert!(uneven(&[10, 3, 2, 3, 2, 10]));
        assert!(!uneven(&[2, 2, 2, 2]));
        assert!(!uneven(&[2, 3, 3, 2]));
        assert!(!uneven(&[6, 7, 6, 7]));
        let one = |c: u8| Frame { w: 1, h: 1, px: vec![Some([c, c, c])] };
        // Equal pictures in a row are one hold.
        assert_eq!(holds(&[(50.0, one(1)), (50.0, one(1)), (33.4, one(2))]), vec![6, 2]);
    }

    #[test]
    fn a_clip_that_jumps_fails_and_a_steady_one_passes() {
        let text = "sprite a 12x15\nregion b #808080\nregion h #c0c0c0\ngroup head chars=h\ngroup all chars=bh\nrows\n3. 4h\n3. 4h\n3. 4h\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\nend\n\
clip jump canvas=40x40 at=14,12 loop\nframe 100\nframe 100\n  shift 0,-6\nend\n\
clip idle canvas=40x40 at=14,12 loop\nframe 200\nframe 200\n  move head by=0,1\nend\n";
        let s = super::super::format::parse(text, &|_| Err(String::new())).unwrap();
        let j = check(&s, "jump").unwrap();
        assert!(j.pops > 0 && j.faults.iter().any(|f| f.starts_with("pop")), "{:?}", j);
        let i = check(&s, "idle").unwrap();
        assert!(i.faults.is_empty(), "{:?}", i);
        assert_eq!(i.still, 200.0);
    }

    #[test]
    fn a_dead_hold_is_one_picture_held_and_hit_stop_and_the_rest_at_the_end_are_not() {
        let (a, b) = (Frame { w: 1, h: 1, px: vec![Some([1, 1, 1])] }, Frame { w: 1, h: 1, px: vec![Some([2, 2, 2])] });
        let clip = vec![(60.0, a.clone()), (80.0, a.clone()), (40.0, b.clone()), (90.0, b.clone())];
        assert_eq!(dead(&clip, &[false; 4], false), 140.0, "the last frame rests");
        assert_eq!(dead(&clip, &[false, true, false, false], false), 60.0, "a hit-stop hold is not dead");
        let round = vec![(60.0, a.clone()), (80.0, b.clone()), (40.0, b), (90.0, a.clone())];
        assert_eq!(dead(&round, &[false; 4], true), 150.0, "a loop's end runs into its start");
        assert_eq!(dead(&[(100.0, a.clone()), (100.0, a)], &[false; 2], true), 200.0, "a loop of one picture holds it all");
    }

    #[test]
    fn a_torso_that_slides_over_its_skirt_is_torn_and_a_planted_skirt_is_not() {
        let robe = |skirt: &str, by: i32| {
            let rows = "12b\n".repeat(24);
            let text = format!("sprite a 12x24\nregion b #808080\ngroup all chars=b\nrows\n{}end\nbone hips all rows=0-11 pivot=6,12 fill=below\n{}clip hit canvas=40x40 at=14,12\nframe 100\nframe 100\n  pose hips by={},0\nend\n", rows, skirt, by);
            check(&super::super::format::parse(&text, &|_| Err(String::new())).unwrap(), "hit").unwrap()
        };
        let cut = robe("", -5);
        assert_eq!(cut.torn, 5);
        assert!(cut.faults.iter().any(|f| f.starts_with("torn: frame 1: the body above row 12 ")), "{:?}", cut.faults);
        assert!(!robe("", 2).faults.iter().any(|f| f.starts_with("torn")), "a small lean passes");
        let whole = robe("bone skirt all rows=12-23 pivot=6,12 parent=hips planted\n", -5);
        assert!(whole.torn <= 1, "{:?}", whole);
    }
}
