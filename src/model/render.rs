// A posed model drawn small, without anti-aliasing: each pixel's centre looks along the view and
// takes the material it meets and a tone of its ramp, so the result is a region grid the style
// passes finish like a hand drawing. The light is fixed to the view: every facing is lit alike.

use super::pose::{Place, Pose};
use super::solid::{Shape, Solid};
use super::vec::*;
use super::Model;

/// A pixel: its material and tone.
pub type Cell = Option<(usize, usize)>;

/// The view's right, up and toward-the-eye directions, in the model.
struct Camera {
    right: V3,
    up: V3,
    eye: V3,
    foot: (f64, f64),
    /// Pixels to a unit of the model.
    scale: f64,
}

impl Camera {
    fn new(m: &Model, yaw: f64) -> Camera {
        // yaw 0 looks at the front; 90 has the model face the screen's right.
        let q = Quat::about([1.0, 0.0, 0.0], m.pitch).then(Quat::about([0.0, 1.0, 0.0], yaw)).inv();
        Camera { right: q.apply([1.0, 0.0, 0.0]), up: q.apply([0.0, 1.0, 0.0]), eye: q.apply([0.0, 0.0, 1.0]), foot: m.foot, scale: m.scale }
    }
    /// A point's place on the picture, and how near the eye it is, in pixels.
    fn see(&self, p: V3) -> (f64, f64, f64) {
        let p = mul(p, self.scale);
        (self.foot.0 + dot(p, self.right), self.foot.1 - dot(p, self.up), dot(p, self.eye))
    }
    fn point(&self, x: f64, y: f64, near: f64) -> V3 {
        mul(add(add(mul(self.right, x - self.foot.0), mul(self.up, self.foot.1 - y)), mul(self.eye, near)), 1.0 / self.scale)
    }
}

/// The pixel a point of the model (carried by a joint, given as at rest; or still) is drawn at, and
/// whether a part of the figure other than that joint's stands before it.
/// Where a point carried by `joint` (given as at rest) is seen on the drawing, unrounded.
pub fn seen(m: &Model, pose: &Pose, yaw: f64, joint: usize, at: V3) -> (f64, f64) {
    let pl = pose.places(&m.joints);
    let cam = Camera::new(m, yaw);
    // A point on one of the joint's blades goes where that blade is drawn: a straight blade is
    // turned a little about its grip so its line steps evenly (`even`).
    let on_blade = m.solids.iter().filter(|s| s.joint == joint).find(|s| match &s.shape {
        Shape::Blade { a, b, width, .. } => {
            let (d, q) = (sub(*b, *a), sub(at, *a));
            let t = (dot(q, d) / dot(d, d).max(1e-9)).clamp(0.0, 1.0);
            len(sub(q, mul(d, t))) <= width + 1.0
        }
        _ => false,
    });
    let place = on_blade.map_or(pl[joint], |s| even(&pl[joint], s, &cam));
    let (x, y, _) = cam.see(place.put(at));
    (x, y)
}

/// Each pixel's surface normal on the drawing, from the solids themselves (the slope of their
/// distance where the ray met them), never from the colours: x right, y down, z toward the
/// viewer; None where no solid is met.
#[cfg(test)]
pub fn normals(m: &Model, w: usize, h: usize, pose: &Pose, yaw: f64) -> Vec<Option<[f64; 3]>> {
    hits(m, w, h, pose, yaw).into_iter().map(|c| c.map(|c| c.1)).collect()
}

/// Each pixel's first solid and its normal, from one trace: what `normals` and `mask` give,
/// for a caller that wants both (an export with normals and a mask).
pub fn hits(m: &Model, w: usize, h: usize, pose: &Pose, yaw: f64) -> Vec<Option<(usize, [f64; 3])>> {
    let at = look(m, pose, yaw);
    trace(m, w, h, &at, |k, _, q| {
        let s = &m.solids[k];
        let e = 0.05;
        let g = [0, 1, 2].map(|i| {
            let (mut a, mut b) = (q, q);
            a[i] += e;
            b[i] -= e;
            s.dist(a) - s.dist(b)
        });
        // Sized and turned as the solid is: a normal goes by the inverse of the sizing.
        let p = &at.ps[k];
        let n = p.q.apply(times(g, p.size.map(|v| 1.0 / v.max(1e-6))));
        let l = len(n).max(1e-9);
        let n = mul(n, 1.0 / l);
        (k, [dot(n, at.cam.right), -dot(n, at.cam.up), dot(n, at.cam.eye)])
    })
}

