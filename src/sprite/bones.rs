// Bones: a rig over the drawing's cells, posed per frame by forward kinematics (`pose`, an angle
// relative to the parent) and two-bone inverse kinematics (`reach`, a bone's tip to a point).
//
// A bone owns cells of the drawing (a selection, as `group` lines write it) and turns about its
// pivot; a child bone moves with its parent, so a weapon that is a child of the hand stays in the
// hand. Every frame is solved from the drawing as drawn (never from the previous frame), so
// nothing drifts. Solving gives each bone a world angle (its own angle plus its ancestors') and
// where its pivot lands; `apply` cuts the moved bones' cells out of the grid, fills the holes,
// and draws each bone turned (with `rotate`) and moved, parents first, so children are drawn over
// their parents; a `behind` bone only lands on empty cells.

use super::anim::{Fill, Sel};
use super::rotate::Method;

/// A bone as its `bone` line defines it.
#[derive(Clone, Debug, PartialEq)]
pub struct Bone {
    pub name: String,
    pub sel: Sel,
    /// Where it turns, in pixel corners (the drawing's coordinates).
    pub pivot: (f64, f64),
    /// Index of the parent bone (always defined above it).
    pub parent: Option<usize>,
    /// Its end as drawn: what `reach` puts on the target. Default: the owned cell centre farthest
    /// from the pivot in the main drawing.
    pub tip: (f64, f64),
    /// What the cells it leaves become.
    pub fill: Fill,
    /// Drawn only onto empty cells (behind the body and the bones drawn before it).
    pub behind: bool,
    /// Keeps its own angle on screen: its pivot goes where the parent takes it, but the parent's
    /// turn is not added to its angle (a foot flat on the ground, a shield held level).
    pub steady: bool,
    /// Its lowest row stays where it is drawn and its top goes with the parent: the rows between
    /// lean and close up (or stretch) to join them (a long skirt under a body that lunges).
    pub planted: bool,
    /// A held item that must show: the least share of its cells visible in a frame that poses
    /// bones (`doug check`).
    pub visible: Option<f64>,
    pub method: Method,
    /// An angle sheet of this many angles (0: none): the bone is drawn from it, snapped to the
    /// nearest angle, never turned live (`sheet`).
    pub angles: usize,
    /// Its sheet's entries keep their lit side toward the light (`light=key`), see `sheet::relight`.
    pub light: bool,
    /// The joint's range: the least and most angle relative to its parent IK may give it
    /// (`limit=A0,A1`, degrees; an elbow or a knee that bends one way only).
    pub limit: Option<(f64, f64)>,
    /// Its sheet is made from its cells in this view (`from=VIEW`): a limb drawn whole where the
    /// main drawing hides part of it (a thigh under a coat).
    pub view: Option<String>,
}

/// A bone's pose in one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Posed {
    /// Its angle relative to its parent, degrees clockwise.
    pub local: f64,
    /// Its angle on screen: its own and its ancestors'.
    pub world: f64,
    /// Where its pivot lands (drawing coordinates, before rounding).
    pub at: (f64, f64),
    /// Extra whole-pixel move given to it (and so to its children).
    pub by: (i32, i32),
}

/// What a frame asks of the rig, in the order written: poses first, then reaches (each reach
/// re-solves its chain with what is known so far).
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Pose { bone: usize, angle: f64, by: (i32, i32) },
    /// `onto`: the target is that bone's pivot as solved so far (a hand on a grip), not `to`.
    Reach { bone: usize, to: (f64, f64), onto: Option<usize>, bend: Option<i8> },
}

fn rot((x, y): (f64, f64), deg: f64) -> (f64, f64) {
    let t = deg.to_radians();
    (x * t.cos() - y * t.sin(), x * t.sin() + y * t.cos())
}

fn ang((x, y): (f64, f64)) -> f64 {
    y.atan2(x).to_degrees()
}

