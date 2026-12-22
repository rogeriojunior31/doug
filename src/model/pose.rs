// Joints and stances: a stance turns and moves joints, puts a hand or foot on a point (two-bone
// inverse kinematics) and aims what it holds; two stances blend joint by joint.

use super::vec::*;

/// A joint: where it stands at rest, and its parent (always an earlier joint).
#[derive(Clone, Debug)]
pub struct Joint {
    pub name: String,
    pub parent: Option<usize>,
    pub at: V3,
    /// What `aim` points: a held blade's direction at rest.
    pub axis: V3,
    /// Keeps its own direction whatever its parents do (a planted foot).
    pub steady: bool,
}

/// A hand or foot put on a point.
#[derive(Clone, Debug)]
pub struct Reach {
    pub to: V3,
    /// The point is carried by this joint, given as at rest.
    pub on: Option<usize>,
    /// The way the elbow or knee points; None keeps the way it bends at rest.
    pub bend: Option<V3>,
}

/// What a stance says, per joint.
#[derive(Clone, Debug, Default)]
pub struct Stance {
    pub name: String,
    pub turn: Vec<(usize, V3)>,
    pub shift: Vec<(usize, V3)>,
    pub reach: Vec<(usize, Reach)>,
    pub aim: Vec<(usize, V3)>,
}

/// A solved stance: each joint's own turn and move, and the points its planted joints keep.
#[derive(Clone, Debug)]
pub struct Pose {
    own: Vec<(Quat, V3)>,
    pins: Vec<(usize, V3)>,
}

/// Where a joint is: a point `p` of the rest pose goes to `at + q(p - rest)`.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub q: Quat,
    pub at: V3,
    pub rest: V3,
}

impl Place {
    pub fn put(&self, p: V3) -> V3 {
        add(self.at, self.q.apply(sub(p, self.rest)))
    }
    pub fn back(&self, p: V3) -> V3 {
        add(self.rest, self.q.inv().apply(sub(p, self.at)))
    }
}

/// Every joint's place, from its own turn and move and its parents'.
fn places(js: &[Joint], own: &[(Quat, V3)]) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::with_capacity(js.len());
    for (j, (q, mv)) in js.iter().zip(own) {
        let (pq, at) = match j.parent {
            Some(p) => (out[p].q, out[p].put(add(j.at, *mv))),
            None => (Quat::ID, add(j.at, *mv)),
        };
        out.push(Place { q: if j.steady { *q } else { pq.then(*q) }, at, rest: j.at });
    }
    out
}

/// Turns a joint so it stands at `q` in the model.
fn set(js: &[Joint], pl: &[Place], own: &mut [(Quat, V3)], j: usize, q: Quat) {
    own[j].0 = match js[j].parent {
        Some(p) if !js[j].steady => pl[p].q.inv().then(q),
        _ => q,
    };
}

/// Puts joint `end` on `to` by turning its parent and grandparent; out of reach, it stretches
/// straight toward the point.
fn reach(js: &[Joint], own: &mut [(Quat, V3)], end: usize, to: V3, bend: Option<V3>) {
    let (Some(mid), Some(top)) = (js[end].parent, js[end].parent.and_then(|m| js[m].parent)) else { return };
    let pl = places(js, own);
    let (s, e, h) = (pl[top].at, pl[mid].at, pl[end].at);
    let (a, b) = (len(sub(e, s)), len(sub(h, e)));
    let line = sub(to, s);
    let d = len(line).clamp((a - b).abs() + 1e-3, a + b - 1e-3);
    let u = unit(line);
    // The bend's direction, square to the line to the point.
    let hint = bend.unwrap_or_else(|| {
        let along = unit(sub(h, s));
        let off = sub(e, s);
        // The rest bend, carried with the limb as it swings to the new line.
        Quat::between(along, u).apply(sub(off, mul(along, dot(off, along))))
    });
    let mut n = sub(hint, mul(u, dot(hint, u)));
    if len(n) < 1e-6 {
        n = cross(u, if u[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] });
    }
    let c = ((a * a + d * d - b * b) / (2.0 * a * d)).clamp(-1.0, 1.0);
    let knee = add(s, add(mul(u, a * c), mul(unit(n), a * (1.0 - c * c).sqrt())));
    set(js, &pl, own, top, Quat::between(sub(e, s), sub(knee, s)).then(pl[top].q));
    let pl = places(js, own);
    let hand = add(s, mul(u, d));
    set(js, &pl, own, mid, Quat::between(sub(pl[end].at, pl[mid].at), sub(hand, pl[mid].at)).then(pl[mid].q));
}