/// Which solids `joints` (and the joints under them) carry.
pub fn carried(m: &Model, joints: &[usize]) -> Vec<bool> {
    m.solids
        .iter()
        .map(|s| {
            let mut j = Some(s.joint);
            while let Some(k) = j {
                if joints.contains(&k) {
                    return true;
                }
                j = m.joints[k].parent;
            }
            false
        })
        .collect()
}

/// Where the drawing shows what `joints` (and the joints under them) carry: the pixels whose ray
/// meets one of their solids first (a weapon as seen, the hand over it and the body before it left
/// out).
#[cfg(test)]
pub fn mask(m: &Model, w: usize, h: usize, pose: &Pose, yaw: f64, joints: &[usize]) -> Vec<bool> {
    let at = look(m, pose, yaw);
    let carried = carried(m, joints);
    trace(m, w, h, &at, |k, _, _| carried[k]).into_iter().map(|c| c == Some(true)).collect()
}

/// What a joint and the joints under it carry, seen on the drawing: per solid, a capsule
/// `[x0, y0, x1, y1, r]` (a limb or blade a capsule a segment; any other shape the circle round it).
/// A game's hit area: the weapon's own shape, behind the body or not.
pub fn area(m: &Model, pose: &Pose, yaw: f64, joint: usize) -> Vec<[f64; 5]> {
    area_except(m, pose, yaw, joint, &[])
}

/// As `area`, but what hangs from a joint of `skip` is left out (that joint and the ones under it):
/// a body's hurt area without the hand that holds the sword, or without the cape.
pub fn area_except(m: &Model, pose: &Pose, yaw: f64, joint: usize, skip: &[usize]) -> Vec<[f64; 5]> {
    let cam = Camera::new(m, yaw);
    let pl = pose.places(&m.joints);
    let under = |mut j: usize| loop {
        if j == joint {
            return true;
        }
        if skip.contains(&j) {
            return false;
        }
        match m.joints[j].parent {
            Some(p) => j = p,
            None => return false,
        }
    };
    let mut out = Vec::new();
    for s in m.solids.iter().filter(|s| under(s.joint)) {
        let p = even(&pl[s.joint], s, &cam);
        if p.size.iter().any(|k| *k < 0.02) {
            continue; // shrunk away
        }
        let big = p.size[0].max(p.size[1]).max(p.size[2]) * m.scale;
        let see = |q: V3| { let (x, y, _) = cam.see(p.put(q)); (x, y) };
        match s.shape.spine() {
            Some(segs) => out.extend(segs.into_iter().map(|(a, b, r)| { let (a, b) = (see(a), see(b)); [a.0, a.1, b.0, b.1, r * big] })),
            None => {
                let (c, r) = s.shape.bound();
                let c = see(c);
                out.push([c.0, c.1, c.0, c.1, r * big]);
            }
        }
    }
    out
}

pub fn spot(m: &Model, pose: &Pose, yaw: f64, joint: Option<usize>, at: V3) -> (f64, f64, bool) {
    let pl = pose.places(&m.joints);
    let p = joint.map_or(at, |j| pl[j].put(at));
    let cam = Camera::new(m, yaw);
    let (x, y, _) = cam.see(p);
    let reach: f64 = m.solids.iter().map(|s| len(sub(pl[s.joint].put(s.shape.bound().0), p)) + 2.0 * s.shape.bound().1).fold(0.0, f64::max);
    let behind = (2..=reach as usize).any(|t| {
        let q = add(p, mul(cam.eye, t as f64));
        m.solids.iter().any(|s| Some(s.joint) != joint && pl[s.joint].size.iter().all(|k| *k > 0.02) && s.dist(pl[s.joint].back(q)) < 0.0)
    });
    (x.floor(), y.floor(), behind)
}

/// The tone of `n` steps for light `v` (the surface's facing, with folds and shade put in): with
/// five steps, a wide middle, a narrow lit top and a dark kept for what turns away.
fn tone(v: f64, n: usize) -> usize {
    const CUTS: [f64; 6] = [-0.6, -0.12, 0.25, 0.58, 0.86, 1.2];
    (1..n)
        .filter(|&i| {
            let t = i as f64 * 5.0 / n as f64;
            let k = t.floor() as usize;
            v > CUTS[k] + (CUTS[k + 1] - CUTS[k]) * t.fract()
        })
        .count()
}

/// What a pixel met: its solid, how near the eye, and its light.
#[derive(Clone, Copy)]
struct Hit {
    solid: usize,
    near: f64,
    v: f64,
}

