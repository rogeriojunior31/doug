# Getting started

Two ways to use Doug: ask an AI agent for a drawing in your own words, or write the text files
yourself in a terminal. Both make the same files.

## 1. Install

You need [Rust](https://rustup.rs) to build it (stable; Doug has no other dependency).

```text
git clone https://github.com/rogeriojunior31/doug
cd doug
.\install.ps1 -AddPath        Windows
./install.sh                  Linux, macOS
```

`doug help` in a new terminal shows that it works. The program is one file and holds everything it
needs: starters, the language and the agent skill.

## 2. Connect the app you talk to

```text
doug setup claude             Claude Code: installs the skill and adds the MCP server
doug setup                    prints what to paste for the others
```

| App | What to do |
|---|---|
| Claude Code | `doug setup claude`, then open a new session |
| Claude Desktop | Settings > Developer > Edit Config, paste what `doug setup` prints, restart the app. Files go in a `doug` folder in your home folder |
| Cursor | Paste it in `.cursor/mcp.json` of the project, or `~/.cursor/mcp.json` |
| VS Code | Paste it in `.vscode/mcp.json` of the project |
| Codex | Run the `codex mcp add` line it prints |
| Another | Any app that takes MCP servers: the command is `doug` with the argument `mcp`, and `--dir FOLDER` when the app has no project folder |

If a config file already lists servers, add only the `"doug"` entry beside them.

`doug setup claude` changes two things: the folder `~/.claude/skills/doug-sprites`, and a `doug` entry
in Claude Code's own list. To undo it, run `claude mcp remove --scope user doug` and delete the folder.

## 3. Ask

No need to know the format. For example:

- "Draw me a fat orange cat with a crown, standing and walking."
- "Make a skeleton knight for a game seen from above, with idle, walk, attack and death, 4 directions."
- "Give it a red and a blue version, and one with a helmet."
- "Put the cat and the knight in a scene at night, by a lantern."
- "Export it for Godot."

In Claude Code the server also adds ready requests to the `/` menu: `/mcp__doug__draw`,
`/mcp__doug__animate` and `/mcp__doug__scene`.

What helps: say what it is for (a game, a sticker, an avatar), how big, seen from where (the side,
above), and two or three traits that make it *this* character. Then ask for changes as you would to
an artist: "the tail is too thin", "slower walk", "darker coat".

## 4. Where the files are

Beside each `fox.char`, a folder `out/fox/` holds:

| File | What |
|---|---|
| `idle.gif`, `walk.gif`, ... | Each clip, enlarged, to look at or share |
| `look.png` | Every drawing and every frame on one picture |
| `fix.png` | The pixels the checks found, marked (only when there are some) |
| `report.json` | The list of what to fix, for programs |

The `.char` file is the drawing itself: keep it, and everything else can be made again. A scene is a
`.scene` file, with its GIF in `out/NAME/scene.gif`.

For a game, ask for an export or run `doug export fox.char --format aseprite -o fox.json`: `fox.png`
has every frame, and `fox.json` the frames, tags and durations as Aseprite writes them, which game
engines read directly or through an importer.

## By hand, in a terminal

```sh
mkdir -p my-art && cd my-art
doug new hound -o fox.char          # a whole animal to change
doug make fox.char                  # look at out/fox/look.png; it prints what to fix
doug spec start                     # the language, on short cards
```

Change the file, make it again. Every line and option is in [sprites.md](sprites.md).

## When something is wrong

| What you see | Why, and what to do |
|---|---|
| `doug` is not recognised | It is not on your PATH: run `.\install.ps1 -AddPath` (Windows) or add the folder the installer names, then open a new terminal |
| The app does not list doug | Restart it. In Claude Code, `claude mcp list` shows whether it connects |
| "no `claude` command was found" | Claude Code is not installed for this terminal; the skill is in place, and the message has the line to run later |
| The app works, but I cannot find the files | Ask the agent for the full path; `doug_read` with no file lists what is in its folder |
| Files land in a strange folder | Add `"--dir", "YOUR FOLDER"` after `"mcp"` in the app's config |
| `not touched: ... is not this skill` | A different skill has that folder name: move it, then run setup again |

To update: `git pull`, install again, and run `doug setup claude` again (it renews the skill). Close
the apps that use Doug first.
