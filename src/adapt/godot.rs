// A Godot 4 `SpriteFrames` resource (`doug export --godot`): the trimmed sheet's frames as
// `AtlasTexture`s on its PNG (each piece's place in the cell kept as the margin, so every frame
// stands where it was drawn), one animation per clip with its loop and its durations in
// milliseconds (speed 1000), and as metadata what happens on the frames (`events`, `hitstop`),
// where the character stands in the cell (`origin`: the ground between its feet when it has a
// model, else the drawing's bottom middle) and, when the JSON has them, each frame's named
// points, hit areas and their polygons (`points`, `areas`, `hulls`), in the cell's pixels. Read
// from the Aseprite JSON the sheet comes with; a sheet laid out as that one (normals, packed, a
// mask, effects) takes the same resource on its own image.

use super::json::{self, Json};

/// The version of what Doug writes for Godot (nodes, tracks, metadata and their units, as in
/// `docs/godot.md`): a change to what any of them means raises it, so a game's runtime script
/// (`doug godot-init`) older than its scenes says so instead of misreading them.
pub const FORMAT: u32 = 1;

/// The two lines every resource and scene carries: the format and the Doug that wrote it.
fn stamp() -> String {
    format!("metadata/doug_format = {}\nmetadata/doug_version = {}\n", FORMAT, quoted(env!("CARGO_PKG_VERSION")))
}
use std::collections::HashMap;
use std::fmt::Write;

