// The solids a model is made of, as distance functions: each gives, for a point, about how far it
// is from the surface (negative inside). Every solid stands in the model's rest pose.

use super::vec::*;

#[derive(Clone, Debug)]
pub enum Shape {
    /// An ellipsoid.
    Ball { at: V3, r: V3 },
    /// Round limbs through points, each with its radius; `flat` squashes them along an axis.
    Limb { pts: Vec<V3>, r: Vec<f64>, flat: Option<(V3, f64)> },
    /// A box, its edges rounded by `round`.
    Box { at: V3, half: V3, round: f64 },
    /// A standing drum: a belt, a hat's brim. `deep` scales it front to back.
    Drum { at: V3, r: f64, half: f64, deep: f64 },
    /// Cloth hanging round a vertical axis from `y1` (radius `r1`) down to `y0` (`r0`), pleated,
    /// open at the front by `open` pixels each side of the middle at the hem.
    Cloth { x: f64, z: f64, y0: f64, y1: f64, r0: f64, r1: f64, deep: f64, open: f64, folds: f64 },
    /// A blade from its guard to its point, `edge` the way its lit edge looks.
    Blade { a: V3, b: V3, width: f64, curve: f64, edge: V3 },
}

/// A solid: its joint, its material (an index into the model's), its shape and what is cut out.
#[derive(Clone, Debug)]
pub struct Solid {
    /// Its line in the file, up to its place: what a report calls it.
    pub name: String,
    pub joint: usize,
    pub mat: usize,
    pub shape: Shape,
    pub cuts: Vec<Shape>,
    /// Fold waves in the shading, how many round (cloth) or along it (others).
    pub folds: f64,
    /// Locks of hair in the shading: how many round a ball's crown or a limb's length.
    pub strands: f64,
    /// A blade's smear takes this material.
    pub smear: usize,
}

fn limb(p: V3, a: V3, b: V3, r0: f64, r1: f64, flat: Option<(V3, f64)>) -> f64 {
    let ab = sub(b, a);
    let q = sub(p, a);
    let h = (dot(q, ab) / dot(ab, ab).max(1e-9)).clamp(0.0, 1.0);
    let mut d = sub(q, mul(ab, h));
    if let Some((n, k)) = flat {
        d = add(d, mul(n, dot(d, n) * (k - 1.0)));
    }
    (len(d) - (r0 + (r1 - r0) * h)) / flat.map_or(1.0, |f| f.1.max(1.0))
}

/// A blade's middle, bowed `curve` pixels away from its lit edge at two thirds.
fn blade_mid(a: V3, b: V3, curve: f64, edge: V3) -> V3 {
    add(lerp(a, b, 0.62), mul(edge, -curve))
}

impl Shape {
    pub fn dist(&self, p: V3) -> f64 {
        match self {
            Shape::Ball { at, r } => {
                let q = [(p[0] - at[0]) / r[0], (p[1] - at[1]) / r[1], (p[2] - at[2]) / r[2]];
                (len(q) - 1.0) * r[0].min(r[1]).min(r[2])
            }
            Shape::Limb { pts, r, flat } => {
                pts.windows(2).zip(r.windows(2)).map(|(s, r)| limb(p, s[0], s[1], r[0], r[1], *flat)).fold(f64::MAX, f64::min)
            }
            Shape::Box { at, half, round } => {
                let q = [0, 1, 2].map(|i| (p[i] - at[i]).abs() - (half[i] - round));
                len(q.map(|v| v.max(0.0))) + q[0].max(q[1]).max(q[2]).min(0.0) - round
            }
            Shape::Drum { at, r, half, deep } => {
                let d = (p[0] - at[0]).hypot((p[2] - at[2]) / deep) - r;
                (d * deep.min(1.0)).max((p[1] - at[1]).abs() - half)
            }
            Shape::Cloth { x, z, y0, y1, r0, r1, deep, open, folds } => {
                let (px, pz) = (p[0] - x, p[2] - z);
                let h = ((p[1] - y0) / (y1 - y0)).clamp(0.0, 1.0);
                let a = px.atan2(pz);
                let r = (r0 + (r1 - r0) * h) * (1.0 + 0.05 * (folds * a).cos() * (1.0 - h));
                let hem = y0 + if *folds > 0.0 { 0.8 * ((folds - 2.0) * a + 1.0).cos() } else { 0.0 };
                let mut d = ((px.hypot(pz / deep) - r) * 0.7).max(hem - p[1]).max(p[1] - y1);
                if *open > 0.0 && pz > 0.0 {
                    d = d.max(open * (1.15 - h) - px.abs());
                }
                d
            }
            Shape::Blade { a, b, width, curve, edge } => {
                let m = blade_mid(*a, *b, *curve, *edge);
                let flat = Some((unit(cross(sub(*b, *a), *edge)), 1.5));
                let w = width / 2.0;
                limb(p, *a, m, w, w * 0.9, flat).min(limb(p, m, *b, w * 0.9, w * 0.4, flat))
            }
        }
    }

