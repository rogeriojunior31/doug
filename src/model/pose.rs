// Joints and stances: a stance turns and moves joints, puts a hand or foot on a point (two-bone
// inverse kinematics) and aims what it holds; two stances blend joint by joint.

use super::vec::*;

/// A joint's own turn, move and size.
type Own = (Quat, V3, V3);

/// A joint: where it stands at rest, and its parent (always an earlier joint).
#[derive(Clone, Debug)]
pub struct Joint {
    pub name: String,
    pub parent: Option<usize>,
    pub at: V3,
    /// What `aim` points: a held blade's direction at rest.
    pub axis: V3,
    /// Hangs loose: how strongly it lags behind the body's moves in a clip (0: not at all).
    pub loose: f64,
    /// Its spring when loose (`spring=F,Z`): swings a second, and the damping ratio (0 rings on,
    /// 1 settles without swinging past). A cape 2.4,.35; a held blade stiffer, 4 to 6.
    pub spring: (f64, f64),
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
    /// Written from this joint (`reach hand.R chest+12,4,6`): `to` is its rest place and the
    /// offset, and a `build` that moves the joint moves the point with it.
    pub from: Option<usize>,
}

/// What a stance says, per joint.
#[derive(Clone, Debug, Default)]
pub struct Stance {
    pub name: String,
    pub turn: Vec<(usize, V3)>,
    pub shift: Vec<(usize, V3)>,
    pub reach: Vec<(usize, Reach)>,
    pub aim: Vec<(usize, V3)>,
    /// How many times its size at rest, along the rest pose's axes.
    pub size: Vec<(usize, V3)>,
    /// The faces worn, by index into the model's.
    pub face: Vec<usize>,
    /// Parts off the body (`fly JOINT X,Y,Z turn=...`): the joint, and all it carries, with its
    /// rest place put on the point and turned so, whatever its parent does; the joint a point is
    /// written from, for a `build`.
    pub fly: Vec<Fly>,
}

/// A part off the body: where its joint's rest place goes, how it is turned, and the joint the
/// point is written from (`FROM+X,Y,Z`), if any.
#[derive(Clone, Debug)]
pub struct Fly {
    pub joint: usize,
    pub to: V3,
    pub turn: V3,
    pub from: Option<usize>,
    /// Carried by this joint as the stance puts it: the point and the turn are in its frame.
    pub on: Option<usize>,
}

/// A solved stance: each joint's own turn and move, and the points its planted joints keep.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    own: Vec<Own>,
    pins: Vec<(usize, V3)>,
    pub face: Vec<usize>,
    /// Joints off the body, each with where it is and how it is turned in the model.
    free: Vec<(usize, V3, Quat)>,
}

/// Where a joint is: a point `p` of the rest pose goes to `at + q(size * (p - rest))`.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub q: Quat,
    pub at: V3,
    pub rest: V3,
    pub size: V3,
}

impl Place {
    pub fn put(&self, p: V3) -> V3 {
        add(self.at, self.q.apply(times(sub(p, self.rest), self.size)))
    }
    pub fn back(&self, p: V3) -> V3 {
        add(self.rest, self.toward(sub(p, self.at)))
    }
    /// A direction, turned and sized back into the rest pose.
    pub fn toward(&self, d: V3) -> V3 {
        times(self.q.inv().apply(d), self.size.map(|k| 1.0 / k.max(1e-6)))
    }
}

/// Every joint's place, from its own turn and move and its parents'.
fn places(js: &[Joint], own: &[Own]) -> Vec<Place> {
    places_free(js, own, &[])
}