/// The `.tres` text for `sheet` (an Aseprite JSON of Doug's, trimmed or not) on `image`, a PNG
/// beside the resource laid out as the sheet (`None`: its own, `meta.image`). `lean` leaves the
/// points, areas and hulls out (a scene beside it holds them as nodes).
pub fn sprite_frames(sheet: &Json, image: Option<&str>, lean: bool) -> Result<String, String> {
    let bad = |what: &str| format!("--godot: the sheet has no {}", what);
    let meta = sheet.get("meta").ok_or_else(|| bad("meta"))?;
    let image = match image {
        Some(i) => i,
        None => meta.get("image").and_then(|v| v.as_str()).ok_or_else(|| bad("meta.image"))?,
    };
    let frames = sheet.get("frames").and_then(|v| v.as_arr()).ok_or_else(|| bad("frames"))?;
    let tags = meta.get("frameTags").and_then(|v| v.as_arr()).ok_or_else(|| bad("frameTags"))?;
    let num = |v: &Json, k: &str| v.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0);
    let rect = |v: Option<&Json>| v.map_or([0.0; 4], |r| [num(r, "x"), num(r, "y"), num(r, "w"), num(r, "h")]);
    // Each frame's piece: one AtlasTexture per distinct region and margin.
    let mut subs = String::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut piece = Vec::with_capacity(frames.len());
    for f in frames {
        let [x, y, w, h] = rect(f.get("frame"));
        let [ox, oy, _, _] = rect(f.get("spriteSourceSize"));
        let cell = f.get("sourceSize").ok_or_else(|| bad("sourceSize"))?;
        let (cw, ch) = (num(cell, "w"), num(cell, "h"));
        let text = format!("region = Rect2({}, {}, {}, {})\nmargin = Rect2({}, {}, {}, {})\n", n(x), n(y), n(w), n(h), n(ox), n(oy), n(cw - w), n(ch - h));
        let k = seen.len();
        let id = *seen.entry(text.clone()).or_insert_with(|| {
            let _ = write!(subs, "[sub_resource type=\"AtlasTexture\" id=\"p{}\"]\natlas = ExtResource(\"1\")\n{}\n", k, text);
            k
        });
        piece.push(id);
    }
    let mut anims = Vec::new();
    let (mut events, mut stops, mut data) = (Vec::new(), Vec::new(), Vec::new());
    // Per clip, per frame: its points, areas and hulls, each a dictionary by name.
    let mut shapes: [(&str, Vec<String>, bool); 3] = [("points", Vec::new(), false), ("areas", Vec::new(), false), ("hulls", Vec::new(), false)];
    for t in tags {
        let name = t.get("name").and_then(|v| v.as_str()).ok_or_else(|| bad("tag name"))?;
        let (from, to) = (num(t, "from") as usize, num(t, "to") as usize);
        // A tag that plays once carries `repeat`; one without loops.
        let looped = t.get("repeat").is_none();
        let mut list = Vec::new();
        let mut on: Vec<(String, Vec<usize>)> = Vec::new();
        let mut hold = Vec::new();
        let (mut times, mut hits) = (Vec::new(), Vec::new());
        for (k, i) in (from..=to.min(frames.len().saturating_sub(1))).enumerate() {
            let f = &frames[i];
            list.push(format!("{{\n\"duration\": {},\n\"texture\": SubResource(\"p{}\")\n}}", n(num(f, "duration")), piece[i]));
            times.push(num(f, "duration"));
            hits.push(f.get("events").and_then(|v| v.as_arr()).unwrap_or(&[]).iter().any(|e| e.as_str().is_some_and(|e| e.starts_with("hit"))));
            for e in f.get("events").and_then(|v| v.as_arr()).unwrap_or(&[]).iter().filter_map(|e| e.as_str()) {
                match on.iter_mut().find(|(n, _)| n == e) {
                    Some((_, at)) => at.push(k),
                    None => on.push((e.to_string(), vec![k])),
                }
            }
            if let Some(ms) = f.get("hitstop").and_then(|v| v.as_f64()) {
                hold.push(format!("{}: {}", k, n(ms)));
            }
            for (key, out, any) in shapes.iter_mut() {
                let by = f.get(key).and_then(|v| v.as_obj()).unwrap_or(&[]);
                *any |= !by.is_empty();
                let one = by.iter().map(|(name, v)| format!("{}: {}", quoted(name), shape(key, v))).collect::<Vec<_>>().join(", ");
                if k == 0 {
                    out.push(format!("{}: [", quoted(name)));
                }
                let last = out.last_mut().expect("the clip's entry");
                let _ = write!(last, "{}{{{}}}", if k == 0 { "" } else { ", " }, one);
            }
        }
        for (_, out, _) in shapes.iter_mut() {
            if let Some(last) = out.last_mut().filter(|l| l.starts_with(&format!("{}: [", quoted(name)))) {
                last.push(']');
            }
        }
        anims.push(format!("{{\n\"frames\": [{}],\n\"loop\": {},\n\"name\": &{},\n\"speed\": 1000.0\n}}", list.join(", "), looped, quoted(name)));
        let on: Vec<String> = on.iter().map(|(e, at)| format!("{}: [{}]", quoted(e), at.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", "))).collect();
        events.push(format!("{}: {{{}}}", quoted(name), on.join(", ")));
        if !hold.is_empty() {
            stops.push(format!("{}: {{{}}}", quoted(name), hold.join(", ")));
        }
        // A blow's startup, active and recovery frames at 60 a second, as the sheet plays.
        if let Some((a, b, c)) = crate::sprite::anim::frame_data(&times, &hits) {
            data.push(format!("{}: Vector3i({}, {}, {})", quoted(name), a, b, c));
        }
    }
    let origin = origin(meta);
    let mut out = String::from("[gd_resource type=\"SpriteFrames\" format=3]\n\n");
    let _ = write!(out, "[ext_resource type=\"Texture2D\" path={} id=\"1\"]\n\n", quoted(image));
    out += &subs;
    let _ = write!(out, "[resource]\nanimations = [{}]\n", anims.join(", "));
    out += &stamp();
    let _ = writeln!(out, "metadata/events = {{{}}}", events.join(", "));
    let _ = writeln!(out, "metadata/hitstop = {{{}}}", stops.join(", "));
    if !data.is_empty() {
        let _ = writeln!(out, "metadata/frame_data = {{{}}}", data.join(", "));
    }
    let _ = writeln!(out, "metadata/origin = Vector2({}, {})", n(origin.0), n(origin.1));
    for (key, list, any) in &shapes {
        if *any && !lean {
            let _ = writeln!(out, "metadata/{} = {{{}}}", key, list.join(", "));
        }
    }
    Ok(out)
}

