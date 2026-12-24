// Engine v2: sprites as region grids, finished by a style (docs/engine-v2.md).
//
// A sprite is a grid of chars, one per pixel, each naming the region (part) the pixel belongs to.
// A style is an ordered list of passes that turn that grid into colours: shading from ramps,
// despeckling, a local lamp, lifting dark edges, glints, sparks, an outline. Clips (`anim`) pose
// the grid frame by frame before the style runs (moving, cutting and turning parts, with `rotate`
// for a clean pixel-art rotation, and posing `bones` by forward and inverse kinematics) and draw
// items (`draw`) around the body. Nothing here reads files; `format` parses the text files (`template` first expands a template: slots,
// `extends`, parts placed from a library) and `cli` does the IO.

pub mod anim;
pub mod bones;
pub mod clean;
pub mod draw;
pub mod format;
pub mod grid;
pub mod light;
pub mod lint;
pub mod motion;
pub mod ramp;
pub mod rotate;
pub mod sheet;
pub mod style;
pub mod template;
pub mod upscale;
pub mod validate;
pub mod water;

use std::collections::HashMap;

pub type Rgb = [u8; 3];

/// How a region gets its colour.
#[derive(Clone, Debug, PartialEq)]
pub enum Region {
    /// Shaded by the style from a named ramp (tones dark to light).
    Ramp(String),
    /// Always one tone of a ramp, never shaded.
    Tone(String, usize),
    /// One colour, never shaded.
    Flat(Rgb),
}

/// A local light: edges facing it take a ramp's top tones, warmed toward its colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Lamp {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub c: Rgb,
}

/// A glint: two bright pixels from (x, y) rightwards, optionally only over some regions.
#[derive(Clone, Debug, PartialEq)]
pub struct Glint {
    pub x: i32,
    pub y: i32,
    pub on: Option<String>,
}

/// A seam: a 4-connected stroke of `ch` from (x0, y0) to (x1, y1), drawn only over ink.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
    pub ch: char,
}

/// A `game` line: the joints whose polygons hit and are hit, the points, the polygons' corners
/// and the game's ticks a second.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Game {
    pub hit: Vec<String>,
    pub hurt: Vec<String>,
    pub points: Vec<String>,
    pub hull: Option<usize>,
    pub ticks: Option<f64>,
}

/// One character or template, as its file describes it.
#[derive(Clone, Debug, Default)]
pub struct Sprite {
    pub name: String,
    pub w: usize,
    pub h: usize,
    pub ramps: HashMap<String, Vec<Rgb>>,
    pub regions: HashMap<char, Region>,
    /// The main drawing, in run-length rows (`"8. 5h k 2y k 7v"`).
    pub rows: Vec<String>,
    /// Other drawings of the same character (a front view, without a weapon), by name.
    pub views: HashMap<String, Vec<String>>,
    pub marks: Vec<Mark>,
    pub glints: Vec<Glint>,
    pub lamp: Option<Lamp>,
    /// Flat regions' colour on odd frames (a flame's flicker).
    pub flicker: HashMap<char, Rgb>,
    /// Spark pixels on even and odd frames, drawn only while `spark_need` is in the grid.
    pub sparks: [Vec<(i32, i32)>; 2],
    pub spark_need: Option<char>,
    pub style: style::Style,
    /// Named selections of cells the clips' operations refer to (`group head chars=hvyk rows=0-10`).
    pub groups: HashMap<String, anim::Sel>,
    /// The rig: bones over the drawing's cells, parents before children (`bone` lines).
    pub bones: Vec<bones::Bone>,
    /// Pieces of the drawing a frame can place again, turned (a held weapon).
    pub pieces: HashMap<String, anim::PieceDef>,
    /// Small pictures with their own colours (a glove, a fist), placed by frames.
    pub pics: HashMap<String, Pic>,
    /// The clips, in file order.
    pub clips: Vec<anim::Clip>,
    /// Fields an adapter writes into a sheet, in order (`sheet KEY [JSON]`): the core does not read
    /// them; a key without a value marks where a field the adapter makes goes.
    pub sheet: Vec<(String, Option<String>)>,
    /// Lint rules waived on purpose, with the reason (`lint allow RULE TARGET because ...`): (rule,
    /// target, reason).
    pub lint_allow: Vec<(String, String, String)>,
    /// What a game needs of the file (`require clips A,B` and `require event NAME in A,B`): the
    /// clips, and the event each must have; `doug check` fails when one is missing.
    pub requires: Vec<(Vec<String>, Option<String>)>,
    /// What a game reads from the sheet (`game hit= hurt= points= hull= ticks=`): an export with
    /// `--scene` takes each from here unless its command line names it.
    pub game: Option<Game>,
    /// `require colours N`: the most colours the drawing and its clips may use together (a game's
    /// indexed palette).
    pub colours: Option<usize>,
    /// Which solid of the model each pixel of its drawings comes from.
    pub owners: Option<std::sync::Arc<crate::model::Owners>>,
    /// Angle sheets of the bones with `angles=N`, by bone index (built when the file is read).
    pub sheets: HashMap<usize, sheet::Sheet>,
    /// Approved `angle` blocks as read: (bone, degrees, cells), applied when the sheets are built.
    pub angle_blocks: Vec<(String, f64, Vec<sheet::Px>)>,
    /// Drawn poses as read (`pose BONE NAME angle=DEG ...` blocks): (bone, name, degrees, cells),
    /// added to the bone's sheet as entries of their own.
    pub pose_blocks: Vec<(String, String, f64, Vec<sheet::Px>)>,
    /// The region char standing for each colour of a sheet's entries (a flat region each).
    pub held_char: HashMap<Rgb, char>,
    /// Colourways (`palette NAME RAMP=... ...`): each replaces the named ramps, same step count, so
    /// one drawing renders in many colours. In file order.
    pub palettes: Vec<(String, Vec<(String, Vec<Rgb>)>)>,
    /// A generated ramp's settings (steps, hue, saturation, spread), for `palette ... RAMP=gen:#base`.
    pub ramp_gen: HashMap<String, (usize, f64, f64, Option<f64>)>,
    /// Colours that give light (`glow #c ...`): a lit tip, an eye, a lamp's flame. The light
    /// preview leaves them as drawn, and lint does not count them as stray pixels.
    pub glow: Vec<Rgb>,
    /// The character as joints and solids (`model` block); `model::build` draws it.
    pub model: Option<crate::model::Model>,
}