/// `places`, with joints off the body (`free`) where they are, their children following them.
fn places_free(js: &[Joint], own: &[Own], free: &[(usize, V3, Quat)]) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::with_capacity(js.len());
    for (i, (j, (q, mv, k))) in js.iter().zip(own).enumerate() {
        if let Some((_, at, fq)) = free.iter().find(|f| f.0 == i) {
            let size = j.parent.map_or(*k, |p| times(out[p].size, *k));
            out.push(Place { q: *fq, at: *at, rest: j.at, size });
            continue;
        }
        let (pq, at, size) = match j.parent {
            Some(p) => (out[p].q, out[p].put(add(j.at, *mv)), times(out[p].size, *k)),
            None => (Quat::ID, add(j.at, *mv), *k),
        };
        out.push(Place { q: if j.steady { *q } else { pq.then(*q) }, at, rest: j.at, size });
    }
    out
}

/// Turns a joint so it stands at `q` in the model.
fn set(js: &[Joint], pl: &[Place], own: &mut [Own], j: usize, q: Quat) {
    own[j].0 = match js[j].parent {
        Some(p) if !js[j].steady => pl[p].q.inv().then(q),
        _ => q,
    };
}

/// Puts joint `end` on `to` by turning its parent and grandparent; out of reach, it stretches
/// straight toward the point.
fn reach(js: &[Joint], own: &mut [Own], end: usize, to: V3, bend: Option<V3>) {
    let (Some(mid), Some(top)) = (js[end].parent, js[end].parent.and_then(|m| js[m].parent)) else { return };
    let pl = places(js, own);
    let (s, e, h) = (pl[top].at, pl[mid].at, pl[end].at);
    let (a, b) = (len(sub(e, s)), len(sub(h, e)));
    let line = sub(to, s);
    // Of a part hidden with `size 0` no length is left: the bend is then of no matter, but no crash.
    let least = (a - b).abs() + 1e-3;
    let d = len(line).clamp(least, (a + b - 1e-3).max(least));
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
    /// Moves a joint (and what hangs on it) by `d` more, in its parent's frame.
    pub fn lift(&mut self, j: usize, d: V3) {
        if let Some(o) = self.own.get_mut(j) {
            o.1 = add(o.1, d);
        }
    }

    pub fn of(js: &[Joint], st: &Stance) -> Pose {
        let mut own = vec![(Quat::ID, [0.0; 3], [1.0; 3]); js.len()];
        for (j, t) in &st.turn {
            own[*j].0 = Quat::turn(*t);
        }
        for (j, m) in &st.shift {
            own[*j].1 = *m;
        }
        for (j, k) in &st.size {
            own[*j].2 = *k;
        }
        let mut pins = Vec::new();
        // A part off the body reaches for nothing: the reach of a hand on a flown arm is left out.
        let flown = |mut j: usize| loop {
            if st.fly.iter().any(|f| f.joint == j) {
                break true;
            }
            match js[j].parent {
                Some(p) => j = p,
                None => break false,
            }
        };
        // In joint order, so a hand carried by an arm finds that arm already placed.
        let mut order: Vec<&(usize, Reach)> = st.reach.iter().filter(|r| !flown(r.0)).collect();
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
        let mut fly: Vec<&Fly> = st.fly.iter().collect();
        fly.sort_by_key(|f| f.joint);
        let pl = places(js, &own);
        let free = fly
            .iter()
            .map(|f| match f.on {
                Some(o) => (f.joint, pl[o].put(f.to), pl[o].q.then(Quat::turn(f.turn))),
                None => (f.joint, f.to, Quat::turn(f.turn)),
            })
            .collect();
        Pose { own, pins, face: st.face.clone(), free }
    }

    /// Swings a joint so that what hung toward `from` hangs toward `to` (directions in the model).
    pub fn swing(&mut self, js: &[Joint], j: usize, from: V3, to: V3) {
        let pl = places(js, &self.own);
        set(js, &pl, &mut self.own, j, Quat::between(from, to).then(pl[j].q));
    }

    /// Part way from `self` to `to`: joints turn, so a hand swings on an arc; a hand or foot on the
    /// same point in both stays on it.
    pub fn blend(&self, to: &Pose, e: f64, js: &[Joint]) -> Pose {
        self.blend_down(to, e, js, 0.0)
    }

    /// Part way (`e`) from this pose to `to` on a cardinal spline through `before` (the key before
    /// this one) and `after` (the key after `to`): a joint keeps moving through a key instead of
    /// stopping on it. Turns are splined as quaternions, kept on one side and made whole again;
    /// moves and sizes as points. `lag` as in `blend_down`; planted points keep a straight blend.
    pub fn flow(&self, to: &Pose, before: &Pose, after: &Pose, e: f64, js: &[Joint], lag: f64, tension: f64, steps: bool) -> Pose {
        if e == 1.0 {
            return to.clone();
        }
        let mut p = self.blend_with(to, e, js, lag, steps);
        let lags = Pose::lags(js, e, lag);
        let sp = |a: V3, b: V3, c: V3, d: V3, t: f64| [0, 1, 2].map(|k| crate::sprite::anim::spline(a[k], b[k], c[k], d[k], t, tension));
        for j in 0..p.own.len() {
            let t = lags[j];
            let (q0, q1, q2, q3) = (before.own[j].0, self.own[j].0, to.own[j].0, after.own[j].0);
            // Each on the side of the one before it, so the spline does not go the long way round.
            let near = |q: Quat, r: Quat| if q.w * r.w + dot(q.v, r.v) < 0.0 { Quat { w: -q.w, v: mul(q.v, -1.0) } } else { q };
            let q0 = near(q0, q1);
            let q2 = near(q2, q1);
            let q3 = near(q3, q2);
            let w = crate::sprite::anim::spline(q0.w, q1.w, q2.w, q3.w, t, tension);
            let v = sp(q0.v, q1.v, q2.v, q3.v, t);
            let n = (w * w + dot(v, v)).sqrt();
            if n > 1e-9 {
                p.own[j].0 = Quat { w: w / n, v: mul(v, 1.0 / n) };
            }
            p.own[j].1 = sp(before.own[j].1, self.own[j].1, to.own[j].1, after.own[j].1, t);
            p.own[j].2 = sp(before.own[j].2, self.own[j].2, to.own[j].2, after.own[j].2, t);
        }
        // Planted points hold as the straight blend put them.
        let pins = p.pins.clone();
        for (j, at) in &pins {
            reach(js, &mut p.own, *j, *at, None);
        }
        p
    }

    /// How far along each joint is at `e` with `lag` (see `blend_down`).
    fn lags(js: &[Joint], e: f64, lag: f64) -> Vec<f64> {
        let mut depth = vec![0i32; js.len()];
        for (j, joint) in js.iter().enumerate() {
            depth[j] = joint.parent.map_or(0, |p| depth[p] + 1);
        }
        (0..js.len())
            .map(|j| {
                if lag <= 0.0 {
                    return e;
                }
                let d = 1.0 - (1.0 - lag).powi(depth[j]);
                // Past 1 (an overshoot) a joint further down goes further past.
                let s = ((e - d) / (1.0 - d)).max(0.0);
                // A joint that starts late eases in and out over its own part of the move, so it
                // lands as softly as the root instead of catching up at the end.
                if depth[j] > 0 && s < 1.0 {
                    s * s * (3.0 - 2.0 * s)
                } else {
                    s
                }
            })
            .collect()
    }

    /// `blend`, each joint `lag` of the way behind its parent down the chain (0: all together):
    /// a joint `d` links from the root starts when `1 - (1 - lag)^d` of the move is done, and makes
    /// up the rest by the end, so every one is on the key at `e` = 1. Planted points keep `e`.
    pub fn blend_down(&self, to: &Pose, e: f64, js: &[Joint], lag: f64) -> Pose {
        self.blend_with(to, e, js, lag, false)
    }

    /// `blend_down`; with `steps`, a planted foot (a `steady` joint put on the same height in
    /// both poses) that the two put more than a unit apart steps there, lifted in an arc, instead
    /// of sliding on the ground.
    pub fn blend_with(&self, to: &Pose, e: f64, js: &[Joint], lag: f64, steps: bool) -> Pose {
        if e == 1.0 {
            return to.clone();
        }
        let at = Pose::lags(js, e, lag);
        let mut own: Vec<Own> = self.own.iter().zip(&to.own).enumerate().map(|(j, (a, b))| {
            let e = at[j];
            (a.0.slerp(b.0, e), lerp(a.1, b.1, e), lerp(a.2, b.2, e))
        }).collect();
        let mut pins = Vec::new();
        for (j, a) in &self.pins {
            if let Some((_, b)) = to.pins.iter().find(|(k, b)| k == j && len(sub(*a, *b)) < 1.0) {
                let at = lerp(*a, *b, e);
                reach(js, &mut own, *j, at, None);
                pins.push((*j, at));
            } else if let Some((_, b)) = to.pins.iter().find(|(k, b)| steps && k == j && js[*j].steady && (a[1] - b[1]).abs() < 0.5 && len(sub(*a, *b)) <= STEP) {
                // A step: along the ground smoothly, up and down in an arc a third of its length.
                let d = len(sub(*a, *b));
                let s = e * e * (3.0 - 2.0 * e);
                let mut at = lerp(*a, *b, s);
                at[1] += (0.35 * d).min(3.0) * (std::f64::consts::PI * e).sin();
                reach(js, &mut own, *j, at, None);
                pins.push((*j, at));
            }
        }
        // A part off the body in either pose flies from where it is in one to where it is in
        // the other: off the shoulder it was on, or from one point in the air to the next.
        let mut free = Vec::new();
        if !self.free.is_empty() || !to.free.is_empty() {
            let (pa, pb) = (self.places(js), to.places(js));
            let mut joints: Vec<usize> = self.free.iter().chain(&to.free).map(|f| f.0).collect();
            joints.sort();
            joints.dedup();
            for j in joints {
                let (a, b) = (&pa[j], &pb[j]);
                free.push((j, lerp(a.at, b.at, e), a.q.slerp(b.q, e)));
            }
        }
        Pose { own, pins, face: if e < 0.5 { self.face.clone() } else { to.face.clone() }, free }
    }

    pub fn places(&self, js: &[Joint]) -> Vec<Place> {
        places_free(js, &self.own, &self.free)
    }
}