/// Locks of hair: ridges running down from a ball's crown or along a limb, dark and narrow between.
fn strand(s: &Solid, p: V3) -> f64 {
    let (a, along, near) = match &s.shape {
        Shape::Ball { at, r } => {
            let q = [(p[0] - at[0]) / r[0], (p[1] - at[1]) / r[1], (p[2] - at[2]) / r[2]];
            (q[0].atan2(q[2]), p[1] - at[1], (q[0].hypot(q[2]) * 1.6).min(1.0))
        }
        Shape::Limb { pts, .. } => {
            let axis = unit(sub(pts[pts.len() - 1], pts[0]));
            let side = unit(cross(axis, if axis[2].abs() < 0.8 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] }));
            let q = sub(p, pts[0]);
            (dot(q, side).atan2(dot(q, cross(side, axis))), dot(q, axis), 1.0)
        }
        _ => return 0.0,
    };
    let w = 0.5 + 0.5 * (s.strands * a + 0.45 * (0.7 * along).sin()).cos();
    near * (0.16 - 0.6 * (1.0 - w).powf(2.2))
}

/// The light a solid takes at a point of the rest pose.
fn facing(s: &Solid, p: V3, light: V3) -> f64 {
    if let Shape::Blade { a, b, width, curve, edge } = &s.shape {
        // A blade has two flats: a bright one along its edge, a dark one along its back.
        let axis = unit(sub(*b, *a));
        let t = dot(sub(p, *a), axis) / len(sub(*b, *a));
        let bow = -curve * if t < 0.62 { t / 0.62 } else { (1.0 - t) / 0.38 };
        // The bright one is never under a pixel wide, or a thin blade loses it from some sides.
        return if dot(sub(p, *a), *edge) - bow > (0.45 * width - 1.05).min(0.2) { 0.95 } else { 0.4 };
    }
    let e = 0.25;
    let g = [0, 1, 2].map(|i| {
        let (mut a, mut b) = (p, p);
        a[i] += e;
        b[i] -= e;
        s.dist(a) - s.dist(b)
    });
    let mut v = dot(unit(g), light);
    if s.folds > 0.0 {
        v += match s.shape {
            // Folds open toward the hem: every other one dies out on the way up, and a crease is
            // narrower than the swell beside it.
            Shape::Cloth { x, z, y0, y1, .. } => {
                let up = ((p[1] - y0) / (y1 - y0)).clamp(0.0, 1.0);
                let a = s.folds * (p[0] - x).atan2(p[2] - z) + 0.7 * (3.0 * up).sin();
                let minor = if (a / std::f64::consts::TAU).round().rem_euclid(2.0) < 0.5 { 1.0 } else { (1.0 - 1.4 * up).max(0.0) };
                let swell = 0.55 - (0.5 - 0.5 * a.cos()).powf(2.5) * 1.55;
                (0.12 + 0.3 * (1.0 - up)) * swell * minor
            }
            _ => 0.2 * (s.folds * (0.24 * p[1] + 0.12 * p[0] + 0.07 * p[2])).sin(),
        };
    }
    if s.strands > 0.0 {
        v += strand(s, p);
    }
    v
}

/// A straight blade's place, turned a little on the picture so its line steps evenly: 1 across for
/// 1 up, 2 for 1, 3 for 1, as a hand draws it, never 3, 2, 3.
fn even(p: &Place, s: &Solid, cam: &Camera) -> Place {
    let Shape::Blade { a, b, curve, .. } = &s.shape else { return *p };
    let ((x0, y0, _), (x1, y1, _)) = (cam.see(p.put(*a)), cam.see(p.put(*b)));
    let (dx, dy) = (x1 - x0, y0 - y1);
    if curve.abs() > 0.3 || dx.hypot(dy) < 5.0 {
        return *p;
    }
    let (long, short) = (dx.abs().max(dy.abs()), dx.abs().min(dy.abs()));
    let now = short.atan2(long);
    let slopes = [0.0, 1.0 / 8.0, 1.0 / 6.0, 0.2, 0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 1.0f64].map(|k| k.atan());
    let to = slopes.into_iter().min_by(|p, q| (p - now).abs().total_cmp(&(q - now).abs())).unwrap_or(now);
    // Counter-clockwise on the picture, whichever eighth of the circle the blade is in.
    let way = if (dx.abs() >= dy.abs()) == (dx * dy >= 0.0) { 1.0 } else { -1.0 };
    let q = Quat::about(cam.eye, ((to - now) * way).to_degrees());
    let grip = p.put(*a);
    Place { q: q.then(p.q), at: add(grip, q.apply(sub(p.at, grip))), ..*p }
}

