// Adapters: other programs' file formats, converted at the edges. The sprite core never calls
// them; the command line does (`doug export`, `doug import`, `doug diff`). No IO here either.
//
// - `json`: a small JSON reader and writer (written as JavaScript's `JSON.stringify` writes).
// - `appsheet`: the app sheet format (letter palette, cropped parts, layered frames), out and in.
// - `aseprite`: Aseprite-compatible spritesheet JSON with its PNG.
// - `packed`: the packed sheet (palette index, normal, shine in one RGBA texture) and its palette.

pub mod appsheet;
pub mod aseprite;
pub mod godot;
pub mod json;
pub mod packed;