/// An angle brought into -180..180.
pub fn norm(a: f64) -> f64 {
    let a = (a + 180.0).rem_euclid(360.0) - 180.0;
    if a == -180.0 {
        180.0
    } else {
        a
    }
}

/// Forward kinematics: world angles and pivot positions from each bone's local angle and move.
pub fn forward(bones: &[Bone], local: &[f64], by: &[(i32, i32)]) -> Vec<Posed> {
    let mut out: Vec<Posed> = Vec::with_capacity(bones.len());
    for (i, b) in bones.iter().enumerate() {
        let (pw, pat) = match b.parent {
            Some(p) => {
                let pp = &out[p];
                let q = &bones[p];
                // The parent's transform applied to this bone's pivot.
                let r = rot((b.pivot.0 - q.pivot.0, b.pivot.1 - q.pivot.1), pp.world);
                (pp.world, (pp.at.0 + r.0, pp.at.1 + r.1))
            }
            None => (0.0, b.pivot),
        };
        let at = (pat.0 + by[i].0 as f64, pat.1 + by[i].1 as f64);
        let world = if b.steady { local[i] } else { pw + local[i] };
        out.push(Posed { local: local[i], world, at, by: by[i] });
    }
    out
}

/// Where a drawing point owned by bone `i` lands under the pose.
pub fn place(bones: &[Bone], posed: &[Posed], i: usize, p: (f64, f64)) -> (f64, f64) {
    let b = &bones[i];
    let r = rot((p.0 - b.pivot.0, p.1 - b.pivot.1), posed[i].world);
    (posed[i].at.0 + r.0, posed[i].at.1 + r.1)
}

/// Solves a frame's asks: poses set local angles and moves; each reach then turns the bone and
/// its parent (or, for a bone with no parent, the bone alone) so its tip reaches the target.
pub fn solve(bones: &[Bone], asks: &[Ask]) -> Vec<Posed> {
    let n = bones.len();
    let mut local = vec![0.0; n];
    let mut by = vec![(0, 0); n];
    for a in asks {
        if let Ask::Pose { bone, angle, by: m } = a {
            local[*bone] = *angle;
            by[*bone] = *m;
        }
    }
    for a in asks {
        if let Ask::Reach { bone, to, onto, bend } = a {
            let to = match onto {
                Some(o) => forward(bones, &local, &by)[*o].at,
                None => *to,
            };
            reach(bones, &mut local, &by, *bone, to, *bend);
        }
    }
    forward(bones, &local, &by)
}

/// Two-bone IK. The chain is the parent (upper, from its pivot to the bone's pivot, the joint) and
/// the bone (lower, from the joint to its tip). A target out of reach gets the chain straight,
/// pointing at it; `bend` picks which way the joint bends (`+` clockwise from upper to lower on
/// screen), by default the way it bends as drawn.
fn reach(bones: &[Bone], local: &mut [f64], by: &[(i32, i32)], i: usize, to: (f64, f64), bend: Option<i8>) {
    let b = &bones[i];
    let v0 = (b.tip.0 - b.pivot.0, b.tip.1 - b.pivot.1);
    let l2 = v0.0.hypot(v0.1);
    let posed = forward(bones, local, by);
    let p = match b.parent {
        Some(p) if l2 > 1e-9 => p,
        _ => {
            // One bone: aim its tip at the target.
            if l2 > 1e-9 {
                let s = posed[i].at;
                let pw = if b.steady { 0.0 } else { posed[i].world - local[i] };
                local[i] = norm(ang((to.0 - s.0, to.1 - s.1)) - ang(v0) - pw);
            }
            return;
        }
    };
    let q = &bones[p];
    let u0 = (b.pivot.0 - q.pivot.0, b.pivot.1 - q.pivot.1);
    let l1 = u0.0.hypot(u0.1);
    let solve_side = |local: &mut [f64], side: Option<i8>| two_bone(bones, local, &posed, i, p, to, side);
    if b.limit.is_none() && q.limit.is_none() {
        solve_side(local, bend);
        return;
    }
    // Joint limits: the side asked for (or as drawn) if it keeps both joints in range; without a
    // `bend`, the other side if that one does; else the first, clamped into range.
    let inside = |l: &[f64]| [(i, b), (p, q)].iter().all(|(k, bb)| bb.limit.map_or(true, |(lo, hi)| (lo - 1e-6..=hi + 1e-6).contains(&l[*k])));
    let mut first = local.to_vec();
    solve_side(&mut first, bend);
    let pick = if inside(&first) || bend.is_some() {
        first
    } else {
        let mut other = local.to_vec();
        let drawn = { let v0 = (b.tip.0 - b.pivot.0, b.tip.1 - b.pivot.1); if u0.0 * v0.1 - u0.1 * v0.0 < 0.0 { -1 } else { 1 } };
        solve_side(&mut other, Some(-drawn));
        if inside(&other) { other } else { first }
    };
    local.copy_from_slice(&pick);
    for (k, bb) in [(p, q), (i, b)] {
        if let Some((lo, hi)) = bb.limit {
            local[k] = local[k].clamp(lo, hi);
        }
    }
    let _ = l1;
}

