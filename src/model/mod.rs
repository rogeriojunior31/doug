// Models: a character as joints and simple solids (`model` ... `end` in a `.char` file), posed by
// stances and drawn at final size into region grids. When the file is read, `build` turns every
// `show` line into a drawing and every clip frame with a `stance` into a view, so clips, styles,
// lint, light and exports work on them as on drawn rows.

pub mod parse;
pub mod pose;
pub mod render;
pub mod solid;
pub mod vec;

use crate::sprite::anim::Clip;
use crate::sprite::{Region, Rgb, Sprite};
pub use pose::Pose;
use pose::{Joint, Stance};
use solid::Solid;
use std::collections::HashMap;
use crate::par::each;
use vec::V3;

/// What a solid is made of: a ramp of the file, or one colour.
#[derive(Clone, Debug, PartialEq)]
pub enum Mat {
    Ramp(String),
    Flat(Rgb),
}

/// A drawing made from the model.
#[derive(Clone, Debug)]
pub struct Show {
    pub view: String,
    pub stance: Option<usize>,
    pub yaw: f64,
}

/// Rows of cells, drawn by hand.
pub type Drawn = Vec<Vec<render::Cell>>;

/// A face drawn pixel by pixel over a joint's solids: from the front, a quarter turned and from the
/// side, the turned ones as facing the screen's right.
#[derive(Clone, Debug)]
pub struct Face {
    pub name: String,
    pub joint: usize,
    /// Where the drawings' middle lies: the head's middle, as at rest.
    pub at: V3,
    pub views: [Option<Drawn>; 3],
}

#[derive(Clone, Debug, Default)]
pub struct Model {
    /// Where the origin (the ground between the feet) sits on the drawing.
    pub foot: (f64, f64),
    /// Pixels to a unit of the model: the whole figure bigger or smaller.
    pub scale: f64,
    /// How far the view looks down, in degrees.
    pub pitch: f64,
    /// Toward the light, in the view.
    pub light: V3,
    pub joints: Vec<Joint>,
    pub mats: Vec<Mat>,
    pub solids: Vec<Solid>,
    pub faces: Vec<Face>,
    pub stances: Vec<Stance>,
    pub shows: Vec<Show>,
    /// Named points a joint carries (`point NAME JOINT X,Y,Z`, as at rest): a blade's tip, a fist,
    /// a foot's sole, for an export to say where they are in each frame.
    pub points: Vec<(String, usize, V3)>,
    /// How many solids the last `solid` line made (`cut` reads it).
    last: usize,
    /// The last `solid` was left out by its `when=`, and its cuts with it.
    dropped: bool,
    /// Parts (`part NAME` ... `end part`): solid, cut and point lines round a joint `@` at 0,0,0,
    /// put on a joint by `use NAME on=JOINT`.
    parts: std::collections::HashMap<String, Vec<String>>,
    /// The part being read, and its lines so far.
    defining: Option<(String, Vec<String>)>,
    /// `build JOINT long=K wide=K thick=K`: how the body is reshaped when the block ends.
    builds: Vec<(usize, f64, f64, f64)>,
}

/// A clip frame's stance: part way (`e`) from one to another, seen at `yaw`, the blades of the
/// `trail` joints smearing from the frame before.
#[derive(Clone, Debug, PartialEq)]
pub struct Posed {
    pub from: usize,
    pub to: usize,
    pub e: f64,
    pub yaw: f64,
    pub trail: Vec<usize>,
    /// With `ease=spline`: the stances of the keys before `from` and after `to`, and the tension,
    /// so the joints flow through the keys instead of stopping on each.
    pub around: Option<(usize, usize, f64)>,
}

/// An item placed on the model: which list of the frame and which item, the joint that carries it
/// (None: the ground, which turns with the model but does not move) and the point, as at rest.
#[derive(Clone, Debug, PartialEq)]
pub struct Pin {
    pub list: String,
    pub i: usize,
    pub joint: Option<usize>,
    pub at: V3,
}

/// The ways a clip can be seen, an eighth of a turn apart, from facing the viewer.
pub const WAYS: [&str; 8] = ["down", "down-right", "right", "up-right", "up", "up-left", "left", "down-left"];

/// `dirs=`: 4, 8, `diagonal`, or names.
pub fn ways(v: &str) -> Result<Vec<(String, f64)>, String> {
    let pick = |from: usize, step: usize| WAYS.iter().enumerate().skip(from).step_by(step).map(|(i, w)| (w.to_string(), i as f64 * 45.0)).collect();
    Ok(match v {
        "4" => pick(0, 2),
        "8" => pick(0, 1),
        "diagonal" => pick(1, 2),
        _ => {
            let mut out: Vec<(String, f64)> = Vec::new();
            for n in v.split(',') {
                let i = WAYS.iter().position(|w| *w == n).ok_or_else(|| format!("dirs: '{}' is not 4, 8, diagonal or names of {}", n, WAYS.join(", ")))?;
                if out.iter().any(|o| o.0 == n) {
                    return Err(format!("dirs: '{}' is there twice", n));
                }
                out.push((n.to_string(), i as f64 * 45.0));
            }
            out
        }
    })
}

/// Each clip with `dirs=` as a clip a way, NAME-WAY, its frames turned; what the file allows the
/// clip, it allows each.
fn turn_clips(s: &mut Sprite) -> Result<(), String> {
    for c in std::mem::take(&mut s.clips) {
        if c.dirs.is_empty() {
            s.clips.push(c);
            continue;
        }
        for (i, f) in c.frames.iter().enumerate() {
            if f.stance.is_none() {
                return Err(format!("clip {}: with dirs= every frame needs a stance", c.name));
            }
            let items = [("under", f.under.len()), ("back", f.back.len()), ("over", f.over.len()), ("fx", f.fx.len())];
            if let Some((l, _)) = items.iter().find(|(l, n)| f.pins.iter().filter(|p| p.list == *l).count() < *n) {
                return Err(format!("clip {} (frame {} as drawn): with dirs=, place each `{}` item on the model: on=JOINT or on=ground", c.name, i, l));
            }
        }
        for (way, yaw) in &c.dirs {
            let mut d = Clip { name: format!("{}-{}", c.name, way), dirs: Vec::new(), way: Some((c.name.clone(), way.clone())), ..c.clone() };
            for p in d.frames.iter_mut().filter_map(|f| f.stance.as_mut()) {
                p.yaw = (p.yaw - c.home.unwrap_or(0.0) + yaw).rem_euclid(360.0);
            }
            let same: Vec<_> = s.lint_allow.iter().filter(|a| a.0 != "hue" && a.1 == c.name).map(|a| (a.0.clone(), d.name.clone(), a.2.clone())).collect();
            s.lint_allow.extend(same);
            s.clips.push(d);
        }
    }
    let mut names: Vec<&String> = s.clips.iter().map(|c| &c.name).collect();
    names.sort();
    match names.windows(2).find(|w| w[0] == w[1]) {
        Some(w) if s.model.is_some() => Err(format!("clip {}: there twice (dirs= makes clips of these names)", w[0])),
        _ => Ok(()),
    }
}

