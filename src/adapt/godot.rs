// A Godot 4 `SpriteFrames` resource (`doug export --godot`): the trimmed sheet's frames as
// `AtlasTexture`s on its PNG (each piece's place in the cell kept as the margin, so every frame
// stands where it was drawn), one animation per clip with its loop and its durations in
// milliseconds (speed 1000), and as metadata what happens on the frames (`events`, `hitstop`) and
// where the drawing stands in the cell (`origin`). Read from the Aseprite JSON the sheet comes with.

use super::json::{self, Json};
use std::collections::HashMap;
use std::fmt::Write;

/// The `.tres` text for `sheet` (an Aseprite JSON of Doug's, trimmed or not); the PNG is named as
/// its `meta.image`, beside the resource.
pub fn sprite_frames(sheet: &Json) -> Result<String, String> {
    let bad = |what: &str| format!("--godot: the sheet has no {}", what);
    let meta = sheet.get("meta").ok_or_else(|| bad("meta"))?;
    let image = meta.get("image").and_then(|v| v.as_str()).ok_or_else(|| bad("meta.image"))?;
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
    let (mut events, mut stops) = (Vec::new(), Vec::new());
    for t in tags {
        let name = t.get("name").and_then(|v| v.as_str()).ok_or_else(|| bad("tag name"))?;
        let (from, to) = (num(t, "from") as usize, num(t, "to") as usize);
        // A tag that plays once carries `repeat`; one without loops.
        let looped = t.get("repeat").is_none();
        let mut list = Vec::new();
        let mut on: Vec<(String, Vec<usize>)> = Vec::new();
        let mut hold = Vec::new();
        for (k, i) in (from..=to.min(frames.len().saturating_sub(1))).enumerate() {
            let f = &frames[i];
            list.push(format!("{{\n\"duration\": {},\n\"texture\": SubResource(\"p{}\")\n}}", n(num(f, "duration")), piece[i]));
            for e in f.get("events").and_then(|v| v.as_arr()).unwrap_or(&[]).iter().filter_map(|e| e.as_str()) {
                match on.iter_mut().find(|(n, _)| n == e) {
                    Some((_, at)) => at.push(k),
                    None => on.push((e.to_string(), vec![k])),
                }
            }
            if let Some(ms) = f.get("hitstop").and_then(|v| v.as_f64()) {
                hold.push(format!("{}: {}", k, n(ms)));
            }
        }
        anims.push(format!("{{\n\"frames\": [{}],\n\"loop\": {},\n\"name\": &{},\n\"speed\": 1000.0\n}}", list.join(", "), looped, quoted(name)));
        let on: Vec<String> = on.iter().map(|(e, at)| format!("{}: [{}]", quoted(e), at.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", "))).collect();
        events.push(format!("{}: {{{}}}", quoted(name), on.join(", ")));
        if !hold.is_empty() {
            stops.push(format!("{}: {{{}}}", quoted(name), hold.join(", ")));
        }
    }
    // Where the drawing stands in the cell: the middle of its box's bottom.
    let bounds = meta.get("slices").and_then(|v| v.as_arr()).and_then(|s| s.first()).and_then(|s| s.get("keys")).and_then(|k| k.as_arr()).and_then(|k| k.first()).and_then(|k| k.get("bounds"));
    let [bx, by, bw, bh] = rect(bounds);
    let mut out = String::from("[gd_resource type=\"SpriteFrames\" format=3]\n\n");
    let _ = write!(out, "[ext_resource type=\"Texture2D\" path={} id=\"1\"]\n\n", quoted(image));
    out += &subs;
    let _ = write!(out, "[resource]\nanimations = [{}]\n", anims.join(", "));
    let _ = writeln!(out, "metadata/events = {{{}}}", events.join(", "));
    let _ = writeln!(out, "metadata/hitstop = {{{}}}", stops.join(", "));
    let _ = writeln!(out, "metadata/origin = Vector2({}, {})", n(bx + bw / 2.0), n(by + bh));
    Ok(out)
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
        let t = sprite_frames(&sheet).unwrap();
        assert!(t.starts_with("[gd_resource type=\"SpriteFrames\" format=3]"));
        assert!(t.contains("path=\"a b.png\""));
        assert_eq!(t.matches("type=\"AtlasTexture\"").count(), 2, "a held picture is one piece:\n{}", t);
        assert!(t.contains("region = Rect2(0.0, 0.0, 4.0, 5.0)\nmargin = Rect2(2.0, 3.0, 6.0, 7.0)"), "{}", t);
        assert!(t.contains("\"duration\": 60.0,\n\"texture\": SubResource(\"p0\")"));
        assert!(t.contains("\"loop\": false,\n\"name\": &\"light\"") && t.contains("\"loop\": true,\n\"name\": &\"idle\""));
        assert!(t.contains("metadata/events = {\"light\": {\"hit1\": [1], \"step\": [1]}, \"idle\": {\"step\": [0]}}"), "{}", t);
        assert!(t.contains("metadata/hitstop = {\"light\": {1: 90.0}}"));
        assert!(t.contains("metadata/origin = Vector2(5.0, 12.0)"));
    }
}
