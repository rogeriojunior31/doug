// `doug mcp`: Doug as a Model Context Protocol server on stdio, so an AI agent draws in one call
// per step: it writes or edits a `.char`, calls `render`, and gets back the picture itself (an
// image block, scaled to read), with the file's authoring mistakes and the artist's lint findings
// as data beside it. Like cli.rs it reads and writes files; the sprite core stays pure.
//
// Transport: one JSON-RPC 2.0 message per line on stdin and stdout; nothing else is written to
// stdout. Both the `initialize` handshake (protocol 2024-11-05 to 2025-11-25) and the stateless
// 2026-07-28 revision (`server/discover`, `resultType`) are answered.

use crate::adapt::json::{self, Json};
use crate::sprite::{self, Frame, Sprite};
use std::io::{BufRead, Write};
use std::path::PathBuf;

const LATEST: &str = "2026-07-28";
/// Versions with the `initialize` handshake, newest first.
const HANDSHAKE: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Doug draws pixel-art characters and their animations from plain-text .char files \
(a grid of region chars, one per pixel; ramps of colours; a rig; clips of key poses). The loop: write or edit the \
.char file, call `render` and look at the picture, fix what `problems` and `lint` report, repeat. Start from a \
template (`slots`, then `new`) or from the starter (resource doug://skill/starter/goblin.char, with its style \
doug://skill/vults.style beside it). Read doug://skill/SKILL.md for the workflow and doug://docs/sprites.md for every line. \
Paths are relative to the server's working directory; absolute paths are safest.";

/// Runs the server until stdin closes.
pub fn serve() -> Result<(), String> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| format!("stdin: {}", e))?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle_line(&line) {
            stdout.write_all(reply.as_bytes()).and_then(|_| stdout.write_all(b"\n")).and_then(|_| stdout.flush()).map_err(|e| format!("stdout: {}", e))?;
        }
    }
    Ok(())
}

/// The reply to one line (None for a notification).
pub fn handle_line(line: &str) -> Option<String> {
    let msg = match json::parse(line) {
        Ok(m) => m,
        Err(e) => return Some(json::write(&error(Json::Null, -32700, &format!("parse error: {}", e)))),
    };
    // A batch (2025-03-26) is answered as one array.
    if let Some(items) = msg.as_arr() {
        let replies: Vec<Json> = items.iter().filter_map(handle).collect();
        return if replies.is_empty() { None } else { Some(json::write(&Json::Arr(replies))) };
    }
    handle(&msg).map(|r| json::write(&r))
}

fn handle(msg: &Json) -> Option<Json> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Json::Obj(vec![]));
    let id = match id {
        Some(id) => id,
        None => return None, // a notification (notifications/initialized, cancelled ...)
    };
    let result = match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(|v| v.as_str()).unwrap_or(HANDSHAKE[0]);
            let v = if HANDSHAKE.contains(&asked) { asked } else { HANDSHAKE[0] };
            Ok(obj(vec![
                ("protocolVersion", s(v)),
                ("capabilities", capabilities()),
                ("serverInfo", server_info()),
                ("instructions", s(INSTRUCTIONS)),
            ]))
        }
        "server/discover" => {
            let mut versions = vec![s(LATEST)];
            versions.extend(HANDSHAKE.iter().map(|v| s(v)));
            Ok(obj(vec![
                ("supportedVersions", Json::Arr(versions)),
                ("capabilities", capabilities()),
                ("_meta", obj(vec![("io.modelcontextprotocol/serverInfo", server_info())])),
                ("instructions", s(INSTRUCTIONS)),
                ("ttlMs", n(3_600_000.0)),
                ("cacheScope", s("public")),
            ]))
        }
        "ping" => Ok(obj(vec![])),
        "tools/list" => Ok(obj(vec![("tools", Json::Arr(tools())), ("ttlMs", n(3_600_000.0)), ("cacheScope", s("public"))])),
        "tools/call" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let args = params.get("arguments").cloned().unwrap_or(Json::Obj(vec![]));
            if !tools().iter().any(|t| t.get("name").and_then(|n| n.as_str()) == Some(name.as_str())) {
                Err((-32602, format!("unknown tool '{}'", name)))
            } else {
                Ok(match call(&name, &args) {
                    Ok(content) => content,
                    Err(e) => obj(vec![("content", Json::Arr(vec![text(&format!("error: {}", e))])), ("isError", Json::Bool(true))]),
                })
            }
        }
        "resources/list" => Ok(obj(vec![
            ("resources", Json::Arr(RESOURCES.iter().map(|r| obj(vec![("uri", s(r.0)), ("name", s(r.1)), ("mimeType", s("text/plain"))])).collect())),
            ("ttlMs", n(3_600_000.0)),
            ("cacheScope", s("public")),
        ])),
        "resources/read" => {
            let uri = params.get("uri").and_then(|v| v.as_str()).unwrap_or("");
            match RESOURCES.iter().find(|r| r.0 == uri) {
                Some(r) => Ok(obj(vec![
                    ("contents", Json::Arr(vec![obj(vec![("uri", s(r.0)), ("mimeType", s("text/plain")), ("text", s(r.2))])])),
                    ("ttlMs", n(3_600_000.0)),
                    ("cacheScope", s("public")),
                ])),
                None => Err((-32602, format!("no resource '{}'", uri))),
            }
        }
        "resources/templates/list" => Ok(obj(vec![("resourceTemplates", Json::Arr(vec![])), ("ttlMs", n(3_600_000.0)), ("cacheScope", s("public"))])),
        "prompts/list" => Ok(obj(vec![("prompts", Json::Arr(prompts())), ("ttlMs", n(3_600_000.0)), ("cacheScope", s("public"))])),
        "prompts/get" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(Json::Obj(vec![]));
            prompt(name, &args).map_err(|e| (-32602, e))
        }
        _ => Err((-32601, format!("method not found: {}", method))),
    };
    Some(match result {
        Ok(Json::Obj(mut kv)) => {
            kv.push(("resultType".to_string(), s("complete")));
            obj_owned(vec![("jsonrpc".to_string(), s("2.0")), ("id".to_string(), id), ("result".to_string(), Json::Obj(kv))])
        }
        Ok(other) => obj_owned(vec![("jsonrpc".to_string(), s("2.0")), ("id".to_string(), id), ("result".to_string(), other)]),
        Err((code, m)) => error(id, code, &m),
    })
}

