// The Model Context Protocol over a line of JSON a message: an agent's program starts `doug mcp`
// and calls its tools. Two generations of clients are served: 2026-07-28, where every request
// carries its version in `_meta`, and the earlier ones, which open with `initialize`. This module
// holds the protocol; the tools' work is the caller's.

use crate::adapt::json::{self, Json};

const NOW: &str = "2026-07-28";
const EARLIER: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Doug draws pixel-art characters and animations from text (.char files). Read doug_spec `start` first. Write or change a file, call doug_make, look at the picture it returns, fix what it lists, and again until nothing fails and it looks right.";

/// What a tool returns: words and pictures.
pub enum Content {
    Text(String),
    Png(Vec<u8>),
}

/// The tools, as `tools/list` gives them.
const TOOLS: &str = r##"[
{"name":"doug_spec","title":"Read the sprite language","description":"The language on short cards: start, model (shapes and joints), stance (poses), clip, frame, item (effects), colour, rows (pixels by hand), rig, style, cast (variants), fix (what each fault means), all.","inputSchema":{"type":"object","properties":{"topic":{"type":"string","description":"A card's name; start when left out"}}},"annotations":{"readOnlyHint":true}},
{"name":"doug_new","title":"Start from a whole character","description":"Writes a whole character to change: golem (a creature with variants), duelist (a person with a bare face, hair and a cape), hound (an animal on four legs that walks), shrine (scenery), burst (an effect), alchemist (a hooded person with two weapons). Never replaces a file.","inputSchema":{"type":"object","properties":{"starter":{"type":"string","enum":["golem","duelist","hound","shrine","burst","alchemist"]},"file":{"type":"string","description":"The .char file to write"}},"required":["starter","file"]},"annotations":{"destructiveHint":false}},
{"name":"doug_make","title":"Draw and check a character","description":"Draws a character and returns one picture of every view and every clip's frames, a list of what to fix (worst first, with how), and the pixels to fix marked. Give `file` (a .char), or `text` (a whole .char) to preview without writing, or both to write the text to the file first, replacing it. With a file it also writes look.png, a GIF a clip and report.json in out/NAME beside it.","inputSchema":{"type":"object","properties":{"file":{"type":"string","description":"A .char file"},"text":{"type":"string","description":"A whole .char file's text"},"clips":{"type":"array","items":{"type":"string"},"description":"Only these clips"},"set":{"type":"object","additionalProperties":{"type":"string"},"description":"Slot values"},"palette":{"type":"string"},"variant":{"type":"string","description":"One of the file's variants, or all: every one, with a picture of the cast"}}}},
{"name":"doug_export","title":"Export a sheet for a game","description":"Writes every clip as one PNG sheet with an Aseprite-style JSON beside it (frame tags, durations).","inputSchema":{"type":"object","properties":{"file":{"type":"string","description":"A .char file"},"out":{"type":"string","description":"The .json to write; the .png goes beside it"},"clips":{"type":"array","items":{"type":"string"}},"set":{"type":"object","additionalProperties":{"type":"string"}},"palette":{"type":"string"},"variant":{"type":"string","description":"One of the file's variants, or all: a sheet each"},"normals":{"type":"boolean","description":"Also a normal map sheet"}},"required":["file","out"]}}
]"##;

fn obj(kv: Vec<(&str, Json)>) -> Json {
    Json::Obj(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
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
            return Ok(obj(vec![("protocolVersion", text(version)), ("capabilities", obj(vec![("tools", obj(vec![]))])), ("serverInfo", me), ("instructions", text(INSTRUCTIONS))]));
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
                Ok(done(vec![("supportedVersions", Json::Arr(known)), ("capabilities", obj(vec![("tools", obj(vec![]))])), ("instructions", text(INSTRUCTIONS))], true))
            }
            "tools/list" => Ok(done(vec![("tools", json::parse(TOOLS).unwrap_or(Json::Arr(Vec::new())))], true)),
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
        assert_eq!(l.get("result").unwrap().get("tools").unwrap().as_arr().unwrap().len(), 4);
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
