// The Model Context Protocol over a line of JSON a message: an agent's program starts `doug mcp`
// and calls its tools. Two generations of clients are served: 2026-07-28, where every request
// carries its version in `_meta`, and the earlier ones, which open with `initialize`. This module
// holds the protocol; the tools' work is the caller's.

use crate::adapt::json::{self, Json};

const NOW: &str = "2026-07-28";
const EARLIER: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Doug draws pixel-art characters, animals, props, effects and whole scenes from text files, and animates them. The user talks about the picture they want; the file format is yours to handle. How to work: 1. doug_spec `start`, then the `model` and `stance` cards (`clip` before animating, `scene` for a scene, `game` for a game's character or sheet), only the cards the task needs; a line not on a card does not exist. 2. doug_new with the nearest starter. 3. Change it with doug_make and `edits`, a few lines at a time; LOOK at the picture each call returns, say to yourself what is wrong with it, and fix that and what the list says. 4. Repeat until nothing fails and it looks like what was asked. 5. Go through every clip with doug_look, up to 4 frames at a time: is the body whole, does each part follow the one it hangs from, does anything jump or stay behind? Fix what you find; the checks do not see all of it. For a game, doug_contact shows every clip's timing and hits at once before doug_export. Then tell the user what you made and give the full path of the GIF or picture to open. Ask before starting only when the request could mean two very different things; otherwise choose, and offer changes after. The user's existing files: doug_read. The user can watch you draw and paint over what is wrong on a page: offer it (doug_live), and read what they mark (doug_notes).";

/// What a tool returns: words and pictures.
pub enum Content {
    Text(String),
    Png(Vec<u8>),
}

/// The tools, as `tools/list` gives them.
const TOOLS: &str = r##"[
{"name":"doug_spec","title":"Read the sprite language","description":"The language on short cards: start, model (shapes and joints), stance (poses), clip, frame, item (effects), colour, rows (pixels by hand), rig, style, cast (variants), scene (many characters on one picture), game (a character for a game: weights, hits, checks, contact sheet, export to an engine and Godot), fix (what each fault means), all. Read only the cards the task needs.","inputSchema":{"type":"object","properties":{"topic":{"type":"string","description":"A card's name; start when left out"}}},"annotations":{"readOnlyHint":true}},
{"name":"doug_new","title":"Start from a whole character","description":"Writes a whole character to change, and returns its text: golem (a creature with variants), duelist (a person with a bare face, hair and a cape; clips from 4 sides), hound (an animal on four legs that walks), beast (an animal on Doug's shared four-legged skeleton with idle, walk, bite, pounce, hurt and die: a wolf, a boar or a stag by `build` and its own solids), shrine (scenery), burst (an effect), alchemist (a hooded person with two weapons). Never replaces a file.","inputSchema":{"type":"object","properties":{"starter":{"type":"string","enum":["golem","duelist","hound","shrine","burst","alchemist"]},"file":{"type":"string","description":"The .char file to write, as fox.char"}},"required":["starter","file"]},"annotations":{"destructiveHint":false}},
{"name":"doug_make","title":"Draw and check a character","description":"Draws a character and returns one picture of every view and every clip's frames, a list of what to fix (worst first, with how), and the pixels to fix marked. Give `file` (a .char); with `edits` to change it first (the usual way to work), or with `text` to write the whole file first, replacing it. `text` alone is a preview that writes nothing. With a file it also writes look.png, a GIF a clip and report.json in out/NAME beside it.","inputSchema":{"type":"object","properties":{"file":{"type":"string","description":"A .char file"},"edits":{"type":"array","description":"Changes to the file: each `old` text, which must be there exactly once, becomes `new`. Nothing is written when the result does not read.","items":{"type":"object","properties":{"old":{"type":"string"},"new":{"type":"string"}},"required":["old","new"]}},"text":{"type":"string","description":"A whole .char file's text"},"clips":{"type":"array","items":{"type":"string"},"description":"Only these clips"},"set":{"type":"object","additionalProperties":{"type":"string"},"description":"Slot values; a colour slot also takes any colour as gen:#rrggbb, shaded like a ramp"},"palette":{"type":"string"},"variant":{"type":"string","description":"One of the file's variants, or all: every one, with a picture of the cast"}}}},
{"name":"doug_scene","title":"Play a scene","description":"Characters, scenery and effects on one picture, playing on one clock (doug_spec scene is the language). Give `file` (a .scene), with `edits` or a whole `text` to write it first. Returns twelve moments on one picture and writes the GIF in out/NAME beside the file.","inputSchema":{"type":"object","properties":{"file":{"type":"string","description":"A .scene file; the .char files it uses are named from its folder"},"edits":{"type":"array","description":"Changes to the file: each `old` text, which must be there exactly once, becomes `new`. Nothing is written when the result does not read.","items":{"type":"object","properties":{"old":{"type":"string"},"new":{"type":"string"}},"required":["old","new"]}},"text":{"type":"string","description":"The whole .scene file's text"},"at":{"type":"number","description":"Return only this moment, in ms, enlarged"}},"required":["file"]}},
{"name":"doug_look","title":"Look closely at a few frames","description":"doug_make shows a whole character small; this shows up to 4 frames of a clip, or one drawing, large, with rulers in the drawing's pixels and, beside each frame, what moved since the one before, and lists what the checks found in each frame with its place. Go through every clip with it, a few frames at a time, before you say it is done: a body that comes apart, a limb that jumps or a part left behind hides in a small picture. `area` enlarges one part.","inputSchema":{"type":"object","properties":{"file":{"type":"string","description":"A .char file"},"clip":{"type":"string","description":"A clip; the main drawing when left out"},"frames":{"type":"string","description":"As 4 or 4-7, from 0; the first 4 when left out"},"view":{"type":"string","description":"A drawing by name, in place of a clip"},"area":{"type":"string","description":"left,top,right,bottom in the drawing's pixels, as 12,20,30,44"},"set":{"type":"object","additionalProperties":{"type":"string"}},"palette":{"type":"string"},"variant":{"type":"string"}},"required":["file"]},"annotations":{"readOnlyHint":true}},
{"name":"doug_contact","title":"See every clip's timing","description":"Every clip on one picture, a row a clip: each frame with its time in ms, a frame with events framed yellow with their names, the hitting frame framed red with its hit-stop, each clip's frames, length and loop in its title. To check a whole character's timing at once: where hits land, how long they hold, which clip is slow.","inputSchema":{"type":"object","properties":{"file":{"type":"string","description":"A .char file"},"clips":{"type":"array","items":{"type":"string"},"description":"Only these clips"},"set":{"type":"object","additionalProperties":{"type":"string"}},"palette":{"type":"string"},"variant":{"type":"string"}},"required":["file"]},"annotations":{"readOnlyHint":true}},
{"name":"doug_live","title":"Open the live page for the user","description":"Opens a page in the user's browser, on this computer only, that shows their characters as you change them: every version from the first sketch on, clips to play and step through, and notes they paint on the picture. It runs until this session ends. Offer it when you start a character with them, and call it when they want to watch, compare or point at something. Returns its address.","inputSchema":{"type":"object","properties":{"open":{"type":"boolean","description":"false: only return the address"}}}},
{"name":"doug_notes","title":"Read the user's notes on a character","description":"What the user wrote on the live page about a file's pictures: the clip, the frames, the painted area, the solids and materials in it, and a picture with it outlined. Read them when the user says they left notes, or doug_make says some wait. After changing the file and looking at that frame, call it with `done` to answer each one: the user reads the answer on the page.","inputSchema":{"type":"object","properties":{"file":{"type":"string","description":"A .char or .scene file"},"done":{"type":"array","items":{"type":"object","properties":{"id":{"type":"integer"},"answer":{"type":"string","description":"What you changed, in a few words, in the user's language"}},"required":["id","answer"]}}},"required":["file"]}},
{"name":"doug_read","title":"Read or list the user's files","description":"The text of a .char, .scene, .style or .parts file; with no file, the ones in the working folder and the folders in it.","inputSchema":{"type":"object","properties":{"file":{"type":"string"}}},"annotations":{"readOnlyHint":true}},
{"name":"doug_export","title":"Export a sheet for a game","description":"Writes every clip as one PNG sheet with an Aseprite-style JSON beside it (frame tags, durations).","inputSchema":{"type":"object","properties":{"file":{"type":"string","description":"A .char file"},"out":{"type":"string","description":"The .json to write; the .png goes beside it"},"clips":{"type":"array","items":{"type":"string"}},"set":{"type":"object","additionalProperties":{"type":"string"}},"palette":{"type":"string"},"variant":{"type":"string","description":"One of the file's variants, or all: a sheet each"},"normals":{"type":"boolean","description":"Also a normal map sheet"},"hitstop":{"type":"string","enum":["frames","data"],"description":"data: a hitstop= frame's hold is left out and the hitting frame carries \"hitstop\": ms, so the game freezes only when the blow lands; frames (default): the hold is drawn"},"points":{"type":"array","items":{"type":"string"},"description":"Named points of the model (point lines) or joints: each frame says where they are in its cell, \"points\": {name: [x, y]} (a blade's tip for a hitbox)"},"areas":{"type":"array","items":{"type":"string"},"description":"Joints whose hit area each frame carries: what the joint and those under it hold (a weapon, a fist), as capsules on the cell, \"areas\": {joint: [[x0, y0, x1, y1, r], ...]}, behind the body or not"},"colours":{"type":"integer","description":"Cut the sheet to this many colours (an indexed palette): the nearest made one, the less used taking the more used one's colour"},"trim":{"type":"boolean","description":"Each frame cut to its pixels and a repeated picture kept once, packed: a much smaller sheet; each frame's spriteSourceSize says where it sits in its cell"},"packed":{"type":"boolean","description":"Also OUT_p.png, one RGBA texture a shader lights and recolours (R palette index 1 to 31, G and B the normal x right and y down, A 255 less the shine of glow colours), and OUT_palette.png (32 colours a row); at most 31 colours, so pair it with colours"},"hull":{"type":"integer","description":"With areas: each joint's hit area also as one convex polygon of at most this many corners (3 to 32), \"hulls\": {joint: [[x, y], ...]}"},"mask":{"type":"array","items":{"type":"string"},"description":"Joints of the model: also OUT_mask.png, white where each frame shows what they carry (a weapon as seen), laid out as the sheet"},"skins":{"type":"array","items":{"type":"string"},"description":"With packed: palettes of the file, each one more row of OUT_palette.png (the same indexes recoloured, no sheet of their own)"},"weapon":{"type":"boolean","description":"With mask: also OUT_weapon.png and OUT_weapon.json, the colours of what the mask joints carry as seen, trimmed on an atlas of their own (and OUT_weapon_p.png with packed): over the body exported without the weapon it gives the frame back"},"godot":{"type":"boolean","description":"Also OUT.tres, a Godot 4 SpriteFrames on the trimmed PNG (implies trim): an animation per clip with its loop and durations in ms (speed 1000), metadata events {clip: {event: [frames]}}, hitstop {clip: {frame: ms}}, origin (the drawing's bottom middle in the cell), and with points, areas, hull: points, areas, hulls per frame; also OUT_p, OUT_n, OUT_mask, OUT_fx .tres for those sheets"}},"required":["file","out"]}},
{"name":"doug_build","title":"Build many sheets at once","description":"Runs a jobs file: each line a doug export or doug sprite command as typed after doug (its own --set, --palette, --variant), all in one run that shares the cores and draws a model once for its colourways. Paths are from the working folder. For a game's whole art.","inputSchema":{"type":"object","properties":{"jobs":{"type":"string","description":"The jobs file"},"at_once":{"type":"integer","description":"Lines run at once (default: a quarter of the cores)"},"force":{"type":"boolean","description":"Run every line; by default a line whose files, words and Doug are as at the last build, its outputs there, is skipped"}},"required":["jobs"]}}
]"##;

