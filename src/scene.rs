// A scene: ground, things and actors from `.char` files on one picture, seen from above or from the
// side (docs/sprites.md, Scenes). Each actor plays its clips one after another, on one clock; what
// stands lower on the picture is in front. Reads no files: the caller gives the sprites.

use crate::sprite::{anim, hex, mix, Frame, Rgb, Sprite};
use std::collections::HashMap;

/// `use NAME FILE [variant=V] [palette=P] [SLOT=VALUE ...]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Use {
    pub name: String,
    pub file: String,
    pub variant: Option<String>,
    pub palette: Option<String>,
    pub sets: Vec<(String, String)>,
}

/// One thing an actor does: a clip, how long, and where it goes meanwhile.
#[derive(Clone, Debug, PartialEq)]
struct Beat {
    clip: String,
    times: Option<usize>,
    ms: Option<f64>,
    /// Goes on till this time of the scene.
    until: Option<f64>,
    to: Option<(f64, f64)>,
}

#[derive(Clone, Debug, PartialEq)]
enum Look {
    /// A drawing: the main one, or a view.
    Still(Option<String>),
    /// A clip once, from a time of the scene on; nothing before or after.
    Once { clip: String, at: f64 },
    Beats(Vec<Beat>),
}

#[derive(Clone, Debug)]
struct Thing {
    who: String,
    /// Where its foot stands.
    at: (f64, f64),
    look: Look,
    /// Lies on the ground: beneath everything that stands.
    flat: bool,
    mirror: bool,
    shadow: Option<f64>,
    /// Drawn so many pixels above where it stands.
    up: f64,
    line: usize,
}

/// The whole picture jumps, less and less.
#[derive(Clone, Debug)]
struct Shake {
    at: f64,
    by: f64,
    ms: f64,
}

#[derive(Clone, Debug)]
struct Lamp {
    at: (f64, f64),
    r: f64,
    color: Rgb,
}

#[derive(Clone, Debug)]
struct Ground {
    who: String,
    views: Vec<Option<String>>,
    /// Its corners; the whole picture when None.
    area: Option<[f64; 4]>,
    line: usize,
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub name: String,
    pub w: usize,
    pub h: usize,
    ms: Option<f64>,
    back: Rgb,
    pub uses: Vec<Use>,
    ground: Vec<Ground>,
    things: Vec<Thing>,
    dusk: Option<Rgb>,
    lamps: Vec<Lamp>,
    shakes: Vec<Shake>,
}

fn num(s: &str) -> Result<f64, String> {
    s.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or_else(|| format!("expected a number, got '{}'", s))
}

fn xy(s: &str) -> Result<(f64, f64), String> {
    let (x, y) = s.split_once(',').ok_or_else(|| format!("expected X,Y, got '{}'", s))?;
    Ok((num(x)?, num(y)?))
}

fn color(s: &str) -> Result<Rgb, String> {
    hex(s).ok_or_else(|| format!("expected #rrggbb, got '{}'", s))
}

/// Reads a `.scene` file.
pub fn parse(text: &str) -> Result<Scene, String> {
    let mut s: Option<Scene> = None;
    // Whether `play` lines still belong to the last thing.
    let mut acting = false;
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line == "#" || line.starts_with("# ") {
            continue;
        }
        read(&mut s, &mut acting, line, n + 1).map_err(|e| format!("line {}: {}\n  {} | {}", n + 1, e, n + 1, line))?;
    }
    s.ok_or_else(|| "an empty scene: it starts with `scene NAME WxH`".to_string())
}