impl Model {
    /// Where a named point (or a joint, by its name) is on the drawing in a frame posed `pose`
    /// and seen at `yaw`, in pixels from the drawing's top-left. None: no such point or joint.
    pub fn point(&self, name: &str, pose: &Pose, yaw: f64) -> Option<(f64, f64)> {
        let (j, at) = match self.points.iter().find(|p| p.0 == name) {
            Some(p) => (p.1, p.2),
            None => {
                let j = self.joints.iter().position(|j| j.name == name)?;
                (j, self.joints[j].at)
            }
        };
        Some(render::seen(self, pose, yaw, j, at))
    }

    /// Each pixel's surface normal on a `w` x `h` drawing of a pose: `render::normals`.
    #[cfg(test)]
    pub fn normals(&self, w: usize, h: usize, pose: &Pose, yaw: f64) -> Vec<Option<[f64; 3]>> {
        render::normals(self, w, h, pose, yaw)
    }

    /// Each pixel's first solid and its normal: `render::hits`.
    pub fn hits(&self, w: usize, h: usize, pose: &Pose, yaw: f64) -> Vec<Option<(usize, [f64; 3])>> {
        render::hits(self, w, h, pose, yaw)
    }

    /// Which solids the named joints carry: `render::carried`. None for a name that is no joint.
    pub fn carried(&self, joints: &[String]) -> Option<Vec<bool>> {
        let js = joints.iter().map(|n| self.joints.iter().position(|j| &j.name == n)).collect::<Option<Vec<usize>>>()?;
        Some(render::carried(self, &js))
    }

    /// Where the drawing shows what the named joints carry: `render::mask`. None for a name that is
    /// no joint.
    #[cfg(test)]
    pub fn mask(&self, joints: &[String], w: usize, h: usize, pose: &Pose, yaw: f64) -> Option<Vec<bool>> {
        let js = joints.iter().map(|n| self.joints.iter().position(|j| &j.name == n)).collect::<Option<Vec<usize>>>()?;
        Some(render::mask(self, w, h, pose, yaw, &js))
    }

    /// The hit area of a joint (and the joints under it), on the drawing: `render::area`.
    pub fn area(&self, joint: &str, pose: &Pose, yaw: f64) -> Option<Vec<[f64; 5]>> {
        let j = self.joints.iter().position(|j| j.name == joint)?;
        Some(render::area(self, pose, yaw, j))
    }

    /// As `area`, without what the joints of `skip` (and those under them) carry: `None` when a
    /// joint is not the model's.
    pub fn area_except(&self, joint: &str, skip: &[String], pose: &Pose, yaw: f64) -> Option<Vec<[f64; 5]>> {
        let at = |n: &str| self.joints.iter().position(|j| j.name == n);
        let skip = skip.iter().map(|n| at(n)).collect::<Option<Vec<usize>>>()?;
        Some(render::area_except(self, pose, yaw, at(joint)?, &skip))
    }
}

impl Posed {
    /// Part way from `a` to this one (both keys).
    pub fn after(&self, a: &Posed, e: f64) -> Posed {
        Posed { from: a.to, e, yaw: a.yaw + (self.yaw - a.yaw) * e, around: None, ..self.clone() }
    }
}

/// Which solid each pixel of a drawing made from the model comes from, for the checks that name it.
#[derive(Debug, Default)]
pub struct Owners {
    /// Each solid's line in the file.
    pub names: Vec<String>,
    /// How many pixels each solid would show with nothing before it, in the `show` where it is biggest.
    pub alone: Vec<usize>,
    /// By view (the main drawing's name is empty): its yaw and each pixel's solid.
    pub pics: HashMap<String, (f64, Vec<Who>)>,
}

/// The solid a pixel is on, kept small: a model has hundreds of pictures of tens of thousands of
/// pixels each, and they are kept while the file is open.
pub type Who = Option<u16>;

/// Each pixel's solid, as kept.
fn whose(o: Vec<Option<usize>>) -> Vec<Who> {
    o.into_iter().map(|k| k.map(|k| k as u16)).collect()
}

/// A drawn cell kept in 4 bytes until the drawings become rows (0: empty; else material and tone).
fn pack(g: Vec<render::Cell>) -> Vec<u32> {
    g.into_iter().map(|c| c.map_or(0, |(m, t)| ((m as u32) << 8 | t as u32) + 1)).collect()
}

fn unpack(c: u32) -> render::Cell {
    (c != 0).then(|| (((c - 1) >> 8) as usize, ((c - 1) & 0xff) as usize))
}

const LETTERS: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// A clip frame's picture still to draw: its place among the pictures, the pose, the yaw, and the
/// pose its blades smear from with the joints that carry them.
struct Job {
    place: usize,
    pose: Pose,
    yaw: f64,
    trail: Option<(Pose, Vec<usize>)>,
    /// With a trail: where the same pose without it goes, drawn from the same rays.
    bare: Option<usize>,
}