/// Ready requests a user picks in their app (Claude Code: `/mcp__doug__draw`): name, title, what it
/// does, the argument, what it says about it, and the words sent with `{}` as the argument.
const PROMPTS: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("draw", "Draw a character", "A pixel-art character, animal, prop or effect from a few words", "what", "What to draw, as: a fat orange cat with a crown", "Draw this in pixel art with doug: {}. Give it an idle clip. Follow doug's instructions: read the cards, start from the nearest starter, look at every picture, and stop when nothing fails and it looks right. Then show me what you made and where the GIF is."),
    ("animate", "Animate a character", "A new clip for a character you have", "what", "The file and the movement, as: fox.char, a jump", "Add this clip to a doug character: {}. Read the file with doug_read and the `clip` and `stance` cards first. Look at every frame, and check that a loop closes. Then tell me where the GIF is."),
    ("scene", "Make a scene", "Characters and scenery playing together", "what", "What happens, as: the fox meets the golem by the shrine at night", "Make a scene with doug: {}. Read the `scene` card. Use my .char files where they fit (doug_read lists them) and make what is missing. Look at the twelve moments and time the blows. Then tell me where the GIF is."),
];

fn obj(kv: Vec<(&str, Json)>) -> Json {
    Json::Obj(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn abilities() -> Json {
    obj(vec![("tools", obj(vec![])), ("prompts", obj(vec![]))])
}

fn prompts() -> Json {
    let one = |p: &(&str, &str, &str, &str, &str, &str)| {
        let arg = obj(vec![("name", text(p.3)), ("description", text(p.4)), ("required", Json::Bool(true))]);
        obj(vec![("name", text(p.0)), ("title", text(p.1)), ("description", text(p.2)), ("arguments", Json::Arr(vec![arg]))])
    };
    Json::Arr(PROMPTS.iter().map(one).collect())
}

fn text(s: &str) -> Json {
    Json::Str(s.to_string())
}

pub fn base64(data: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len() * 4 / 3 + 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            out.push(if k <= c.len() { ABC[(n >> (18 - 6 * k)) as usize & 63] as char } else { '=' });
        }
    }
    out
}