fn read(scene: &mut Option<Scene>, acting: &mut bool, line: &str, n: usize) -> Result<(), String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let (mut bare, mut kv): (Vec<&str>, Vec<(&str, &str)>) = (Vec::new(), Vec::new());
    for w in &words[1..] {
        match w.split_once('=') {
            Some(p) => kv.push(p),
            None => bare.push(w),
        }
    }
    let known = |keys: &[&str]| match kv.iter().find(|(k, _)| !keys.contains(k)) {
        Some((k, _)) => Err(format!("{}: unknown setting '{}' (has: {})", words[0], k, keys.join(", "))),
        None => Ok(()),
    };
    let get = |k: &str| kv.iter().find(|p| p.0 == k).map(|p| p.1);
    if words[0] == "scene" {
        known(&["ms"])?;
        let [name, size] = bare[..] else { return Err("scene NAME WxH [ms=MS]".to_string()) };
        let (w, h) = size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or("the size is WxH, as 240x135")?;
        if !(1..=2000).contains(&w) || !(1..=2000).contains(&h) {
            return Err("the size is from 1x1 to 2000x2000".to_string());
        }
        if scene.is_some() {
            return Err("a file is one scene".to_string());
        }
        *scene = Some(Scene {
            name: name.to_string(),
            w,
            h,
            ms: get("ms").map(num).transpose()?,
            back: [26, 27, 34],
            uses: Vec::new(),
            ground: Vec::new(),
            things: Vec::new(),
            dusk: None,
            lamps: Vec::new(),
            shakes: Vec::new(),
        });
        return Ok(());
    }
    let s = scene.as_mut().ok_or("the first line is `scene NAME WxH`")?;
    let used = |name: &str| {
        if s.uses.iter().any(|u| u.name == name) {
            return Ok(name.to_string());
        }
        let has: Vec<&str> = s.uses.iter().map(|u| u.name.as_str()).collect();
        Err(format!("no '{}' in use above (has: {})", name, if has.is_empty() { "none".to_string() } else { has.join(", ") }))
    };
    let was = std::mem::take(acting);
    match words[0] {
        "back" => {
            let [c] = bare[..] else { return Err("back #rrggbb".to_string()) };
            known(&[])?;
            s.back = color(c)?;
        }
        "use" => {
            let [name, file] = bare[..] else { return Err("use NAME FILE.char [variant=V] [palette=P] [SLOT=VALUE ...]".to_string()) };
            if used(name).is_ok() {
                return Err(format!("'{}' is there twice", name));
            }
            let sets = kv.iter().filter(|p| p.0 != "variant" && p.0 != "palette").map(|(k, v)| (k.to_string(), v.to_string())).collect();
            s.uses.push(Use { name: name.to_string(), file: file.to_string(), variant: get("variant").map(String::from), palette: get("palette").map(String::from), sets });
        }
        "ground" => {
            known(&["views"])?;
            let who = used(bare.first().ok_or("ground NAME [X0,Y0 X1,Y1] [views=A,B,...]")?)?;
            let area = match bare[1..] {
                [] => None,
                [a, b] => {
                    let (a, b) = (xy(a)?, xy(b)?);
                    Some([a.0, a.1, b.0, b.1])
                }
                _ => return Err("ground NAME [X0,Y0 X1,Y1] [views=A,B,...]".to_string()),
            };
            let views = get("views").map_or(vec![None], |v| v.split(',').map(view).collect());
            s.ground.push(Ground { who, views, area, line: n });
        }
        "put" | "actor" => {
            let put = words[0] == "put";
            known(if put { &["view", "clip", "shadow"] } else { &["shadow"] })?;
            let usage = if put { "put NAME X,Y [view=V|clip=C] [shadow=R] [flat] [mirror]" } else { "actor NAME X,Y [shadow=R] [mirror], then `play` lines" };
            let [name, at, ref flags @ ..] = bare[..] else { return Err(usage.to_string()) };
            if let Some(f) = flags.iter().find(|f| **f != "mirror" && !(put && **f == "flat")) {
                return Err(format!("unknown word '{}': {}", f, usage));
            }
            let look = match (get("view"), get("clip")) {
                (Some(_), Some(_)) => return Err("view= or clip=, not both".to_string()),
                (_, Some(c)) => Look::Beats(vec![Beat { clip: c.to_string(), times: None, ms: None, until: None, to: None }]),
                (v, None) if put => Look::Still(v.and_then(view)),
                _ => Look::Beats(Vec::new()),
            };
            let shadow = get("shadow").map(num).transpose()?;
            s.things.push(Thing { who: used(name)?, at: xy(at)?, look, flat: flags.contains(&"flat"), mirror: flags.contains(&"mirror"), shadow, up: 0.0, line: n });
            *acting = !put;
        }
        "effect" => {
            const USE: &str = "effect NAME CLIP X,Y at=MS [up=N] [mirror]";
            known(&["at", "up"])?;
            let (name, clip, foot, mirror) = match bare[..] {
                [n, c, p] => (n, c, p, false),
                [n, c, p, "mirror"] => (n, c, p, true),
                _ => return Err(USE.to_string()),
            };
            let at = num(get("at").ok_or(USE)?)?;
            if at < 0.0 {
                return Err("at is a time of the scene, 0 or more".to_string());
            }
            let look = Look::Once { clip: clip.to_string(), at };
            s.things.push(Thing { who: used(name)?, at: xy(foot)?, look, flat: false, mirror, shadow: None, up: get("up").map_or(Ok(0.0), num)?, line: n });
        }
        "shake" => {
            known(&["at", "by", "for"])?;
            let v = |k: &str, or: f64| get(k).map_or(Ok(or), num);
            let k = Shake { at: num(get("at").filter(|_| bare.is_empty()).ok_or("shake at=MS [by=PIXELS] [for=MS]")?)?, by: v("by", 2.0)?, ms: v("for", 200.0)? };
            if k.at < 0.0 || !(1.0..=20.0).contains(&k.by) || !(40.0..=5000.0).contains(&k.ms) {
                return Err("at is 0 or more, by from 1 to 20 pixels, for from 40 to 5000 ms".to_string());
            }
            s.shakes.push(k);
        }
        "play" => {
            const USE: &str = "play CLIP [times=N|for=MS|until=MS] [to=X,Y]";
            known(&["times", "for", "until", "to"])?;
            let [clip] = bare[..] else { return Err(USE.to_string()) };
            let Some(Thing { look: Look::Beats(b), .. }) = s.things.last_mut().filter(|_| was) else { return Err("play goes under an actor line".to_string()) };
            let times = get("times").map(|v| v.parse::<usize>().ok().filter(|n| (1..=1000).contains(n)).ok_or("times is a whole number from 1")).transpose()?;
            let ms = get("for").map(num).transpose()?;
            let until = get("until").map(num).transpose()?;
            if times.is_some() as u8 + ms.is_some() as u8 + until.is_some() as u8 > 1 {
                return Err("one of times=, for= and until=".to_string());
            }
            if ms.map_or(false, |v| v < 10.0) {
                return Err("for is in milliseconds, 10 or more".to_string());
            }
            b.push(Beat { clip: clip.to_string(), times, ms, until, to: get("to").map(xy).transpose()? });
            *acting = true;
        }
        "dusk" => {
            let [c] = bare[..] else { return Err("dusk #rrggbb".to_string()) };
            known(&[])?;
            s.dusk = Some(color(c)?);
        }
        "lamp" => {
            known(&["r"])?;
            let (at, c) = match bare[..] {
                [at] => (at, "#ffe2b0"),
                [at, c] => (at, c),
                _ => return Err("lamp X,Y r=R [#rrggbb]".to_string()),
            };
            let r = num(get("r").ok_or("lamp: r= is required")?)?;
            if r <= 0.0 {
                return Err("r is more than 0".to_string());
            }
            s.lamps.push(Lamp { at: xy(at)?, r, color: color(c)? });
        }
        k => return Err(format!("unknown line '{}' (scene, back, use, ground, put, actor, play, effect, shake, dusk, lamp)", k)),
    }
    Ok(())
}

