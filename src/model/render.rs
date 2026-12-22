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
    if let Shape::Blade { a, b, curve, edge, .. } = &s.shape {
        // A blade has two flats: a bright one along its edge, a dark one along its back.
        let axis = unit(sub(*b, *a));
        let t = dot(sub(p, *a), axis) / len(sub(*b, *a));
        let bow = -curve * if t < 0.62 { t / 0.62 } else { (1.0 - t) / 0.38 };
        return if dot(sub(p, *a), *edge) - bow > 0.2 { 0.95 } else { 0.4 };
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

/// The model in a pose, seen at `yaw`, and the solid each pixel met. `trail`: the blades of these joints smear from where they
/// stood in an earlier pose.
pub fn draw(m: &Model, w: usize, h: usize, pose: &Pose, yaw: f64, steps: &[usize], trail: Option<(&Pose, &[usize])>) -> (Vec<Cell>, Vec<Option<usize>>) {
    let cam = Camera::new(m, yaw);
    let pl = pose.places(&m.joints);
    let light = add(add(mul(cam.right, m.light[0]), mul(cam.up, m.light[1])), mul(cam.eye, m.light[2]));
    // Each solid's ball on the picture, its light and its ray direction in the rest pose.
    let seen: Vec<(f64, f64, f64, f64, V3, V3)> = m
        .solids
        .iter()
        .map(|s| {
            let (c, r) = s.shape.bound();
            let p = &pl[s.joint];
            let (x, y, near) = cam.see(p.put(c));
            let big = p.size[0].max(p.size[1]).max(p.size[2]);
            (x, y, near, (r * big + 0.1) * m.scale, p.q.inv().apply(light), p.toward(cam.eye))
        })
        .collect();
    let mut hits: Vec<Option<Hit>> = vec![None; w * h];
    for y in 0..h {
        for x in 0..w {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let mut best: Option<(usize, f64, V3)> = None;
            for (k, s) in m.solids.iter().enumerate() {
                let (cx, cy, near, r, _, ray) = seen[k];
                if (px - cx).hypot(py - cy) > r || best.map_or(false, |b| near + r < b.1) {
                    continue;
                }
                // March from the ball's near side to its far one, in the solid's rest pose.
                let p = &pl[s.joint];
                let small = p.size[0].min(p.size[1]).min(p.size[2]);
                if small < 0.02 {
                    continue; // shrunk away
                }
                let o = p.back(cam.point(px, py, near + r));
                let mut t = 0.0;
                while t * m.scale < 2.0 * r {
                    let q = sub(o, mul(ray, t));
                    let d = s.dist(q);
                    if d < 0.03 {
                        if best.map_or(true, |b| near + r - t * m.scale > b.1) {
                            best = Some((k, near + r - t * m.scale, q));
                        }
                        break;
                    }
                    t += (d * 0.85 * small).max(0.03);
                }
            }
            hits[y * w + x] = best.map(|(k, near, q)| Hit { solid: k, near, v: facing(&m.solids[k], q, seen[k].4) });
        }
    }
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
    for f in pose.face.iter().filter_map(|k| m.faces.get(*k)) {
        face(m, f, &cam, &pl, w, h, &hits, &mut out);
    }
    if let Some((from, joints)) = trail {
        smear(m, &cam, from, pose, joints, steps, w, h, &hits, &mut out);
    }
    (out, hits.iter().map(|h| h.map(|h| h.solid)).collect())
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
            let mut near = Vec::with_capacity(4);
            for (ok, j) in [(x + 1 < w, i + 1), (x > 0, i.wrapping_sub(1)), (y + 1 < h, i + w), (y > 0, i.wrapping_sub(w))] {
                if let (true, Some(Some((n, u)))) = (ok, was.get(j)) {
                    if *n == m {
                        near.push(*u);
                    }
                }
            }
            if near.len() > 1 && !near.contains(&t) {
                near.sort();
                out[i] = Some((m, near[near.len() / 2]));
            }
        }
    }
}

/// The crescent a blade leaves between two poses: whole at the blade, a thread at its tail; bright
/// where it is new. Only over what lies behind it.
fn smear(m: &Model, cam: &Camera, from: &Pose, to: &Pose, joints: &[usize], steps: &[usize], w: usize, h: usize, hits: &[Option<Hit>], out: &mut [Cell]) {
    const N: usize = 200;
    let path: Vec<Vec<Place>> = (0..N).map(|k| from.blend(to, k as f64 / N as f64, &m.joints).places(&m.joints)).collect();
    for s in m.solids.iter().filter(|s| joints.contains(&s.joint)) {
        let Shape::Blade { a, b, .. } = &s.shape else { continue };
        for (k, pl) in path.iter().enumerate() {
            let age = 1.0 - k as f64 / N as f64;
            let p = &pl[s.joint];
            let top = steps[s.smear].saturating_sub(1);
            let t = ((1.0 - age).sqrt() * (top + 1) as f64) as usize;
            let len = (40.0 * m.scale.max(1.0)).ceil() as usize;
            for i in 0..=len {
                let r = i as f64 / len as f64;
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
    fn tones_climb_with_the_light_and_stay_in_the_ramp() {
        for n in 1..9 {
            let t: Vec<usize> = (-10..=12).map(|v| tone(v as f64 / 10.0, n)).collect();
            assert!(t.windows(2).all(|w| w[0] <= w[1]) && t[22] == n - 1, "{} steps: {:?}", n, t);
        }
    }
}