/// Where the character stands in the cell: the ground between its feet (the `ground` slice's
/// pivot, in its box), else the middle of the drawing box's bottom.
fn origin(meta: &Json) -> (f64, f64) {
    let num = |v: &Json, k: &str| v.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0);
    let key = |name: &str| meta.get("slices").and_then(|v| v.as_arr()).and_then(|s| s.iter().find(|s| s.get("name").and_then(|n| n.as_str()) == Some(name))).and_then(|s| s.get("keys")).and_then(|k| k.as_arr()).and_then(|k| k.first());
    let bounds = |k: &Json| k.get("bounds").map_or([0.0; 4], |r| [num(r, "x"), num(r, "y"), num(r, "w"), num(r, "h")]);
    let [bx, by, bw, bh] = key("drawing").map_or([0.0; 4], bounds);
    match key("ground") {
        Some(g) => {
            let [gx, gy, _, _] = bounds(g);
            let p = g.get("pivot").map_or((0.0, 0.0), |p| (num(p, "x"), num(p, "y")));
            (gx + p.0, gy + p.1)
        }
        None => (bx + bw / 2.0, by + bh),
    }
}

/// What a scene puts together (`doug export --scene`): the joints whose polygons hit (`--areas`)
/// and are hit (`--hurt`), and the named points (`--points`).
#[derive(Clone, Debug, Default)]
pub struct SceneOpts {
    pub hit: Vec<String>,
    pub hurt: Vec<String>,
    pub points: Vec<String>,
}

/// A node's name for a joint or point: Godot keeps `.`, `:`, `@`, `/`, `"` and `%` out of names,
/// so each becomes `_` (`hand.R` is the node `hand_R`).
pub fn node_name(s: &str) -> String {
    s.chars().map(|c| if ".:@/\"%".contains(c) { '_' } else { c }).collect()
}