/// `main` is the main drawing.
fn view(v: &str) -> Option<String> {
    (v != "main").then(|| v.to_string())
}

/// One picture of a thing from a time on: which (None: it is gone), and where its foot is.
struct Shown {
    from: f64,
    pic: Option<usize>,
    at: (f64, f64),
}

/// A thing ready to draw: its pictures with the foot's place on them, and when each shows.
struct Track {
    pics: Vec<(Frame, (i32, i32))>,
    shown: Vec<Shown>,
    /// When its beats are over; what it does last goes on.
    end: f64,
}

/// Where a sprite stands on its drawing: a model's `foot`, else the middle under its lowest pixel.
fn foot(s: &Sprite, main: &Frame) -> (i32, i32) {
    match &s.model {
        Some(m) => (m.foot.0.round() as i32, m.foot.1.round() as i32),
        None => {
            let low = (0..main.h).rev().find(|y| (0..main.w).any(|x| main.px[y * main.w + x].is_some())).unwrap_or(0);
            (main.w as i32 / 2, low as i32 + 1)
        }
    }
}

/// A clip's frames, and where the drawing's corner is on them.
type Drawn = (Vec<(f64, Frame)>, (i32, i32));

fn clip_of(t: &Thing, s: &Sprite, name: &str) -> Result<Drawn, String> {
    let Some(c) = s.clips.iter().find(|c| c.name == name) else {
        let has: Vec<&str> = s.clips.iter().map(|c| c.name.as_str()).collect();
        return Err(format!("{} has no clip '{}' (has: {})", t.who, name, has.join(", ")));
    };
    Ok((anim::render_clip(s, name)?, c.origin))
}