/// The longest step a planted foot takes between two poses (`steps`), in units; further, it is
/// left to the joints, as without.
const STEP: f64 = 24.0;

/// A loose joint's spring unless it says: 2.4 swings a second, damping ratio .35.
pub const SPRING: (f64, f64) = (2.4, 0.35);

/// Lets the loose joints of a clip's poses lag: each hangs on a damped spring whose end stays behind
/// when the body moves it, swings past and settles. True when there are any.
pub fn hang(js: &[Joint], posed: &mut [Option<Pose>], ms: &[f64], looped: bool) -> bool {
    const REACH: f64 = 9.0;
    let loose: Vec<usize> = (0..js.len()).filter(|&j| js[j].loose > 0.0).collect();
    for &j in &loose {
        // Where the joint is and where it hangs to, before it swings (its parents have swung).
        let line = |p: &Pose| {
            let at = p.places(js)[j];
            (at.at, at.q.apply(js[j].axis))
        };
        let lines: Vec<Option<(V3, V3)>> = posed.iter().map(|p| p.as_ref().map(line)).collect();
        let (mut x, mut v) = ([0.0; 3], [0.0; 3]);
        // A loop swings into itself: a round to settle in, then the one that is drawn.
        for round in (if looped { 0 } else { 2 })..3 {
            for i in 0..posed.len() {
                let before = if i > 0 { Some(i - 1) } else if looped { Some(posed.len() - 1) } else { None };
                let Some((at, dir)) = lines[i] else { continue };
                if let Some((a, d)) = before.and_then(|b| lines[b]) {
                    let moved = sub(add(at, mul(dir, REACH)), add(a, mul(d, REACH)));
                    x = sub(x, mul(moved, 0.55));
                }
                // The joint's spring: by default 2.4 swings a second, dying out in about two.
                let (w, n) = (js[j].spring.0 * std::f64::consts::TAU, 8);
                let damp = 2.0 * js[j].spring.1;
                let dt = ms[i] / 1000.0 / n as f64;
                for _ in 0..n {
                    v = add(v, mul(add(mul(x, -w * w), mul(v, -damp * w)), dt));
                    x = add(x, mul(v, dt));
                }
                if round == 2 {
                    let mut by = mul(x, js[j].loose);
                    let l = len(by);
                    if l > REACH * 0.9 {
                        by = mul(by, REACH * 0.9 / l);
                    }
                    if let Some(p) = posed[i].as_mut().filter(|_| l > 0.25) {
                        p.swing(js, j, dir, add(mul(dir, REACH), by));
                    }
                }
            }
        }
    }
    !loose.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leg() -> Vec<Joint> {
        let j = |name: &str, parent, at| Joint { name: name.into(), parent, at, axis: [0.0, 1.0, 0.0], loose: 0.0, spring: SPRING, steady: false };
        vec![j("hips", None, [0.0, 20.0, 0.0]), j("thigh", Some(0), [3.0, 19.0, 0.0]), j("shin", Some(1), [3.0, 11.0, 1.0]), Joint { steady: true, ..j("foot", Some(2), [3.0, 3.0, 0.0]) }]
    }

    #[test]
    fn a_part_off_the_body_flies_where_it_is_put_and_carries_what_hangs_on_it() {
        let js = leg();
        // The shin cut off, on the ground, turned flat; the hips moved: the shin does not follow.
        let fly = Fly { joint: 2, to: [20.0, 1.0, 0.0], turn: [0.0, 0.0, 90.0], from: None, on: None };
        let foot = (3, Reach { to: [3.0, 3.0, 0.0], on: None, bend: None, from: None });
        let st = Stance { fly: vec![fly], reach: vec![foot], shift: vec![(0, [0.0, -5.0, 0.0])], ..Stance::default() };
        let off = Pose::of(&js, &st);
        let pl = off.places(&js);
        assert!(len(sub(pl[2].at, [20.0, 1.0, 0.0])) < 1e-6, "{:?}", pl[2].at);
        let shin = len(sub(js[3].at, js[2].at));
        assert!((len(sub(pl[3].at, pl[2].at)) - shin).abs() < 1e-6, "the foot keeps to the shin");
        assert!((pl[3].at[1] - 1.0).abs() < 1e-6, "turned flat, the foot lies on the shin's height: {:?}", pl[3].at);
        assert!(off.pins.is_empty(), "a flown foot reaches for nothing");
        // Half way from on the body to off it: half way from the knee to the point.
        let on = Pose::of(&js, &Stance::default());
        let mid = on.blend(&off, 0.5, &js).places(&js)[2].at;
        assert!(len(sub(mid, lerp(js[2].at, [20.0, 1.0, 0.0], 0.5))) < 1e-6, "{:?}", mid);
        // Carried by a joint: the point in its frame, where the stance puts it.
        let fly = Fly { joint: 3, to: [3.0, 3.0, 0.0], turn: [0.0; 3], from: None, on: Some(0) };
        let st = Stance { fly: vec![fly], shift: vec![(0, [4.0, 0.0, 0.0])], ..Stance::default() };
        assert!(len(sub(Pose::of(&js, &st).places(&js)[3].at, [7.0, 3.0, 0.0])) < 1e-6);
    }

    #[test]
    fn a_reach_lands_on_its_point_and_the_knee_bends_forward() {
        let js = leg();
        let st = Stance { reach: vec![(3, Reach { to: [5.0, 5.0, 4.0], on: None, bend: None, from: None })], ..Stance::default() };
        let pl = Pose::of(&js, &st).places(&js);
        assert!(len(sub(pl[3].at, [5.0, 5.0, 4.0])) < 1e-6, "{:?}", pl[3].at);
        assert!((len(sub(pl[2].at, pl[1].at)) - len(sub(js[2].at, js[1].at))).abs() < 1e-6, "the thigh keeps its length");
        assert!(pl[2].at[2] > 2.0, "knee {:?}", pl[2].at);
        assert_eq!(pl[3].q, Quat::ID, "a steady foot stays level");
    }

    #[test]
    fn a_foot_set_down_elsewhere_steps_there_instead_of_sliding() {
        let js = leg();
        let put = |x: f64| Pose::of(&js, &Stance { reach: vec![(3, Reach { to: [x, 4.0, 3.0], on: None, bend: None, from: None })], ..Stance::default() });
        let (a, b) = (put(2.0), put(8.0));
        let foot = |p: &Pose| p.places(&js)[3].at;
        // Without steps the pin lets go: the foot follows the joints. With, it lifts mid-way.
        let mid = a.blend_with(&b, 0.5, &js, 0.0, true);
        assert!((foot(&mid)[0] - 5.0).abs() < 1e-6 && (foot(&mid)[1] - 6.1).abs() < 1e-6, "{:?}", foot(&mid));
        // Down on the ground at both ends, and a near move still slides as it did.
        assert!((foot(&a.blend_with(&b, 0.0, &js, 0.0, true))[1] - 4.0).abs() < 1e-6);
        let near = put(2.5);
        assert_eq!(a.blend_with(&near, 0.5, &js, 0.0, true), a.blend_with(&near, 0.5, &js, 0.0, false));
    }

    #[test]
    fn a_planted_foot_stays_put_while_the_hips_move() {
        let js = leg();
        let foot = (3, Reach { to: [4.0, 4.0, 3.0], on: None, bend: None, from: None });
        let a = Pose::of(&js, &Stance { reach: vec![foot.clone()], ..Stance::default() });
        let b = Pose::of(&js, &Stance { reach: vec![foot], shift: vec![(0, [0.0, -3.0, 2.0])], ..Stance::default() });
        for k in 0..=10 {
            let pl = a.blend(&b, k as f64 / 10.0, &js).places(&js);
            assert!(len(sub(pl[3].at, [4.0, 4.0, 3.0])) < 1e-3, "{}: {:?}", k, pl[3].at);
        }
    }

    #[test]
    fn overlapping_joints_follow_their_parents_and_meet_on_the_key() {
        let js = leg();
        let a = Pose::of(&js, &Stance::default());
        let b = Pose::of(&js, &Stance { turn: vec![(0, [0.0, 0.0, 30.0]), (1, [0.0, 0.0, 30.0]), (2, [0.0, 0.0, 30.0])], ..Stance::default() });
        let own = |p: &Pose, j: usize| p.own[j].0;
        // No overlap is the plain blend.
        let (p, q) = (a.blend(&b, 0.4, &js), a.blend_down(&b, 0.4, &js, 0.0));
        assert!((0..3).all(|j| own(&p, j) == own(&q, j)));
        // Part way, the hips have gone further than the thigh, the thigh further than the shin.
        let q = a.blend_down(&b, 0.4, &js, 0.25);
        let gone = |j: usize| { let (x, y) = (own(&q, j), own(&a, j)); (x.w * y.w + dot(x.v, y.v)).abs() };
        assert!(gone(0) < gone(1) && gone(1) < gone(2), "{} {} {}", gone(0), gone(1), gone(2));
        assert_eq!(own(&q, 0), own(&p, 0), "the root leads on the plain blend");
        // On the key, every joint is there.
        let k = a.blend_down(&b, 1.0, &js, 0.25);
        assert!((0..3).all(|j| own(&k, j) == own(&b, j)));
    }

    #[test]
    fn a_flow_through_keys_keeps_going_where_a_blend_stops() {
        let js = leg();
        let turn = |deg: f64| Pose::of(&js, &Stance { turn: vec![(0, [0.0, 0.0, deg])], ..Stance::default() });
        let (p0, p1, p2, p3) = (turn(0.0), turn(20.0), turn(40.0), turn(60.0));
        let ang = |p: &Pose| 2.0 * p.own[0].0.w.clamp(-1.0, 1.0).acos().to_degrees();
        // On the keys it is the keys.
        assert!((ang(&p1.flow(&p2, &p0, &p3, 0.0, &js, 0.0, 0.0, false)) - 20.0).abs() < 1e-6);
        assert!((ang(&p1.flow(&p2, &p0, &p3, 1.0, &js, 0.0, 0.0, false)) - 40.0).abs() < 1e-6);
        // On an even run it moves evenly: just past the key it has gone about a tenth of the way.
        let a = ang(&p1.flow(&p2, &p0, &p3, 0.1, &js, 0.0, 0.0, false));
        assert!((a - 22.0).abs() < 0.5, "{}", a);
    }

    #[test]
    fn a_size_carries_to_what_the_joint_holds_and_undoes_itself() {
        let js = leg();
        let pl = Pose::of(&js, &Stance { size: vec![(1, [2.0, 0.5, 1.0])], ..Stance::default() }).places(&js);
        // The shin stands half as far below the thigh, and is itself half as tall.
        assert!((pl[2].at[1] - 15.0).abs() < 1e-9 && pl[2].size == [2.0, 0.5, 1.0]);
        let p = [4.0, 7.0, 2.0];
        assert!(len(sub(pl[2].back(pl[2].put(p)), p)) < 1e-9);
    }

    #[test]
    fn a_reach_too_far_stretches_toward_the_point() {
        let js = leg();
        let st = Stance { reach: vec![(3, Reach { to: [3.0, -40.0, 0.0], on: None, bend: None, from: None })], ..Stance::default() };
        let pl = Pose::of(&js, &st).places(&js);
        assert!(pl[3].at[1] > 0.0 && (pl[3].at[0] - 3.0).abs() < 0.1, "{:?}", pl[3].at);
    }

    /// A body that steps to its left at frame 2 with a tail hanging from it: the tail's lean, a frame.
    fn swung(loose: f64, looped: bool, moves: bool) -> Vec<f64> {
        swung_on(loose, SPRING, looped, moves)
    }

    fn swung_on(loose: f64, spring: (f64, f64), looped: bool, moves: bool) -> Vec<f64> {
        let mut js = leg();
        js.truncate(2);
        (js[1].axis, js[1].loose, js[1].spring) = ([0.0, -1.0, 0.0], loose, spring);
        let at = |x: f64| Pose::of(&js, &Stance { shift: vec![(0, [x, 0.0, 0.0])], ..Stance::default() });
        let mut posed: Vec<Option<Pose>> = (0..12).map(|i| Some(at(if moves && i >= 2 { 6.0 } else { 0.0 }))).collect();
        hang(&js, &mut posed, &[60.0; 12], looped);
        posed.iter().map(|p| p.as_ref().expect("posed").places(&js)[1].q.apply([0.0, -1.0, 0.0])[0]).collect()
    }

    #[test]
    fn a_loose_joint_stays_behind_swings_past_and_settles() {
        let x = swung(1.0, false, true);
        assert!(x[1].abs() < 1e-9 && x[2] < -0.1, "{:?}", x);
        assert!(x.iter().any(|v| *v > 0.02), "{:?}", x);
        assert!(x[11].abs() < 0.1, "{:?}", x);
        assert!(swung(1.0, true, false).iter().all(|v| v.abs() < 1e-9));
        assert!(swung(0.0, false, true).iter().all(|v| v.abs() < 1e-9));
    }

    #[test]
    fn a_stiffer_spring_comes_back_sooner_and_a_damped_one_does_not_swing_past() {
        let soft = swung(1.0, false, true);
        let stiff = swung_on(1.0, (6.0, 0.35), false, true);
        // The stiff one is home two frames after the move; the soft one still swings.
        assert!(stiff[2] != 0.0 && stiff[4..].iter().all(|v| v.abs() < 1e-9), "{:?}", stiff);
        assert!(soft[5].abs() > 0.05, "{:?}", soft);
        let damped = swung_on(1.0, (3.0, 1.2), false, true);
        assert!(damped.iter().all(|v| *v <= 1e-9), "{:?}", damped);
    }
}
