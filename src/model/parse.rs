// The lines of a `.char` file's `model` block (docs/sprites.md, Models).

use super::pose::{Fly, Joint, Reach, Stance};
use super::solid::{Shape, Solid};
use super::vec::*;
use super::{render, Drawn, Face, Mat, Model, Show};
use std::collections::HashMap;

/// A line's settings (`key=value`) and its other words; every one must be used.
struct Line<'a> {
    bare: Vec<&'a str>,
    kv: HashMap<&'a str, &'a str>,
}

fn num(s: &str) -> Result<f64, String> {
    s.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or_else(|| format!("expected a number, got '{}'", s))
}

fn nums(s: &str) -> Result<Vec<f64>, String> {
    s.split(',').map(num).collect()
}

fn v3(s: &str) -> Result<V3, String> {
    match nums(s)?[..] {
        [x, y, z] => Ok([x, y, z]),
        _ => Err(format!("expected X,Y,Z, got '{}'", s)),
    }
}

impl<'a> Line<'a> {
    fn new(words: &[&'a str]) -> Line<'a> {
        let mut l = Line { bare: Vec::new(), kv: HashMap::new() };
        for w in words {
            match w.split_once('=') {
                Some((k, v)) => {
                    l.kv.insert(k, v);
                }
                None => l.bare.push(w),
            }
        }
        l
    }
    fn num(&self, k: &str, d: f64) -> Result<f64, String> {
        self.kv.get(k).map_or(Ok(d), |v| num(v).map_err(|e| format!("{}: {}", k, e)))
    }
    fn size(&self, k: &str, d: f64) -> Result<f64, String> {
        self.num(k, d).and_then(|v| if v > 0.0 { Ok(v) } else { Err(format!("{} is more than 0", k)) })
    }
    fn v3(&self, k: &str, d: V3) -> Result<V3, String> {
        self.kv.get(k).map_or(Ok(d), |v| v3(v).map_err(|e| format!("{}: {}", k, e)))
    }
    fn need(&self, k: &str) -> Result<&'a str, String> {
        self.kv.get(k).copied().ok_or_else(|| format!("{}= is required", k))
    }
    fn known(&self, keys: &[&str]) -> Result<(), String> {
        match self.kv.keys().find(|k| !keys.contains(k)) {
            Some(k) => Err(format!("unknown setting '{}' (has: {})", k, keys.join(", "))),
            None => Ok(()),
        }
    }
}

/// `arm.L` for `arm.R` and back; a name with no side is its own twin.
fn twin(name: &str) -> String {
    match (name.strip_suffix(".L"), name.strip_suffix(".R")) {
        (Some(n), _) => format!("{}.R", n),
        (_, Some(n)) => format!("{}.L", n),
        _ => name.to_string(),
    }
}

/// A shape from its words: `ball X,Y,Z r=..`, `limb P P .. r=..`, `box`, `drum`, `cloth`, `blade`.
/// `common` are the settings its line takes besides the shape's own.
fn shape(words: &[&str], common: &[&str]) -> Result<Shape, String> {
    const KINDS: &str = "ball, limb, box, drum, cloth, blade";
    let kind = *words.first().ok_or(format!("missing shape ({})", KINDS))?;
    let l = Line::new(&words[1..]);
    let pts: Vec<V3> = if kind == "cloth" { Vec::new() } else { l.bare.iter().filter(|w| **w != "mirror").map(|w| v3(w)).collect::<Result<_, _>>()? };
    let own = |keys: &[&str]| l.known(&[keys, common].concat());
    let count = |n: usize| if pts.len() == n { Ok(()) } else { Err(format!("{} takes {} point{} X,Y,Z, got {}", kind, n, if n == 1 { "" } else { "s" }, pts.len())) };
    let radii = |v: Vec<f64>| if v.iter().all(|r| *r > 0.0) { Ok(v) } else { Err("r is more than 0".to_string()) };
    Ok(match kind {
        "ball" => {
            own(&["r"])?;
            count(1)?;
            let r = match radii(nums(l.need("r")?)?)?[..] {
                [r] => [r; 3],
                [x, y, z] => [x, y, z],
                _ => return Err("ball: r is R or RX,RY,RZ".to_string()),
            };
            Shape::Ball { at: pts[0], r }
        }
        "limb" => {
            own(&["r", "flat", "across"])?;
            if pts.len() < 2 {
                return Err("limb takes two or more points X,Y,Z".to_string());
            }
            let r = radii(nums(l.need("r")?)?)?;
            // One radius for all, one a point, or two for a long limb: even steps between them.
            let r = match r.len() {
                1 => vec![r[0]; pts.len()],
                2 => (0..pts.len()).map(|i| r[0] + (r[1] - r[0]) * i as f64 / (pts.len() - 1) as f64).collect(),
                n if n == pts.len() => r,
                n => return Err(format!("limb: {} radii for {} points (give 1, 2 or one a point)", n, pts.len())),
            };
            let k = l.size("flat", 1.0)?;
            Shape::Limb { pts, r, flat: (k != 1.0).then_some((unit(l.v3("across", [0.0, 0.0, 1.0])?), k)) }
        }
        "box" => {
            own(&["size", "round"])?;
            count(1)?;
            let half = mul(v3(l.need("size")?)?, 0.5);
            let least = half[0].min(half[1]).min(half[2]);
            if least <= 0.0 {
                return Err("box: size is more than 0".to_string());
            }
            Shape::Box { at: pts[0], half, round: l.num("round", 0.0)?.clamp(0.0, least) }
        }
        "drum" => {
            own(&["r", "tall", "deep"])?;
            count(1)?;
            l.need("r")?;
            Shape::Drum { at: pts[0], r: l.size("r", 1.0)?, half: l.size("tall", 2.0)? / 2.0, deep: l.size("deep", 1.0)? }
        }
        "cloth" => {
            own(&["y", "r", "deep", "open", "at"])?;
            let two = |k: &str| match nums(l.need(k)?)?[..] {
                [a, b] => Ok((a, b)),
                _ => Err(format!("cloth: {} is HEM,TOP", k)),
            };
            let ((y0, y1), (r0, r1)) = (two("y")?, two("r")?);
            if y1 <= y0 || r0 <= 0.0 || r1 <= 0.0 {
                return Err("cloth: y is HEM,TOP (the top higher), r more than 0".to_string());
            }
            let (x, z) = match l.kv.get("at").map(|v| nums(v)).transpose()?.as_deref() {
                None => (0.0, 0.0),
                Some([x, z]) => (*x, *z),
                Some(_) => return Err("cloth: at is X,Z".to_string()),
            };
            Shape::Cloth { x, z, y0, y1, r0, r1, deep: l.size("deep", 1.0)?, open: l.num("open", 0.0)?, folds: l.num("folds", 0.0)?.round() }
        }
        "blade" => {
            own(&["width", "curve", "edge"])?;
            count(2)?;
            let along = unit(sub(pts[1], pts[0]));
            let e = l.v3("edge", [0.0, 0.0, 1.0])?;
            let edge = sub(e, mul(along, dot(e, along)));
            if len(edge) < 1e-6 {
                return Err("blade: edge= points across the blade, not along it".to_string());
            }
            Shape::Blade { a: pts[0], b: pts[1], width: l.size("width", 2.5)?, curve: l.num("curve", 0.0)?, edge: unit(edge) }
        }
        k => return Err(format!("unknown shape '{}' ({})", k, KINDS)),
    })
}

impl Model {
    /// The `model` line's settings.
    pub fn open(words: &[&str], w: usize, h: usize) -> Result<Model, String> {
        let l = Line::new(words);
        if let Some(b) = l.bare.first() {
            return Err(format!("model: unexpected '{}'", b));
        }
        l.known(&["foot", "pitch", "light", "scale"])?;
        let foot = match l.kv.get("foot").map(|v| nums(v)).transpose()?.as_deref() {
            None => (w as f64 / 2.0, h as f64 - 2.0),
            Some([x, y]) => (*x, *y),
            Some(_) => return Err("model: foot is X,Y".to_string()),
        };
        Ok(Model { foot, scale: l.size("scale", 1.0)?, pitch: l.num("pitch", 0.0)?, light: unit(l.v3("light", [-0.55, 0.72, 0.5])?), ..Model::default() })
    }