pub struct Server<'a> {
    /// A client opened with `initialize`: its requests carry no version.
    earlier: bool,
    tool: &'a dyn Fn(&str, &Json) -> Result<Vec<Content>, String>,
}

impl<'a> Server<'a> {
    pub fn new(tool: &'a dyn Fn(&str, &Json) -> Result<Vec<Content>, String>) -> Server<'a> {
        Server { earlier: false, tool }
    }

    /// The reply to one line, on one line; None for a notification.
    pub fn answer(&mut self, line: &str) -> Option<String> {
        let (id, result) = match json::parse(line) {
            Err(e) => (Json::Null, Err((-32700, format!("Parse error: {}", e), None))),
            Ok(m) => match (m.get("method").and_then(|v| v.as_str()), m.get("id")) {
                // A notification, or a reply to a request (this server sends none).
                (Some(_), None) => return None,
                (None, Some(_)) if m.get("result").is_some() || m.get("error").is_some() => return None,
                (Some(method), Some(id)) => (id.clone(), self.call(method, m.get("params").unwrap_or(&Json::Null))),
                (None, id) => (id.cloned().unwrap_or(Json::Null), Err((-32600, "Invalid Request: no method".to_string(), None))),
            },
        };
        let mut out = vec![("jsonrpc", text("2.0")), ("id", id)];
        match result {
            Ok(r) => out.push(("result", r)),
            Err((code, message, data)) => {
                let mut e = vec![("code", Json::Num(code as f64)), ("message", Json::Str(message))];
                e.extend(data.map(|d| ("data", d)));
                out.push(("error", obj(e)));
            }
        }
        Some(json::write(&obj(out)))
    }

    fn call(&mut self, method: &str, params: &Json) -> Result<Json, (i32, String, Option<Json>)> {
        let me = obj(vec![("name", text("doug")), ("version", text(env!("CARGO_PKG_VERSION")))]);
        if method == "initialize" {
            self.earlier = true;
            let asked = params.get("protocolVersion").and_then(|v| v.as_str()).unwrap_or("");
            let version = EARLIER.iter().find(|v| **v == asked).unwrap_or(&EARLIER[0]);
            return Ok(obj(vec![("protocolVersion", text(version)), ("capabilities", abilities()), ("serverInfo", me), ("instructions", text(INSTRUCTIONS))]));
        }
        if method == "ping" {
            return Ok(obj(vec![]));
        }
        let meta = |k: &str| params.get("_meta").and_then(|m| m.get(&format!("io.modelcontextprotocol/{}", k)));
        let now = match meta("protocolVersion").and_then(|v| v.as_str()) {
            Some(NOW) if meta("clientCapabilities").is_none() => return Err((-32602, "Invalid params: _meta has no io.modelcontextprotocol/clientCapabilities".to_string(), None)),
            Some(NOW) => true,
            Some(v) if !self.earlier => {
                let known = [NOW].iter().chain(&EARLIER).map(|v| text(v)).collect();
                return Err((-32022, "Unsupported protocol version".to_string(), Some(obj(vec![("supported", Json::Arr(known)), ("requested", text(v))]))));
            }
            _ if self.earlier => false,
            _ => return Err((-32602, "Invalid params: _meta has no io.modelcontextprotocol/protocolVersion (or open with initialize)".to_string(), None)),
        };
        // What a reply of the current version adds.
        let done = |mut kv: Vec<(&str, Json)>, lasting: bool| {
            if now {
                kv.push(("resultType", text("complete")));
                kv.push(("_meta", obj(vec![("io.modelcontextprotocol/serverInfo", me.clone())])));
                if lasting {
                    kv.push(("ttlMs", Json::Num(3_600_000.0)));
                    kv.push(("cacheScope", text("public")));
                }
            }
            obj(kv)
        };
        match method {
            "server/discover" if now => {
                let known = [NOW].iter().chain(&EARLIER).map(|v| text(v)).collect();
                Ok(done(vec![("supportedVersions", Json::Arr(known)), ("capabilities", abilities()), ("instructions", text(INSTRUCTIONS))], true))
            }
            "tools/list" => Ok(done(vec![("tools", json::parse(TOOLS).unwrap_or(Json::Arr(Vec::new())))], true)),
            "prompts/list" => Ok(done(vec![("prompts", prompts())], true)),
            "prompts/get" => {
                let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let Some(p) = PROMPTS.iter().find(|p| p.0 == name) else { return Err((-32602, format!("Unknown prompt: {}", name), None)) };
                let Some(what) = params.get("arguments").and_then(|a| a.get(p.3)).and_then(|v| v.as_str()).filter(|v| !v.trim().is_empty()) else {
                    return Err((-32602, format!("{}: '{}' is required: {}", p.0, p.3, p.4), None));
                };
                let said = obj(vec![("role", text("user")), ("content", obj(vec![("type", text("text")), ("text", Json::Str(p.5.replacen("{}", what, 1)))]))]);
                Ok(done(vec![("description", text(p.2)), ("messages", Json::Arr(vec![said]))], false))
            }
            "tools/call" => {
                let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                if !TOOLS.contains(&format!("\"name\":\"{}\"", name)) || name.is_empty() {
                    return Err((-32602, format!("Unknown tool: {}", name), None));
                }
                let none = obj(vec![]);
                let args = params.get("arguments").unwrap_or(&none);
                // A fault in one drawing must not end the server.
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.tool)(name, args))).unwrap_or_else(|_| Err("doug stopped on this file: a fault in doug itself".to_string()));
                let (content, bad) = match r {
                    Ok(c) => (c, false),
                    Err(e) => (vec![Content::Text(e)], true),
                };
                let content = content
                    .into_iter()
                    .map(|c| match c {
                        Content::Text(t) => obj(vec![("type", text("text")), ("text", Json::Str(t))]),
                        Content::Png(b) => obj(vec![("type", text("image")), ("data", Json::Str(base64(&b))), ("mimeType", text("image/png"))]),
                    })
                    .collect();
                Ok(done(vec![("content", Json::Arr(content)), ("isError", Json::Bool(bad))], false))
            }
            m => Err((-32601, format!("Method not found: {}", m), None)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const META: &str = r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}"#;