/// Steadies a loop: a tone or material that one pixel alone takes for a frame or two, while those
/// round it stay, goes back to what it was. `drawn` says a cell is a face's: an eye may blink.
pub fn settle(made: &mut [&mut Vec<Cell>], w: usize, drawn: impl Fn(usize, usize, usize) -> bool) {
    let n = made.len();
    for span in 1..=2 {
        if n < span + 2 {
            return;
        }
        for i in 0..n {
            for j in 0..made[i].len() {
                let old = made[i][j];
                let (Some(a), Some(c)) = (old, made[(i + 1) % n][j]) else { continue };
                let held = (1..=span).all(|k| made[(i + k) % n][j] == Some(c));
                if a == c || !held || made[(i + span + 1) % n][j] != old {
                    continue;
                }
                if a.0 != c.0 && (drawn(i, j, a.0) || drawn((i + 1) % n, j, c.0)) {
                    continue;
                }
                let (x, y) = ((j % w) as i32, (j / w) as i32);
                let moved = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy))).filter(|&(x, y)| {
                    let k = (y * w as i32 + x) as usize;
                    x >= 0 && y >= 0 && x < w as i32 && k < made[i].len() && made[i][k] != made[(i + 1) % n][k]
                });
                if moved.count() <= 2 {
                    for k in 1..=span {
                        made[(i + k) % n][j] = old;
                    }
                }
            }
        }
    }
}

/// The model in a pose, seen at `yaw`, and the solid each pixel met. `trail`: the blades of these joints smear from where they
/// stood in an earlier pose.
/// A pose seen at a yaw: the camera, the joints' places and each solid's (turned for an even blade).
struct Seen {
    cam: Camera,
    pl: Vec<Place>,
    ps: Vec<Place>,
}

fn look(m: &Model, pose: &Pose, yaw: f64) -> Seen {
    let cam = Camera::new(m, yaw);
    let pl = pose.places(&m.joints);
    let ps: Vec<Place> = m.solids.iter().map(|s| even(&pl[s.joint], s, &cam)).collect();
    Seen { cam, pl, ps }
}