    pub fn joint(&self, name: &str) -> Result<usize, String> {
        self.joints.iter().position(|j| j.name == name).ok_or_else(|| {
            let has: Vec<&str> = self.joints.iter().map(|j| j.name.as_str()).collect();
            format!("no joint '{}' above this line (has: {})", name, has.join(", "))
        })
    }

    /// The first face of each joint: the one worn by default.
    pub fn first_faces(&self) -> Vec<usize> {
        (0..self.faces.len()).filter(|&k| !self.faces[..k].iter().any(|f| f.joint == self.faces[k].joint)).collect()
    }

    pub fn stance(&self, name: &str) -> Result<usize, String> {
        self.stances.iter().position(|j| j.name == name).ok_or_else(|| {
            let has: Vec<&str> = self.stances.iter().map(|j| j.name.as_str()).collect();
            format!("no stance '{}' in the model above (has: {})", name, has.join(", "))
        })
    }

    fn mat(&mut self, name: &str) -> Result<usize, String> {
        let m = if name.starts_with('#') { Mat::Flat(crate::sprite::hex(name).ok_or(format!("expected a ramp or #rrggbb, got '{}'", name))?) } else { Mat::Ramp(name.to_string()) };
        Ok(self.mats.iter().position(|x| *x == m).unwrap_or_else(|| {
            self.mats.push(m);
            self.mats.len() - 1
        }))
    }