fn track(t: &Thing, s: &Sprite, till: f64) -> Result<Track, String> {
    let main = s.render(None, false)?;
    let stand = foot(s, &main);
    let turned = |f: Frame, at: (i32, i32)| if t.mirror { (crate::sprite::light::mirror(&f), (f.w as i32 - at.0, at.1)) } else { (f, at) };
    let beats = match &t.look {
        Look::Still(v) => {
            let f = if v.is_none() { main } else { s.render(v.as_deref(), false)? };
            return Ok(Track { pics: vec![turned(f, stand)], shown: vec![Shown { from: 0.0, pic: Some(0), at: t.at }], end: 0.0 });
        }
        Look::Once { clip, at } => {
            let (frames, origin) = clip_of(t, s, clip)?;
            let stand = (stand.0 + origin.0, stand.1 + origin.1);
            let (mut now, mut shown) = (*at, Vec::new());
            for (i, f) in frames.iter().enumerate() {
                shown.push(Shown { from: now, pic: Some(i), at: t.at });
                now += f.0;
            }
            shown.push(Shown { from: now, pic: None, at: t.at });
            return Ok(Track { pics: frames.into_iter().map(|(_, f)| turned(f, stand)).collect(), shown, end: now });
        }
        Look::Beats(b) if b.is_empty() => return Err("an actor needs a `play` line under it".to_string()),
        Look::Beats(b) => b,
    };
    let (mut pics, mut shown): (Vec<(Frame, (i32, i32))>, Vec<Shown>) = (Vec::new(), Vec::new());
    let mut first: HashMap<&str, (usize, Vec<f64>, bool)> = HashMap::new();
    let (mut now, mut at, mut end) = (0.0, t.at, 0.0);
    for (k, b) in beats.iter().enumerate() {
        if !first.contains_key(b.clip.as_str()) {
            let (frames, origin) = clip_of(t, s, &b.clip)?;
            let stand = (stand.0 + origin.0, stand.1 + origin.1);
            let from = pics.len();
            let ms = frames.iter().map(|f| f.0).collect();
            pics.extend(frames.into_iter().map(|(_, f)| turned(f, stand)));
            first.insert(&b.clip, (from, ms, s.clips.iter().any(|c| c.name == b.clip && c.looped)));
        }
        let (from, ms, looped) = &first[b.clip.as_str()];
        let once: f64 = ms.iter().sum::<f64>().max(1.0);
        let last = k + 1 == beats.len();
        let span = b.ms.or(b.until.map(|u| u - now));
        if span.map_or(false, |v| v < 10.0) {
            return Err(format!("{}: `play {}` starts at {:.0} ms, after its until=", t.who, b.clip, now));
        }
        let asked = span.unwrap_or(once * b.times.unwrap_or(1) as f64);
        // The last beat goes on: a loop round and round, another clip on its last picture.
        let endless = last && span.is_none() && b.times.is_none() && b.to.is_none();
        let long = if endless && *looped { (till - now).max(once) } else { asked };
        let (start, to) = (at, b.to.unwrap_or(at));
        let mut t0 = 0.0;
        'beat: loop {
            for (i, d) in ms.iter().enumerate() {
                if t0 >= long - 1e-6 {
                    break 'beat;
                }
                let e = t0 / long;
                shown.push(Shown { from: now + t0, pic: Some(from + i), at: (start.0 + (to.0 - start.0) * e, start.1 + (to.1 - start.1) * e) });
                t0 += d.max(1.0);
            }
            if span.is_some() && !*looped {
                break; // held on its last picture for the time that is left
            }
        }
        at = to;
        now += long;
        end = now - if endless && *looped { long - once } else { 0.0 };
    }
    Ok(Track { pics, shown, end })
}