    /// A ball round the shape: its centre and radius.
    pub fn bound(&self) -> (V3, f64) {
        let round = |pts: &[V3], r: f64| {
            let mut c = [0.0; 3];
            for p in pts {
                c = add(c, mul(*p, 1.0 / pts.len() as f64));
            }
            (c, pts.iter().map(|p| len(sub(*p, c))).fold(0.0, f64::max) + r)
        };
        match self {
            Shape::Ball { at, r } => (*at, r[0].max(r[1]).max(r[2])),
            Shape::Limb { pts, r, .. } => round(pts, r.iter().copied().fold(0.0, f64::max)),
            Shape::Box { at, half, .. } => (*at, len(*half)),
            Shape::Drum { at, r, half, deep } => (*at, (r * deep.max(1.0)).hypot(*half)),
            Shape::Cloth { x, z, y0, y1, r0, r1, deep, .. } => ([*x, (y0 + y1) / 2.0, *z], (r0.max(*r1) * 1.05 * deep.max(1.0)).hypot((y1 - y0) / 2.0 + 0.8)),
            Shape::Blade { a, b, width, curve, edge } => round(&[*a, blade_mid(*a, *b, *curve, *edge), *b], width / 2.0),
        }
    }

    /// For a shape made of segments (a limb, a blade), each segment's ends and the most any of it
    /// lies from the segment: a tighter bound than the ball's for a long thin part.
    pub fn spine(&self) -> Option<Vec<(V3, V3, f64)>> {
        match self {
            Shape::Limb { pts, r, .. } if pts.len() >= 2 => Some(pts.windows(2).zip(r.windows(2)).map(|(p, r)| (p[0], p[1], r[0].max(r[1]))).collect()),
            Shape::Blade { a, b, width, curve, edge } => {
                let m = blade_mid(*a, *b, *curve, *edge);
                Some(vec![(*a, m, width / 2.0), (m, *b, width / 2.0 * 0.9)])
            }
            _ => None,
        }
    }

    /// The shape seen in a mirror across the body's middle.
    pub fn mirrored(&self) -> Shape {
        let m = |p: &V3| [-p[0], p[1], p[2]];
        let mut s = self.clone();
        match &mut s {
            Shape::Ball { at, .. } | Shape::Box { at, .. } | Shape::Drum { at, .. } => *at = m(at),
            Shape::Limb { pts, flat, .. } => {
                pts.iter_mut().for_each(|p| *p = m(p));
                if let Some((n, _)) = flat {
                    *n = m(n);
                }
            }
            Shape::Cloth { x, .. } => *x = -*x,
            Shape::Blade { a, b, edge, .. } => {
                (*a, *b, *edge) = (m(a), m(b), m(edge));
            }
        }
        s
    }
}

impl Solid {
    pub fn dist(&self, p: V3) -> f64 {
        self.cuts.iter().fold(self.shape.dist(p), |d, c| d.max(-c.dist(p)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_lies_inside_its_bound() {
        let shapes = [
            Shape::Ball { at: [1.0, 2.0, 3.0], r: [2.0, 4.0, 3.0] },
            Shape::Limb { pts: vec![[0.0; 3], [3.0, 5.0, 1.0], [6.0, 5.0, 4.0]], r: vec![2.0, 1.0, 0.5], flat: None },
            Shape::Box { at: [0.0; 3], half: [2.0, 3.0, 1.0], round: 0.5 },
            Shape::Drum { at: [0.0; 3], r: 4.0, half: 1.0, deep: 0.8 },
            Shape::Cloth { x: 0.0, z: 0.0, y0: 0.0, y1: 9.0, r0: 6.0, r1: 3.0, deep: 0.8, open: 2.0, folds: 7.0 },
            Shape::Blade { a: [0.0; 3], b: [0.0, 12.0, 0.0], width: 3.0, curve: 1.5, edge: [1.0, 0.0, 0.0] },
        ];
        for s in shapes {
            let (c, r) = s.bound();
            let mut inside = 0;
            for i in 0..40 * 40 * 40 {
                let p = [(i % 40) as f64 - 20.0, (i / 40 % 40) as f64 - 20.0, (i / 1600) as f64 - 20.0].map(|v| v * 0.6);
                if s.dist(p) < 0.0 {
                    inside += 1;
                    assert!(len(sub(p, c)) <= r + 1e-6, "{:?} at {:?}", s, p);
                    if let Some(segs) = s.spine() {
                        let off = segs.iter().map(|&(a, b, r)| {
                            let (d, q) = (sub(b, a), sub(p, a));
                            let t = (dot(q, d) / dot(d, d)).clamp(0.0, 1.0);
                            len(sub(q, mul(d, t))) - r
                        });
                        assert!(off.fold(f64::MAX, f64::min) <= 1e-6, "{:?} off its spine at {:?}", s, p);
                    }
                }
            }
            assert!(inside > 10, "{:?} is empty", s);
        }
    }
}