/// The `.tscn` text of a ready character for `sheet` whose `SpriteFrames` is `frames` (a path
/// beside the scene): a `Node2D` root on the runtime script `res://addons/doug/doug_character.gd`,
/// `Sprite` (an `AnimatedSprite2D` the player steps, its cell's origin at 0,0), `Hitbox` and
/// `Hurtbox` (`Area2D`s, a `CollisionPolygon2D` a joint), `Points` (a `Marker2D` a point) and an
/// `AnimationPlayer` with an animation a clip: discrete tracks for the sprite's animation and
/// frame, each polygon, each point and each polygon's `disabled` (a hit polygon is on only on a
/// frame with a `hit` event, a hurt one on every frame it has 3 corners or more), and a method
/// track calling `_doug_event(name, frame)` on each event. The hit-stops are the root's
/// `metadata/hitstop` (`{clip: {frame: ms}}`): the game freezes on contact, not the scene.
pub fn scene(sheet: &Json, frames: &str, o: &SceneOpts) -> Result<String, String> {
    let bad = |what: &str| format!("--scene: the sheet has no {}", what);
    let meta = sheet.get("meta").ok_or_else(|| bad("meta"))?;
    let all = sheet.get("frames").and_then(|v| v.as_arr()).ok_or_else(|| bad("frames"))?;
    let tags = meta.get("frameTags").and_then(|v| v.as_arr()).ok_or_else(|| bad("frameTags"))?;
    let num = |v: &Json, k: &str| v.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0);
    let (ox, oy) = origin(meta);
    // Seconds, kept to the microsecond.
    let secs = |ms: f64| json::num((ms * 1000.0).round() / 1e6);
    let xy = |p: &Json| {
        let v = p.as_arr().unwrap_or(&[]);
        let at = |i: usize| v.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0);
        // To the tenth of a pixel, as the sheet has them.
        (((at(0) - ox) * 10.0).round() / 10.0, ((at(1) - oy) * 10.0).round() / 10.0)
    };
    let poly = |f: &Json, key: &str, joint: &str| -> Vec<(f64, f64)> { f.get(key).and_then(|h| h.get(joint)).and_then(|v| v.as_arr()).unwrap_or(&[]).iter().map(xy).collect() };
    let packed = |p: &[(f64, f64)]| format!("PackedVector2Array({})", p.iter().map(|(x, y)| format!("{}, {}", n(*x), n(*y))).collect::<Vec<_>>().join(", "));
    let mut subs = String::new();
    let mut lib = Vec::new();
    let mut stops = Vec::new();
    let mut first = None;
    for (a, t) in tags.iter().enumerate() {
        let name = t.get("name").and_then(|v| v.as_str()).ok_or_else(|| bad("tag name"))?;
        first.get_or_insert(name);
        let (from, to) = (num(t, "from") as usize, (num(t, "to") as usize).min(all.len().saturating_sub(1)));
        let fs: Vec<&Json> = all.get(from..=to).unwrap_or(&[]).iter().collect();
        let mut times = Vec::with_capacity(fs.len());
        let mut at = 0.0;
        for f in &fs {
            times.push(at);
            at += num(f, "duration");
        }
        let events = |f: &Json| f.get("events").and_then(|v| v.as_arr()).unwrap_or(&[]).iter().filter_map(|e| e.as_str().map(|e| e.to_string())).collect::<Vec<_>>();
        let hits: Vec<bool> = fs.iter().map(|f| events(f).iter().any(|e| e.starts_with("hit"))).collect();
        let mut tracks: Vec<(String, Vec<(usize, String)>)> = Vec::new();
        let every = |v: &dyn Fn(usize, &Json) -> String| fs.iter().enumerate().map(|(k, f)| (k, v(k, f))).collect::<Vec<_>>();
        tracks.push(("Sprite:animation".into(), vec![(0, format!("&{}", quoted(name)))]));
        tracks.push(("Sprite:frame".into(), every(&|k, _| k.to_string())));
        // The hit polygons are `hulls`; the hurt ones `hurtHulls` (the body without the weapon).
        for (group, joints, hit, key) in [("Hitbox", &o.hit, true, "hulls"), ("Hurtbox", &o.hurt, false, "hurtHulls")] {
            for j in joints {
                let path = format!("{}/{}", group, node_name(j));
                let shapes: Vec<Vec<(f64, f64)>> = fs.iter().map(|f| poly(f, key, j)).collect();
                tracks.push((format!("{}:polygon", path), shapes.iter().enumerate().map(|(k, p)| (k, packed(if p.len() >= 3 { p } else { &[] }))).collect()));
                tracks.push((format!("{}:disabled", path), shapes.iter().enumerate().map(|(k, p)| (k, (p.len() < 3 || (hit && !hits[k])).to_string())).collect()));
            }
        }
        for pt in &o.points {
            // A frame without the point keeps where it was.
            let keys: Vec<(usize, String)> = fs.iter().enumerate().filter_map(|(k, f)| f.get("points").and_then(|p| p.get(pt)).map(|p| (k, format!("Vector2({}, {})", n(xy(p).0), n(xy(p).1))))).collect();
            if !keys.is_empty() {
                tracks.push((format!("Points/{}:position", node_name(pt)), keys));
            }
        }
        let id = format!("Animation_{}", a);
        let _ = writeln!(subs, "[sub_resource type=\"Animation\" id=\"{}\"]", id);
        let _ = writeln!(subs, "resource_name = {}", quoted(name));
        let _ = writeln!(subs, "length = {}", secs(at.max(1.0)));
        if t.get("repeat").is_none() {
            let _ = writeln!(subs, "loop_mode = 1");
        }
        let mut i = 0;
        for (path, keys) in &tracks {
            let _ = write!(subs, "tracks/{i}/type = \"value\"\ntracks/{i}/imported = false\ntracks/{i}/enabled = true\ntracks/{i}/path = NodePath({})\ntracks/{i}/interp = 0\ntracks/{i}/loop_wrap = true\n", quoted(path), i = i);
            let ts: Vec<String> = keys.iter().map(|(k, _)| secs(times[*k])).collect();
            let _ = write!(
                subs,
                "tracks/{}/keys = {{\n\"times\": PackedFloat32Array({}),\n\"transitions\": PackedFloat32Array({}),\n\"update\": 1,\n\"values\": [{}]\n}}\n",
                i,
                ts.join(", "),
                vec!["1"; ts.len()].join(", "),
                keys.iter().map(|(_, v)| v.as_str()).collect::<Vec<_>>().join(", ")
            );
            i += 1;
        }
        let calls: Vec<(usize, String)> = fs.iter().enumerate().flat_map(|(k, f)| events(f).into_iter().map(move |e| (k, e))).collect();
        if !calls.is_empty() {
            let _ = write!(subs, "tracks/{i}/type = \"method\"\ntracks/{i}/imported = false\ntracks/{i}/enabled = true\ntracks/{i}/path = NodePath(\".\")\ntracks/{i}/interp = 0\ntracks/{i}/loop_wrap = true\n", i = i);
            let _ = write!(
                subs,
                "tracks/{}/keys = {{\n\"times\": PackedFloat32Array({}),\n\"transitions\": PackedFloat32Array({}),\n\"values\": [{}]\n}}\n",
                i,
                calls.iter().map(|(k, _)| secs(times[*k])).collect::<Vec<_>>().join(", "),
                vec!["1"; calls.len()].join(", "),
                calls.iter().map(|(k, e)| format!("{{\n\"args\": [&{}, {}],\n\"method\": &\"_doug_event\"\n}}", quoted(e), k)).collect::<Vec<_>>().join(", ")
            );
        }
        subs.push('\n');
        lib.push(format!("&{}: SubResource(\"{}\")", quoted(name), id));
        let hold: Vec<String> = fs.iter().enumerate().filter_map(|(k, f)| f.get("hitstop").and_then(|v| v.as_f64()).map(|ms| format!("{}: {}", k, n(ms)))).collect();
        if !hold.is_empty() {
            stops.push(format!("{}: {{{}}}", quoted(name), hold.join(", ")));
        }
    }
    let root = meta.get("layers").and_then(|v| v.as_arr()).and_then(|l| l.first()).and_then(|l| l.get("name")).and_then(|v| v.as_str()).unwrap_or("character");
    let mut out = String::from("[gd_scene format=3]\n\n");
    out += "[ext_resource type=\"Script\" path=\"res://addons/doug/doug_character.gd\" id=\"1\"]\n";
    let _ = write!(out, "[ext_resource type=\"SpriteFrames\" path={} id=\"2\"]\n\n", quoted(frames));
    out += &subs;
    let _ = write!(out, "[sub_resource type=\"AnimationLibrary\" id=\"AnimationLibrary_0\"]\n_data = {{\n{}\n}}\n\n", lib.join(",\n"));
    let _ = write!(out, "[node name={} type=\"Node2D\"]\nscript = ExtResource(\"1\")\nmetadata/hitstop = {{{}}}\n{}\n", quoted(&node_name(root)), stops.join(", "), stamp());
    let _ = write!(out, "[node name=\"Sprite\" type=\"AnimatedSprite2D\" parent=\".\"]\nsprite_frames = ExtResource(\"2\")\n");
    if let Some(f) = first {
        let _ = writeln!(out, "animation = &{}", quoted(f));
    }
    let _ = write!(out, "centered = false\noffset = Vector2({}, {})\n\n", n(-ox), n(-oy));
    for (group, joints) in [("Hitbox", &o.hit), ("Hurtbox", &o.hurt)] {
        let _ = write!(out, "[node name=\"{}\" type=\"Area2D\" parent=\".\"]\n\n", group);
        for j in joints {
            let _ = write!(out, "[node name={} type=\"CollisionPolygon2D\" parent=\"{}\"]\ndisabled = true\n\n", quoted(&node_name(j)), group);
        }
    }
    out += "[node name=\"Points\" type=\"Node2D\" parent=\".\"]\n\n";
    for pt in &o.points {
        let _ = write!(out, "[node name={} type=\"Marker2D\" parent=\"Points\"]\n\n", quoted(&node_name(pt)));
    }
    let _ = write!(out, "[node name=\"AnimationPlayer\" type=\"AnimationPlayer\" parent=\".\"]\ncallback_mode_process = 0\nlibraries/ = SubResource(\"AnimationLibrary_0\")\n");
    Ok(out)
}