/// What each pixel's ray meets first, as `hit` makes it of the solid, how near the eye and the
/// point in the solid's rest pose.
fn trace<T: Clone>(m: &Model, w: usize, h: usize, at: &Seen, hit: impl Fn(usize, f64, V3) -> T) -> Vec<Option<T>> {
    let (cam, ps) = (&at.cam, &at.ps);
    // Each solid's ball on the picture and its ray direction in the rest pose.
    let seen: Vec<(f64, f64, f64, f64, V3)> = m
        .solids
        .iter()
        .zip(ps.iter())
        .map(|(s, p)| {
            let (c, r) = s.shape.bound();
            let (x, y, near) = cam.see(p.put(c));
            let big = p.size[0].max(p.size[1]).max(p.size[2]);
            (x, y, near, (r * big + 0.1) * m.scale, p.toward(cam.eye))
        })
        .collect();
    // A limb's spine on the picture, its segments and how far from them it reaches: a pixel off
    // them misses it, which its ball (around the whole limb) does not tell.
    let spines: Vec<Option<Vec<[f64; 5]>>> = m
        .solids
        .iter()
        .zip(ps.iter())
        .map(|(s, p)| {
            let big = p.size[0].max(p.size[1]).max(p.size[2]);
            let see = |q: V3| { let (x, y, _) = cam.see(p.put(q)); (x, y) };
            Some(s.shape.spine()?.into_iter().map(|(a, b, r)| { let (a, b) = (see(a), see(b)); [a.0, a.1, b.0, b.1, (r * big + 0.1) * m.scale] }).collect())
        })
        .collect();
    let off_spine = |k: usize, px: f64, py: f64| -> bool {
        let Some(segs) = &spines[k] else { return false };
        segs.iter().all(|&[ax, ay, bx, by, r]| {
            let (dx, dy) = (bx - ax, by - ay);
            let l = dx * dx + dy * dy;
            let t = if l > 0.0 { (((px - ax) * dx + (py - ay) * dy) / l).clamp(0.0, 1.0) } else { 0.0 };
            (px - ax - t * dx).powi(2) + (py - ay - t * dy).powi(2) > r * r
        })
    };
    // The nearest solid wins a pixel; of two as near, the one written first. Trying them nearest
    // first lets the rest be passed over once one is met (the winner does not depend on the order).
    let mut order: Vec<usize> = (0..m.solids.len()).collect();
    order.sort_by(|&i, &j| (seen[j].2 + seen[j].3).total_cmp(&(seen[i].2 + seen[i].3)).then(i.cmp(&j)));
    let beats = |depth: f64, k: usize, b: Option<(usize, f64, V3)>| b.map_or(true, |b| depth > b.1 || (depth == b.1 && k < b.0));
    let mut met: Vec<Option<T>> = vec![None; w * h];
    for y in 0..h {
        let py = y as f64 + 0.5;
        // The solids whose ball reaches this row.
        let row: Vec<usize> = order.iter().copied().filter(|&k| (py - seen[k].1).abs() <= seen[k].3).collect();
        // And of those, by blocks of pixels across, the ones whose ball reaches the block (in the
        // same order): a pixel tries only solids near it.
        const BLOCK: usize = 8;
        let blocks: Vec<Vec<usize>> = (0..w.div_ceil(BLOCK))
            .map(|b| {
                let (lo, hi) = ((b * BLOCK) as f64 + 0.5, ((b * BLOCK + BLOCK).min(w) - 1) as f64 + 0.5);
                row.iter().copied().filter(|&k| seen[k].0 + seen[k].3 >= lo && seen[k].0 - seen[k].3 <= hi).collect()
            })
            .collect();
        for x in 0..w {
            let px = x as f64 + 0.5;
            let mut best: Option<(usize, f64, V3)> = None;
            for &k in &blocks[x / BLOCK] {
                let s = &m.solids[k];
                let (cx, cy, near, r, ray) = seen[k];
                // Off the ball across (the cheap test first: |dx| > r means hypot > r too).
                if (px - cx).abs() > r || (px - cx).hypot(py - cy) > r || best.map_or(false, |b| near + r < b.1) || off_spine(k, px, py) {
                    continue;
                }
                // March from the ball's near side to its far one, in the solid's rest pose.
                let p = &ps[k];
                let small = p.size[0].min(p.size[1]).min(p.size[2]);
                if small < 0.02 {
                    continue; // shrunk away
                }
                let o = p.back(cam.point(px, py, near + r));
                let mut t = 0.0;
                while t * m.scale < 2.0 * r {
                    // Past the nearest met so far: nothing further on can win.
                    if best.map_or(false, |b| near + r - t * m.scale < b.1) {
                        break;
                    }
                    let q = sub(o, mul(ray, t));
                    let d = s.dist(q);
                    if d < 0.03 {
                        if beats(near + r - t * m.scale, k, best) {
                            best = Some((k, near + r - t * m.scale, q));
                        }
                        break;
                    }
                    t += (d * 0.85 * small).max(0.03);
                }
            }
            met[y * w + x] = best.map(|(k, near, q)| hit(k, near, q));
        }
    }
    met
}

pub fn draw(m: &Model, w: usize, h: usize, pose: &Pose, yaw: f64, steps: &[usize], trail: Option<(&Pose, &[usize])>) -> (Vec<Cell>, Vec<Option<usize>>) {
    let (out, _, whose) = draw_both(m, w, h, pose, yaw, steps, trail);
    (out, whose)
}

/// As `draw`, and with a trail the drawing without it too (the same rays: the smear is laid over
/// after), so a frame and its bare body are traced once.
pub fn draw_both(m: &Model, w: usize, h: usize, pose: &Pose, yaw: f64, steps: &[usize], trail: Option<(&Pose, &[usize])>) -> (Vec<Cell>, Option<Vec<Cell>>, Vec<Option<usize>>) {
    let at = look(m, pose, yaw);
    let light = add(add(mul(at.cam.right, m.light[0]), mul(at.cam.up, m.light[1])), mul(at.cam.eye, m.light[2]));
    let lit: Vec<V3> = at.ps.iter().map(|p| p.q.inv().apply(light)).collect();
    let mut hits: Vec<Option<Hit>> = trace(m, w, h, &at, |k, near, q| Hit { solid: k, near, v: facing(&m.solids[k], q, lit[k]) });
    let Seen { cam, pl, .. } = at;
    let at = |x: i32, y: i32| if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { None } else { hits[y as usize * w + x as usize] };
    let mut out: Vec<Cell> = vec![None; w * h];
    for i in 0..w * h {
        let Some(c) = hits[i] else { continue };
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        // A part well behind the one above or beside it lies in its shade.
        let mut v = c.v;
        let mat = m.solids[c.solid].mat;
        let mut most = steps[mat];
        for (dx, dy, k) in [(0, -1, 0.34), (-1, 0, 0.1), (1, 0, 0.16)] {
            if let Some(q) = at(x + dx, y + dy).filter(|q| q.solid != c.solid && q.near - c.near > 1.6) {
                v -= k;
                // Of one colour, the line between them is drawn: a tone under the nearer one's.
                if m.solids[q.solid].mat == mat && q.near - c.near > 2.2 {
                    most = most.min(tone(q.v, steps[mat]).saturating_sub(1));
                }
            }
        }
        out[i] = Some((mat, tone(v, steps[mat]).min(most)));
    }
    tidy(&mut out, w, h);
    even_edges(&mut out, &mut hits, w, h);
    for f in pose.face.iter().filter_map(|k| m.faces.get(*k)) {
        face(m, f, &cam, &pl, w, h, &hits, &mut out);
    }
    let mut bare = None;
    if let Some((from, joints)) = trail {
        bare = Some(out.clone());
        smear(m, &cam, from, pose, joints, steps, w, h, &hits, &mut out);
    }
    (out, bare, hits.iter().map(|h| h.map(|h| h.solid)).collect())
}

