# Getting started

Two ways to use Doug: ask an AI agent for a drawing in your own words, or write the text files
yourself in a terminal. Both make the same files.

## 1. Install

Pick one way; each puts `doug` on your PATH. Open a new terminal afterwards.

| Way | Install | Update |
|---|---|---|
| Installer, Windows | `powershell -ExecutionPolicy Bypass -c "irm https://github.com/rogeriojunior31/doug/releases/latest/download/doug-installer.ps1 \| iex"` | `doug update` |
| Installer, Linux and macOS | `curl --proto '=https' --tlsv1.2 -LsSf https://github.com/rogeriojunior31/doug/releases/latest/download/doug-installer.sh \| sh` | `doug update` |
| Scoop (Windows) | `scoop bucket add doug https://github.com/rogeriojunior31/doug` then `scoop install doug` | `scoop update doug` |
| winget (Windows) | `winget install rogeriojunior31.Doug` | `winget upgrade rogeriojunior31.Doug` |
| cargo, from the source | `cargo install --git https://github.com/rogeriojunior31/doug --locked` | the same with `--force` |

The installer puts `doug` and its updater `doug-update` in `~/.local/bin` (on Windows
`%USERPROFILE%\.local\bin`) and adds the folder to your PATH. Each release on
[GitHub](https://github.com/rogeriojunior31/doug/releases) lists its archives with their sha256, for one system at a time. winget
takes a few days to have a new release: Microsoft reviews each one. cargo needs
[Rust](https://rustup.rs) (stable; Doug has no other dependency); in a clone,
`cargo install --path . --locked` does the same.

`doug help` in a new terminal shows that it works. The program is one file and holds everything it
needs: starters, the language and the agent skill.

### Updates

Once a day, a command you type asks GitHub in the background whether a newer release is out (the
answer is kept in `%LOCALAPPDATA%\doug` or `~/.cache/doug`); when one is, the next command says
so, with the line that updates the way you installed. `doug update --check` asks now. Nothing is
installed without you: `doug update` does it.

- Installed by the installer, `doug update` runs `doug-update`, which replaces the program (even
  while an MCP server runs it), then writes the new skill where one was installed.
- Installed by Scoop, it runs `scoop update doug`. Installed by winget or cargo, it says the line
  to run: they write over the running file, so they run after doug ends.
- A program built in a checkout (`target/release`) never asks. `DOUG_NO_UPDATE_CHECK=1` turns the
  daily question off.

MCP servers keep the program they started with: reconnect them after an update (Claude Code:
`/mcp`). An older Doug put in `%LOCALAPPDATA%\Programs\doug` by the old `install.ps1`: delete
that folder and its PATH entry, then run `doug setup claude` (or `agy`) again so the MCP server
starts the new one.

## 2. Connect the app you talk to

```text
doug setup claude             Claude Code: installs the skill and adds the MCP server
doug setup agy                Antigravity: installs the skill and adds the MCP server
doug setup                    prints what to paste for the others
```

| App | What to do |
|---|---|
| Claude Code | `doug setup claude`, then open a new session |
| Claude Desktop | Settings > Developer > Edit Config, paste what `doug setup` prints, restart the app. Files go in a `doug` folder in your home folder |
| Cursor | Paste it in `.cursor/mcp.json` of the project, or `~/.cursor/mcp.json` |
| VS Code | Paste it in `.vscode/mcp.json` of the project |
| Codex | Run the `codex mcp add` line it prints |
| Antigravity (`agy`) | `doug setup agy`, then open a new session (in a Doug checkout `.agents/skills.json` also loads the skill automatically) |
| Another | Any app that takes MCP servers: the command is `doug` with the argument `mcp`, and `--dir FOLDER` when the app has no project folder |

If a config file already lists servers, add only the `"doug"` entry beside them.

`doug setup claude` changes two things: the folder `~/.claude/skills/doug-sprites`, and a `doug` entry
in Claude Code's own list. To undo it, run `claude mcp remove --scope user doug` and delete the folder.

`doug setup agy` changes `~/.gemini/config/skills/doug-sprites` and adds `doug` to
`~/.gemini/config/mcp_config.json` via `agy mcp add`. To undo it, run `agy mcp remove doug` and
delete the folder.

## 3. Ask

No need to know the format. For example:

- "Draw me a fat orange cat with a crown, standing and walking."
- "Make a skeleton knight for a game seen from above, with idle, walk, attack and death, 4 directions."
- "Give it a red and a blue version, and one with a helmet."
- "Put the cat and the knight in a scene at night, by a lantern."
- "Export it for Godot."

In Claude Code the server also adds ready requests to the `/` menu: `/mcp__doug__draw`,
`/mcp__doug__animate` and `/mcp__doug__scene`.

In Antigravity (`agy`), open a new session after adding the server or skill; `agy mcp list` confirms
that `doug` is enabled.

What helps: say what it is for (a game, a sticker, an avatar), how big, seen from where (the side,
above), and two or three traits that make it *this* character. Then ask for changes as you would to
an artist: "the tail is too thin", "slower walk", "darker coat".

## 4. Watch, and point

Ask the agent to "open the live page", or run `doug live` in the folder of your characters. The page
follows what the agent changes. Paint over what is wrong and write why, for one frame, several
(Shift+click) or the whole clip: the agent gets the exact frames and area the next time it draws. When it is not working, press the copy button
and paste the line in your chat. The strip at the bottom keeps every version: pick one to compare it,
or to go back to it. More: [sprites.md](sprites.md#the-live-page).

## 5. Where the files are

Beside each `fox.char`, a folder `out/fox/` holds:

| File | What |
|---|---|
| `idle.gif`, `walk.gif`, ... | Each clip, enlarged, to look at or share |
| `look.png` | Every drawing and every frame on one picture |
| `fix.png` | The pixels the checks found, marked (only when there are some) |
| `report.json` | The list of what to fix, for programs |
| `versions/`, `notes.json` | Each text the character had, and your notes, once you use the live page or an agent edits it through the MCP server |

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
| `doug` is not recognised | Open a new terminal. Still not: the installer prints the folder it used; add it to your PATH |
| Windows or macOS warns about the program | The programs are not signed. macOS: `xattr -d com.apple.quarantine ~/.local/bin/doug` |
| The app does not list doug | Restart it (or open a new session). In Claude Code, `claude mcp list` shows whether it connects; in Antigravity, `agy mcp list` shows whether it is enabled |
| "no `claude` command was found" | Claude Code is not installed for this terminal; the skill is in place, and the message has the line to run later |
| The app works, but I cannot find the files | Ask the agent for the full path; `doug_read` with no file lists what is in its folder |
| The live page says Disconnected | The `doug live` command, or the agent's session that opened it, ended: start it again |
| Files land in a strange folder | Add `"--dir", "YOUR FOLDER"` after `"mcp"` in the app's config |
| `not touched: ... is not this skill` | A different skill has that folder name: move it, then run setup again |

To update: [updates](#updates). `doug setup claude` or `doug setup agy` run again renews the
skill atomically, removes files older versions left behind, and updates the MCP server's path if it
changed; `doug setup skills` renews only the skills already installed.
