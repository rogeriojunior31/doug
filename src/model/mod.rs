// Models: a character as joints and simple solids (`model` ... `end` in a `.char` file), posed by
// stances and drawn at final size into region grids. When the file is read, `build` turns every
// `show` line into a drawing and every clip frame with a `stance` into a view, so clips, styles,
// lint, light and exports work on them as on drawn rows.

pub mod parse;
pub mod pose;
pub mod render;
pub mod solid;
pub mod vec;

use crate::sprite::{Region, Rgb, Sprite};
use pose::{Joint, Pose, Stance};
use solid::Solid;
use std::collections::HashMap;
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
    pub stances: Vec<Stance>,
    pub shows: Vec<Show>,
    /// How many solids the last `solid` line made (`cut` reads it).
    last: usize,
    /// The last `solid` was left out by its `when=`, and its cuts with it.
    dropped: bool,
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
}

impl Posed {
    /// Part way from `a` to this one (both keys).
    pub fn after(&self, a: &Posed, e: f64) -> Posed {
        Posed { from: a.to, e, yaw: a.yaw + (self.yaw - a.yaw) * e, ..self.clone() }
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
    pub pics: HashMap<String, (f64, Vec<Option<usize>>)>,
}

const LETTERS: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Draws the model's shows and the clips' stances into the sprite's drawings.
pub fn build(s: &mut Sprite) -> Result<(), String> {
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
    let rest = Pose::of(&m.joints, &Stance::default());
    let poses: Vec<Pose> = m.stances.iter().map(|t| Pose::of(&m.joints, t)).collect();
    let at = |p: &Posed| poses[p.from].blend(&poses[p.to], p.e, &m.joints);
    // Every picture, then the chars they need, so a file's regions come out in one order.
    let mut made: Vec<(Option<String>, Vec<render::Cell>)> = Vec::new();
    let mut own = Owners { names: m.solids.iter().map(|x| x.name.clone()).collect(), alone: vec![0; m.solids.len()], pics: HashMap::new() };
    for v in &m.shows {
        let pose = v.stance.map_or(&rest, |i| &poses[i]);
        let (g, o) = render::draw(&m, s.w, s.h, pose, v.yaw, &steps, None);
        for (k, solid) in m.solids.iter().enumerate() {
            let one = Model { solids: vec![solid.clone()], ..m.clone() };
            let n = render::draw(&one, s.w, s.h, pose, v.yaw, &steps, None).1.iter().flatten().count();
            own.alone[k] = own.alone[k].max(n);
        }
        own.pics.insert(if v.view == "main" { String::new() } else { v.view.clone() }, (v.yaw, o));
        made.push(((v.view != "main").then(|| v.view.clone()), g));
    }
    let mut known: HashMap<String, String> = HashMap::new();
    let mut clips = std::mem::take(&mut s.clips);
    for c in clips.iter_mut() {
        let stances: Vec<Option<Posed>> = c.frames.iter().map(|f| f.stance.clone()).collect();
        for (i, f) in c.frames.iter_mut().enumerate() {
            let Some(p) = &stances[i] else { continue };
            let pose = at(p);
            // The frame before (in a loop, the last one's), for the smear.
            let before = if i > 0 { Some(i - 1) } else if c.looped { Some(stances.len() - 1) } else { None };
            let before = before.and_then(|b| stances[b].as_ref()).filter(|_| !p.trail.is_empty()).map(&at);
            let mut draw = |trail: Option<&Pose>, tag: &str| {
                let key = format!("{:?} {}", (p.from, p.to, p.e, p.yaw), if trail.is_some() { format!("{} {}", c.name, i) } else { String::new() });
                known
                    .entry(key)
                    .or_insert_with(|| {
                        let name = format!("{}#{}{}", c.name, i, tag);
                        let (g, o) = render::draw(&m, s.w, s.h, &pose, p.yaw, &steps, trail.map(|t| (t, &p.trail[..])));
                        own.pics.insert(name.clone(), (p.yaw, o));
                        made.push((Some(name.clone()), g));
                        name
                    })
                    .clone()
            };
            f.bare_view = Some(draw(None, ""));
            f.view = match &before {
                Some(b) => Some(draw(Some(b), "+")),
                None => f.bare_view.clone(),
            };
        }
    }
    s.clips = clips;
    // A letter for each material and tone in use, then private chars.
    let mut used: Vec<(usize, usize)> = made.iter().flat_map(|g| g.1.iter().flatten().copied()).collect();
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
        let rows: Vec<String> = g.chunks(s.w).map(|r| r.iter().map(|c| format!("1{}", c.map_or('.', |c| ch[&c]))).collect::<Vec<_>>().join(" ")).collect();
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