impl Pose {
    pub fn of(js: &[Joint], st: &Stance) -> Pose {
        let mut own = vec![(Quat::ID, [0.0; 3]); js.len()];
        for (j, t) in &st.turn {
            own[*j].0 = Quat::turn(*t);
        }
        for (j, m) in &st.shift {
            own[*j].1 = *m;
        }
        let mut pins = Vec::new();
        // In joint order, so a hand carried by an arm finds that arm already placed.
        let mut order: Vec<&(usize, Reach)> = st.reach.iter().collect();
        order.sort_by_key(|r| r.0);
        for (j, r) in order {
            let to = r.on.map_or(r.to, |o| places(js, &own)[o].put(r.to));
            reach(js, &mut own, *j, to, r.bend);
            pins.push((*j, to));
        }
        let mut aims = st.aim.clone();
        aims.sort_by_key(|a| a.0);
        for (j, dir) in aims {
            let pl = places(js, &own);
            set(js, &pl, &mut own, j, Quat::between(pl[j].q.apply(js[j].axis), dir).then(pl[j].q));
        }
        Pose { own, pins }
    }

    /// Part way from `self` to `to`: joints turn, so a hand swings on an arc; a hand or foot on the
    /// same point in both stays on it.
    pub fn blend(&self, to: &Pose, e: f64, js: &[Joint]) -> Pose {
        if e >= 1.0 {
            return to.clone();
        }
        let mut own: Vec<(Quat, V3)> = self.own.iter().zip(&to.own).map(|(a, b)| (a.0.slerp(b.0, e), lerp(a.1, b.1, e))).collect();
        let mut pins = Vec::new();
        for (j, a) in &self.pins {
            if let Some((_, b)) = to.pins.iter().find(|(k, b)| k == j && len(sub(*a, *b)) < 1.0) {
                let at = lerp(*a, *b, e);
                reach(js, &mut own, *j, at, None);
                pins.push((*j, at));
            }
        }
        Pose { own, pins }
    }

    pub fn places(&self, js: &[Joint]) -> Vec<Place> {
        places(js, &self.own)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leg() -> Vec<Joint> {
        let j = |name: &str, parent, at| Joint { name: name.into(), parent, at, axis: [0.0, 1.0, 0.0], steady: false };
        vec![j("hips", None, [0.0, 20.0, 0.0]), j("thigh", Some(0), [3.0, 19.0, 0.0]), j("shin", Some(1), [3.0, 11.0, 1.0]), Joint { steady: true, ..j("foot", Some(2), [3.0, 3.0, 0.0]) }]
    }

    #[test]
    fn a_reach_lands_on_its_point_and_the_knee_bends_forward() {
        let js = leg();
        let st = Stance { reach: vec![(3, Reach { to: [5.0, 5.0, 4.0], on: None, bend: None })], ..Stance::default() };
        let pl = Pose::of(&js, &st).places(&js);
        assert!(len(sub(pl[3].at, [5.0, 5.0, 4.0])) < 1e-6, "{:?}", pl[3].at);
        assert!((len(sub(pl[2].at, pl[1].at)) - len(sub(js[2].at, js[1].at))).abs() < 1e-6, "the thigh keeps its length");
        assert!(pl[2].at[2] > 2.0, "knee {:?}", pl[2].at);
        assert_eq!(pl[3].q, Quat::ID, "a steady foot stays level");
    }

    #[test]
    fn a_planted_foot_stays_put_while_the_hips_move() {
        let js = leg();
        let foot = (3, Reach { to: [4.0, 4.0, 3.0], on: None, bend: None });
        let a = Pose::of(&js, &Stance { reach: vec![foot.clone()], ..Stance::default() });
        let b = Pose::of(&js, &Stance { reach: vec![foot], shift: vec![(0, [0.0, -3.0, 2.0])], ..Stance::default() });
        for k in 0..=10 {
            let pl = a.blend(&b, k as f64 / 10.0, &js).places(&js);
            assert!(len(sub(pl[3].at, [4.0, 4.0, 3.0])) < 1e-3, "{}: {:?}", k, pl[3].at);
        }
    }

    #[test]
    fn a_reach_too_far_stretches_toward_the_point() {
        let js = leg();
        let st = Stance { reach: vec![(3, Reach { to: [3.0, -40.0, 0.0], on: None, bend: None })], ..Stance::default() };
        let pl = Pose::of(&js, &st).places(&js);
        assert!(pl[3].at[1] > 0.0 && (pl[3].at[0] - 3.0).abs() < 0.1, "{:?}", pl[3].at);
    }
}