fn capabilities() -> Json {
    obj(vec![("tools", obj(vec![])), ("resources", obj(vec![])), ("prompts", obj(vec![]))])
}

fn server_info() -> Json {
    obj(vec![("name", s("doug")), ("title", s("Doug pixel-art engine")), ("version", s(env!("CARGO_PKG_VERSION")))])
}

fn error(id: Json, code: i64, message: &str) -> Json {
    obj_owned(vec![
        ("jsonrpc".to_string(), s("2.0")),
        ("id".to_string(), id),
        ("error".to_string(), obj(vec![("code", n(code as f64)), ("message", s(message))])),
    ])
}

// ---- small JSON builders

fn s(v: &str) -> Json {
    Json::Str(v.to_string())
}
fn n(v: f64) -> Json {
    Json::Num(v)
}
fn obj(kv: Vec<(&str, Json)>) -> Json {
    Json::Obj(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
fn obj_owned(kv: Vec<(String, Json)>) -> Json {
    Json::Obj(kv)
}
fn text(t: &str) -> Json {
    obj(vec![("type", s("text")), ("text", s(t))])
}
fn image(png: &[u8]) -> Json {
    obj(vec![("type", s("image")), ("data", s(&base64(png))), ("mimeType", s("image/png"))])
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for c in data.chunks(3) {
        let b = [c[0], *c.get(1).unwrap_or(&0), *c.get(2).unwrap_or(&0)];
        let v = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(T[(v >> 18) as usize & 63] as char);
        out.push(T[(v >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(v >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[v as usize & 63] as char } else { '=' });
    }
    out
}

// ---- tools

/// A JSON Schema property.
fn prop(kind: &str, desc: &str) -> (String, Json) {
    (String::new(), obj(vec![("type", s(kind)), ("description", s(desc))]))
}

fn schema(props: Vec<(&str, (String, Json))>, required: &[&str]) -> Json {
    let mut kv = vec![
        ("type", s("object")),
        ("properties", Json::Obj(props.into_iter().map(|(k, (_, v))| (k.to_string(), v)).collect())),
    ];
    if !required.is_empty() {
        kv.push(("required", Json::Arr(required.iter().map(|r| s(r)).collect())));
    }
    obj(kv)
}

fn src_props() -> Vec<(&'static str, (String, Json))> {
    vec![
        ("path", prop("string", "The .char file to read. Its style, include and parts lines are read beside it.")),
        ("source", prop("string", "The .char text itself, instead of path (no file needed).")),
        ("dir", prop("string", "With source: the folder its style, include and parts lines are read from (default: the working directory).")),
        ("set", prop("object", "Template slots to fill, {\"slot\": \"value\"}, as doug new --set. A colour slot also takes a free colour, gen:#rrggbb, shaded like a ramp.")),
        ("palette", prop("string", "A palette row (colourway) of the file to draw it in.")),
    ]
}

fn tools() -> Vec<Json> {
    let tool = |name: &str, title: &str, desc: &str, props: Vec<(&str, (String, Json))>, required: &[&str], read_only: bool| {
        obj(vec![
            ("name", s(name)),
            ("title", s(title)),
            ("description", s(desc)),
            ("inputSchema", schema(props, required)),
            ("annotations", obj(vec![("readOnlyHint", Json::Bool(read_only)), ("openWorldHint", Json::Bool(false))])),
        ])
    };
    let mut render_props = src_props();
    render_props.extend(vec![
        ("view", prop("string", "A named view to draw instead of the main drawing.")),
        ("clip", prop("string", "A clip to render: every frame, tiled left to right, top to bottom.")),
        ("scale", prop("integer", "Pixels per sprite pixel (default: as large as fits about 1200 px).")),
        ("columns", prop("integer", "Frames per row for a clip (default: about square).")),
        ("light", prop("string", "Relight it: day, dusk, night, or all (as drawn and the three side by side).")),
        ("mirror", prop("boolean", "Flip it to face the other way.")),
        ("normals", prop("boolean", "Draw its normal map instead.")),
        ("bones", prop("boolean", "Draw the rig (each bone's line, pivot and tip) over it.")),
        ("lint", prop("boolean", "Run the artist checks and list what fails or warns (default true).")),
        ("save", prop("string", "Also write the picture to this path (.png; for a clip .gif writes an animation).")),
    ]);
    let mut lint_props = src_props();
    lint_props.push(("clips", prop("boolean", "Also lint every frame of every clip and the clip rules (boil, pop, still, wrap).")));
    lint_props.push(("ground", prop("string", "The background colour #rrggbb it is shown on, to check its edges read.")));
    let mut grid_props = src_props();
    grid_props.push(("view", prop("string", "A named view instead of the main drawing.")));
    vec![
        tool(
            "render",
            "Render a character",
            "Render a .char drawing, view or clip and return the picture (PNG), with the file's authoring problems \
(undefined region chars drawn magenta, unknown groups) and the artist lint findings that warn or fail, each with \
cells in drawing coordinates. The one call to make after every edit: look at the image, then fix.",
            render_props,
            &[],
            false,
        ),
        tool(
            "grid",
            "Region grid as text",
            "The drawing (or a view) as an editable `rows ... end` block, one char per pixel, with x rulers and \
`# y=N` row marks. Paste it over the file's block and edit pixels in place.",
            grid_props,
            &[],
            true,
        ),
        tool(
            "lint",
            "Artist quality checks",
            "Artist checks on every drawing (and with clips=true every clip frame): orphans, speckle, jaggies, banding, \
pillow shading, flat masses, head size, silhouette, boil, pops. Returns only what warns or fails, with cells, and ramp warnings.",
            lint_props,
            &[],
            true,
        ),
        tool(
            "validate",
            "Find authoring mistakes",
            "Mistakes that render without an error: chars with no region line (magenta), selections naming a group \
that does not exist (with a did-you-mean), selection chars no region has.",
            src_props(),
            &[],
            true,
        ),
        tool(
            "check",
            "Rig and motion checks",
            "doug check on a file: held items (bones with visible=) show in every frame, angle sheets are faithful; \
with motion=true: pops, head jumps, frozen idles, cadence and loop wrap per clip.",
            vec![
                ("path", prop("string", "The .char file.")),
                ("clips", prop("string", "Only these clips, comma separated.")),
                ("motion", prop("boolean", "Check motion instead of held items.")),
            ],
            &["path"],
            true,
        ),
        tool(
            "slots",
            "A template's choices",
            "The slots of a template (name, default, the note written beside it), the parts in each part library it \
reads, and the named ramps a colour slot can take (or a free colour gen:#rrggbb). Read it before `new`.",
            vec![("path", prop("string", "The template .char (for example examples/vults/humanoid.char)."))],
            &["path"],
            true,
        ),
        tool(
            "new",
            "New character from a template",
            "Write a plain .char from a template with its slots filled (doug new), then render it and return the picture. \
The new file is yours to edit like any other.",
            vec![
                ("template", prop("string", "The template .char.")),
                ("set", prop("object", "Slots to fill, {\"slot\": \"value\"}. Colour slots take a ramp name or gen:#rrggbb.")),
                ("out", prop("string", "The .char file to write.")),
                ("scale", prop("integer", "Pixels per sprite pixel of the preview (default: as large as fits about 1200 px).")),
            ],
            &["template", "out"],
            false,
        ),
        tool(
            "export",
            "Export a sheet for an engine",
            "doug export: an Aseprite sheet (PNG + JSON with frame tags and durations) or the app sheet JSON.",
            vec![
                ("path", prop("string", "The .char file.")),
                ("format", prop("string", "aseprite or app.")),
                ("out", prop("string", "The .json to write (Aseprite also writes the .png beside it).")),
                ("clips", prop("string", "Only these clips, comma separated, in this order.")),
                ("normals", prop("boolean", "Aseprite: also write the normal maps (OUT_n.png).")),
                ("split_fx", prop("boolean", "Aseprite: effects in a sheet of their own (OUT_fx.png).")),
                ("palette", prop("string", "A palette row, or all (a sheet per colourway).")),
            ],
            &["path", "format", "out"],
            false,
        ),
    ]
}

fn call(name: &str, a: &Json) -> Result<Json, String> {
    match name {
        "render" => tool_render(a),
        "grid" => {
            let s = sprite_of(a)?;
            Ok(content(vec![text(&crate::cli::grid_text(&s, str_arg(a, "view"))?)], None))
        }
        "lint" => {
            let sp = sprite_of(a)?;
            let mut cx = sprite::lint::Ctx::of(&sp);
            if let Some(g) = str_arg(a, "ground") {
                cx.ground = Some(sprite::hex(g).ok_or("ground is a colour #rrggbb")?);
            }
            let names: Vec<String> = if bool_arg(a, "clips").unwrap_or(false) { sp.clips.iter().map(|c| c.name.clone()).collect() } else { vec![] };
            let (worst, items) = lint_report(&sp, &cx, None, &names)?;
            let ramps: Vec<Json> = sprite::lint::ramps(&sp)
                .into_iter()
                .filter(|r| !r.warn.is_empty() && r.allowed.is_none())
                .map(|r| obj(vec![("ramp", s_(&r.name)), ("warnings", Json::Arr(r.warn.iter().map(|w| s_(w)).collect()))]))
                .collect();
            let v = obj(vec![("result", s(worst)), ("findings", Json::Arr(items)), ("ramps", Json::Arr(ramps))]);
            Ok(content(vec![text(&json::write(&v))], Some(v)))
        }
        "validate" => {
            let s = sprite_of(a)?;
            let p = problems_json(&s);
            let v = obj(vec![("ok", Json::Bool(p.is_empty())), ("problems", Json::Arr(p))]);
            Ok(content(vec![text(&json::write(&v))], Some(v)))
        }
        "check" => {
            let path = str_arg(a, "path").ok_or("path is required")?;
            let mut args = vec!["check".to_string(), path.to_string()];
            if let Some(c) = str_arg(a, "clips") {
                args.extend(["--clips".to_string(), c.to_string()]);
            }
            if bool_arg(a, "motion").unwrap_or(false) {
                args.push("--motion".to_string());
            }
            run_self(&args)
        }
        "slots" => tool_slots(a),
        "new" => {
            let template = str_arg(a, "template").ok_or("template is required")?;
            let out = str_arg(a, "out").ok_or("out is required")?;
            crate::cli::new_file(template, &sets_of(a)?, out)?;
            let mut r = obj(vec![("path", s(out))]);
            if let (Json::Obj(kv), Some(sc)) = (&mut r, a.get("scale")) {
                kv.push(("scale".to_string(), sc.clone()));
            }
            let mut res = tool_render(&r)?;
            if let Json::Obj(kv) = &mut res {
                if let Some((_, Json::Arr(c))) = kv.iter_mut().find(|(k, _)| k == "content") {
                    c.insert(0, text(&format!("wrote {}", out)));
                }
            }
            Ok(res)
        }
        "export" => {
            let mut args = vec!["export".to_string(), str_arg(a, "path").ok_or("path is required")?.to_string()];
            args.extend(["--format".to_string(), str_arg(a, "format").ok_or("format is required")?.to_string()]);
            args.extend(["-o".to_string(), str_arg(a, "out").ok_or("out is required")?.to_string()]);
            if let Some(c) = str_arg(a, "clips") {
                args.extend(["--clips".to_string(), c.to_string()]);
            }
            if bool_arg(a, "normals").unwrap_or(false) {
                args.push("--normals".to_string());
            }
            if bool_arg(a, "split_fx").unwrap_or(false) {
                args.push("--split-fx".to_string());
            }
            if let Some(p) = str_arg(a, "palette") {
                args.extend(["--palette".to_string(), p.to_string()]);
            }
            run_self(&args)
        }
        _ => Err(format!("unknown tool '{}'", name)),
    }
}

fn s_(v: &str) -> Json {
    s(v)
}

fn content(blocks: Vec<Json>, structured: Option<Json>) -> Json {
    let mut kv = vec![("content", Json::Arr(blocks))];
    if let Some(v) = structured {
        kv.push(("structuredContent", v));
    }
    kv.push(("isError", Json::Bool(false)));
    obj(kv)
}

fn str_arg<'a>(a: &'a Json, k: &str) -> Option<&'a str> {
    a.get(k).and_then(|v| v.as_str()).filter(|v| !v.is_empty())
}
fn bool_arg(a: &Json, k: &str) -> Option<bool> {
    a.get(k).and_then(|v| v.as_bool().or_else(|| v.as_str().map(|s| s == "true")))
}
fn usize_arg(a: &Json, k: &str) -> Result<Option<usize>, String> {
    match a.get(k) {
        None | Some(Json::Null) => Ok(None),
        Some(v) => v
            .as_i64()
            .or_else(|| v.as_str().and_then(|t| t.parse().ok()))
            .filter(|&n| n >= 1)
            .map(|n| Some(n as usize))
            .ok_or_else(|| format!("{} is a whole number, at least 1", k)),
    }
}

fn sets_of(a: &Json) -> Result<Vec<(String, String)>, String> {
    match a.get("set") {
        None | Some(Json::Null) => Ok(vec![]),
        Some(Json::Obj(kv)) => kv
            .iter()
            .map(|(k, v)| match v {
                Json::Str(t) => Ok((k.clone(), t.clone())),
                Json::Num(x) => Ok((k.clone(), json::num(*x))),
                Json::Bool(b) => Ok((k.clone(), b.to_string())),
                _ => Err(format!("set: slot '{}' takes a string", k)),
            })
            .collect(),
        Some(_) => Err("set is an object, {\"slot\": \"value\"}".to_string()),
    }
}

/// The sprite an argument object names: `path`, or `source` read from `dir`.
fn sprite_of(a: &Json) -> Result<Sprite, String> {
    let sets = sets_of(a)?;
    let palette = str_arg(a, "palette");
    if let Some(path) = str_arg(a, "path") {
        let (text, load) = crate::cli::file_and_loader(path)?;
        return sprite::format::parse_in(&text, &load, &sets, palette).map_err(|e| format!("{}: {}", path, e));
    }
    let text = str_arg(a, "source").ok_or("give path (a .char file) or source (its text)")?;
    let dir: PathBuf = str_arg(a, "dir").map(PathBuf::from).unwrap_or_default();
    let load = move |name: &str| -> Result<String, String> {
        let p = dir.join(name);
        std::fs::read_to_string(&p).map_err(|e| format!("{}: {}", p.display(), e))
    };
    sprite::format::parse_in(text, &load, &sets, palette).map_err(|e| format!("source: {}", e))
}

fn problems_json(s: &Sprite) -> Vec<Json> {
    sprite::validate::problems(s)
        .into_iter()
        .map(|p| {
            let mut kv = vec![("kind", s_(p.kind)), ("message", s_(&p.message))];
            if !p.cells.is_empty() {
                kv.push(("cells", cells_json(&p.cells)));
            }
            obj(kv)
        })
        .collect()
}

fn cells_json(cells: &[(i32, i32)]) -> Json {
    Json::Arr(cells.iter().take(8).map(|c| Json::Arr(vec![n(c.0 as f64), n(c.1 as f64)])).collect())
}

/// Lint of the drawings (only `view` when given, else main, every view and the odd frame) and of
/// the clips named: the worst grade and every finding that warns or fails.
fn lint_report(s: &Sprite, cx: &sprite::lint::Ctx, view: Option<&str>, clips: &[String]) -> Result<(&'static str, Vec<Json>), String> {
    use sprite::lint::{self, Grade};
    let mut found: Vec<(String, lint::Finding)> = Vec::new();
    let mut views: Vec<Option<String>> = Vec::new();
    match view {
        Some(v) => views.push(Some(v.to_string())),
        None => {
            views.push(None);
            let mut vn: Vec<&String> = s.views.keys().collect();
            vn.sort();
            views.extend(vn.into_iter().map(|v| Some(v.clone())));
        }
    }
    for v in &views {
        let f = s.render(v.as_deref(), false)?;
        let label = format!("drawing {}", v.as_deref().unwrap_or("main"));
        for x in lint::frame(&f, cx) {
            found.push((label.clone(), x));
        }
        if v.is_none() {
            if let Some(h) = lint::head(s) {
                found.push((label.clone(), h));
            }
        }
    }
    for name in clips {
        let c = s.clips.iter().find(|c| &c.name == name).ok_or_else(|| format!("no clip '{}'", name))?;
        let frames = sprite::anim::render_clip_untrailed(s, name)?;
        for (k, (_, f)) in frames.iter().enumerate() {
            for x in lint::frame(f, cx) {
                found.push((format!("clip {} frame {}", name, k), x));
            }
        }
        for x in lint::clip(&frames, c.looped, name.starts_with("idle"), cx) {
            found.push((format!("clip {}", name), x));
        }
    }
    let mut worst = Grade::Ok;
    let mut items = Vec::new();
    for (label, f) in &found {
        let g = f.grade();
        worst = worst.max(g);
        if g == Grade::Ok {
            continue;
        }
        let r = lint::rule(f.rule);
        items.push(obj(vec![
            ("where", s_(label)),
            ("rule", s_(f.rule)),
            ("grade", s_(g.word())),
            ("value", n((f.value * 1000.0).round() / 1000.0)),
            ("unit", s_(r.unit)),
            ("warn", n(r.warn)),
            ("fail", n(r.fail)),
            ("count", n(f.count as f64)),
            ("cells", cells_json(&f.cells)),
        ]));
    }
    Ok((worst.word(), items))
}

fn tool_render(a: &Json) -> Result<Json, String> {
    use sprite::light::{normal_map, relight, Light};
    let sp = sprite_of(a)?;
    let view = str_arg(a, "view");
    let clip = str_arg(a, "clip");
    let bones = bool_arg(a, "bones").unwrap_or(false);
    let mirror = bool_arg(a, "mirror").unwrap_or(false);
    let normals = bool_arg(a, "normals").unwrap_or(false);
    let light = str_arg(a, "light");
    if let Some(l) = light {
        if l != "all" && Light::preset(l).is_none() {
            return Err(format!("light is day, dusk, night or all, got '{}'", l));
        }
    }
    let cxl = sprite::lint::Ctx::of(&sp);
    let look = |f: Frame| -> Frame {
        let f = if mirror { sprite::light::mirror(&f) } else { f };
        if normals {
            return normal_map(&f, &cxl);
        }
        match light {
            None => f,
            Some("all") => {
                let mut row = vec![f.clone()];
                row.extend(Light::NAMES.iter().map(|n| relight(&f, &cxl, &Light::preset(n).unwrap())));
                let refs: Vec<&Frame> = row.iter().collect();
                crate::io::tile(&refs, row.len(), 2, None)
            }
            Some(l) => relight(&f, &cxl, &Light::preset(l).unwrap()),
        }
    };
    let mut summary: Vec<(&str, Json)> = vec![("name", s_(&sp.name)), ("size", Json::Arr(vec![n(sp.w as f64), n(sp.h as f64)]))];
    let (sheet, frames) = match clip {
        Some(name) => {
            let frames: Vec<(f64, Frame)> = sprite::anim::render_clip_with(&sp, name, bones)?.into_iter().map(|(ms, f)| (ms, look(f))).collect();
            let k = frames.len();
            let cols = usize_arg(a, "columns")?.unwrap_or_else(|| ((k as f64).sqrt().ceil() as usize).clamp(1, 8)).min(k.max(1));
            let refs: Vec<&Frame> = frames.iter().map(|(_, f)| f).collect();
            summary.push(("clip", s_(name)));
            summary.push(("frames", n(k as f64)));
            summary.push(("columns", n(cols as f64)));
            summary.push(("frame_size", Json::Arr(vec![n(frames[0].1.w as f64), n(frames[0].1.h as f64)])));
            summary.push(("durations_ms", Json::Arr(frames.iter().map(|(ms, _)| n(*ms)).collect())));
            (crate::io::tile(&refs, cols, 1, None), Some(frames))
        }
        None => {
            let f = if bones { sprite::anim::render_bones(&sp, view)? } else { sp.render(view, false)? };
            (look(f), None)
        }
    };
    let longest = sheet.w.max(sheet.h).max(1);
    let scale = match usize_arg(a, "scale")? {
        Some(k) => k.min((4096 / longest).max(1)),
        None => (1200 / longest).clamp(1, 12),
    };
    summary.push(("scale", n(scale as f64)));
    let png = crate::io::frame_png(&sheet, scale);
    if let Some(path) = str_arg(a, "save") {
        let bytes = match (&frames, path.ends_with(".gif")) {
            (Some(fr), true) => crate::io::gif(fr, scale),
            _ => png.clone(),
        };
        std::fs::write(path, bytes).map_err(|e| format!("{}: {}", path, e))?;
        summary.push(("saved", s_(path)));
    }
    let problems = problems_json(&sp);
    let mut ok = problems.is_empty();
    summary.push(("problems", Json::Arr(problems)));
    if bool_arg(a, "lint").unwrap_or(true) {
        let cx = sprite::lint::Ctx::of(&sp);
        let names: Vec<String> = clip.map(|c| vec![c.to_string()]).unwrap_or_default();
        let (worst, items) = lint_report(&sp, &cx, if clip.is_some() { Some("") } else { view }.filter(|v| !v.is_empty()), &names)?;
        ok &= worst != "fail";
        // Fails first, then warnings; a long clip's tail is counted, not listed.
        let mut items = items;
        items.sort_by_key(|f| if f.get("grade").and_then(|g| g.as_str()) == Some("fail") { 0 } else { 1 });
        let more = items.len().saturating_sub(24);
        items.truncate(24);
        let mut l = vec![("result", s(worst)), ("findings", Json::Arr(items))];
        if more > 0 {
            l.push(("more_findings", n(more as f64)));
        }
        summary.push(("lint", obj(l)));
    }
    summary.insert(0, ("ok", Json::Bool(ok)));
    let v = obj(summary);
    Ok(content(vec![image(&png), text(&json::write(&v))], Some(v)))
}

fn tool_slots(a: &Json) -> Result<Json, String> {
    let path = str_arg(a, "path").ok_or("path is required")?;
    let (text_in, load) = crate::cli::file_and_loader(path)?;
    if !sprite::template::uses_templates(&text_in) {
        return Err(format!("{}: not a template (no extends, slot, parts or place line)", path));
    }
    let (slots, libs) = sprite::template::slots(&text_in, &load).map_err(|e| format!("{}: {}", path, e))?;
    let sp = sprite::format::parse_in(&text_in, &load, &[], None).map_err(|e| format!("{}: {}", path, e))?;
    let mut ramps: Vec<&String> = sp.ramps.keys().filter(|r| !r.starts_with("gen:")).collect();
    ramps.sort();
    let v = obj(vec![
        ("slots", Json::Arr(slots.iter().map(|x| obj(vec![("name", s_(&x.name)), ("default", s_(&x.default)), ("note", s_(&x.note))])).collect())),
        ("parts", Json::Obj(libs.into_iter().map(|(f, names)| (f, Json::Arr(names.iter().map(|p| s_(p)).collect()))).collect())),
        ("ramps", Json::Arr(ramps.into_iter().map(|r| s_(r)).collect())),
        ("free_colour", s("a colour slot also takes gen:#rrggbb (or gen:#rrggbb:STEPS): a ramp generated round that colour")),
        ("palettes", Json::Arr(sp.palettes.iter().map(|(p, _)| s_(p)).collect())),
    ]);
    Ok(content(vec![text(&json::write(&v))], Some(v)))
}

/// Runs this binary with `args` and returns what it printed (a failing check is a result, not an
/// error: the text says what fails).
fn run_self(args: &[String]) -> Result<Json, String> {
    let exe = std::env::current_exe().map_err(|e| format!("doug: {}", e))?;
    let out = std::process::Command::new(exe).args(args).output().map_err(|e| format!("doug: {}", e))?;
    let mut t = String::from_utf8_lossy(&out.stdout).to_string();
    let err = String::from_utf8_lossy(&out.stderr);
    if !err.trim().is_empty() {
        t.push_str(&err);
    }
    if t.trim().is_empty() {
        t = if out.status.success() { "done".to_string() } else { "failed".to_string() };
    }
    let v = obj(vec![("passed", Json::Bool(out.status.success())), ("output", s_(&t))]);
    Ok(content(vec![text(&t)], Some(v)))
}

// ---- resources and prompts

const RESOURCES: &[(&str, &str, &str)] = &[
    ("doug://skill/SKILL.md", "The agent workflow: make, rig, animate and export a character", include_str!("../skills/doug-sprites/SKILL.md")),
    ("doug://skill/reference/drawing.md", "Drawing, materials, rows, styles and pixel-art rules", include_str!("../skills/doug-sprites/reference/drawing.md")),
    ("doug://skill/reference/motion.md", "Clips: operations, timing, recipes for idle, attack, hurt, death, hop", include_str!("../skills/doug-sprites/reference/motion.md")),
    ("doug://skill/reference/templates.md", "Templates, slots and part libraries", include_str!("../skills/doug-sprites/reference/templates.md")),
    ("doug://skill/reference/quality.md", "Artist quality: lint rules, clean-up, angle sheets", include_str!("../skills/doug-sprites/reference/quality.md")),
    ("doug://skill/reference/export.md", "Exports: Aseprite and app sheets, import, diff", include_str!("../skills/doug-sprites/reference/export.md")),
    ("doug://skill/starter/goblin.char", "A small rigged character with an idle clip to start from", include_str!("../skills/doug-sprites/starter/goblin.char")),
    ("doug://skill/vults.style", "The style the starter names (save it beside the .char)", include_str!("../examples/vults/vults.style")),
    ("doug://docs/sprites.md", "The full reference: every file, line, operation and command", include_str!("../docs/sprites.md")),
];

fn prompts() -> Vec<Json> {
    vec![obj(vec![
        ("name", s("new_character")),
        ("title", s("Make a new character")),
        ("description", s("Make an original pixel-art character with Doug, from a description, and animate it.")),
        (
            "arguments",
            Json::Arr(vec![
                obj(vec![("name", s("description")), ("description", s("Who the character is and how they look")), ("required", Json::Bool(true))]),
                obj(vec![("name", s("size")), ("description", s("Sprite size, WxH (default 32x32)")), ("required", Json::Bool(false))]),
                obj(vec![("name", s("clips")), ("description", s("Clips to make (default idle, attack)")), ("required", Json::Bool(false))]),
                obj(vec![("name", s("palette")), ("description", s("Colours to use, for example 'moss green cloak, bronze armour'")), ("required", Json::Bool(false))]),
            ]),
        ),
    ])]
}

fn prompt(name: &str, a: &Json) -> Result<Json, String> {
    if name != "new_character" {
        return Err(format!("no prompt '{}'", name));
    }
    let get = |k: &str, d: &str| str_arg(a, k).unwrap_or(d).to_string();
    let t = format!(
        "Make an original pixel-art character with the Doug tools: {}.\n\
Size: {}. Clips: {}. Colours: {}.\n\n\
1. Read doug://skill/SKILL.md. If a template fits (a humanoid warrior), call `slots` on it and `new` with your choices; \
colour slots take gen:#rrggbb for any colour. Otherwise start from doug://skill/starter/goblin.char (save \
doug://skill/vults.style beside it) and redraw it with `grid`.\n\
2. After every edit call `render` and look at the image. Fix every item in `problems` first, then what `lint` fails, then what it warns.\n\
3. Name the parts clips move (`group` lines, or bones) and write the clips from doug://skill/reference/motion.md. Render each clip and look at every frame; `check` with motion=true must pass.\n\
4. Keep the silhouette readable at 1x, use one region char per part, leave one empty pixel round the drawing for the outline.\n\
5. When it reads well, `export` it (format aseprite) and show the user the final render.",
        get("description", "a character"),
        get("size", "32x32"),
        get("clips", "idle, attack"),
        get("palette", "your choice, hue-shifted ramps")
    );
    Ok(obj(vec![
        ("description", s("Make a new character with Doug")),
        ("messages", Json::Arr(vec![obj(vec![("role", s("user")), ("content", text(&t))])])),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(line: &str) -> Json {
        json::parse(&handle_line(line).expect("a reply")).unwrap()
    }

    #[test]
    fn base64_matches_known_values() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn initialize_echoes_a_known_version_and_lists_tools() {
        let r = reply(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#);
        assert_eq!(r.get("result").and_then(|x| x.get("protocolVersion")).and_then(|v| v.as_str()), Some("2025-06-18"));
        assert!(handle_line(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());
        let t = reply(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
        let names: Vec<&str> = t.get("result").unwrap().get("tools").unwrap().as_arr().unwrap().iter().map(|x| x.get("name").unwrap().as_str().unwrap()).collect();
        assert_eq!(names, ["render", "grid", "lint", "validate", "check", "slots", "new", "export"]);
        let d = reply(r#"{"jsonrpc":"2.0","id":3,"method":"server/discover","params":{}}"#);
        assert_eq!(d.get("result").unwrap().get("resultType").and_then(|v| v.as_str()), Some("complete"));
    }

    #[test]
    fn render_returns_a_png_and_the_problems() {
        let src = "sprite t 4x3\\nramp skin #331100 #663300 #996600\\nregion a skin\\nrows\\n....\\n.aa.\\n.az.\\nend\\n";
        let r = reply(&format!(r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"name":"render","arguments":{{"source":"{}","lint":false}}}}}}"#, src));
        let res = r.get("result").unwrap();
        assert_eq!(res.get("isError").and_then(|v| v.as_bool()), Some(false));
        let c = res.get("content").unwrap().as_arr().unwrap();
        assert_eq!(c[0].get("type").and_then(|v| v.as_str()), Some("image"));
        assert!(c[0].get("data").unwrap().as_str().unwrap().starts_with("iVBORw0KGgo"), "a PNG");
        let sc = res.get("structuredContent").unwrap();
        assert_eq!(sc.get("ok").and_then(|v| v.as_bool()), Some(false));
        assert_eq!(sc.get("problems").unwrap().as_arr().unwrap().len(), 1);
    }

    #[test]
    fn a_parse_error_is_a_tool_error_the_model_can_read() {
        let r = reply(r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"render","arguments":{"source":"sprite t 2x2\nregion a nosuch\nrows\naa\naa\nend\n"}}}"#);
        let res = r.get("result").unwrap();
        assert_eq!(res.get("isError").and_then(|v| v.as_bool()), Some(true));
        let msg = res.get("content").unwrap().as_arr().unwrap()[0].get("text").unwrap().as_str().unwrap().to_string();
        assert!(msg.contains("nosuch"), "{}", msg);
        let e = reply(r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"nope","arguments":{}}}"#);
        assert_eq!(e.get("error").and_then(|x| x.get("code")).and_then(|c| c.as_i64()), Some(-32602));
    }

    #[test]
    fn resources_are_embedded() {
        let r = reply(r#"{"jsonrpc":"2.0","id":7,"method":"resources/read","params":{"uri":"doug://skill/SKILL.md"}}"#);
        let t = r.get("result").unwrap().get("contents").unwrap().as_arr().unwrap()[0].get("text").unwrap().as_str().unwrap().to_string();
        assert!(t.contains("Making characters with Doug"));
    }

    #[test]
    fn the_starter_renders_from_its_own_folder() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/vults");
        let a = obj(vec![("source", s(include_str!("../skills/doug-sprites/starter/goblin.char"))), ("dir", s(&dir.to_string_lossy())), ("clip", s("idle"))]);
        let r = tool_render(&a).unwrap();
        let sc = r.get("structuredContent").unwrap();
        assert!(sc.get("frames").and_then(|f| f.as_i64()).unwrap_or(0) > 1);
        assert_eq!(sc.get("problems").unwrap().as_arr().unwrap().len(), 0);
    }
}
