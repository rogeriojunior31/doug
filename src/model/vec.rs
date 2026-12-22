// Vectors and rotations for posed models: x to the character's left, y up, z the way it faces.

pub type V3 = [f64; 3];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn times(a: V3, b: V3) -> V3 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
/// The unit vector along `a`; up when `a` has no length.
pub fn unit(a: V3) -> V3 {
    let l = len(a);
    if l < 1e-9 { [0.0, 1.0, 0.0] } else { mul(a, 1.0 / l) }
}
pub fn lerp(a: V3, b: V3, e: f64) -> V3 {
    add(a, mul(sub(b, a), e))
}

/// A rotation (a unit quaternion).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub w: f64,
    pub v: V3,
}

impl Quat {
    pub const ID: Quat = Quat { w: 1.0, v: [0.0; 3] };

    /// `deg` degrees about an axis (right-handed).
    pub fn about(axis: V3, deg: f64) -> Quat {
        let h = deg.to_radians() / 2.0;
        Quat { w: h.cos(), v: mul(unit(axis), h.sin()) }
    }

    /// Lean forward, twist to the left, tilt to the right, in degrees: tilt last.
    pub fn turn(t: V3) -> Quat {
        Quat::about([0.0, 0.0, 1.0], t[2]).then(Quat::about([1.0, 0.0, 0.0], t[0])).then(Quat::about([0.0, 1.0, 0.0], t[1]))
    }

    /// `self * q`: `q` turns first.
    pub fn then(self, q: Quat) -> Quat {
        Quat { w: self.w * q.w - dot(self.v, q.v), v: add(add(mul(q.v, self.w), mul(self.v, q.w)), cross(self.v, q.v)) }
    }

    pub fn inv(self) -> Quat {
        Quat { w: self.w, v: mul(self.v, -1.0) }
    }

    pub fn apply(self, p: V3) -> V3 {
        let t = mul(cross(self.v, p), 2.0);
        add(add(p, mul(t, self.w)), cross(self.v, t))
    }

    /// The shortest turn taking the direction of `a` to that of `b`.
    pub fn between(a: V3, b: V3) -> Quat {
        let (a, b) = (unit(a), unit(b));
        let d = dot(a, b);
        if d < -0.999999 {
            let side = if a[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
            return Quat::about(cross(a, side), 180.0);
        }
        Quat { w: 1.0 + d, v: cross(a, b) }.norm()
    }

    fn norm(self) -> Quat {
        let l = (self.w * self.w + dot(self.v, self.v)).sqrt();
        Quat { w: self.w / l, v: mul(self.v, 1.0 / l) }
    }

    /// Part way (0 to 1) from `self` to `q`, the short way round, at an even angle.
    pub fn slerp(self, q: Quat, e: f64) -> Quat {
        let mut d = self.w * q.w + dot(self.v, q.v);
        let q = if d < 0.0 { Quat { w: -q.w, v: mul(q.v, -1.0) } } else { q };
        d = d.abs();
        let (a, b) = if d > 0.9995 {
            (1.0 - e, e)
        } else {
            let t = d.acos();
            (((1.0 - e) * t).sin() / t.sin(), (e * t).sin() / t.sin())
        };
        Quat { w: self.w * a + q.w * b, v: add(mul(self.v, a), mul(q.v, b)) }.norm()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: V3, b: V3) -> bool {
        len(sub(a, b)) < 1e-9
    }

    #[test]
    fn a_lean_goes_forward_and_a_twist_goes_left() {
        assert!(close(Quat::turn([90.0, 0.0, 0.0]).apply([0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]));
        assert!(close(Quat::turn([0.0, 90.0, 0.0]).apply([0.0, 0.0, 1.0]), [1.0, 0.0, 0.0]));
    }

    #[test]
    fn between_takes_one_direction_to_another_even_when_opposite() {
        for (a, b) in [([1.0, 2.0, 3.0], [-3.0, 0.5, 1.0]), ([0.0, 1.0, 0.0], [0.0, -1.0, 0.0])] {
            assert!(close(Quat::between(a, b).apply(unit(a)), unit(b)));
        }
    }

    #[test]
    fn slerp_ends_on_its_ends_and_halves_the_angle() {
        let (a, b) = (Quat::ID, Quat::about([0.0, 1.0, 0.0], 80.0));
        let p = [0.0, 0.0, 1.0];
        assert!(close(a.slerp(b, 1.0).apply(p), b.apply(p)));
        assert!(close(a.slerp(b, 0.5).apply(p), Quat::about([0.0, 1.0, 0.0], 40.0).apply(p)));
    }
}