    /// One line of the block.
    pub fn line(&mut self, line: &str) -> Result<(), String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.is_empty() {
            return Ok(());
        }
        // A part's lines are kept, not read, till `end part`.
        if let Some((name, lines)) = self.defining.as_mut() {
            if words == ["end", "part"] {
                let (name, lines) = (name.clone(), std::mem::take(lines));
                self.defining = None;
                self.parts.insert(name, lines);
            } else if !matches!(words[0], "solid" | "cut" | "point") {
                return Err(format!("part {}: holds solid, cut and point lines, got '{}'", name, words[0]));
            } else {
                lines.push(line.to_string());
            }
            return Ok(());
        }
        match words[0] {
            "part" => {
                let [_, name] = words[..] else { return Err("part NAME (its lines, then end part)".to_string()) };
                self.defining = Some((name.to_string(), Vec::new()));
                Ok(())
            }
            "use" => self.use_part(&words).map_err(|e| format!("use: {}", e)),
            _ => self.read(&words).map_err(|e| if e.starts_with(words[0]) { e } else { format!("{}: {}", words[0], e) }),
        }
    }

    /// Reshapes the body by its `build` lines, once, as the block ends: each joint's offset from
    /// its parent K times as long (`long`) and its across K times (`wide`), what it carries K times
    /// as thick (`thick`). A point a joint carries moves with it, or between it and the child
    /// whose bone it lies along, so a limb stretches with its bone; the feet (`steady` joints)
    /// stay on the ground, the body lifted over them.
    pub fn finish(&mut self) {
        if self.builds.is_empty() {
            return;
        }
        let old: Vec<V3> = self.joints.iter().map(|j| j.at).collect();
        let mut new = old.clone();
        for (k, j) in self.joints.iter().enumerate() {
            let (mut long, mut wide) = (1.0, 1.0);
            for b in self.builds.iter().filter(|b| b.0 == k) {
                (long, wide) = (long * b.1, wide * b.2);
            }
            new[k] = match j.parent {
                Some(p) => {
                    let o = sub(old[k], old[p]);
                    add(new[p], [o[0] * long * wide, o[1] * long, o[2] * long])
                }
                None => [old[k][0] * long * wide, old[k][1] * long, old[k][2] * long],
            };
        }
        // The feet back on the ground: the body rises (or sinks) by what the lowest foot moved.
        let feet: Vec<usize> = (0..old.len()).filter(|&k| self.joints[k].steady).collect();
        if let Some(&low) = feet.iter().min_by(|a, b| old[**a][1].total_cmp(&old[**b][1])) {
            let up = old[low][1] - new[low][1];
            new.iter_mut().for_each(|p| p[1] += up);
        }
        let kids: Vec<Vec<usize>> = (0..old.len()).map(|k| (0..old.len()).filter(|&c| self.joints[c].parent == Some(k)).collect()).collect();
        // Where a point the joint carries goes: with the joint, or along its nearest bone.
        let moved = |j: usize, p: V3| -> V3 {
            let dj = sub(new[j], old[j]);
            let near = kids[j].iter().map(|&c| {
                let ab = sub(old[c], old[j]);
                let t = (dot(sub(p, old[j]), ab) / dot(ab, ab).max(1e-9)).clamp(0.0, 1.0);
                (len(sub(p, add(old[j], mul(ab, t)))), c, t)
            }).min_by(|a, b| a.0.total_cmp(&b.0));
            match near {
                Some((_, c, t)) => add(p, add(mul(dj, 1.0 - t), mul(sub(new[c], old[c]), t))),
                None => add(p, dj),
            }
        };
        let thick: Vec<f64> = (0..old.len()).map(|k| self.builds.iter().filter(|b| b.0 == k).map(|b| b.3).product()).collect();
        let reshape = |s: &mut Shape, j: usize| {
            let k = thick[j];
            match s {
                Shape::Ball { at, r } => {
                    *at = moved(j, *at);
                    *r = mul(*r, k);
                }
                Shape::Box { at, half, round } => {
                    *at = moved(j, *at);
                    *half = mul(*half, k);
                    *round *= k;
                }
                Shape::Drum { at, r, .. } => {
                    *at = moved(j, *at);
                    *r *= k;
                }
                Shape::Limb { pts, r, .. } => {
                    pts.iter_mut().for_each(|p| *p = moved(j, *p));
                    r.iter_mut().for_each(|r| *r *= k);
                }
                Shape::Blade { a, b, width, .. } => {
                    (*a, *b) = (moved(j, *a), moved(j, *b));
                    *width *= k;
                }
                Shape::Cloth { x, z, y0, y1, r0, r1, .. } => {
                    let (top, hem) = (moved(j, [*x, *y1, *z]), moved(j, [*x, *y0, *z]));
                    (*x, *z, *y1, *y0) = (top[0], top[2], top[1], hem[1]);
                    (*r0, *r1) = (*r0 * k, *r1 * k);
                }
            }
        };
        for s in self.solids.iter_mut() {
            reshape(&mut s.shape, s.joint);
            for c in s.cuts.iter_mut() {
                reshape(c, s.joint);
            }
        }
        for p in self.points.iter_mut() {
            p.2 = moved(p.1, p.2);
        }
        for f in self.faces.iter_mut() {
            f.at = moved(f.joint, f.at);
        }
        for st in self.stances.iter_mut() {
            for f in st.fly.iter_mut() {
                f.to = match (f.from, f.on) {
                    (Some(k), _) => add(f.to, sub(new[k], old[k])),
                    (None, Some(on)) => moved(on, f.to),
                    (None, None) => f.to,
                };
            }
            for (_, r) in st.reach.iter_mut() {
                // Written from a joint: it keeps its offset from that joint. Else carried by `on`.
                if let Some(f) = r.from {
                    r.to = add(r.to, sub(new[f], old[f]));
                } else if let Some(on) = r.on {
                    r.to = moved(on, r.to);
                }
            }
        }
        for (j, at) in self.joints.iter_mut().zip(new) {
            j.at = at;
        }
        self.builds.clear();
    }