    fn tool(name: &str, args: &Json) -> Result<Vec<Content>, String> {
        match args.get("topic").and_then(|t| t.as_str()) {
            Some("bad") => Err("no such card".to_string()),
            Some("panic") => panic!("on purpose"),
            _ => Ok(vec![Content::Text(name.to_string()), Content::Png(vec![1, 2, 3, 4])]),
        }
    }

    fn ask(s: &mut Server, line: &str) -> Json {
        let r = s.answer(line).expect("a reply");
        assert!(!r.contains('\n'), "one line");
        json::parse(&r).expect("json")
    }

    fn code(j: &Json) -> i64 {
        j.get("error").and_then(|e| e.get("code")).and_then(|c| c.as_i64()).unwrap_or(0)
    }

    #[test]
    fn base64_pads() {
        assert_eq!((base64(b"Man"), base64(b"Ma"), base64(b"M"), base64(b"")), ("TWFu".into(), "TWE=".into(), "TQ==".into(), String::new()));
    }

    #[test]
    fn a_client_of_today_discovers_lists_and_calls() {
        let mut s = Server::new(&tool);
        let d = ask(&mut s, &format!(r#"{{"jsonrpc":"2.0","id":"d","method":"server/discover","params":{{{}}}}}"#, META));
        let r = d.get("result").unwrap();
        assert_eq!(r.get("supportedVersions").unwrap().as_arr().unwrap()[0].as_str(), Some(NOW));
        assert_eq!(r.get("resultType").unwrap().as_str(), Some("complete"));
        let l = ask(&mut s, &format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{{{}}}}}"#, META));
        assert_eq!(l.get("result").unwrap().get("tools").unwrap().as_arr().unwrap().len(), 11);
        let c = ask(&mut s, &format!(r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"doug_spec","arguments":{{}},{}}}}}"#, META));
        let c = c.get("result").unwrap();
        assert_eq!(c.get("isError").unwrap().as_bool(), Some(false));
        assert_eq!(c.get("content").unwrap().as_arr().unwrap()[1].get("data").unwrap().as_str(), Some("AQIDBA=="));
        // No version, a wrong one, an unknown tool.
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#)), -32602);
        assert_eq!(code(&ask(&mut s, &format!(r#"{{"jsonrpc":"2.0","id":4,"method":"tools/list","params":{{{}}}}}"#, META.replace("2026-07-28", "1900-01-01")))), -32022);
        assert_eq!(code(&ask(&mut s, &format!(r#"{{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{{"name":"rm",{}}}}}"#, META))), -32602);
    }

    #[test]
    fn a_ready_request_carries_the_users_words() {
        let mut s = Server::new(&tool);
        ask(&mut s, r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#);
        let l = ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"prompts/list"}"#);
        assert_eq!(l.get("result").unwrap().get("prompts").unwrap().as_arr().unwrap().len(), PROMPTS.len());
        let g = ask(&mut s, r#"{"jsonrpc":"2.0","id":2,"method":"prompts/get","params":{"name":"draw","arguments":{"what":"a red owl"}}}"#);
        let m = g.get("result").unwrap().get("messages").unwrap().as_arr().unwrap()[0].get("content").unwrap().get("text").unwrap().as_str().unwrap().to_string();
        assert!(m.contains("a red owl") && !m.contains("{}"));
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":3,"method":"prompts/get","params":{"name":"draw"}}"#)), -32602);
    }

    #[test]
    fn an_earlier_client_opens_and_calls_without_a_version() {
        let mut s = Server::new(&tool);
        let i = ask(&mut s, r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#);
        assert_eq!(i.get("result").unwrap().get("protocolVersion").unwrap().as_str(), Some("2025-06-18"));
        assert!(s.answer(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());
        let l = ask(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#);
        assert!(l.get("result").unwrap().get("resultType").is_none());
        assert!(ask(&mut s, r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#).get("result").is_some());
        assert_eq!(code(&ask(&mut s, r#"{"jsonrpc":"2.0","id":3,"method":"resources/list"}"#)), -32601);
        // A tool's fault is a result to read, not a protocol error, and never ends the server.
        for bad in ["bad", "panic"] {
            let c = ask(&mut s, &format!(r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"name":"doug_spec","arguments":{{"topic":"{}"}}}}}}"#, bad));
            assert_eq!(c.get("result").unwrap().get("isError").unwrap().as_bool(), Some(true));
        }
        assert_eq!(code(&ask(&mut s, "{nonsense")), -32700);
    }
}
