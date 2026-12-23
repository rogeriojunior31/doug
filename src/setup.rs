// Putting doug in an agent's hands: the agent skill, built into the program, and how each app starts
// the MCP server (`doug setup`). Writes nothing: the caller does.

/// The agent skill's files, by their path in its folder.
pub const SKILL: &[(&str, &str)] = &[
    ("SKILL.md", include_str!("../skills/doug-sprites/SKILL.md")),
    ("examples/imp.char", include_str!("../skills/doug-sprites/examples/imp.char")),
    ("reference/drawing.md", include_str!("../skills/doug-sprites/reference/drawing.md")),
    ("reference/export.md", include_str!("../skills/doug-sprites/reference/export.md")),
    ("reference/game.md", include_str!("../skills/doug-sprites/reference/game.md")),
    ("reference/model.md", include_str!("../skills/doug-sprites/reference/model.md")),
    ("reference/motion.md", include_str!("../skills/doug-sprites/reference/motion.md")),
    ("reference/quality.md", include_str!("../skills/doug-sprites/reference/quality.md")),
    ("reference/rows.md", include_str!("../skills/doug-sprites/reference/rows.md")),
    ("reference/templates.md", include_str!("../skills/doug-sprites/reference/templates.md")),
    ("scripts/export-cast.sh", include_str!("../skills/doug-sprites/scripts/export-cast.sh")),
    ("scripts/review-cast.sh", include_str!("../skills/doug-sprites/scripts/review-cast.sh")),
    ("starter/beast.char", include_str!("../skills/doug-sprites/starter/beast.char")),
    ("starter/burst.char", include_str!("../skills/doug-sprites/starter/burst.char")),
    ("starter/duelist.char", include_str!("../skills/doug-sprites/starter/duelist.char")),
    ("starter/goblin.char", include_str!("../skills/doug-sprites/starter/goblin.char")),
    ("starter/golem.char", include_str!("../skills/doug-sprites/starter/golem.char")),
    ("starter/hound.char", include_str!("../skills/doug-sprites/starter/hound.char")),
    ("starter/shrine.char", include_str!("../skills/doug-sprites/starter/shrine.char")),
];

/// Whether a SKILL.md is this skill's: only then is a folder written over.
pub fn is_ours(card: &str) -> bool {
    card.lines().any(|l| l.trim_end() == "name: doug-sprites")
}

fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// How to connect each app: `exe` is this program, `dir` where an app with no project folder puts
/// its files.
pub fn guide(exe: &str, dir: &str) -> String {
    // A path with a space must stay one word in a terminal.
    let word = if exe.contains(' ') { format!("\"{}\"", exe) } else { exe.to_string() };
    let server = format!("{{ \"command\": {}, \"args\": [\"mcp\"] }}", quoted(exe));
    let desk = format!("{{ \"command\": {}, \"args\": [\"mcp\", \"--dir\", {}] }}", quoted(exe), quoted(dir));
    format!(
        "Connect doug to the app you talk to. Then ask it, in your own words: \"draw me a fox in pixel art\".

Claude Code (does it for you: the agent skill and the MCP server)
  doug setup claude

Claude Desktop: Settings > Developer > Edit Config, then restart the app
  {{ \"mcpServers\": {{ \"doug\": {} }} }}

Cursor: in .cursor/mcp.json of a project, or ~/.cursor/mcp.json for all
  {{ \"mcpServers\": {{ \"doug\": {} }} }}

VS Code: in .vscode/mcp.json of a project
  {{ \"servers\": {{ \"doug\": {} }} }}

Codex
  codex mcp add doug -- {} mcp

Antigravity (does it for you: the agent skill and the MCP server)
  doug setup agy

Any other app that takes MCP servers: the command is {} with the argument mcp (and --dir FOLDER, where
its files go, when the app has no project folder). When a config file already has servers, add only the
\"doug\" entry beside them.
",
        desk, server, server, word, word
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_skill_inside_the_program_is_the_whole_folder() {
        fn walk(dir: &std::path::Path, base: &std::path::Path, out: &mut Vec<String>) {
            for e in std::fs::read_dir(dir).expect("reads").flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, base, out);
                } else {
                    out.push(p.strip_prefix(base).expect("inside").to_string_lossy().replace('\\', "/"));
                }
            }
        }
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/doug-sprites");
        let mut there = Vec::new();
        walk(&base, &base, &mut there);
        there.sort();
        let mut here: Vec<String> = SKILL.iter().map(|f| f.0.to_string()).collect();
        here.sort();
        assert_eq!(here, there);
        assert!(is_ours(SKILL[0].1));
    }

    #[test]
    fn the_guides_json_reads_with_a_windows_path() {
        let g = guide("C:\\Program Files\\doug.exe", "C:\\Users\\me\\doug");
        let configs: Vec<&str> = g.lines().map(str::trim).filter(|l| l.starts_with('{')).collect();
        assert_eq!(configs.len(), 3);
        for c in configs {
            let j = crate::adapt::json::parse(c).expect("json");
            let s = j.get("mcpServers").or(j.get("servers")).and_then(|s| s.get("doug")).expect("a server");
            assert_eq!(s.get("command").and_then(|c| c.as_str()), Some("C:\\Program Files\\doug.exe"));
        }
        assert!(g.contains("-- \"C:\\Program Files\\doug.exe\" mcp"));
    }
}