/// Draws the model's shows and the clips' stances into the sprite's drawings.
pub fn build(s: &mut Sprite) -> Result<(), String> {
    if s.clips.iter().any(|c| !c.dirs.is_empty()) {
        turn_clips(s)?;
    }
    let Some(m) = s.model.take() else { return Ok(()) };
    if s.w == 0 || s.h == 0 {
        return Err("model: the `sprite NAME WxH` line goes above it".to_string());
    }
    let steps: Vec<usize> = m
        .mats
        .iter()
        .map(|x| match x {
            Mat::Flat(_) => Ok(1),
            Mat::Ramp(r) => s.ramps.get(r).map(|t| t.len()).ok_or_else(|| format!("model: no ramp '{}'", r)),
        })
        .collect::<Result<_, _>>()?;
    for f in &m.faces {
        for (mat, t) in f.views.iter().flatten().flatten().flatten().flatten() {
            if *t >= steps[*mat] {
                return Err(format!("face {}: step {} of a ramp of {} (0 to {})", f.name, t, steps[*mat], steps[*mat] - 1));
            }
        }
    }
    let rest = Pose::of(&m.joints, &Stance { face: m.first_faces(), ..Stance::default() });
    let poses: Vec<Pose> = m.stances.iter().map(|t| Pose::of(&m.joints, t)).collect();
    let at = |p: &Posed, lag: f64, steps: bool| match p.around {
        Some((b, a, tension)) => poses[p.from].flow(&poses[p.to], &poses[b], &poses[a], p.e, &m.joints, lag, tension, steps),
        None => poses[p.from].blend_with(&poses[p.to], p.e, &m.joints, lag, steps),
    };
    // Every picture, then the chars they need, so a file's regions come out in one order.
    let mut made: Vec<(Option<String>, Vec<u32>)> = Vec::new();
    if m.solids.len() >= u16::MAX as usize || m.mats.len() >= 1 << 23 || steps.iter().any(|&n| n > 256) {
        return Err("model: too many solids, materials or tones".to_string());
    }
    let mut own = Owners { names: m.solids.iter().map(|x| x.name.clone()).collect(), alone: vec![0; m.solids.len()], pics: HashMap::new() };
    for v in &m.shows {
        let pose = v.stance.map_or(&rest, |i| &poses[i]);
        let (g, o) = render::draw(&m, s.w, s.h, pose, v.yaw, &steps, None);
        let bare = Model { solids: Vec::new(), faces: Vec::new(), ..m.clone() };
        let alone = each(&m.solids, |solid| {
            let one = Model { solids: vec![solid.clone()], ..bare.clone() };
            render::draw(&one, s.w, s.h, pose, v.yaw, &steps, None).1.iter().flatten().count()
        });
        for (k, n) in alone.into_iter().enumerate() {
            own.alone[k] = own.alone[k].max(n);
        }
        own.pics.insert(if v.view == "main" { String::new() } else { v.view.clone() }, (v.yaw, whose(o)));
        made.push(((v.view != "main").then(|| v.view.clone()), pack(g)));
    }
    let mut known: HashMap<String, String> = HashMap::new();
    let mut jobs: Vec<Job> = Vec::new();
    let mut steady: Vec<Vec<String>> = Vec::new();
    let mut clips = std::mem::take(&mut s.clips);
    for c in clips.iter_mut() {
        // A loop shorter than a breath plays again till it holds one: each round breathes at
        // another point of it.
        if let (true, Some((_, every, _))) = (c.looped, c.breathe) {
            let total: f64 = c.frames.iter().map(|f| f.ms).sum();
            let rounds = if total > 0.0 { (every / total).round().max(1.0) as usize } else { 1 };
            if rounds > 1 {
                let one = c.frames.clone();
                for _ in 1..rounds {
                    c.frames.extend(one.iter().cloned());
                }
            }
        }
        let stances: Vec<Option<Posed>> = c.frames.iter().map(|f| f.stance.clone()).collect();
        let mut posed: Vec<Option<Pose>> = stances.iter().map(|p| p.as_ref().map(|p| at(p, c.overlap, c.steps))).collect();
        let ms: Vec<f64> = c.frames.iter().map(|f| f.ms).collect();
        // `breathe=`: the joint rises and settles on top of the poses, before what hangs loose
        // follows them; a loop holds a whole number of breaths, so it closes.
        let mut lifts = vec![0.0; posed.len()];
        if let Some((j, every, px)) = c.breathe {
            let total: f64 = ms.iter().sum();
            let every = if c.looped && total > 0.0 { total / (total / every).round().max(1.0) } else { every };
            let mut t = 0.0;
            for (k, p) in posed.iter_mut().enumerate() {
                let up = px / m.scale.max(1e-6) * (1.0 - (std::f64::consts::TAU * t / every).cos()) / 2.0;
                if let Some(p) = p {
                    p.lift(j, [0.0, up, 0.0]);
                }
                lifts[k] = up;
                t += ms[k];
            }
        }
        let loose = pose::hang(&m.joints, &mut posed, &ms, c.looped);
        for (i, f) in c.frames.iter_mut().enumerate() {
            let (Some(p), Some(pose)) = (&stances[i], &posed[i]) else { continue };
            f.posed = Some((pose.clone(), p.yaw));
            let mut behind: Vec<usize> = Vec::new();
            for pin in &f.pins {
                let (x, y, hid) = render::spot(&m, pose, p.yaw, pin.joint, pin.at);
                // `under` and `fx` are fixed on the canvas; the others move with the body already.
                let (list, by) = match pin.list.as_str() {
                    "under" => (&mut f.under, f.shift),
                    "back" => (&mut f.back, (0, 0)),
                    "over" => (&mut f.over, (0, 0)),
                    _ => (&mut f.fx, f.shift),
                };
                if let Some(it) = list.get_mut(pin.i) {
                    it.nudge(x + by.0 as f64, y + by.1 as f64);
                    if hid && pin.list == "fx" {
                        behind.push(pin.i);
                    }
                }
            }
            // A spark on a hand behind the body shines from behind it.
            behind.sort();
            for i in behind.into_iter().rev() {
                f.under.push(f.fx.remove(i));
            }
            // The frame before (in a loop, the last one's), for the smear.
            let before = if i > 0 { Some(i - 1) } else if c.looped { Some(stances.len() - 1) } else { None };
            let before = before.and_then(|b| posed[b].as_ref()).filter(|_| !p.trail.is_empty());
            let mut draw = |trail: Option<&Pose>, tag: &str| {
                // A clip whose joints overlap has poses of its own.
                let key = format!("{:?}{:?}{} {} {}", (p.from, p.to, p.e, p.yaw), p.around, if c.overlap > 0.0 || c.steps { format!(" overlap {} {}", c.overlap, c.steps) } else { String::new() }, if trail.is_some() || loose { format!("{} {}{}", c.name, i, tag) } else { String::new() }, lifts[i]);
                let new = !known.contains_key(&key);
                let name = known
                    .entry(key)
                    .or_insert_with(|| {
                        let name = format!("{}#{}{}", c.name, i, tag);
                        jobs.push(Job { place: made.len(), pose: pose.clone(), yaw: p.yaw, trail: trail.map(|t| (t.clone(), p.trail.clone())), bare: None });
                        made.push((Some(name.clone()), Vec::new()));
                        name
                    })
                    .clone();
                (name, new)
            };
            let (bare, bare_new) = draw(None, "");
            let trailed = before.map(|b| draw(Some(b), "+"));
            // Both new: the trailed job draws the bare one too, from the same rays.
            if bare_new && trailed.as_ref().is_some_and(|t| t.1) {
                let b = jobs.remove(jobs.len() - 2);
                if let Some(t) = jobs.last_mut() {
                    t.bare = Some(b.place);
                }
            }
            f.view = Some(trailed.map_or_else(|| bare.clone(), |t| t.0));
            f.bare_view = Some(bare);
        }
        let names: Vec<String> = c.frames.iter().filter_map(|f| f.view.clone()).collect();
        if c.looped && loose && names.len() == c.frames.len() {
            steady.push(names);
        }
    }
    // Frames that came to the very same pose (a hold, a loose joint at rest) are drawn once.
    let mut first: HashMap<String, usize> = HashMap::new();
    let mut copies: Vec<(usize, Job)> = Vec::new();
    let mut once: Vec<Job> = Vec::new();
    for j in jobs {
        let key = format!("{:?} {} {:?} {}", j.pose, j.yaw, j.trail, j.bare.is_some());
        match first.get(&key) {
            Some(&u) => copies.push((u, j)),
            None => {
                first.insert(key, once.len());
                once.push(j);
            }
        }
    }
    let jobs = once;
    let drawn = each(&jobs, |j| {
        let (g, bare, o) = render::draw_both(&m, s.w, s.h, &j.pose, j.yaw, &steps, j.trail.as_ref().map(|t| (&t.0, &t.1[..])));
        (pack(g), bare.map(pack), whose(o))
    });
    for (j, (g, bare, o)) in jobs.iter().zip(drawn) {
        if let (Some(at), Some(b)) = (j.bare, bare) {
            let (name, cells) = &mut made[at];
            *cells = b;
            own.pics.insert(name.clone().unwrap_or_default(), (j.yaw, o.clone()));
        }
        let (name, cells) = &mut made[j.place];
        *cells = g;
        own.pics.insert(name.clone().unwrap_or_default(), (j.yaw, o));
    }
    for (u, j) in &copies {
        let src = &jobs[*u];
        for (from, to) in [(Some(src.place), Some(j.place)), (src.bare, j.bare)] {
            let (Some(from), Some(to)) = (from, to) else { continue };
            let cells = made[from].1.clone();
            let pic = own.pics.get(made[from].0.as_deref().unwrap_or_default()).cloned();
            made[to].1 = cells;
            if let Some(p) = pic {
                own.pics.insert(made[to].0.clone().unwrap_or_default(), p);
            }
        }
    }
    // A loop's shading is steadied, when each of its frames has a drawing of its own.
    for names in &steady {
        let mut of: Vec<(usize, &mut Vec<u32>)> = made.iter_mut().filter_map(|(v, g)| names.iter().position(|n| v.as_ref() == Some(n)).map(|i| (i, g))).collect();
        of.sort_by_key(|o| o.0);
        let mut cells: Vec<Vec<render::Cell>> = of.iter().map(|o| o.1.iter().map(|&c| unpack(c)).collect()).collect();
        let whose: Vec<&Vec<Who>> = names.iter().map(|n| &own.pics[n].1).collect();
        render::settle(&mut cells.iter_mut().collect::<Vec<_>>(), s.w, |i, j, mat| whose[i][j].map_or(true, |k| m.solids[k as usize].mat != mat));
        for (o, g) in of.iter_mut().zip(cells) {
            *o.1 = pack(g);
        }
    }
    s.clips = clips;
    // A letter for each material and tone in use, then private chars.
    let mut used: Vec<(usize, usize)> = made.iter().flat_map(|g| g.1.iter().filter_map(|&c| unpack(c))).collect();
    used.sort();
    used.dedup();
    let mut free = LETTERS.chars().chain((0..0x400).filter_map(|i| char::from_u32(0xE800 + i))).filter(|c| !s.regions.contains_key(c)).collect::<Vec<_>>().into_iter();
    let mut ch = HashMap::new();
    let mut parts: HashMap<&str, String> = HashMap::new();
    for (mat, tone) in used {
        let c = free.next().ok_or("model: too many materials")?;
        ch.insert((mat, tone), c);
        let region = match &m.mats[mat] {
            Mat::Flat(c) => Region::Flat(*c),
            Mat::Ramp(r) => {
                parts.entry(r).or_default().push(c);
                Region::Tone(r.clone(), tone)
            }
        };
        s.regions.insert(c, region);
    }
    // Each ramp's cells are a group of its name, for the clips' operations and lint.
    for (name, chars) in parts {
        s.groups.entry(name.to_string()).or_insert_with(|| crate::sprite::anim::Sel { chars: Some(chars), ..Default::default() });
    }
    for (view, g) in made {
        // `1.` a run of one: a row of letters alone could read as a count.
        let rows: Vec<String> = g
            .chunks(s.w)
            .map(|r| {
                let mut row = String::with_capacity(r.len() * 3);
                for (i, c) in r.iter().enumerate() {
                    if i > 0 {
                        row.push(' ');
                    }
                    row.push('1');
                    row.push(unpack(*c).map_or('.', |c| ch[&c]));
                }
                row
            })
            .collect();
        match view {
            Some(v) => {
                s.views.insert(v, rows);
            }
            None => s.rows = rows,
        }
    }
    s.model = Some(m);
    s.owners = Some(std::sync::Arc::new(own));
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::sprite::Sprite;

    const HEAD: &str = "sprite t 24x24\nramp a #202020 #606060 #a0a0a0\nmodel foot=12,20\njoint hips 0,8,0\njoint arm.L hips 4,8,0 mirror\n\
        solid hips a ball 0,8,0 r=4\nsolid arm.L #ff0000 ball 7,8,0 r=1.5 mirror\nstance rest\nstance lean from=rest\nturn hips 0,0,40\n";

    fn read(text: &str) -> Result<Sprite, String> {
        crate::sprite::format::parse(text, &|_: &str| Err("none".to_string()))
    }

    fn red(s: &Sprite, rows: &[String]) -> usize {
        let c = s.regions.iter().find(|r| matches!(r.1, crate::sprite::Region::Flat([255, 0, 0]))).map(|r| *r.0);
        rows.iter().flat_map(|r| r.split(' ')).filter(|t| t.chars().nth(1) == c).count()
    }

    #[test]
    fn shows_become_drawings_and_a_near_solid_hides_a_far_one() {
        let s = read(&format!("{}show main stance=rest\nshow side stance=rest yaw=90\nend\n", HEAD)).expect("parses");
        assert_eq!((s.rows.len(), s.views["side"].len()), (24, 24));
        // Both arms from the front, one from the side.
        assert_eq!(red(&s, &s.rows), 2 * red(&s, &s.views["side"]));
        assert!(s.groups.contains_key("a"));
    }

    #[test]
    fn a_reach_from_a_joint_is_the_point_written_out_and_follows_a_build() {
        let arm = "joint up hips 0,12,0\njoint el up 3,12,0\njoint hd el 6,12,0\nsolid hd #ff0000 ball 6,12,0 r=1.5\n";
        let with = |reach: &str, more: &str| read(&format!("{}{}stance reach\nreach hd {}\n{}show main stance=reach\nend\n", HEAD.replace("stance rest", &format!("{}stance rest", arm)), "", reach, more));
        let (a, b) = (with("hips+5,6,2", "").expect("parses"), with("5,14,2", "").expect("parses"));
        assert_eq!(a.rows, b.rows, "up+X,Y,Z is the rest place and the offset");
        assert_eq!(with("hd", "").expect("parses").rows, with("6,12,0", "").expect("parses").rows, "a joint alone is its rest place");
        let long = with("up+2,1,0", "build up long=2\n").expect("parses");
        let m = long.model.as_ref().unwrap();
        let (up, r) = (m.joints[m.joint("up").unwrap()].at, m.stances.iter().find_map(|st| st.reach.first()).unwrap().1.to);
        assert_eq!((r[0] - up[0], r[1] - up[1], r[2] - up[2]), (2.0, 1.0, 0.0), "the point kept its place from the joint the build moved");
        assert!(with("nothing+1,1,1", "").is_err());
    }

    #[test]
    fn a_seam_is_the_in_betweens_from_one_clips_end_to_the_next_ones_start() {
        let clips = "show main\nend\nclip a\nframe 50\n  stance rest\nframe 50 tween=2 event=hit\n  stance lean\nend\nclip b loop\nframe 60\n  stance rest\nend\n";
        let s = read(&format!("{}{}seam a b ms=90 tween=3\n", HEAD, clips)).expect("parses");
        let c = s.clips.iter().find(|c| c.name == "a>b").expect("a clip a>b");
        assert_eq!(c.frames.len(), 3);
        assert!(c.frames.iter().all(|f| f.events.is_empty() && (f.ms - 30.0).abs() < 1e-9 && !c.looped));
        let (a, b) = (&s.clips[0], &s.clips[1]);
        let rows = |f: &crate::sprite::anim::ClipFrame| format!("{:?}", f.stance.as_ref().map(|p| (p.from, p.to, (p.e * 100.0).round())));
        let first = c.frames[0].stance.as_ref().unwrap();
        assert!((first.from, first.to) == (1, 0) && first.e > 0.0 && first.e < 0.25, "eased out of lean, where a ends, toward rest: {}", first.e);
        assert_ne!(rows(&c.frames[2]), rows(&b.frames[0]), "b's own first pose is b's");
        assert_ne!(rows(&c.frames[0]), rows(a.frames.last().unwrap()));
        assert!(read(&format!("{}{}seam a nothing\n", HEAD, clips)).unwrap_err().contains("no clip 'nothing'"));
        assert!(read(&format!("{}{}seam a b spin=2\n", HEAD, clips)).is_err());
    }

    #[test]
    fn a_flown_part_is_drawn_where_the_line_puts_it_and_keeps_its_point_from_a_joint_under_a_build() {
        let arm = "joint up hips 0,12,0\njoint el up 3,12,0\njoint hd el 6,12,0\nsolid hd #ff0000 ball 6,12,0 r=1.5\n";
        let with = |line: &str, more: &str| read(&format!("{}stance off\n{}\n{}show main stance=off\nend\n", HEAD.replace("stance rest", &format!("{}stance rest", arm)), line, more));
        let (a, b) = (with("fly hd hips+4,-6,0", "").expect("parses"), with("fly hd 4,2,0", "").expect("parses"));
        assert_eq!(a.rows, b.rows, "from a joint as a reach is");
        assert_ne!(a.rows, with("fly hd 6,12,0", "").expect("parses").rows, "the part moved off the arm");
        let long = with("fly hd up+2,1,0", "build up long=2\n").expect("parses");
        let m = long.model.as_ref().unwrap();
        let (up, f) = (m.joints[m.joint("up").unwrap()].at, m.stances.iter().find_map(|st| st.fly.first()).unwrap().to);
        assert_eq!((f[0] - up[0], f[1] - up[1], f[2] - up[2]), (2.0, 1.0, 0.0));
        assert!(with("fly hd 1,1,1 spin=3", "").is_err(), "an unknown setting");
    }

    #[test]
    fn a_build_moves_the_joints_and_what_they_carry_and_keeps_the_feet_down() {
        let wide = read(&format!("{}build arm.L wide=2 mirror\nshow main\nend\n", HEAD)).expect("parses");
        let by_hand = read(&format!("{}show main\nend\n", HEAD.replace("joint arm.L hips 4,8,0", "joint arm.L hips 8,8,0").replace("ball 7,8,0", "ball 11,8,0"))).expect("parses");
        assert_eq!(wide.rows, by_hand.rows, "the arm and its ball as if written out wider");
        let leg = "joint shin hips 2,4,0\njoint foot shin 2,1,0 steady\nsolid shin a limb 2,4,0 2,1,0 r=1\n";
        let long = read(&format!("{}{}build foot long=2\nbuild shin thick=2\nend\n", HEAD.replace("stance rest", &format!("{}stance rest", leg)), "")).expect("parses");
        let m = long.model.as_ref().unwrap();
        let at = |n: &str| m.joints[m.joint(n).unwrap()].at;
        assert_eq!((at("foot"), at("shin"), at("hips")), ([2.0, 1.0, 0.0], [2.0, 7.0, 0.0], [0.0, 11.0, 0.0]), "the shin twice as long, the foot still down");
        let super::solid::Shape::Limb { pts, r, .. } = &m.solids.iter().find(|s| s.joint == m.joint("shin").unwrap()).unwrap().shape else { panic!("a limb") };
        assert_eq!((pts[0], pts[1]), ([2.0, 7.0, 0.0], [2.0, 1.0, 0.0]), "the limb stretched with its bone");
        assert_eq!(r[0], 2.0);
        assert!(read(&format!("{}build arm.L long=9\nend\n", HEAD)).is_err());
    }

    #[test]
    fn a_part_used_on_a_joint_is_its_solids_round_that_joint() {
        let part = "part knob\nsolid @ #00ff00 ball 1,0,0 r=1\ncut ball 1,0,1 r=.5\npoint top @ 0,1,0\nend part\n";
        let used = read(&format!("{}{}use knob on=arm.L at=0,1,0 scale=2 mirror\nshow main\nend\n", HEAD, part)).expect("parses");
        let written = read(&format!("{}solid arm.L #00ff00 ball 6,9,0 r=2 mirror\ncut ball 6,9,2 r=1\npoint top arm.L 4,11,0\nshow main\nend\n", HEAD)).expect("parses");
        assert_eq!(used.rows, written.rows, "the same drawing as written out by hand");
        assert_eq!(used.regions, written.regions);
        let green = used.regions.iter().find(|r| matches!(r.1, crate::sprite::Region::Flat([0, 255, 0]))).map(|r| *r.0);
        assert!(used.rows.iter().flat_map(|r| r.split(' ')).any(|t| t.chars().nth(1) == green), "and the knobs are drawn");
        let m = used.model.as_ref().unwrap();
        assert_eq!(m.points.last().map(|p| p.2), written.model.as_ref().unwrap().points.last().map(|p| p.2));
        let bad = |text: &str| read(&format!("{}{}show main\nend\n", HEAD, text)).unwrap_err();
        assert!(bad(&format!("{}use nothing on=hips\n", part)).contains("no part 'nothing' (has: knob)"));
        assert!(read(&format!("{}part open\nsolid @ #00ff00 ball 0,0,0 r=1\nend\n", HEAD)).unwrap_err().contains("no `end part`"));
        assert!(bad("part p\nstance x\nend part\n").contains("holds solid, cut and point lines"));
    }

    #[test]
    fn a_clip_frame_takes_its_stance_and_an_in_between_its_own_drawing() {
        let s = read(&format!("{}show main\nend\nclip c\nframe 100\nstance rest yaw=30\nframe 100 tween=2\nstance lean\nend\n", HEAD)).expect("parses");
        let f = &s.clips[0].frames;
        let yaws: Vec<f64> = f.iter().map(|f| f.stance.as_ref().unwrap().yaw).collect();
        assert!(yaws.iter().all(|y| *y == 30.0), "the yaw carries on: {:?}", yaws);
        let mut seen: Vec<&Vec<String>> = f.iter().map(|f| &s.views[f.view.as_ref().unwrap()]).collect();
        let n = seen.len();
        seen.dedup();
        assert!(n >= 3 && seen.len() == n, "every frame is its own picture");
    }

    #[test]
    fn a_clip_with_dirs_is_a_clip_a_way_with_its_items_on_the_model() {
        let clip = "lint allow motion c because it lunges\nclip c loop dirs=4\nframe 100\nstance rest yaw=30\nfx puff #ffffff r=1 on=arm.L rest=7,8,0\nframe 100\nstance rest yaw=40\nend\n";
        let s = read(&format!("{}show main\nend\n{}", HEAD, clip)).expect("parses");
        assert_eq!(s.clip_names(None), ["c-down", "c-right", "c-up", "c-left"]);
        assert_eq!(s.clip_names(Some(&["c".to_string()])).len(), 4);
        assert_eq!(s.lint_allow.len(), 5);
        // The first frame's yaw is the way itself; the second turns 10 more.
        let yaw = |c: usize, f: usize| s.clips[c].frames[f].stance.as_ref().unwrap().yaw;
        assert_eq!((yaw(0, 0), yaw(0, 1), yaw(3, 1)), (0.0, 10.0, 280.0));
        // Its left arm: right of the middle from the front, left of it from behind.
        let x = |c: usize| match s.clips[c].frames[0].fx[0] {
            crate::sprite::draw::Item::Puff { x, .. } => x,
            _ => panic!("a puff"),
        };
        assert_eq!((x(0), x(2)), (19.0, 5.0));
        // From the right, the left arm is behind the body: its puff goes beneath.
        let under: Vec<usize> = s.clips.iter().map(|c| c.frames[0].under.len()).collect();
        assert_eq!(under, [0, 1, 0, 0]);
        let err = |c: &str| read(&format!("{}show main\nend\n{}", HEAD, c)).err().expect("an error");
        assert!(err("clip c dirs=4\nframe 100\nstance rest\nfx puff 3,3 #ffffff r=1\nend\n").contains("on=JOINT"));
        assert!(err("clip c dirs=4\nframe 100\nend\n").contains("needs a stance"));
        assert!(err("clip c dirs=north\nframe 100\nstance rest\nend\n").contains("not 4, 8"));
    }

    const FACE: &str = "face calm hips 0,8,3 front=k.w quarter=kw side=k k=#00ff00 w=#0000ff\nface shut hips 0,8,3 front=www w=#0000ff\n";

    fn count(s: &Sprite, view: &str, rgb: [u8; 3]) -> usize {
        let rows = if view.is_empty() { &s.rows } else { &s.views[view] };
        let c = s.regions.iter().find(|r| matches!(r.1, crate::sprite::Region::Flat(f) if *f == rgb)).map(|r| *r.0);
        rows.iter().flat_map(|r| r.split(' ')).filter(|t| t.chars().nth(1) == c).count()
    }

    #[test]
    fn a_face_is_drawn_as_the_head_is_turned_and_a_stance_changes_it() {
        let head = HEAD.replace("stance rest", &format!("{}stance rest", FACE));
        let s = read(&format!("{}stance sleep from=rest\nface shut\nshow main stance=rest\nshow three stance=rest yaw=-45\nshow back stance=rest yaw=180\nshow z stance=sleep\nend\n", head)).expect("parses");
        let (g, b) = ([0, 255, 0], [0, 0, 255]);
        assert_eq!((count(&s, "", g), count(&s, "", b)), (1, 1));
        assert_eq!((count(&s, "back", g), count(&s, "back", b)), (0, 0));
        assert_eq!((count(&s, "z", g), count(&s, "z", b)), (0, 3));
        // Turned to the screen's left, the drawing is flipped: `kw` reads `wk`.
        let at = |rgb: [u8; 3]| {
            let c = s.regions.iter().find(|r| matches!(r.1, crate::sprite::Region::Flat(f) if *f == rgb)).map(|r| *r.0);
            s.views["three"].iter().find_map(|r| r.split(' ').position(|t| t.chars().nth(1) == c)).expect("drawn")
        };
        assert!(at(b) < at(g));
        let e = read(&format!("{}face none\nend\n", head)).err().expect("fails");
        assert!(e.contains("no face 'none' (has: calm, shut)"), "{}", e);
        let e = read(&HEAD.replace("stance rest", "face f hips 0,8,3 front=kk/k k=#00ff00\nstance rest")).err().expect("fails");
        assert!(e.contains("every row is as long as the first") && e.contains("row 2"), "{}", e);
    }

    #[test]
    fn a_blade_smears_beside_a_loose_part() {
        let head = HEAD.replace("stance rest", "joint tail hips 0,6,0 axis=0,-1,0 loose=1\nsolid hips a blade 0,8,0 0,18,0 width=2\nstance rest");
        let s = read(&format!("{}end\nclip c\nframe 40\nstance rest\nframe 40\nstance lean trail=hips\nend\n", head)).expect("parses");
        let f = &s.clips[0].frames[1];
        let (a, b) = (f.view.as_ref().expect("drawn"), f.bare_view.as_ref().expect("drawn"));
        assert!(a != b && s.views[a] != s.views[b]);
    }

    #[test]
    fn a_point_turns_with_its_joint_and_each_frame_keeps_its_pose() {
        let head = HEAD.replace("stance rest", "point fist arm.L 7,8,0\nstance rest");
        let s = read(&format!("{}end\nclip c\nframe 40\nstance rest\nframe 40\nstance lean\nend\n", head)).expect("parses");
        let m = s.model.as_ref().expect("a model");
        let at = |k: usize, name: &str| {
            let (pose, yaw) = s.clips[0].frames[k].posed.as_ref().expect("posed");
            m.point(name, pose, *yaw).expect("a point")
        };
        // At rest the fist is 7 units right of the hips' middle, at its height (foot at 12,20).
        let (x, y) = at(0, "fist");
        assert!((x - 19.0).abs() < 1e-9 && (y - 12.0).abs() < 1e-9, "{} {}", x, y);
        // Leaning 40 degrees, it swings up with the hips; a joint is a point too.
        assert!(at(1, "fist").1 < y - 3.0);
        assert!(at(1, "arm.L") != at(0, "arm.L") && m.point("nothing", &s.clips[0].frames[0].posed.as_ref().unwrap().0, 0.0).is_none());
        // A point may not take a joint's name.
        assert!(read(&HEAD.replace("stance rest", "point hips arm.L 0,0,0\nstance rest")).is_err());
    }

    #[test]
    fn a_balls_normals_face_the_viewer_in_the_middle_and_out_at_its_edges() {
        let s = read(&format!("{}end\n", HEAD)).expect("parses");
        let m = s.model.as_ref().expect("a model");
        let pose = super::Pose::of(&m.joints, &super::Stance::default());
        let n = m.normals(s.w, s.h, &pose, 0.0);
        // The hips' ball (r=4) is drawn round (12, 12): its middle faces the viewer, its right edge
        // right, its top up (y down).
        let at = |x: usize, y: usize| n[y * s.w + x].expect("met");
        assert!(at(12, 12)[2] > 0.9, "{:?}", at(12, 12));
        assert!(at(15, 12)[0] > 0.5, "{:?}", at(15, 12));
        assert!(at(12, 9)[1] < -0.5, "{:?}", at(12, 9));
        assert!(n[0].is_none());
    }

    #[test]
    fn a_joints_area_is_what_it_carries_and_follows_it() {
        let head = HEAD.replace("stance rest", "solid arm.L a blade 7,8,0 7,16,0 width=2 edge=1,0,0\npoint tip arm.L 7,16,0\nstance rest");
        let s = read(&format!("{}end\nclip c\nframe 40\nstance rest\nframe 40\nstance lean\nend\n", head)).expect("parses");
        let m = s.model.as_ref().expect("a model");
        for f in &s.clips[0].frames {
            let (pose, yaw) = f.posed.as_ref().expect("posed");
            let caps = m.area("arm.L", pose, *yaw).expect("a joint");
            // The fist's ball and the blade's two segments; the blade's last end is its tip, where
            // the point on it is (both as drawn: a straight blade is turned a little so its line
            // steps evenly).
            assert_eq!(caps.len(), 3, "{:?}", caps);
            let (x, y) = m.point("tip", pose, *yaw).unwrap();
            assert!(caps.iter().any(|c| (c[2] - x).hypot(c[3] - y) < 1e-6), "{:?} {} {}", caps, x, y);
            assert!(caps.iter().all(|c| c[4] > 0.5 && c[4] < 2.0));
            // The hips carry the arms: their area holds both arms' too.
            assert_eq!(m.area("hips", pose, *yaw).unwrap().len(), 1 + 3 + 1);
            // Without the left arm (the sword hand), the hips keep their own ball and the right
            // arm's; no capsule of the blade is left in it.
            let body = m.area_except("hips", &["arm.L".to_string()], pose, *yaw).unwrap();
            assert_eq!(body.len(), 1 + 1, "{:?}", body);
            assert!(body.iter().all(|c| !caps.contains(c)), "the blade and fist are out: {:?}", body);
            assert!(m.area_except("hips", &["nothing".to_string()], pose, *yaw).is_none());
        }
        assert!(m.area("nothing", &s.clips[0].frames[0].posed.as_ref().unwrap().0, 0.0).is_none());
    }

    #[test]
    fn a_breath_lifts_a_held_pose_and_a_short_loop_plays_till_it_holds_one() {
        let clip = |breathe: &str| read(&format!("{}end\nclip c loop{}\nframe 100\nstance rest\nframe 100\nstance rest\nend\n", HEAD, breathe)).expect("parses");
        let (still, breathing) = (clip(""), clip(" breathe=arm.L,400,2"));
        let frames = |s: &Sprite| crate::sprite::anim::render_clip(s, "c").unwrap();
        let (a, b) = (frames(&still), frames(&breathing));
        assert_eq!((a.len(), b.len()), (2, 4), "200 ms of loop, a breath of 400: played twice");
        assert_eq!(a[0].1, a[1].1, "without it the hold is dead");
        assert_eq!(b[0].1, a[0].1, "the breath starts from the pose");
        assert_ne!(b[2].1, b[0].1, "and halfway it has lifted the arm");
        assert!(read(&format!("{}end\nclip c breathe=nothing\nframe 100\nstance rest\nend\n", HEAD)).is_err());
    }

    #[test]
    fn a_joints_mask_is_what_it_carries_as_seen() {
        let head = HEAD.replace("stance rest", "solid arm.L a blade 7,8,0 7,16,0 width=2 edge=1,0,0\nstance rest");
        let s = read(&format!("{}end\nclip c\nframe 40\nstance rest\nend\n", head)).expect("parses");
        let m = s.model.as_ref().expect("a model");
        let (pose, yaw) = s.clips[0].frames[0].posed.as_ref().expect("posed");
        let arm = m.mask(&["arm.L".to_string()], s.w, s.h, pose, *yaw).expect("a joint");
        let all = m.mask(&["hips".to_string()], s.w, s.h, pose, *yaw).unwrap();
        let drawn = super::render::normals(m, s.w, s.h, pose, *yaw);
        // The arm and its blade are some of the figure; the hips carry it all, as drawn.
        let n = arm.iter().filter(|b| **b).count();
        assert!(n > 4 && n < all.iter().filter(|b| **b).count(), "{}", n);
        assert!(all.iter().zip(&drawn).all(|(a, d)| *a == d.is_some()));
        assert!(arm.iter().zip(&all).all(|(a, b)| !*a || *b));
        assert!(m.mask(&["nothing".to_string()], s.w, s.h, pose, *yaw).is_none());
    }

    #[test]
    fn a_foot_moved_between_stances_slides_unless_the_clip_steps() {
        let leg = "joint thigh hips 2,8,0\njoint shin thigh 2,4,1\njoint foot shin 2,1,0 steady\nsolid thigh a limb 2,8,0 2,4,1 r=1\nsolid shin a limb 2,4,1 2,1,0 r=1\n";
        let head = HEAD.replace("stance rest", &format!("{}stance rest\nreach foot 2,1,0", leg));
        let clip = |flag: &str| format!("{}stance out from=rest\nreach foot 8,1,0\nend\nclip c{}\nframe 40\nstance rest\nframe 40 tween=4\nstance out\nend\n", head, flag);
        let (plain, stepped) = (read(&clip("")).expect("parses"), read(&clip(" steps")).expect("parses"));
        let (a, b) = (crate::sprite::motion::slide(&plain, &plain.clips[0]), crate::sprite::motion::slide(&stepped, &stepped.clips[0]));
        assert!(a > 2.0 && b < a / 2.0, "{} {}", a, b);
    }

    #[test]
    fn a_first_key_tweens_from_the_clips_from_stance() {
        let leg = "joint thigh hips 2,8,0\njoint shin thigh 2,4,1\njoint foot shin 2,1,0 steady\nsolid thigh a limb 2,8,0 2,4,1 r=1\nsolid shin a limb 2,4,1 2,1,0 r=1\n";
        let head = HEAD.replace("stance rest", &format!("{}stance rest\nreach foot 2,1,0", leg));
        let clip = |from: &str| format!("{}stance out from=rest\nreach foot 8,1,0\nend\nclip c{}\nframe 40 tween=4\nstance out\nend\n", head, from);
        let foot = |s: &crate::sprite::Sprite| -> Vec<f64> {
            let m = s.model.as_ref().unwrap();
            s.clips[0].frames.iter().map(|f| f.posed.as_ref().and_then(|(p, y)| m.point("foot", p, *y)).unwrap().0).collect()
        };
        let (held, moved) = (foot(&read(&clip("")).expect("parses")), foot(&read(&clip(" from=rest")).expect("parses")));
        assert_eq!(held.len(), 4);
        assert!(held.windows(2).all(|w| (w[0] - w[1]).abs() < 1e-6), "{:?}", held);
        // From rest the foot travels out, landing where the key puts it.
        assert!(moved[0] < moved[3] - 1.0 && (moved[3] - held[3]).abs() < 1e-6, "{:?} {:?}", moved, held);
        assert!(read(&clip(" from=nowhere")).is_err());
    }

    #[test]
    fn a_hidden_blade_leaves_no_smear() {
        let head = HEAD.replace("stance rest", "joint arm hips 0,8,0 axis=0,1,0\nsolid arm a blade 0,8,0 0,18,0 width=2\nstance rest\nsize arm SIZE");
        let differs = |size: &str| {
            let s = read(&format!("{}stance hit from=rest\naim arm 0,.1,1\nend\nclip c\nframe 40\nstance rest yaw=90\nframe 40\nstance hit trail=arm\nend\n", head.replace("SIZE", size))).expect("parses");
            let f = &s.clips[0].frames[1];
            f.bare_view.as_ref().map_or(false, |b| s.views[b] != s.views[f.view.as_ref().expect("drawn")])
        };
        assert!(differs("1") && !differs("0"));
    }

    #[test]
    fn a_limb_hidden_at_its_elbow_still_reaches() {
        let head = HEAD.replace("stance rest", "joint up hips 0,8,0\njoint elbow up 4,8,0\njoint hand elbow 8,8,0\nsolid up a limb 0,8,0 4,8,0 r=1\nsolid hand a ball 8,8,0 r=1\nstance rest\nsize elbow 0\nreach hand 5,12,0");
        read(&format!("{}show main stance=rest\nend\n", head)).expect("draws");
    }

    #[test]
    fn a_long_blade_s_smear_has_no_stripes() {
        let head = HEAD.replace("stance rest", "joint arm hips 0,8,0 axis=0,1,0\nsolid arm a blade 0,10,0 0,70,0 width=2\nstance rest").replace("foot=12,20", "foot=100,100");
        let head = head.replace("t 24x24", "t 200x120");
        let s = read(&format!("{}stance hit\naim arm 0,.1,1\nend\nclip c\nframe 40\nstance rest yaw=90\nframe 40\nstance hit trail=arm\nend\n", head)).expect("parses");
        let rows: Vec<Vec<&str>> = s.views[s.clips[0].frames[1].view.as_ref().expect("drawn")].iter().map(|r| r.split(' ').collect()).collect();
        let full = |x: usize, y: usize| rows[y][x] != "1.";
        let holes = (1..rows.len() - 1).flat_map(|y| (1..rows[0].len() - 1).map(move |x| (x, y))).filter(|&(x, y)| !full(x, y) && [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)].iter().filter(|p| full(p.0, p.1)).count() >= 3);
        assert_eq!(holes.count(), 0);
    }

    #[test]
    fn a_ramp_step_a_face_does_not_have_is_an_error() {
        let e = read(&format!("{}show main\nend\n", HEAD.replace("stance rest", "face f hips 0,8,3 front=k k=a:7\nstance rest"))).err().expect("fails");
        assert!(e.contains("step 7 of a ramp of 3"), "{}", e);
    }

    #[test]
    fn scale_draws_it_bigger_and_when_leaves_a_solid_and_its_cuts_out() {
        let ink = |s: &Sprite| s.rows.iter().flat_map(|r| r.split(' ')).filter(|t| *t != "1.").count();
        let at = |k: &str| ink(&read(&format!("{}show main\nend\n", HEAD.replace("foot=12,20", &format!("foot=12,20 scale={}", k)))).expect("parses"));
        let (half, one) = (at("0.5") as f64, at("1") as f64);
        assert!((one / half - 4.0).abs() < 1.0, "{} {}", half, one);
        let with = |v: &str| ink(&read(&format!("{}solid hips a ball 0,14,0 r=3 when={}:tall,wide\ncut box 0,20,0 size=9,9,9\nshow main\nend\n", HEAD, v)).expect("parses"));
        assert_eq!(with("none"), at("1"));
        assert!(with("tall") > with("none"));
    }

    #[test]
    fn mistakes_name_the_line_and_what_there_is() {
        let err = |tail: &str| read(&format!("{}{}", HEAD, tail)).err().expect("an error");
        assert!(err("solid hip a ball 0,0,0 r=1\nend\n").contains("no joint 'hip'"));
        assert!(err("solid hips a orb 0,0,0 r=1\nend\n").contains("unknown shape 'orb'"));
        assert!(err("solid hips a ball 0,0,0 r=1 size=2\nend\n").contains("unknown setting 'size'"));
        assert!(err("solid hips b ball 0,0,0 r=1\nshow main\nend\n").contains("no ramp 'b'"));
        assert!(err("end\nclip c\nframe 100\nstance rest yaw\nend\n").contains("unexpected 'yaw'"));
        assert!(err("end\nclip c\nframe 100\nstance run\nend\n").contains("no stance 'run'"));
        assert!(err("show main\n").contains("end"));
    }
}