/// The two-bone solution for `reach`, bending to `bend`'s side (None: as drawn).
fn two_bone(bones: &[Bone], local: &mut [f64], posed: &[Posed], i: usize, p: usize, to: (f64, f64), bend: Option<i8>) {
    let b = &bones[i];
    let v0 = (b.tip.0 - b.pivot.0, b.tip.1 - b.pivot.1);
    let l2 = v0.0.hypot(v0.1);
    let q = &bones[p];
    let u0 = (b.pivot.0 - q.pivot.0, b.pivot.1 - q.pivot.1);
    let l1 = u0.0.hypot(u0.1);
    let s = posed[p].at;
    // The angle the parent inherits from its own parent (none when it is steady).
    let gw = if q.steady { 0.0 } else { posed[p].world - local[p] };
    let d = (to.0 - s.0, to.1 - s.1);
    let dist = d.0.hypot(d.1);
    let base = if dist > 1e-9 { ang(d) } else { ang(u0) + posed[p].world - local[p] };
    let (wu, wv) = if l1 < 1e-9 {
        (gw, base)
    } else {
        let dd = dist.clamp((l1 - l2).abs() + 1e-6, l1 + l2);
        let cos = ((l1 * l1 + dd * dd - l2 * l2) / (2.0 * l1 * dd)).clamp(-1.0, 1.0);
        let alpha = cos.acos().to_degrees();
        let cross = u0.0 * v0.1 - u0.1 * v0.0;
        let side = match bend {
            Some(s) => s as f64,
            None => {
                if cross < 0.0 {
                    -1.0
                } else {
                    1.0
                }
            }
        };
        let wu = base - side * alpha;
        let joint = rot((l1, 0.0), wu);
        let end = rot((dd, 0.0), base);
        (wu, ang((end.0 - joint.0, end.1 - joint.1)))
    };
    let world_p = if l1 < 1e-9 { posed[p].world } else { wu - ang(u0) };
    local[p] = norm(world_p - gw);
    let world_b = wv - ang(v0);
    local[i] = if b.steady { norm(world_b) } else { norm(world_b - (gw + local[p])) };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bone(name: &str, pivot: (f64, f64), parent: Option<usize>, tip: (f64, f64)) -> Bone {
        Bone { name: name.into(), sel: Sel::default(), pivot, parent, tip, fill: Fill::None, behind: false, steady: false, planted: false, visible: None, method: Method::CleanEdge, angles: 0, light: false, limit: None, view: None }
    }

    /// A straight arm pointing right: shoulder at 0, elbow at 10, wrist at 20, hand tip at 25.
    fn arm() -> Vec<Bone> {
        vec![bone("upper", (0.0, 0.0), None, (10.0, 0.0)), bone("fore", (10.0, 0.0), Some(0), (20.0, 0.0)), bone("hand", (20.0, 0.0), Some(1), (25.0, 0.0))]
    }

    fn close(a: (f64, f64), b: (f64, f64), tol: f64) -> bool {
        (a.0 - b.0).abs() <= tol && (a.1 - b.1).abs() <= tol
    }

    #[test]
    fn forward_kinematics_composes_through_a_chain() {
        let b = arm();
        let p = solve(&b, &[Ask::Pose { bone: 0, angle: 90.0, by: (0, 0) }, Ask::Pose { bone: 1, angle: -90.0, by: (0, 0) }, Ask::Pose { bone: 2, angle: 45.0, by: (2, 1) }]);
        assert_eq!((p[0].world, p[1].world, p[2].world), (90.0, 0.0, 45.0));
        // Upper turned down: the elbow is at (0, 10); the forearm points right again: wrist (10, 10),
        // then the hand's own move.
        assert!(close(p[1].at, (0.0, 10.0), 1e-9), "{:?}", p[1].at);
        assert!(close(p[2].at, (12.0, 11.0), 1e-9), "{:?}", p[2].at);
        let tip = place(&b, &p, 2, (25.0, 0.0));
        let r = 5.0 / 2f64.sqrt();
        assert!(close(tip, (12.0 + r, 11.0 + r), 1e-9), "{:?}", tip);
        // A root move carries the whole chain.
        let p = solve(&b, &[Ask::Pose { bone: 0, angle: 0.0, by: (3, -2) }]);
        assert!(close(place(&b, &p, 2, (25.0, 0.0)), (28.0, -2.0), 1e-9));
    }

    #[test]
    fn a_child_keeps_its_offset_to_the_parent_tip() {
        // The hand's pivot is the forearm's tip: wherever the forearm turns, they stay together.
        let b = arm();
        for a in [0.0, 17.0, 45.0, 90.0, 133.0, 200.0, -60.0, 360.0] {
            for c in [0.0, 30.0, -75.0] {
                let p = solve(&b, &[Ask::Pose { bone: 0, angle: c, by: (0, 0) }, Ask::Pose { bone: 1, angle: a, by: (0, 0) }]);
                let ftip = place(&b, &p, 1, b[1].tip);
                assert!(close(ftip, p[2].at, 1e-9), "{} {}: {:?} vs {:?}", a, c, ftip, p[2].at);
                // A point beside the joint keeps its distance and side.
                let off = place(&b, &p, 2, (21.0, 1.0));
                let (dx, dy) = (off.0 - p[2].at.0, off.1 - p[2].at.1);
                assert!((dx.hypot(dy) - 2f64.sqrt()).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn ik_reaches_a_reachable_target_and_stretches_toward_an_unreachable_one() {
        let b = arm();
        for to in [(12.0, 8.0), (5.0, 12.0), (-3.0, 15.0), (15.0, -6.0), (0.0, 19.0)] {
            for bend in [None, Some(1), Some(-1)] {
                let p = solve(&b, &[Ask::Reach { bone: 1, to, onto: None, bend }]);
                let tip = place(&b, &p, 1, b[1].tip);
                assert!(close(tip, to, 1.0), "{:?} {:?}: tip {:?}", to, bend, tip);
                // The upper arm keeps its length: the joint is 10 from the shoulder.
                assert!((p[1].at.0.hypot(p[1].at.1) - 10.0).abs() < 1e-9);
            }
        }
        // The two bend sides put the elbow on opposite sides of the line to the target.
        let side = |s: i8| {
            let p = solve(&b, &[Ask::Reach { bone: 1, to: (12.0, 8.0), onto: None, bend: Some(s) }]);
            12.0 * p[1].at.1 - 8.0 * p[1].at.0
        };
        assert!(side(1) * side(-1) < 0.0);
        // Out of reach: straight, pointing at the target, the tip 20 out on that line.
        let p = solve(&b, &[Ask::Reach { bone: 1, to: (0.0, 50.0), onto: None, bend: None }]);
        let tip = place(&b, &p, 1, b[1].tip);
        assert!(close(tip, (0.0, 20.0), 1e-6), "{:?}", tip);
        assert!(close(p[1].at, (0.0, 10.0), 1e-6));
        // The hand, a child, follows the forearm's tip.
        assert!(close(p[2].at, tip, 1e-6));
    }

    #[test]
    fn a_steady_bone_follows_the_joint_but_keeps_its_angle() {
        let mut b = arm();
        b[2].steady = true;
        let p = solve(&b, &[Ask::Pose { bone: 0, angle: 50.0, by: (0, 0) }, Ask::Pose { bone: 1, angle: 30.0, by: (0, 0) }]);
        assert_eq!(p[2].world, 0.0);
        assert!(close(p[2].at, place(&b, &p, 1, b[1].tip), 1e-9));
        // And under IK the forearm still reaches.
        let p = solve(&b, &[Ask::Reach { bone: 1, to: (8.0, 12.0), onto: None, bend: None }]);
        assert!(close(place(&b, &p, 1, b[1].tip), (8.0, 12.0), 1.0));
        assert_eq!(p[2].world, 0.0);
    }

    #[test]
    fn a_reach_onto_a_bone_follows_it() {
        // Two arms from shoulders 4 apart; the right forearm is posed, the left reaches its hand.
        let b = vec![
            bone("r", (10.0, 0.0), None, (10.0, 5.0)),
            bone("rf", (10.0, 5.0), Some(0), (6.0, 7.0)),
            bone("grip", (6.0, 7.0), Some(1), (6.0, 12.0)),
            bone("l", (2.0, 0.0), None, (2.0, 5.0)),
            bone("lf", (2.0, 5.0), Some(3), (6.0, 7.0)),
        ];
        for a in [0.0, 15.0, 30.0] {
            let p = solve(&b, &[Ask::Pose { bone: 0, angle: a, by: (0, 0) }, Ask::Reach { bone: 4, to: (0.0, 0.0), onto: Some(2), bend: None }]);
            assert!(close(place(&b, &p, 4, b[4].tip), p[2].at, 1e-6), "{}", a);
        }
    }

    #[test]
    fn a_joint_limit_keeps_the_elbow_bending_one_way() {
        let mut b = arm();
        // The forearm may only bend clockwise from the upper arm (0 to 150 degrees).
        b[1].limit = Some((0.0, 150.0));
        for to in [(12.0, 8.0), (12.0, -8.0), (5.0, 12.0), (15.0, -6.0)] {
            let p = solve(&b, &[Ask::Reach { bone: 1, to, onto: None, bend: None }]);
            assert!((0.0 - 1e-6..=150.0 + 1e-6).contains(&p[1].local), "{:?}: {}", to, p[1].local);
            // Reachable either way: the side in range is taken, so the tip still gets there.
            assert!(close(place(&b, &p, 1, b[1].tip), to, 1.0), "{:?}", to);
        }
        // An asked side out of range is clamped.
        let p = solve(&b, &[Ask::Reach { bone: 1, to: (12.0, 8.0), onto: None, bend: Some(-1) }]);
        assert!((0.0 - 1e-6..=150.0 + 1e-6).contains(&p[1].local));
    }

    #[test]
    fn a_one_bone_reach_aims_it() {
        let b = vec![bone("blade", (0.0, 0.0), None, (8.0, 0.0))];
        let p = solve(&b, &[Ask::Reach { bone: 0, to: (0.0, 3.0), onto: None, bend: None }]);
        assert!((p[0].world - 90.0).abs() < 1e-9);
    }
}