/// Draws a face over its joint's solids (and past their edge, for a nose), as the head is turned.
fn face(m: &Model, f: &super::Face, cam: &Camera, pl: &[Place], w: usize, h: usize, hits: &[Option<Hit>], out: &mut [Cell]) {
    let ahead = pl[f.joint].q.apply([0.0, 0.0, 1.0]);
    let turned = dot(ahead, cam.right).atan2(dot(ahead, cam.eye)).to_degrees();
    let view = match turned.abs() {
        t if t < 22.5 => 0,
        t if t < 67.5 => 1,
        t if t < 118.0 => 2,
        _ => return,
    };
    let Some(rows) = f.views[view].as_ref().or(if view == 1 { f.views[0].as_ref() } else { None }) else { return };
    let (x, y, _) = cam.see(pl[f.joint].put(f.at));
    let wide = rows[0].len();
    let (x0, y0) = ((x - wide as f64 / 2.0).round() as i32, (y - rows.len() as f64 / 2.0).round() as i32);
    for (r, row) in rows.iter().enumerate() {
        for (c, cell) in row.iter().enumerate().filter(|c| c.1.is_some()) {
            let (x, y) = (x0 + if turned < 0.0 { wide - 1 - c } else { c } as i32, y0 + r as i32);
            if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                continue;
            }
            let j = y as usize * w + x as usize;
            if hits[j].map_or(true, |q| m.solids[q.solid].joint == f.joint) {
                out[j] = *cell;
            }
        }
    }
}

/// A tone alone among its material's takes its neighbours' middle one: tones stay in clusters.
fn tidy(out: &mut [Cell], w: usize, h: usize) {
    for _ in 0..2 {
        let was = out.to_vec();
        for i in 0..w * h {
            let Some((m, t)) = was[i] else { continue };
            let (x, y) = (i % w, i / w);
            let (mut near, mut n) = ([0usize; 4], 0);
            for (ok, j) in [(x + 1 < w, i + 1), (x > 0, i.wrapping_sub(1)), (y + 1 < h, i + w), (y > 0, i.wrapping_sub(w))] {
                if let (true, Some(Some((k, u)))) = (ok, was.get(j)) {
                    if *k == m {
                        near[n] = *u;
                        n += 1;
                    }
                }
            }
            let near = &mut near[..n];
            if n > 1 && !near.contains(&t) {
                near.sort();
                out[i] = Some((m, near[n / 2]));
            }
        }
    }
}