/// A frame's point (`Vector2`), a joint's capsules (`[x0, y0, x1, y1, r]` each, as
/// `PackedFloat32Array`s) or its polygon (`PackedVector2Array`), as Godot writes them.
fn shape(key: &str, v: &Json) -> String {
    let nums = |v: &Json| v.as_arr().unwrap_or(&[]).iter().map(|x| n(x.as_f64().unwrap_or(0.0))).collect::<Vec<_>>();
    let items = v.as_arr().unwrap_or(&[]);
    match key {
        "points" => format!("Vector2({})", nums(v).join(", ")),
        "areas" => format!("[{}]", items.iter().map(|c| format!("PackedFloat32Array({})", nums(c).join(", "))).collect::<Vec<_>>().join(", ")),
        _ => format!("PackedVector2Array({})", items.iter().map(|p| nums(p).join(", ")).collect::<Vec<_>>().join(", ")),
    }
}

/// A number as Godot writes it: whole numbers with `.0`.
fn n(v: f64) -> String {
    let s = json::num(v);
    if s.contains('.') || s.contains('e') { s } else { s + ".0" }
}

fn quoted(s: &str) -> String {
    let mut out = String::new();
    json::put_str(&mut out, s);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trimmed_sheet_becomes_frames_on_atlas_pieces_with_its_loops_events_and_holds() {
        let sheet = json::parse(
            r#"{"frames": [
            {"frame": {"x": 0, "y": 0, "w": 4, "h": 5}, "spriteSourceSize": {"x": 2, "y": 3, "w": 4, "h": 5}, "sourceSize": {"w": 10, "h": 12}, "duration": 30},
            {"frame": {"x": 0, "y": 0, "w": 4, "h": 5}, "spriteSourceSize": {"x": 2, "y": 3, "w": 4, "h": 5}, "sourceSize": {"w": 10, "h": 12}, "duration": 60, "events": ["hit1", "step"], "hitstop": 90},
            {"frame": {"x": 4, "y": 0, "w": 3, "h": 2}, "spriteSourceSize": {"x": 0, "y": 0, "w": 3, "h": 2}, "sourceSize": {"w": 10, "h": 12}, "duration": 50, "events": ["step"]}],
            "meta": {"image": "a b.png", "frameTags": [{"name": "light", "from": 0, "to": 1, "repeat": "1"}, {"name": "idle", "from": 2, "to": 2}],
            "slices": [{"name": "drawing", "keys": [{"frame": 0, "bounds": {"x": 1, "y": 0, "w": 8, "h": 12}}]}]}}"#,
        )
        .unwrap();
        let t = sprite_frames(&sheet, None, false).unwrap();
        assert!(t.starts_with("[gd_resource type=\"SpriteFrames\" format=3]"));
        assert!(t.contains("path=\"a b.png\""));
        assert_eq!(t.matches("type=\"AtlasTexture\"").count(), 2, "a held picture is one piece:\n{}", t);
        assert!(t.contains("region = Rect2(0.0, 0.0, 4.0, 5.0)\nmargin = Rect2(2.0, 3.0, 6.0, 7.0)"), "{}", t);
        assert!(t.contains("\"duration\": 60.0,\n\"texture\": SubResource(\"p0\")"));
        assert!(t.contains("\"loop\": false,\n\"name\": &\"light\"") && t.contains("\"loop\": true,\n\"name\": &\"idle\""));
        assert!(t.contains("metadata/events = {\"light\": {\"hit1\": [1], \"step\": [1]}, \"idle\": {\"step\": [0]}}"), "{}", t);
        assert!(t.contains("metadata/hitstop = {\"light\": {1: 90.0}}"));
        assert!(t.contains("metadata/frame_data = {\"light\": Vector3i("), "{}", t);
        assert!(t.contains("metadata/origin = Vector2(5.0, 12.0)"));
        assert!(t.contains(&format!("metadata/doug_format = {}\nmetadata/doug_version = \"{}\"", FORMAT, env!("CARGO_PKG_VERSION"))));
        assert!(!t.contains("metadata/points"), "no points asked, none written");
        assert!(sprite_frames(&sheet, Some("a b_n.png"), false).unwrap().contains("path=\"a b_n.png\""), "a sheet laid out as it takes its frames");
    }

    #[test]
    fn a_scene_has_an_animation_a_clip_and_its_polygons_less_the_origin() {
        let sheet = json::parse(
            r#"{"frames": [
            {"frame": {"x": 0, "y": 0, "w": 10, "h": 12}, "spriteSourceSize": {"x": 0, "y": 0, "w": 10, "h": 12}, "sourceSize": {"w": 10, "h": 12}, "duration": 100,
             "points": {"tip": [7, 3]}, "hulls": {"hand.R": [[6, 2], [9, 2], [9, 5]]}, "hurtHulls": {"chest": [[2, 4], [6, 4], [6, 10], [2, 10]]}},
            {"frame": {"x": 0, "y": 0, "w": 10, "h": 12}, "spriteSourceSize": {"x": 0, "y": 0, "w": 10, "h": 12}, "sourceSize": {"w": 10, "h": 12}, "duration": 50, "events": ["hit"], "hitstop": 70,
             "points": {"tip": [8, 3]}, "hulls": {"hand.R": [[7, 2], [10, 2], [10, 5]]}, "hurtHulls": {"chest": [[2, 4], [6, 4]]}},
            {"frame": {"x": 0, "y": 0, "w": 10, "h": 12}, "spriteSourceSize": {"x": 0, "y": 0, "w": 10, "h": 12}, "sourceSize": {"w": 10, "h": 12}, "duration": 40}],
            "meta": {"image": "a.png", "layers": [{"name": "duelist"}], "frameTags": [{"name": "lunge", "from": 0, "to": 1, "repeat": "1"}, {"name": "idle", "from": 2, "to": 2}],
            "slices": [{"name": "drawing", "keys": [{"frame": 0, "bounds": {"x": 0, "y": 0, "w": 10, "h": 12}}]},
                       {"name": "ground", "keys": [{"frame": 0, "bounds": {"x": 0, "y": 0, "w": 10, "h": 12}, "pivot": {"x": 5, "y": 10}}]}]}}"#,
        )
        .unwrap();
        let o = SceneOpts { hit: vec!["hand.R".into()], hurt: vec!["chest".into()], points: vec!["tip".into()] };
        let t = scene(&sheet, "duelist.tres", &o).unwrap();
        assert_eq!(t.matches("[sub_resource type=\"Animation\"").count(), 2, "an animation a clip");
        assert!(t.contains("[ext_resource type=\"SpriteFrames\" path=\"duelist.tres\" id=\"2\"]"));
        assert!(t.contains("offset = Vector2(-5.0, -10.0)"), "the cell's origin at 0,0");
        // Node names keep Godot's rules: hand.R is hand_R.
        assert!(t.contains("[node name=\"hand_R\" type=\"CollisionPolygon2D\" parent=\"Hitbox\"]"));
        assert!(t.contains("[node name=\"chest\" type=\"CollisionPolygon2D\" parent=\"Hurtbox\"]"));
        // Frame 1's hand: the hull less the origin (5, 10); keyed at 0.1 s.
        assert!(t.contains("PackedVector2Array(2.0, -8.0, 5.0, -8.0, 5.0, -5.0)"), "{}", t);
        assert!(t.contains("\"times\": PackedFloat32Array(0, 0.1)"));
        let track = |path: &str| {
            let at = t.find(&format!("NodePath(\"{}\")", path)).unwrap_or_else(|| panic!("no track {}", path));
            let v = &t[at..];
            v[v.find("\"values\": [").unwrap() + 11..v.find("]\n}").unwrap()].to_string()
        };
        assert_eq!(track("Hitbox/hand_R:disabled"), "true, false", "the hit polygon is on on the hit frame only");
        assert_eq!(track("Hurtbox/chest:disabled"), "false, true", "two corners are no polygon: off");
        assert_eq!(track("Points/tip:position"), "Vector2(2.0, -7.0), Vector2(3.0, -7.0)");
        assert!(t.contains("\"args\": [&\"hit\", 1],\n\"method\": &\"_doug_event\""));
        assert!(t.contains("metadata/hitstop = {\"lunge\": {1: 70.0}}"));
        assert!(t.contains("callback_mode_process = 0"), "stepped on the physics tick");
        assert!(t.contains(&format!("metadata/doug_format = {}", FORMAT)), "the root says its format");
        assert_eq!(t.matches("loop_mode = 1").count(), 1, "only the clip without repeat loops");
        // The lean resource beside it leaves out what the scene holds.
        let lean = sprite_frames(&sheet, None, true).unwrap();
        assert!(!lean.contains("metadata/points") && !lean.contains("metadata/hulls") && lean.contains("metadata/origin"));
        assert!(sprite_frames(&sheet, None, false).unwrap().contains("metadata/hulls"));
    }

    #[test]
    fn the_runtime_script_reads_the_format_doug_writes() {
        let script = include_str!("../../godot/addons/doug/doug_character.gd");
        assert!(script.contains(&format!("const FORMAT := {}\n", FORMAT)), "raise FORMAT in doug_character.gd with the one in godot.rs");
    }

    #[test]
    fn a_ground_slice_puts_the_origin_on_its_pivot() {
        let sheet = json::parse(
            r#"{"frames": [{"frame": {"x": 0, "y": 0, "w": 10, "h": 12}, "spriteSourceSize": {"x": 0, "y": 0, "w": 10, "h": 12}, "sourceSize": {"w": 10, "h": 12}, "duration": 30}],
            "meta": {"image": "a.png", "frameTags": [{"name": "idle", "from": 0, "to": 0}],
            "slices": [{"name": "drawing", "keys": [{"frame": 0, "bounds": {"x": 1, "y": 2, "w": 8, "h": 10}}]},
                       {"name": "ground", "keys": [{"frame": 0, "bounds": {"x": 1, "y": 2, "w": 8, "h": 10}, "pivot": {"x": 4, "y": 7.5}}]}]}}"#,
        )
        .unwrap();
        // The pivot is in the slice's box: 1 + 4, 2 + 7.5; without the slice, 5, 12.
        assert!(sprite_frames(&sheet, None, false).unwrap().contains("metadata/origin = Vector2(5.0, 9.5)"));
    }

    #[test]
    fn points_areas_and_hulls_go_per_clip_per_frame() {
        let sheet = json::parse(
            r#"{"frames": [
            {"frame": {"x": 0, "y": 0, "w": 4, "h": 5}, "spriteSourceSize": {"x": 0, "y": 0, "w": 4, "h": 5}, "sourceSize": {"w": 4, "h": 5}, "duration": 30,
             "points": {"tip": [1.5, 2]}, "areas": {"hand": [[0, 1, 3, 1, 0.5]]}, "hulls": {"hand": [[0, 0], [3, 0], [3, 2]]}},
            {"frame": {"x": 0, "y": 0, "w": 4, "h": 5}, "spriteSourceSize": {"x": 0, "y": 0, "w": 4, "h": 5}, "sourceSize": {"w": 4, "h": 5}, "duration": 30}],
            "meta": {"image": "a.png", "frameTags": [{"name": "hit", "from": 0, "to": 1}, {"name": "rest", "from": 1, "to": 1}]}}"#,
        )
        .unwrap();
        let t = sprite_frames(&sheet, None, false).unwrap();
        assert!(t.contains("metadata/points = {\"hit\": [{\"tip\": Vector2(1.5, 2.0)}, {}], \"rest\": [{}]}"), "{}", t);
        assert!(t.contains("metadata/areas = {\"hit\": [{\"hand\": [PackedFloat32Array(0.0, 1.0, 3.0, 1.0, 0.5)]}, {}], \"rest\": [{}]}"), "{}", t);
        assert!(t.contains("metadata/hulls = {\"hit\": [{\"hand\": PackedVector2Array(0.0, 0.0, 3.0, 0.0, 3.0, 2.0)}, {}], \"rest\": [{}]}"), "{}", t);
    }
}