    /// Whether a `part` is still open (its `end part` missing).
    pub fn open_part(&self) -> Option<&str> {
        self.defining.as_ref().map(|d| d.0.as_str())
    }

    /// `use NAME on=JOINT [at=X,Y,Z] [scale=K] [mirror]`: the part's lines on the joint, its points
    /// moved from round 0,0,0 to the joint's place at rest (and `at` more), sizes and points times K.
    fn use_part(&mut self, words: &[&str]) -> Result<(), String> {
        let l = Line::new(&words[1..]);
        l.known(&["on", "at", "scale"])?;
        let name = l.bare.iter().find(|w| **w != "mirror").ok_or("use NAME on=JOINT [at=X,Y,Z] [scale=K] [mirror]")?;
        let lines = self.parts.get(*name).cloned().ok_or_else(|| {
            let mut have: Vec<&String> = self.parts.keys().collect();
            have.sort();
            format!("no part '{}' (has: {})", name, have.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))
        })?;
        let on = l.kv.get("on").ok_or("on=JOINT: the joint that carries it")?;
        let base = add(self.joints[self.joint(on)?].at, l.v3("at", [0.0; 3])?);
        let k = l.num("scale", 1.0)?;
        if !(0.1..=10.0).contains(&k) {
            return Err("scale is from 0.1 to 10".to_string());
        }
        let mirror = l.bare.contains(&"mirror");
        let fmt = |v: f64| { let s = format!("{:.4}", v); s.trim_end_matches('0').trim_end_matches('.').to_string() };
        for line in lines {
            let out: Vec<String> = line
                .split_whitespace()
                .map(|w| {
                    if w == "@" {
                        return on.to_string();
                    }
                    let nums = |t: &str| t.split(',').map(|n| n.parse::<f64>()).collect::<Result<Vec<f64>, _>>().ok();
                    match w.split_once('=') {
                        // Lengths grow with the part; directions do not.
                        Some((key, v)) if matches!(key, "r" | "size" | "round" | "width" | "tall") => match nums(v) {
                            Some(n) => format!("{}={}", key, n.iter().map(|x| fmt(x * k)).collect::<Vec<_>>().join(",")),
                            None => w.to_string(),
                        },
                        Some(_) => w.to_string(),
                        None => match nums(w).filter(|n| n.len() == 3) {
                            Some(n) => (0..3).map(|i| fmt(base[i] + n[i] * k)).collect::<Vec<_>>().join(","),
                            None => w.to_string(),
                        },
                    }
                })
                .collect();
            let mut text = out.join(" ");
            if mirror && out[0] == "solid" && !out.iter().any(|w| w == "mirror") {
                text.push_str(" mirror");
            }
            self.line(&text).map_err(|e| format!("part {}: {}", name, e))?;
        }
        Ok(())
    }

    fn read(&mut self, words: &[&str]) -> Result<(), String> {
        let l = Line::new(&words[1..]);
        let mirror = l.bare.contains(&"mirror");
        if self.stances.is_empty() || !matches!(words[0], "turn" | "move" | "reach" | "aim") {
            if matches!(words[0], "turn" | "move" | "reach" | "aim") {
                return Err("goes under a stance line".to_string());
            }
        }
        match words[0] {
            "joint" => {
                // joint NAME [PARENT] X,Y,Z [axis=X,Y,Z] [loose=K] [spring=F,Z] [steady] [mirror]
                l.known(&["axis", "loose", "spring"])?;
                let loose = l.num("loose", 0.0)?;
                if !(0.0..=5.0).contains(&loose) {
                    return Err("loose is from 0 to 5".to_string());
                }
                let spring = match l.kv.get("spring") {
                    None => super::pose::SPRING,
                    Some(_) if loose == 0.0 => return Err("spring= goes with loose= (how far the joint swings)".to_string()),
                    Some(v) => match v.split(',').map(num).collect::<Result<Vec<f64>, _>>().as_deref() {
                        Ok([f, z]) if (0.5..=12.0).contains(f) && (0.05..=2.0).contains(z) => (*f, *z),
                        _ => return Err("spring is F,Z: swings a second (0.5 to 12) and damping (0.05 rings on, 1 no swing past, to 2)".to_string()),
                    },
                };
                let (mut names, mut at, mut steady) = (Vec::new(), None, false);
                for w in &l.bare {
                    match *w {
                        "mirror" => {}
                        "steady" => steady = true,
                        w if w.contains(',') => at = Some(v3(w)?),
                        w => names.push(w),
                    }
                }
                let at = at.ok_or("missing X,Y,Z")?;
                let (name, parent) = match names[..] {
                    [n] => (n, None),
                    [n, p] => (n, Some(p)),
                    _ => return Err("joint NAME [PARENT] X,Y,Z".to_string()),
                };
                let axis = unit(l.v3("axis", [0.0, 1.0, 0.0])?);
                if mirror && twin(name) == name {
                    return Err(format!("mirror needs a name ending .L or .R, got '{}'", name));
                }
                for side in 0..=mirror as usize {
                    let (n, p, k) = if side == 0 { (name.to_string(), parent.map(|p| p.to_string()), 1.0) } else { (twin(name), parent.map(twin), -1.0) };
                    if self.joints.iter().any(|j| j.name == n) {
                        return Err(format!("joint '{}' is there twice", n));
                    }
                    let parent = p.map(|p| self.joint(&p)).transpose()?;
                    self.joints.push(Joint { name: n, parent, at: [at[0] * k, at[1], at[2]], axis: [axis[0] * k, axis[1], axis[2]], loose, spring, steady });
                }
            }
            "build" => {
                // build JOINT [long=K] [wide=K] [thick=K] [mirror]: reshaped when the block ends.
                l.known(&["long", "wide", "thick"])?;
                let name = l.bare.iter().find(|w| **w != "mirror").ok_or("build JOINT [long=K] [wide=K] [thick=K] [mirror]")?;
                let k = |key: &str| -> Result<f64, String> {
                    let v = l.num(key, 1.0)?;
                    if (0.25..=4.0).contains(&v) { Ok(v) } else { Err(format!("{} is from 0.25 to 4 (times as at rest)", key)) }
                };
                let (long, wide, thick) = (k("long")?, k("wide")?, k("thick")?);
                for n in std::iter::once(name.to_string()).chain(mirror.then(|| twin(name))) {
                    let j = self.joint(&n)?;
                    self.builds.push((j, long, wide, thick));
                }
            }
            "solid" => {
                // solid JOINT MATERIAL SHAPE ... [folds=N] [strands=N] [smear=RAMP] [when=VALUE:A,B] [mirror]
                let [_, joint, mat, ..] = words else { return Err("solid JOINT MATERIAL SHAPE ...".to_string()) };
                let j = self.joint(joint)?;
                let shape = shape(&words[3..], &["folds", "strands", "smear", "when"])?;
                let mat = self.mat(mat)?;
                let smear = match l.kv.get("smear") {
                    Some(_) if !matches!(shape, Shape::Blade { .. }) => return Err("smear= goes with a blade".to_string()),
                    Some(r) => self.mat(r)?,
                    None => mat,
                };
                let s = Solid { name: words[..words.len().min(6)].join(" "), joint: j, mat, shape, cuts: Vec::new(), folds: l.num("folds", 0.0)?, strands: l.num("strands", 0.0)?.round(), smear };
                // when=VALUE:A,B keeps the solid (and its cuts) only while VALUE is A or B.
                let keep = match l.kv.get("when").map(|w| w.split_once(':').ok_or("when is VALUE:A,B (a slot's value and those that keep it)")).transpose()? {
                    Some((v, among)) => among.split(',').any(|a| a == v),
                    None => true,
                };
                self.dropped = !keep;
                if !keep {
                    return Ok(());
                }
                self.last = 1 + mirror as usize;
                if mirror {
                    let t = Solid { joint: self.joint(&twin(joint))?, shape: s.shape.mirrored(), ..s.clone() };
                    self.solids.push(t);
                }
                self.solids.push(s);
            }
            "cut" => {
                // cut SHAPE ...: out of the solid above (and its mirror twin).
                let c = shape(&words[1..], &[])?;
                if self.dropped {
                    return Ok(());
                }
                let n = self.solids.len();
                if self.last == 0 {
                    return Err("no solid above to cut".to_string());
                }
                self.solids[n - 1].cuts.push(c.clone());
                if self.last == 2 {
                    self.solids[n - 2].cuts.push(c.mirrored());
                }
            }
            "stance" => {
                // stance NAME [from=OTHER]
                l.known(&["from"])?;
                let [name] = l.bare[..] else { return Err("stance NAME [from=OTHER]".to_string()) };
                if self.stance(name).is_ok() {
                    return Err(format!("'{}' is there twice", name));
                }
                let mut st = match l.kv.get("from") {
                    Some(o) => self.stances[self.stance(o)?].clone(),
                    // The first face of each joint, till the stance says otherwise.
                    None => Stance { face: self.first_faces(), ..Stance::default() },
                };
                st.name = name.to_string();
                self.stances.push(st);
            }
            "face" if l.bare.len() == 1 && l.kv.is_empty() => {
                // face NAME, in a stance: the face worn there.
                let k = self.faces.iter().position(|f| f.name == l.bare[0]).ok_or_else(|| {
                    let has: Vec<&str> = self.faces.iter().map(|f| f.name.as_str()).collect();
                    format!("no face '{}' (has: {})", l.bare[0], has.join(", "))
                })?;
                let j = self.faces[k].joint;
                let Some(st) = self.stances.last_mut() else { return Err("goes under a stance line".to_string()) };
                let faces = &self.faces;
                st.face.retain(|&o| faces[o].joint != j);
                st.face.push(k);
            }
            "point" => {
                // point NAME JOINT X,Y,Z: a point the joint carries, as at rest.
                l.known(&[])?;
                let [name, joint, at] = l.bare[..] else { return Err("point NAME JOINT X,Y,Z (a point the joint carries, as at rest)".to_string()) };
                if self.points.iter().any(|p| p.0 == name) || self.joints.iter().any(|j| j.name == name) {
                    return Err(format!("point '{}': the name is taken", name));
                }
                let j = self.joint(joint)?;
                self.points.push((name.to_string(), j, v3(at)?));
            }
            "face" => {
                // face NAME JOINT X,Y,Z front=ROWS [quarter=ROWS] [side=ROWS] CHAR=COLOUR ...
                const USE: &str = "face NAME JOINT X,Y,Z front=ROWS [quarter=ROWS] [side=ROWS] CHAR=RAMP:STEP|#rrggbb ...";
                let [name, joint, at] = l.bare[..] else { return Err(USE.to_string()) };
                if !self.stances.is_empty() {
                    return Err("a face is drawn above the stances".to_string());
                }
                let (joint, at) = (self.joint(joint)?, v3(at)?);
                let mut keys: HashMap<char, (usize, usize)> = HashMap::new();
                for (k, v) in l.kv.iter().filter(|k| !["front", "quarter", "side"].contains(k.0)) {
                    let mut cs = k.chars();
                    let (Some(c), None) = (cs.next(), cs.next()) else { return Err(format!("unknown setting '{}': {}", k, USE)) };
                    let (r, t) = if v.starts_with('#') { (*v, "0") } else { v.split_once(':').ok_or(format!("{}: a colour is RAMP:STEP or #rrggbb", k))? };
                    keys.insert(c, (self.mat(r)?, t.parse().map_err(|_| format!("{}: the step is a whole number", k))?));
                }
                let rows = |k: &str| -> Result<Option<Drawn>, String> {
                    let Some(v) = l.kv.get(k) else { return Ok(None) };
                    let rows: Vec<Vec<render::Cell>> = v
                        .split('/')
                        .map(|r| r.chars().map(|c| if c == '.' { Ok(None) } else { keys.get(&c).map(|k| Some(*k)).ok_or(format!("{}: no colour for '{}' (give {}=RAMP:STEP)", k, c, c)) }).collect())
                        .collect::<Result<_, _>>()?;
                    if let Some(i) = rows.iter().position(|r| r.len() != rows[0].len()) {
                        return Err(format!("{}: every row is as long as the first ({}); row {}, '{}', has {}", k, rows[0].len(), i + 1, v.split('/').nth(i).unwrap_or(""), rows[i].len()));
                    }
                    Ok(Some(rows))
                };
                let views = [rows("front")?, rows("quarter")?, rows("side")?];
                if views.iter().all(|v| v.is_none()) {
                    return Err(USE.to_string());
                }
                if self.faces.iter().any(|f| f.name == name) {
                    return Err(format!("'{}' is there twice", name));
                }
                self.faces.push(Face { name: name.to_string(), joint, at, views });
            }
            "size" => {
                // size JOINT K|X,Y,Z: the joint and what it holds, K times as big; 0 hides it.
                l.known(&[])?;
                let [name, by] = l.bare[..] else { return Err("size JOINT K|X,Y,Z".to_string()) };
                let (j, k) = (self.joint(name)?, nums(by)?);
                let k = match k[..] {
                    [k] => [k; 3],
                    [x, y, z] => [x, y, z],
                    _ => return Err("size JOINT K|X,Y,Z".to_string()),
                };
                if k.iter().any(|k| *k < 0.0 || *k > 20.0) {
                    return Err("a size is from 0 to 20".to_string());
                }
                let Some(st) = self.stances.last_mut() else { return Ok(()) };
                st.size.retain(|x| x.0 != j);
                st.size.push((j, k));
            }
            "turn" | "move" | "reach" | "aim" | "fly" => {
                l.known(match words[0] {
                    "reach" => &["on", "bend"],
                    "fly" => &["turn", "on"],
                    _ => &[],
                })?;
                let [name, at] = l.bare[..] else { return Err(format!("{} JOINT X,Y,Z", words[0])) };
                let j = self.joint(name)?;
                // A reach's point from a joint's rest place: `chest+12,4,6`, or `foot.L` itself.
                let from = match (words[0], at.split_once('+')) {
                    ("reach" | "fly", Some((k, _))) => Some(self.joint(k)?),
                    ("reach" | "fly", None) if at.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) => Some(self.joint(at)?),
                    _ => None,
                };
                // In a move, reach or fly, `.5h` is half the root's rest height (the hips above the
                // ground): one stance for a small body and a tall one.
                let hip = self.joints.iter().find(|j| j.parent.is_none()).map_or(1.0, |j| j.at[1]);
                let v3 = |s: &str| -> Result<V3, String> {
                    if words[0] == "turn" || words[0] == "aim" || !s.contains('h') {
                        return v3(s);
                    }
                    let n: Vec<f64> = s
                        .split(',')
                        .map(|t| match t.strip_suffix('h') {
                            Some(k) => k.parse::<f64>().map(|k| k * hip),
                            None => t.parse::<f64>(),
                        })
                        .collect::<Result<_, _>>()
                        .map_err(|_| format!("'{}' is X,Y,Z (a number, or one ending in h: times the hips' height)", s))?;
                    match n[..] {
                        [x, y, z] => Ok([x, y, z]),
                        _ => Err(format!("'{}' is X,Y,Z", s)),
                    }
                };
                let v = match from {
                    Some(f) => {
                        let off = at.split_once('+').map(|(_, o)| v3(o)).transpose()?.unwrap_or([0.0; 3]);
                        let r = self.joints[f].at;
                        [r[0] + off[0], r[1] + off[1], r[2] + off[2]]
                    }
                    None => v3(at)?,
                };
                let on = l.kv.get("on").map(|o| self.joint(o)).transpose()?;
                let bend = l.kv.get("bend").map(|b| v3(b)).transpose()?;
                if words[0] == "reach" && self.joints[j].parent.and_then(|p| self.joints[p].parent).is_none() {
                    return Err(format!("'{}' needs a parent and a grandparent (a shoulder and an elbow) to reach", name));
                }
                if words[0] == "aim" && len(v) < 1e-9 {
                    return Err("the direction has no length".to_string());
                }
                let Some(st) = self.stances.last_mut() else { return Ok(()) };
                fn put<T>(list: &mut Vec<(usize, T)>, j: usize, v: T) {
                    list.retain(|x| x.0 != j);
                    list.push((j, v));
                }
                if words[0] == "fly" {
                    let turn = l.kv.get("turn").map(|t| v3(t)).transpose()?.unwrap_or([0.0; 3]);
                    st.fly.retain(|f| f.joint != j);
                    st.fly.push(Fly { joint: j, to: v, turn, from, on });
                    return Ok(());
                }
                match words[0] {
                    "turn" => put(&mut st.turn, j, v),
                    "move" => put(&mut st.shift, j, v),
                    "aim" => put(&mut st.aim, j, v),
                    _ => put(&mut st.reach, j, Reach { to: v, on, bend, from }),
                }
            }
            "show" => {
                // show VIEW [stance=NAME] [yaw=DEG]: `main` is the main drawing.
                l.known(&["stance", "yaw"])?;
                let [view] = l.bare[..] else { return Err("show VIEW [stance=NAME] [yaw=DEG]".to_string()) };
                let stance = l.kv.get("stance").map(|s| self.stance(s)).transpose()?;
                self.shows.push(Show { view: view.to_string(), stance, yaw: l.num("yaw", 0.0)? });
            }
            w => return Err(format!("unknown model line '{}' (joint, solid, cut, face, stance, turn, move, size, reach, aim, fly, show)", w)),
        }
        Ok(())
    }
}