/// Evens the silhouette's steps: where a slope runs 1, 4, 1 or 3, 1, 3, a pixel is added beside the
/// run so the lengths change steadily, as an artist cleans an edge (the `jaggies` rule).
fn even_edges(out: &mut [Cell], hits: &mut [Option<Hit>], w: usize, h: usize) {
    // From the left, the right, above and below: a line's index and depth to its cell.
    for side in 0..4 {
        let (lines, deep) = if side < 2 { (h, w) } else { (w, h) };
        let cell = |i: usize, d: usize| match side {
            0 => i * w + d,
            1 => i * w + w - 1 - d,
            2 => d * w + i,
            _ => (h - 1 - d) * w + i,
        };
        // Each line's first pixel, found once: a pass below moves one line's out by one.
        let mut first: Vec<Option<usize>> = (0..lines).map(|i| (0..deep).find(|&d| out[cell(i, d)].is_some())).collect();
        for _ in 0..12 {
            // Runs of lines with their first pixel at one depth: (depth, first line, length).
            let mut runs: Vec<(usize, usize, usize)> = Vec::new();
            for i in 0..lines {
                let Some(d) = first[i] else { continue };
                match runs.last_mut() {
                    Some(r) if r.0 == d && r.1 + r.2 == i => r.2 += 1,
                    _ => runs.push((d, i, 1)),
                }
            }
            // The line to bring one pixel out.
            let line = runs.windows(5).find_map(|r| {
                let step = r[1].0 as i32 - r[0].0 as i32;
                if step.abs() != 1 || r.windows(2).any(|p| p[1].0 as i32 - p[0].0 as i32 != step || p[0].1 + p[0].2 != p[1].1) {
                    return None;
                }
                let (a, b, c) = (r[1].2, r[2].2, r[3].2);
                let long = b > a && b > c && b <= 4;
                let short = b < a && b < c && a.max(c) <= 4;
                if !(long || short) || a.abs_diff(b) + b.abs_diff(c) < 3 {
                    return None;
                }
                // The run beside it that lies further out (`long`) or further in (`short`).
                Some(match (long, step < 0) {
                    (true, true) => r[2].1 + b - 1,
                    (true, false) => r[2].1,
                    (false, true) => r[1].1 + a - 1,
                    (false, false) => r[3].1,
                })
            });
            let Some(i) = line else { break };
            // (A line already at the edge brings out its next pixel past the first, as before.)
            let Some(d) = (match first[i] {
                Some(0) => (1..deep).find(|&d| out[cell(i, d)].is_some()),
                d => d,
            }) else {
                break;
            };
            out[cell(i, d - 1)] = out[cell(i, d)];
            hits[cell(i, d - 1)] = hits[cell(i, d)];
            first[i] = Some(first[i].map_or(d - 1, |f| f.min(d - 1)));
        }
    }
}