/// A small picture: literal rows, one char per pixel, each char's colour in `keys` (a char with
/// no key takes its flat region's colour, else is empty).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pic {
    pub keys: HashMap<char, Rgb>,
    pub rows: Vec<String>,
}

/// A finished frame: `w * h` pixels, `None` where empty.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Option<Rgb>>,
}

impl Sprite {
    /// What the file's `require` lines ask that it lacks, a line each. A clip with `dirs=` is
    /// required in every way it is seen (`lunge` is `lunge-right`, `lunge-left`, ...).
    pub fn unmet(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (clips, event) in &self.requires {
            for n in clips.iter().flat_map(|n| self.clip_names(Some(std::slice::from_ref(n)))) {
                let n = &n;
                match (self.clips.iter().find(|c| &c.name == n), event) {
                    (None, _) => out.push(format!("require: no clip '{}'", n)),
                    (Some(c), Some(e)) if !c.frames.iter().any(|f| f.events.contains(e)) => out.push(format!("require: clip '{}' has no frame with event={}", n, e)),
                    _ => {}
                }
            }
        }
        out
    }

    /// The clips asked for (all when None); a clip's name with `dirs=` stands for its every way.
    pub fn clip_names(&self, only: Option<&[String]>) -> Vec<String> {
        let Some(only) = only else { return self.clips.iter().map(|c| c.name.clone()).collect() };
        only.iter()
            .flat_map(|n| {
                let ways: Vec<String> = self.clips.iter().filter(|c| c.way.as_ref().is_some_and(|w| &w.0 == n)).map(|c| c.name.clone()).collect();
                if ways.is_empty() { vec![n.clone()] } else { ways }
            })
            .collect()
    }

    /// The region grid of the main drawing (`view` None) or of a named view.
    pub fn grid(&self, view: Option<&str>) -> Result<grid::Grid, String> {
        match view {
            None => Ok(grid::Grid::from_rows(&self.rows, self.w, self.h, &self.marks)),
            Some(v) => match self.views.get(v) {
                // A view is drawn whole: the main drawing's marks would cross its own seams.
                Some(rows) => Ok(grid::Grid::from_rows(rows, self.w, self.h, &[])),
                None => Err(format!("{}: no view '{}'", self.name, v)),
            },
        }
    }

    /// Renders a drawing through the sprite's style. `odd` picks the odd-frame flicker and sparks.
    pub fn render(&self, view: Option<&str>, odd: bool) -> Result<Frame, String> {
        let g = self.grid(view)?;
        Ok(style::apply(self, &g, odd))
    }
}

pub fn hex(s: &str) -> Option<Rgb> {
    let s = s.strip_prefix('#')?;
    if s.len() != 6 || !s.is_ascii() {
        return None;
    }
    let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok();
    Some([p(0)?, p(2)?, p(4)?])
}

pub fn hex_of(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// Relative luminance, 0 to 1 (Rec. 709 weights on the 8-bit values).
pub fn luma(c: Rgb) -> f64 {
    (0.2126 * c[0] as f64 + 0.7152 * c[1] as f64 + 0.0722 * c[2] as f64) / 255.0
}

/// `a` moved toward `b` by `t`, each channel rounded half up.
pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let m = |i: usize| (a[i] as f64 + (b[i] as f64 - a[i] as f64) * t + 0.5).floor() as u8;
    [m(0), m(1), m(2)]
}
