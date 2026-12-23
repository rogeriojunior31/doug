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
use std::collections::HashMap;
use std::fmt::Write;

/// The `.tres` text for `sheet` (an Aseprite JSON of Doug's, trimmed or not) on `image`, a PNG
/// beside the resource laid out as the sheet (`None`: its own, `meta.image`).
pub fn sprite_frames(sheet: &Json, image: Option<&str>) -> Result<String, String> {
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
    // Where the character stands in the cell: the ground between its feet (the `ground` slice's
    // pivot, in its box), else the middle of the drawing box's bottom.
    let key = |name: &str| meta.get("slices").and_then(|v| v.as_arr()).and_then(|s| s.iter().find(|s| s.get("name").and_then(|n| n.as_str()) == Some(name))).and_then(|s| s.get("keys")).and_then(|k| k.as_arr()).and_then(|k| k.first());
    let [bx, by, bw, bh] = rect(key("drawing").and_then(|k| k.get("bounds")));
    let origin = match key("ground") {
        Some(g) => {
            let [gx, gy, _, _] = rect(g.get("bounds"));
            let p = g.get("pivot").map_or((0.0, 0.0), |p| (num(p, "x"), num(p, "y")));
            (gx + p.0, gy + p.1)
        }
        None => (bx + bw / 2.0, by + bh),
    };
    let mut out = String::from("[gd_resource type=\"SpriteFrames\" format=3]\n\n");
    let _ = write!(out, "[ext_resource type=\"Texture2D\" path={} id=\"1\"]\n\n", quoted(image));
    out += &subs;
    let _ = write!(out, "[resource]\nanimations = [{}]\n", anims.join(", "));
    let _ = writeln!(out, "metadata/events = {{{}}}", events.join(", "));
    let _ = writeln!(out, "metadata/hitstop = {{{}}}", stops.join(", "));
    if !data.is_empty() {
        let _ = writeln!(out, "metadata/frame_data = {{{}}}", data.join(", "));
    }
    let _ = writeln!(out, "metadata/origin = Vector2({}, {})", n(origin.0), n(origin.1));
    for (key, list, any) in &shapes {
        if *any {
            let _ = writeln!(out, "metadata/{} = {{{}}}", key, list.join(", "));
        }
    }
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
        let t = sprite_frames(&sheet, None).unwrap();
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
        assert!(!t.contains("metadata/points"), "no points asked, none written");
        assert!(sprite_frames(&sheet, Some("a b_n.png")).unwrap().contains("path=\"a b_n.png\""), "a sheet laid out as it takes its frames");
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
        assert!(sprite_frames(&sheet, None).unwrap().contains("metadata/origin = Vector2(5.0, 9.5)"));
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
        let t = sprite_frames(&sheet, None).unwrap();
        assert!(t.contains("metadata/points = {\"hit\": [{\"tip\": Vector2(1.5, 2.0)}, {}], \"rest\": [{}]}"), "{}", t);
        assert!(t.contains("metadata/areas = {\"hit\": [{\"hand\": [PackedFloat32Array(0.0, 1.0, 3.0, 1.0, 0.5)]}, {}], \"rest\": [{}]}"), "{}", t);
        assert!(t.contains("metadata/hulls = {\"hit\": [{\"hand\": PackedVector2Array(0.0, 0.0, 3.0, 0.0, 3.0, 2.0)}, {}], \"rest\": [{}]}"), "{}", t);
    }
}