/// The crescent a blade leaves between two poses: whole at the blade, a thread at its tail; bright
/// where it is new. Only over what lies behind it.
fn smear(m: &Model, cam: &Camera, from: &Pose, to: &Pose, joints: &[usize], steps: &[usize], w: usize, h: usize, hits: &[Option<Hit>], out: &mut [Cell]) {
    // Two points a pixel along the longest blade, and as many more poses: a long one leaves no stripes.
    let long = m.solids.iter().filter(|s| joints.contains(&s.joint)).filter_map(|s| match &s.shape {
        Shape::Blade { a, b, .. } => Some(len(sub(*b, *a))),
        _ => None,
    });
    let along = (long.fold(20.0, f64::max) * 2.0 * m.scale.max(1.0)).ceil() as usize;
    let n = 5 * along;
    let path: Vec<Vec<Place>> = (0..n).map(|k| from.blend(to, k as f64 / n as f64, &m.joints).places(&m.joints)).collect();
    for s in m.solids.iter().filter(|s| joints.contains(&s.joint)) {
        let Shape::Blade { a, b, .. } = &s.shape else { continue };
        for (k, pl) in path.iter().enumerate() {
            let age = 1.0 - k as f64 / n as f64;
            let p = &pl[s.joint];
            // A blade hidden with `size JOINT 0` leaves nothing behind it.
            if p.size.iter().any(|k| *k <= 0.02) {
                continue;
            }
            let top = steps[s.smear].saturating_sub(1);
            let t = ((1.0 - age).sqrt() * (top + 1) as f64) as usize;
            for i in 0..=along {
                let r = i as f64 / along as f64;
                if r < 0.45 + 0.55 * age.powf(0.7) {
                    continue;
                }
                let (x, y, near) = cam.see(p.put(lerp(*a, *b, r)));
                if x < 0.0 || y < 0.0 || x >= w as f64 || y >= h as f64 {
                    continue;
                }
                let j = y as usize * w + x as usize;
                if hits[j].map_or(true, |c| c.near < near) {
                    out[j] = Some((s.smear, t.min(top)));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_duelists_chest_less_the_sword_hand_and_head_holds_neither() {
        let duelist = crate::spec::STARTERS.iter().find(|s| s.0 == "duelist").expect("a starter").1;
        let s = crate::sprite::format::parse(duelist, &|_| Err("none".into())).unwrap();
        let m = s.model.as_ref().expect("a model");
        let at = |n: &str| m.joints.iter().position(|j| j.name == n).expect("a joint");
        let (chest, hand, head) = (at("chest"), at("hand.R"), at("head"));
        let lunge = s.clips.iter().find(|c| c.name == "lunge-right").expect("a lunge");
        for f in &lunge.frames {
            let (pose, yaw) = f.posed.as_ref().expect("posed");
            let all = area(m, pose, *yaw, chest);
            let body = area_except(m, pose, *yaw, chest, &[hand, head]);
            // The chest alone still carries the sword and the head; less them, none of their
            // capsules is left, and something of the chest is.
            let (blade, skull) = (area(m, pose, *yaw, hand), area(m, pose, *yaw, head));
            assert!(blade.iter().all(|c| all.contains(c)) && skull.iter().all(|c| all.contains(c)));
            assert!(!body.is_empty() && body.len() < all.len());
            assert!(body.iter().all(|c| !blade.contains(c) && !skull.contains(c)), "{:?}", body);
        }
    }

    #[test]
    fn tones_climb_with_the_light_and_stay_in_the_ramp() {
        for n in 1..9 {
            let t: Vec<usize> = (-10..=12).map(|v| tone(v as f64 / 10.0, n)).collect();
            assert!(t.windows(2).all(|w| w[0] <= w[1]) && t[22] == n - 1, "{} steps: {:?}", n, t);
        }
    }

    #[test]
    fn a_straight_blade_steps_evenly_and_a_curved_one_is_left() {
        let m = Model { foot: (0.0, 0.0), scale: 1.0, ..Model::default() };
        let cam = Camera::new(&m, 0.0);
        let p = Place { q: Quat::ID, at: [0.0; 3], rest: [0.0; 3], size: [1.0; 3] };
        for deg in (0..360).step_by(7) {
            let (y, x) = (deg as f64).to_radians().sin_cos();
            let blade = |curve: f64| Solid {
                name: String::new(),
                joint: 0,
                mat: 0,
                shape: Shape::Blade { a: [0.0; 3], b: [20.0 * x, 20.0 * y, 0.0], width: 2.0, curve, edge: [-y, x, 0.0] },
                cuts: Vec::new(),
                folds: 0.0,
                strands: 0.0,
                smear: 0,
            };
            let tip = |s: &Solid| even(&p, s, &cam).put([20.0 * x, 20.0 * y, 0.0]);
            let t = tip(&blade(0.0));
            let (long, short) = (t[0].abs().max(t[1].abs()), t[0].abs().min(t[1].abs()));
            let k = short / long;
            assert!([0.0, 1.5, 1.0].iter().any(|n| (k * n - 1.0).abs() < 1e-6) || k < 1e-6 || (1.0 / k - (1.0 / k).round()).abs() < 1e-6, "{} degrees: {}", deg, k);
            assert!(len(sub(t, [20.0 * x, 20.0 * y, 0.0])) < 20.0 * 0.1, "{} degrees moves too far", deg);
            assert!(len(sub(tip(&blade(1.0)), [20.0 * x, 20.0 * y, 0.0])) < 1e-9);
        }
    }

    #[test]
    fn an_edge_of_1_4_1_is_evened() {
        // Depth from the left, a line each: runs of 1, 1, 4, 1, 1.
        let depth = [6, 5, 4, 4, 4, 4, 3, 2];
        let (w, h) = (12, depth.len());
        let mut out: Vec<Cell> = (0..w * h).map(|i| (i % w >= depth[i / w]).then_some((0, 1))).collect();
        let mut hits = vec![None; w * h];
        even_edges(&mut out, &mut hits, w, h);
        let now: Vec<usize> = (0..h).map(|y| (0..w).find(|x| out[y * w + x].is_some()).expect("filled")).collect();
        // Runs of 1, 1, 2, 3, 1.
        assert_eq!(now, [6, 5, 4, 4, 3, 3, 3, 2]);
    }

    #[test]
    fn a_loop_keeps_a_lone_flicker_still_but_lets_an_eye_blink_and_a_part_move() {
        let (w, n) = (6, 4);
        let run = |change: &[(usize, usize)], to: (usize, usize), face: bool| {
            let mut f: Vec<Vec<Cell>> = vec![vec![Some((0, 1)); w * w]; n];
            for &(i, j) in change {
                f[i][j] = Some(to);
            }
            settle(&mut f.iter_mut().collect::<Vec<_>>(), w, |_, _, mat| face && mat == to.0);
            f.iter().flatten().filter(|c| **c == Some(to)).count()
        };
        assert_eq!(run(&[(1, 14)], (0, 2), false), 0);
        assert_eq!(run(&[(1, 14), (2, 14)], (1, 0), false), 0);
        assert_eq!(run(&[(1, 14)], (1, 0), true), 1);
        assert_eq!(run(&[(1, 14), (1, 15), (1, 20), (1, 21)], (0, 2), false), 4);
    }
}