/// The light at a place on the ground. On the ground itself (`rings`) it falls in rings, as light is
/// drawn by hand; what stands there is lit whole, in finer steps, so no ring cuts it in two.
fn light(s: &Scene, x: f64, y: f64, rings: bool) -> Rgb {
    let Some(dusk) = s.dusk else { return [255; 3] };
    let fall = |l: &Lamp| {
        let d = ((x - l.at.0) / l.r).hypot((y - l.at.1) / (l.r * 0.72));
        if rings {
            [(0.45, 1.0), (0.72, 0.66), (1.0, 0.33)].iter().find(|k| d < k.0).map_or(0.0, |k| k.1)
        } else {
            (((1.12 - d) * 1.5).clamp(0.0, 1.0) * 6.0).round() / 6.0
        }
    };
    s.lamps.iter().map(|l| (fall(l), l.color)).max_by(|a, b| a.0.total_cmp(&b.0)).map_or(dusk, |(k, c)| mix(dusk, c, k))
}

/// The scene's frames, each with its time in ms. `load` gives the sprite of a `use` line.
pub fn play(s: &Scene, load: &dyn Fn(&Use) -> Result<Sprite, String>) -> Result<Vec<(f64, Frame)>, String> {
    let mut sprites: HashMap<&str, Sprite> = HashMap::new();
    for u in &s.uses {
        sprites.insert(&u.name, load(u)?);
    }
    let on = |line: usize, e: String| format!("line {}: {}", line, e);
    let tracks = |till: f64| s.things.iter().map(|t| track(t, &sprites[t.who.as_str()], till).map_err(|e| on(t.line, e))).collect::<Result<Vec<_>, _>>();
    let mut all = tracks(0.0)?;
    let long = s.ms.unwrap_or_else(|| all.iter().map(|t| t.end).fold(0.0, f64::max)).max(100.0);
    if long > 120_000.0 {
        return Err("a scene is at most 120000 ms long".to_string());
    }
    all = tracks(long)?;

    // What never changes: the ground and what lies on it, each pixel with its light.
    let at = |x: i32, y: i32| light(s, x as f64 + 0.5, y as f64 + 0.5, true);
    let mut floor: Vec<(Rgb, Rgb)> = (0..s.w * s.h).map(|i| (s.back, at((i % s.w) as i32, (i / s.w) as i32))).collect();
    for g in &s.ground {
        let sp = &sprites[g.who.as_str()];
        let tiles = g.views.iter().map(|v| sp.render(v.as_deref(), false)).collect::<Result<Vec<_>, _>>().map_err(|e| on(g.line, e))?;
        let [x0, y0, x1, y1] = g.area.unwrap_or([0.0, 0.0, s.w as f64, s.h as f64]).map(|v| v.round() as i32);
        for y in y0.max(0)..y1.min(s.h as i32) {
            for x in x0.max(0)..x1.min(s.w as i32) {
                let (w, h) = (sp.w as i32, sp.h as i32);
                let t = &tiles[(anim::noise((x - x0) / w, (y - y0) / h) * tiles.len() as f64) as usize % tiles.len()];
                if let Some(c) = t.px[((y - y0) % h) as usize * t.w + ((x - x0) % w) as usize] {
                    floor[y as usize * s.w + x as usize].0 = c;
                }
            }
        }
    }
    let stamp = |out: &mut [(Rgb, Rgb)], t: &Thing, k: &Track, w: &Shown| {
        let Some((f, foot)) = w.pic.map(|i| &k.pics[i]) else { return };
        let glow = &sprites[t.who.as_str()].glow;
        let by = light(s, w.at.0, w.at.1, false);
        let (dx, dy) = (w.at.0.round() as i32 - foot.0, (w.at.1 - t.up).round() as i32 - foot.1);
        for (i, c) in f.px.iter().enumerate() {
            let (x, y) = ((i % f.w) as i32 + dx, (i / f.w) as i32 + dy);
            if let (Some(c), true) = (c, x >= 0 && y >= 0 && x < s.w as i32 && y < s.h as i32) {
                // What gives light itself keeps its colour; what lies flat is lit as the ground.
                let by = if glow.contains(c) { [255; 3] } else if t.flat { at(x, y) } else { by };
                out[y as usize * s.w + x as usize] = (*c, by);
            }
        }
    };
    for (t, k) in s.things.iter().zip(&all).filter(|t| t.0.flat) {
        stamp(&mut floor, t, k, &k.shown[0]);
    }

    let mut times: Vec<f64> = all.iter().flat_map(|t| t.shown.iter().map(|w| w.from)).chain(s.shakes.iter().flat_map(jumps)).filter(|t| *t < long).map(|t| (t / 10.0).round() * 10.0).collect();
    times.push(0.0);
    times.sort_by(f64::total_cmp);
    // Two changes nearer than a GIF's shortest frame are one.
    times.dedup_by(|b, a| *b - *a < 20.0);
    let mut out = Vec::with_capacity(times.len());
    for (i, &now) in times.iter().enumerate() {
        let next = times.get(i + 1).copied().unwrap_or(long);
        let mut px = floor.clone();
        let mut up: Vec<(&Thing, &Track, &Shown)> = s
            .things
            .iter()
            .zip(&all)
            .filter(|t| !t.0.flat)
            .filter_map(|(t, k)| Some((t, k, k.shown.iter().rev().find(|w| w.from < now + 10.0)?)))
            .collect();
        up.sort_by(|a, b| a.2.at.1.total_cmp(&b.2.at.1));
        for (t, _, w) in &up {
            let Some(r) = t.shadow else { continue };
            for y in 0..s.h {
                for x in 0..s.w {
                    if ((x as f64 + 0.5 - w.at.0.round()) / r).hypot((y as f64 + 0.5 - w.at.1.round()) / (r * 0.5)) < 1.0 {
                        let p = &mut px[y * s.w + x];
                        p.0 = shade(p.0);
                    }
                }
            }
        }
        for (t, k, w) in &up {
            stamp(&mut px, t, k, w);
        }
        let (dx, dy) = s.shakes.iter().map(|k| jolt(k, now)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        // Past the edge of a picture that jumped, its last pixels go on.
        let px = (0..s.w * s.h).map(|i| {
            let (x, y) = ((i % s.w) as i32 - dx, (i / s.w) as i32 - dy);
            let (c, by) = px[y.clamp(0, s.h as i32 - 1) as usize * s.w + x.clamp(0, s.w as i32 - 1) as usize];
            Some([0, 1, 2].map(|j| (c[j] as f64 * by[j] as f64 / 255.0).round() as u8))
        });
        out.push((next - now, Frame { w: s.w, h: s.h, px: px.collect() }));
    }
    Ok(out)
}

/// How long a shaking picture stays in one place.
const JUMP: f64 = 40.0;

/// When a shake moves the picture, its end too.
fn jumps(k: &Shake) -> Vec<f64> {
    let n = (k.ms / JUMP).ceil() as usize;
    (0..=n).map(|i| k.at + i as f64 * JUMP).collect()
}

/// How far the picture is from its place at a time: side to side, a little up and down, dying away.
fn jolt(k: &Shake, now: f64) -> (i32, i32) {
    let i = ((now + 10.0 - k.at) / JUMP).floor();
    let left = 1.0 - i * JUMP / k.ms;
    if i < 0.0 || left <= 0.0 {
        return (0, 0);
    }
    let by = (k.by * left).ceil() as i32;
    [(by, 0), (-by, by / 2), (by, -(by / 2)), (-by, 0)][i as usize % 4]
}

/// A colour in the shade of a figure: darker and a little bluer.
fn shade(c: Rgb) -> Rgb {
    mix(c, [10, 12, 26], 0.45)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOT: &str = "sprite dot 3x3\nregion a #ff0000\nregion b #00ff00\nrows\n...\n.a.\n.a.\nend\nview lit\n...\n.b.\n.b.\nend\nclip go loop\nframe 100\nframe 100\n  move all by=0,-1\nend\nclip fall\nframe 50\nframe 50\n  recolor a #0000ff\nend\ngroup all chars=ab\n";

    fn frames(text: &str) -> Result<Vec<(f64, Frame)>, String> {
        let load = |_: &Use| crate::sprite::format::parse(DOT, &|_: &str| Err("none".to_string()));
        play(&parse(text)?, &load)
    }

    fn find(f: &Frame, c: Rgb) -> Vec<(usize, usize)> {
        (0..f.px.len()).filter(|i| f.px[*i] == Some(c)).map(|i| (i % f.w, i / f.w)).collect()
    }

    #[test]
    fn a_thing_stands_on_its_foot_and_the_lower_one_is_in_front() {
        let f = frames("scene t 20x12\nuse d dot.char\nput d 5,8\nput d 5,7 view=lit\n").expect("plays");
        assert_eq!(f.len(), 1);
        assert_eq!(find(&f[0].1, [255, 0, 0]), [(5, 6), (5, 7)]);
        assert_eq!(find(&f[0].1, [0, 255, 0]), [(5, 5)]);
    }

    #[test]
    fn an_actor_walks_then_its_last_clip_stays() {
        let f = frames("scene t 30x12 ms=600\nuse d dot.char\nactor d 5,8\n  play go for=400 to=15,8\n  play fall\n").expect("plays");
        assert_eq!(f.iter().map(|x| x.0).sum::<f64>(), 600.0);
        let x: Vec<usize> = f.iter().take(4).map(|f| find(&f.1, [255, 0, 0])[0].0).collect();
        assert_eq!(x, [5, 8, 10, 13]);
        assert_eq!(find(&f.last().expect("frames").1, [0, 0, 255])[0].0, 15);
    }

    #[test]
    fn until_waits_on_the_scenes_clock() {
        let f = frames("scene t 30x12\nuse d dot.char\nactor d 5,8\n  play fall until=300\n  play go to=9,8\n").expect("plays");
        let blue = |f: &Frame| !find(f, [0, 0, 255]).is_empty();
        assert_eq!(f.iter().map(|x| (x.0, blue(&x.1))).collect::<Vec<_>>(), [(50.0, false), (250.0, true), (100.0, false), (100.0, false)]);
        let e = frames("scene t 30x12\nuse d dot.char\nactor d 5,8\n  play go times=3\n  play go until=300\n").err().expect("late");
        assert!(e.contains("starts at 600 ms"), "{}", e);
    }

    #[test]
    fn an_effect_shows_once_above_its_place() {
        let f = frames("scene t 30x20 ms=400\nuse d dot.char\neffect d fall 5,12 at=100 up=4\n").expect("plays");
        let seen: Vec<_> = f.iter().map(|x| (x.0, find(&x.1, [255, 0, 0]).len(), find(&x.1, [0, 0, 255]))).collect();
        assert_eq!(seen, [(100.0, 0, vec![]), (50.0, 2, vec![]), (50.0, 0, vec![(5, 6), (5, 7)]), (200.0, 0, vec![])]);
    }

    #[test]
    fn a_shake_dies_away_and_leaves_the_picture_in_place() {
        let f = frames("scene t 30x20 ms=400\nuse d dot.char\nput d 9,12\nshake at=100 by=3 for=160\n").expect("plays");
        let x: Vec<_> = f.iter().map(|x| (x.0, find(&x.1, [255, 0, 0])[0].0)).collect();
        assert_eq!(x, [(100.0, 9), (40.0, 12), (40.0, 6), (40.0, 11), (40.0, 8), (140.0, 9)]);
    }

    #[test]
    fn dusk_darkens_what_no_lamp_reaches() {
        let f = frames("scene t 40x12\nuse d dot.char\nput d 5,8\nput d 30,8\ndusk #808080\nlamp 5,8 r=8 #ffffff\n").expect("plays");
        assert_eq!(find(&f[0].1, [255, 0, 0]).len(), 2);
        assert_eq!(find(&f[0].1, [128, 0, 0]).len(), 2);
    }

    #[test]
    fn mistakes_name_their_line() {
        let e = |t: &str| frames(t).err().expect("fails");
        assert!(e("scene t 9x9\nput x 1,1\n").contains("line 2: no 'x' in use above (has: none)"));
        assert!(e("scene t 9x9\nuse d dot.char\nactor d 1,1\n  play run\n").contains("line 3: d has no clip 'run' (has: go, fall)"));
        assert!(e("scene t 9x9\nuse d dot.char\nactor d 1,1\n").contains("needs a `play` line"));
        assert!(e("scene t 9x9\nplay go\n").contains("line 2: play goes under an actor line"));
        assert!(e("use d dot.char\n").contains("the first line is `scene NAME WxH`"));
    }
}
