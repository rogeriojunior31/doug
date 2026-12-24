// Clips: named lists of frames. A frame poses the region grid with rig operations before the style
// runs (so every frame is shaded as one whole drawing and nothing smears), then places the body on
// the clip's canvas with drawn items around it:
//
//   view    -> drawing ─ops (move, cut, set)─► posed grid ─style─► body pixels ─floor, dissolve─►
//   canvas: under items, back items (outlined), the body at its shift, over items (outlined), fx items
//
// Rig operations pick cells with a selection (chars, rows, columns, a named group) and either move
// them by whole pixels, cut them out, set them to another region char, or turn them about a pivot
// with a pixel-art rotation (`rotate`), optionally leaving a smear along the arc they swept. A
// sprite with bones (`bones`) is posed first: `pose` and `reach` lines turn bones and their
// children, solved from the drawing each frame; the other operations then run on the posed grid.
//
// Motion beyond single frames is settled when a clip is read (`finish`): a frame with `tween=N`
// becomes N frames easing from the previous frame's pose to its own, and a `follow` line makes a
// part (a cape, a plume) repeat its parent's motion some frames late. After that a clip is a plain
// list of frames. Everything here is general; the app a character came from lives only in its data.

use super::draw::{self, Canvas, Item, Library};
use super::draw::js_round;
use super::grid::{Grid, EMPTY};
use super::bones::{self, Ask, Bone};
use super::rotate::{self, Method};
use super::{style, Frame, Lamp, Region, Rgb, Sprite};
use std::collections::HashMap;

/// Which cells an operation takes. Every given test must hold; a cell that is empty never matches.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sel {
    /// A named group (`group NAME ...` line) the cell must also be in.
    pub group: Option<String>,
    /// Only these region chars.
    pub chars: Option<String>,
    /// Not these region chars.
    pub not: Option<String>,
    /// Rows y0..=y1 and columns x0..=x1, inclusive.
    pub rows: Option<(i32, i32)>,
    pub cols: Option<(i32, i32)>,
}

/// What a cell a moved or cut part leaves behind becomes.
#[derive(Clone, Debug, PartialEq)]
pub enum Fill {
    /// Empty.
    None,
    /// The neighbouring cell below, else left, else right (a head lifted off a neck).
    Below,
    /// The neighbouring cell left, else right, else below (gear lifted off a body).
    Side,
    /// This region char (the body under a limb).
    With(char),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// Moves the selected cells by (dx, dy) whole pixels; `behind`: they only land on empty cells
    /// (or on the cells they left), passing behind the rest.
    Move { sel: Sel, dx: i32, dy: i32, fill: Fill, behind: bool },
    /// Takes the selected cells away.
    Cut { sel: Sel, fill: Fill },
    /// Turns the selected cells into region char `to` (`.` empties them): a blink, a dropped part.
    Set { sel: Sel, to: char },
    /// Turns the selected cells `angle` degrees (clockwise, as drawn) about `about` with a
    /// pixel-art rotation; with a smear, the arc the part swept since the previous frame is drawn
    /// in the smear's region char behind it. `behind` puts the turned cells only where the grid
    /// is empty, so the part passes behind the body (a sword raised behind the head).
    Turn { sel: Sel, about: (f64, f64), angle: f64, fill: Fill, smear: Option<Smear>, behind: bool, method: Method },
    /// Sets bone `bone`'s angle relative to its parent and moves it (and its children) by whole
    /// pixels. `behind`: this frame the bone only lands on empty cells.
    Pose { bone: usize, angle: f64, by: (i32, i32), smear: Option<Smear>, behind: bool },
    /// Two-bone IK: bone `bone` and its parent turn so its tip reaches `to`; `bend` picks the side
    /// the joint bends to (1 clockwise, -1 the other; None: as drawn).
    /// With `onto`, the target is that bone's pivot (a hand that stays on a grip) and is not eased.
    Reach { bone: usize, to: (f64, f64), onto: Option<usize>, bend: Option<i8>, smear: Option<Smear>, behind: bool },
}

/// The arc a turning part leaves: empty cells it swept since the previous frame (from `from`
/// degrees), out to its reach and `depth` of the way in at its leading edge, tapering to its
/// trailing edge. `from` is filled in when the clip is read.
#[derive(Clone, Debug, PartialEq)]
pub struct Smear {
    pub ch: char,
    pub depth: f64,
    pub from: f64,
}

/// How in-between frames move from one key pose to the next: `t` in 0..1 to a fraction of the way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Ease {
    #[default]
    Linear,
    /// Slow start, fast end (a swing gathering speed).
    In,
    /// Fast start, slow end (settling).
    Out,
    /// Slow at both ends.
    InOut,
    /// Stays on the previous pose and jumps on the last frame.
    Hold,
    /// Eases out of the pose, goes past the next by about a tenth of the move near the end and
    /// comes back onto it on the last frame (a blade that overshoots and settles).
    Back,
    /// A cardinal spline through the keys before and after (the frame's `tension`: 0 a
    /// Catmull-Rom curve, 1 straight lines), so motion flows through a key instead of stopping.
    Spline,
}

/// A key pose's kind (`frame KIND [MS]`): a named key with a default time and in-between spacing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// The wind-up before an action, held so it reads: 167 ms, in-betweens bunched at the key.
    Anticipation,
    /// A pose kept on screen: 167 ms, settling into it.
    Hold,
    /// The hit: 67 ms, the in-betweens gathering speed into it.
    Contact,
    /// A hit that lands: a contact with the hit-stop and shake of the clip's weight (medium when
    /// it has none) unless the frame gives its own.
    Impact,
    /// The way back to rest after an action: 100 ms, slow at both ends.
    Recovery,
    /// A body pressed down (a landing, a crouch before a jump): 67 ms, settling.
    Squash,
    /// A body drawn out in the fast part of an action: 33 ms, gathering speed.
    Stretch,
}

impl Kind {
    pub fn parse(w: &str) -> Option<Kind> {
        Some(match w {
            "anticipation" => Kind::Anticipation,
            "hold" => Kind::Hold,
            "contact" => Kind::Contact,
            "impact" => Kind::Impact,
            "recovery" => Kind::Recovery,
            "squash" => Kind::Squash,
            "stretch" => Kind::Stretch,
            _ => return None,
        })
    }

    /// Its default time in ms, for a clip of this weight (none: medium): a light blow gathers
    /// and recovers fast, a heavy one slow; the hit itself is as quick for all.
    pub fn ms(self, weight: Option<Weight>) -> f64 {
        let w = weight.unwrap_or(Weight::Medium);
        match (self, w) {
            (Kind::Anticipation | Kind::Hold, Weight::Light) => 100.0,
            (Kind::Anticipation | Kind::Hold, Weight::Medium) => 167.0,
            (Kind::Anticipation | Kind::Hold, Weight::Heavy) => 250.0,
            (Kind::Recovery, Weight::Light) => 67.0,
            (Kind::Recovery, Weight::Medium) => 100.0,
            (Kind::Recovery, Weight::Heavy) => 150.0,
            (Kind::Contact | Kind::Impact | Kind::Squash, _) => 67.0,
            (Kind::Stretch, _) => 33.0,
        }
    }

    /// The in-between spacing into it when the frame gives no `ease`: next to the keys. Into a hit
    /// or a stretch the in-betweens gather speed (bunched at the key before); into any other key
    /// they slow down (bunched at this one); a recovery is slow at both ends.
    pub fn ease(self) -> Ease {
        match self {
            Kind::Contact | Kind::Impact | Kind::Stretch => Ease::In,
            Kind::Recovery => Ease::InOut,
            _ => Ease::Out,
        }
    }
}

/// Earlier frames drawn as fading copies behind a frame (a dash's trail): the `n` frames before
/// it, the nearest first, each in two tones of `c` (its light and dark pixels; its lower and right
/// rim dark), each further copy darker toward the ink and thinner (copy k keeps one row in k);
/// only on empty pixels a pixel clear of the frame's own figure.
#[derive(Clone, Debug, PartialEq)]
pub struct Afterimage {
    pub n: usize,
    pub c: Rgb,
}

/// A follower on a spring (second-order dynamics): `f` its natural frequency in Hz, `z` its
/// damping (under 1 overshoots), `r` its response at the start (0: it eases out, over 1: it
/// overshoots ahead); in milliseconds, whatever the frames' durations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub f: f64,
    pub z: f64,
    pub r: f64,
}

impl Ease {
    /// The eased fraction; 0 and 1 map exactly to 0 and 1.
    pub fn at(self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Ease::Linear => t,
            Ease::In => t * t,
            Ease::Out => 1.0 - (1.0 - t) * (1.0 - t),
            Ease::InOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - 2.0 * (1.0 - t) * (1.0 - t)
                }
            }
            Ease::Hold => {
                if t >= 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Ease::Spline => t,
            // Smooth out of the pose, then past the next by about a tenth near the end, and back:
            // a start as gentle as in-out, so the body does not jump on the first frame.
            Ease::Back => t * t * (3.0 - 2.0 * t) + 1.6 * t * t * t * (1.0 - t),
        }
    }
}

/// Secondary motion: the cells of `sel` move as the parent `to` (a group whose `move`s or `turn`s
/// count, a bone, or `body`, the whole-body shift) moved `lag` frames earlier, smoothed by `drag`
/// (0 none, toward 1 slower), filling what they leave with `fill`. When `spring` is set, the
/// follower uses second-order dynamics in milliseconds: a bone follower swings its angle about its
/// pinned pivot (so it never tears off a turning parent); a group follower tracks its attachment
/// point `anchor` through parent moves, bones and turns.
#[derive(Clone, Debug, PartialEq)]
pub struct Follow {
    pub sel: Sel,
    pub to: String,
    pub lag: usize,
    pub drag: f64,
    pub fill: Fill,
    /// Its cells only land on empty cells (a cape behind a held weapon).
    pub behind: bool,
    /// On a spring instead of a frame lag (`f=`, `z=`, `r=`).
    pub spring: Option<Spring>,
    /// A spring follower stays within this many pixels of its parent on each axis (`slack=`), so a
    /// cloak does not tear off a body that hops.
    pub slack: f64,
    /// Where a group follower attaches on the main drawing, so a turning parent bone or `turn`
    /// moves it with the point it hangs from (None: falls back to the parent's pivot).
    pub anchor: Option<(f64, f64)>,
}

/// One frame of a clip.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipFrame {
    pub ms: f64,
    /// The drawing it starts from: a named view, or the main drawing.
    pub view: Option<String>,
    pub ops: Vec<Op>,
    /// The whole body moved on the canvas by whole pixels.
    pub shift: (i32, i32),
    /// Regions drawn in one flat colour for this frame.
    pub recolor: Vec<(char, Rgb)>,
    /// The frame's lamp: None keeps the sprite's, Some(None) turns it off.
    pub lamp: Option<Option<Lamp>>,
    /// Burns the body away: pixels whose noise is under `k` vanish, the next 0.12 take `edge`.
    pub dissolve: Option<(f64, Option<Rgb>)>,
    /// Items beneath the body, unoutlined, fixed on the canvas.
    pub under: Vec<Item>,
    /// Items beneath the body, outlined, moving with the shift.
    pub back: Vec<Item>,
    /// Items over the body, outlined, moving with the shift.
    pub over: Vec<Item>,
    /// Items over everything, unoutlined, fixed on the canvas (light, smears, dust).
    pub fx: Vec<Item>,
    /// As written: reach this frame's pose over `tween` frames from the previous one (0 or 1: at
    /// once), eased by `ease`. `finish` expands it.
    pub tween: usize,
    /// The in-between spacing as written; None: the kind's, else linear.
    pub ease: Option<Ease>,
    /// The spline's tension (`ease=spline tension=T`), 0 to 1.
    pub tension: f64,
    /// Settle (`settle=MS`): after the key, a frame past it (a tenth more of the move that reached
    /// it) and the key again, MS between them. None: the clip's weight says.
    pub settle: Option<f64>,
    /// A key pose's kind (`frame contact`), for its default time and spacing.
    pub kind: Option<Kind>,
    /// Hit-stop: the frame is held this many ms more, everything frozen (followers too).
    pub hitstop: f64,
    /// The hit-stop frame's shake: the body moved this many pixels across.
    pub shake: i32,
    /// This frame is a hit-stop's hold, made by `finish` after the frame that asked for it (an
    /// export with `--hitstop data` leaves it out and gives its time to that frame as data).
    pub held: bool,
    /// What happens in the game during it (`event=hit`): names an export carries, nothing is drawn.
    pub events: Vec<String>,
    /// Earlier frames drawn behind it as fading copies.
    pub afterimage: Option<Afterimage>,
    /// A drawn pose a sheet bone takes this frame by name (`pose BONE ... use=NAME`).
    pub force: Vec<(usize, String)>,
    /// How many of its operations it took from the frame before (`from=previous`), while read.
    pub inherited: usize,
    /// The angle sheet entry each sheet bone takes this frame (bone, entry), settled by `snap`
    /// with hysteresis; a bone not listed takes the entry nearest its angle.
    pub snap: Vec<(usize, usize)>,
    /// The items placed on the model (`on=JOINT`): `model::build` moves each to its joint.
    pub pins: Vec<crate::model::Pin>,
    /// The model's stance (`stance NAME`): `model::build` draws it and sets `view`.
    pub stance: Option<crate::model::Posed>,
    /// The drawing without its blades' smears, for the checks that measure the body.
    pub bare_view: Option<String>,
    /// A model's frame: its final pose (loose joints swung) and yaw, for named points.
    pub posed: Option<(crate::model::Pose, f64)>,
}

impl ClipFrame {
    /// The spacing its in-betweens take: as written, else its kind's, else in-out: the
    /// in-betweens bunch next to the keys at both ends (slow out of one pose, slow into the next),
    /// the animator's default; `ease=linear` for even spacing.
    pub fn spacing(&self) -> Ease {
        self.ease.unwrap_or_else(|| self.kind.map_or(Ease::InOut, |k| k.ease()))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clip {
    pub name: String,
    /// The frame size; the sprite's size when None.
    pub canvas: Option<(usize, usize)>,
    /// Where the sprite's top-left pixel sits on the canvas.
    pub origin: (i32, i32),
    /// A body shifted down past the sprite's bottom presses onto its feet instead of leaving it.
    pub floor: bool,
    /// A model's joints move one after another down each chain (`overlap=N`, N% of a move each
    /// joint waits behind its parent): the hips lead, the hand and what it holds follow, and every
    /// joint still reaches each key on its frame. 0: all together.
    pub overlap: f64,
    /// `weight=light|medium|heavy`: the overlap, the settle after a hit-stop and the recovery's
    /// ease that a blow of that weight has, where the clip does not say them itself.
    pub weight: Option<Weight>,
    /// `steps`: a planted foot that two poses put apart steps there, lifted, instead of sliding.
    pub steps: bool,
    /// `breathe=JOINT[,MS[,PX]]`: the joint (a chest) rises PX and settles back every MS, on top
    /// of the clip's own poses, so a hold is never dead; a loop fits a whole number of breaths,
    /// played again as many times as a breath needs when it is shorter.
    pub breathe: Option<(usize, f64, f64)>,
    /// `from=STANCE`: the model's stance a first key with `tween=N` comes from (outside a loop);
    /// without it such a key is its own picture N times.
    pub from: Option<usize>,
    pub looped: bool,
    /// Empty cells added round the drawing (left, top, right, bottom) so a part can move or turn
    /// out past it (a sword swung out in front). Coordinates stay the drawing's.
    pub room: (i32, i32, i32, i32),
    /// Parts that follow others' motion, applied by `finish`.
    pub follows: Vec<Follow>,
    /// The ways a model's clip is seen (`dirs=`): a name and a yaw each. `model::build` makes a clip
    /// a way, NAME-WAY.
    pub dirs: Vec<(String, f64)>,
    /// Made from a clip with `dirs`: that clip's name and its way.
    pub way: Option<(String, String)>,
    /// The yaw of its first stance as written: with `dirs`, the others are turns from it.
    pub home: Option<f64>,
    pub frames: Vec<ClipFrame>,
}

/// A piece of the drawing a frame can place again, turned (a held weapon): the cells of `chars`
/// (within `rows`, `cols`) as the main drawing shades them, turning about `pivot`, pointing at
/// `angle` degrees as drawn. `fill` (x, y0, y1, char) adds cells the drawing hides, in that
/// region's colour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PieceDef {
    pub chars: String,
    pub rows: Option<(i32, i32)>,
    pub cols: Option<(i32, i32)>,
    pub pivot: (f64, f64),
    pub angle: f64,
    pub fill: Option<(i32, i32, i32, char)>,
    /// Turned with clean edges, not by nearest pixel.
    pub smooth: bool,
}

fn within(v: i32, r: Option<(i32, i32)>) -> bool {
    r.map_or(true, |(a, b)| v >= a && v <= b)
}

pub(crate) fn matches(s: &Sprite, sel: &Sel, x: i32, y: i32, ch: char, depth: usize) -> bool {
    if ch == EMPTY || depth > 8 {
        return false;
    }
    // The cheap tests first; the group (a map lookup and a recursion) only for cells that pass.
    if !(sel.chars.as_ref().map_or(true, |c| c.contains(ch))
        && sel.not.as_ref().map_or(true, |c| !c.contains(ch))
        && within(y, sel.rows)
        && within(x, sel.cols))
    {
        return false;
    }
    match &sel.group {
        Some(g) => matches!(s.groups.get(g), Some(gs) if matches(s, gs, x, y, ch, depth + 1)),
        None => true,
    }
}

/// Moves (or with `by` None, takes away) the cells `pick` selects; each cell left behind is filled.
fn shift_cells(g: &mut Grid, pick: impl Fn(i32, i32, char) -> bool, by: Option<(i32, i32)>, fill: &Fill, behind: bool) {
    let (w, h) = (g.w as i32, g.h as i32);
    let src = g.cells.clone();
    let mut hole = vec![false; src.len()];
    let mut taken = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if src[i] != EMPTY && pick(x, y, src[i]) {
                taken.push((x, y, src[i]));
                hole[i] = true;
            }
        }
    }
    let free = |x: i32, y: i32| x >= 0 && x < w && y >= 0 && y < h && !hole[(y * w + x) as usize] && src[(y * w + x) as usize] != EMPTY;
    for &(x, y, _) in &taken {
        let order: [(i32, i32); 3] = if *fill == Fill::Below { [(0, 1), (-1, 0), (1, 0)] } else { [(-1, 0), (1, 0), (0, 1)] };
        g.cells[(y * w + x) as usize] = match fill {
            Fill::None => EMPTY,
            Fill::With(c) => *c,
            Fill::Below | Fill::Side => order
                .iter()
                .find(|(ox, oy)| free(x + ox, y + oy))
                .map_or(EMPTY, |(ox, oy)| src[((y + oy) * w + x + ox) as usize]),
        };
    }
    if let Some((dx, dy)) = by {
        for (x, y, ch) in taken {
            let (nx, ny) = (x + dx, y + dy);
            if nx >= 0 && nx < w && ny >= 0 && ny < h && !(behind && src[(ny * w + nx) as usize] != EMPTY && !hole[(ny * w + nx) as usize]) {
                g.cells[(ny * w + nx) as usize] = ch;
            }
        }
    }
}

/// The frame's region grid: its drawing with `room` (left, top, right, bottom) empty cells round
/// it, then its operations in order. Operations use the drawing's coordinates.
pub fn pose(s: &Sprite, f: &ClipFrame, room: (i32, i32, i32, i32)) -> Result<Grid, String> {
    Ok(pose_tracked(s, f, room)?.0)
}

/// How far a frame's pose slides a row of the drawing over the row under it, across the body: the
/// biggest such step in pixels, and the row under it. Each cell is followed from the drawing
/// through the bones, moves and turns; a step counts where 8 cells or more, and most of the
/// row, make it, so a limb, a head or a held item that moves by itself is none. (0, 0) for a model's
/// frame, whose parts are solids.
pub fn torn(s: &Sprite, f: &ClipFrame) -> Result<(i32, i32), String> {
    if f.stance.is_some() {
        return Ok((0, 0));
    }
    let g = s.grid(f.view.as_deref())?;
    let (w, h) = (g.w as i32, g.h as i32);
    let asks = asks(&f.ops);
    let owner = if s.bones.is_empty() || asks.is_empty() { vec![None; g.cells.len()] } else { owners(s, &g, (0, 0)) };
    let posed = bones::solve(&s.bones, &asks);
    // The lowest row of each planted part, which stays.
    let foot = |k: usize| (0..g.cells.len()).filter(|&i| owner[i] == Some(k)).map(|i| i as i32 / w).max().unwrap_or(0) as f64;
    let feet: Vec<f64> = s.bones.iter().enumerate().map(|(k, b)| if b.planted { foot(k) } else { 0.0 }).collect();
    let across: Vec<Option<f64>> = (0..g.cells.len())
        .map(|i| {
            let (ch, x0) = (g.cells[i], (i as i32 % w) as f64 + 0.5);
            if ch == EMPTY {
                return None;
            }
            let (mut x, mut y) = (x0, (i as i32 / w) as f64 + 0.5);
            if let Some(k) = owner[i] {
                let b = &s.bones[k];
                if b.planted {
                    let (ox, oy) = bone_offset(b, &posed[k]);
                    let up = ((feet[k] + 0.5 - y) / (feet[k] + 0.5 - b.pivot.1).max(1.0)).clamp(0.0, 1.0);
                    (x, y) = (x + ox as f64 * up, y + oy as f64 * up);
                } else {
                    (x, y) = bones::place(&s.bones, &posed, k, (x, y));
                }
            }
            for op in &f.ops {
                match op {
                    Op::Move { sel, dx, dy, .. } if matches(s, sel, x.floor() as i32, y.floor() as i32, ch, 0) => {
                        (x, y) = (x + *dx as f64, y + *dy as f64);
                    }
                    Op::Turn { sel, about, angle, .. } if matches(s, sel, x.floor() as i32, y.floor() as i32, ch, 0) => {
                        let (sin, cos) = angle.to_radians().sin_cos();
                        let (rx, ry) = (x - about.0, y - about.1);
                        (x, y) = (about.0 + rx * cos - ry * sin, about.1 + rx * sin + ry * cos);
                    }
                    _ => {}
                }
            }
            Some(x - x0)
        })
        .collect();
    let mut worst = (0, 0);
    for y in 1..h {
        let at = |x: i32, y: i32| across[(y * w + x) as usize];
        // The step at each column where both rows are drawn.
        let steps: Vec<Option<i32>> = (0..w).map(|x| Some(js_round(at(x, y - 1)? - at(x, y)?) as i32)).collect();
        let both = steps.iter().flatten().count();
        for side in [1, -1] {
            // The biggest step that most of the row makes together (a cord over it may lag).
            let together = |d: i32| {
                let n = steps.iter().flatten().filter(|&&v| v * side >= d).count();
                n >= 8 && n * 2 > both
            };
            while together(worst.0 + 1) {
                worst = (worst.0 + 1, y);
            }
        }
    }
    Ok(worst)
}

/// What posing a frame tells about its bones: the bone (and char) that put each cell there, each
/// bone's number of cells (its sheet entry's when drawn from one), and the cells each bone drawn
/// from a sheet put (grid coordinates).
pub struct Tracked {
    pub who: Vec<Option<(usize, char)>>,
    pub owned: Vec<usize>,
    pub drawn: Vec<Vec<(i32, i32, char)>>,
}

/// `pose`, with what it tells about the bones (`Tracked`).
fn pose_tracked(s: &Sprite, f: &ClipFrame, room: (i32, i32, i32, i32)) -> Result<(Grid, Tracked), String> {
    let base = s.grid(f.view.as_deref())?;
    let (l, t, r, b) = room;
    let mut g = if room == (0, 0, 0, 0) {
        base
    } else {
        let (w, h) = ((base.w as i32 + l + r).max(1) as usize, (base.h as i32 + t + b).max(1) as usize);
        let mut g = Grid::empty(w, h);
        for y in 0..base.h as i32 {
            for x in 0..base.w as i32 {
                let (nx, ny) = (x + l, y + t);
                if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                    g.cells[ny as usize * w + nx as usize] = base.cells[y as usize * base.w + x as usize];
                }
            }
        }
        g
    };
    let mut turned = vec![false; g.cells.len()];
    let mut tr = apply_bones(s, &mut g, &f.ops, &f.snap, (l, t), &mut turned);
    for op in &f.ops {
        match op {
            Op::Move { sel, dx, dy, fill, behind } => {
                let before = g.cells.clone();
                shift_cells(&mut g, |x, y, ch| matches(s, sel, x - l, y - t, ch, 0), Some((*dx, *dy)), fill, *behind);
                // A held item drawn from its sheet stays in front of parts that move (a lantern
                // swinging, a cape trailing): the cells a move put over it are its own again.
                let w = g.w as i32;
                for (k, cells) in tr.drawn.iter().enumerate() {
                    // Held items only (`visible=`): a limb from a pose sheet is covered as any part.
                    if s.bones[k].visible.is_none() {
                        continue;
                    }
                    for &(x, y, ch) in cells {
                        if x >= 0 && y >= 0 && x < w && (y as usize) < g.h {
                            let i = (y * w + x) as usize;
                            if before[i] == ch && g.cells[i] != ch && !matches(s, sel, x - l, y - t, ch, 0) {
                                g.cells[i] = ch;
                            }
                        }
                    }
                }
            }
            Op::Cut { sel, fill } => shift_cells(&mut g, |x, y, ch| matches(s, sel, x - l, y - t, ch, 0), None, fill, false),
            Op::Set { sel, to } => {
                let w = g.w as i32;
                for i in 0..g.cells.len() {
                    let (x, y) = (i as i32 % w, i as i32 / w);
                    if matches(s, sel, x - l, y - t, g.cells[i], 0) {
                        g.cells[i] = *to;
                    }
                }
            }
            Op::Pose { .. } | Op::Reach { .. } => {}
            Op::Turn { sel, about, angle, fill, smear, behind, method } => {
                let w = g.w as i32;
                let cells: Vec<rotate::Cell> = (0..g.cells.len())
                    .filter_map(|i| {
                        let (x, y, ch) = (i as i32 % w, i as i32 / w, g.cells[i]);
                        matches(s, sel, x - l, y - t, ch, 0).then_some((x, y, ch))
                    })
                    .collect();
                shift_cells(&mut g, |x, y, ch| matches(s, sel, x - l, y - t, ch, 0), None, fill, false);
                let pivot = (about.0 + l as f64, about.1 + t as f64);
                if let Some(sm) = smear {
                    smear_cells(&mut g, &cells, pivot, sm.from, *angle, sm.ch, sm.depth);
                }
                let free = rotate::quarter(*angle).is_none();
                for (x, y, ch) in rotate::rotate_with(&cells, pivot, *angle, *method) {
                    if x >= 0 && y >= 0 && x < w && (y as usize) < g.h && !(*behind && g.cells[(y * w + x) as usize] != EMPTY) {
                        g.cells[(y * w + x) as usize] = ch;
                        turned[(y * w + x) as usize] |= free;
                    }
                }
            }
        }
    }
    // A part drawn from a sheet keeps its entry where a later operation left a hole in it (a coat
    // swinging off a leg drawn behind it uncovers the leg, not an empty cell).
    let w = g.w as i32;
    for (k, cells) in tr.drawn.iter().enumerate() {
        for &(x, y, ch) in cells {
            if x >= 0 && y >= 0 && x < w && (y as usize) < g.h {
                let i = (y * w + x) as usize;
                if g.cells[i] == EMPTY {
                    g.cells[i] = ch;
                    tr.who[i] = Some((k, ch));
                }
            }
        }
    }
    // The style's clean-up pass, on the cells free turns put there.
    if let Some(o) = s.style.passes.iter().find_map(|p| if let style::Pass::Clean(o) = p { Some(*o) } else { None }) {
        if turned.iter().any(|&t| t) {
            super::clean::run(&mut g, &mut turned, o);
        }
    }
    Ok((g, tr))
}

/// Held items that do not show: for every frame of the clip that poses bones, each bone with a
/// `visible=F` setting whose share of cells still showing (not hidden behind the body or other
/// bones, not off the canvas, not covered by a later operation) is under `F`. Gives (frame index,
/// bone name, share).
pub fn hidden(s: &Sprite, name: &str) -> Result<Vec<(usize, String, f64)>, String> {
    let clip = s.clips.iter().find(|c| c.name == name).ok_or_else(|| format!("{}: no clip '{}'", s.name, name))?;
    let mut out = Vec::new();
    if !s.bones.iter().any(|b| b.visible.is_some()) {
        return Ok(out);
    }
    let (rl, rt, _, _) = clip.room;
    let (cw, ch) = clip.canvas.unwrap_or((s.w, s.h));
    for (i, f) in clip.frames.iter().enumerate() {
        if asks(&f.ops).is_empty() {
            continue;
        }
        let (g, tr) = pose_tracked(s, f, clip.room)?;
        let (who, owned) = (&tr.who, &tr.owned);
        for (k, b) in s.bones.iter().enumerate() {
            let Some(want) = b.visible else { continue };
            let shown = (0..g.cells.len())
                .filter(|&j| {
                    let x = (j % g.w) as i32 - rl + clip.origin.0 + f.shift.0;
                    let y = (j / g.w) as i32 - rt + clip.origin.1 + f.shift.1;
                    matches!(who[j], Some((o, c)) if o == k && g.cells[j] == c) && x >= 0 && y >= 0 && (x as usize) < cw && (y as usize) < ch
                })
                .count();
            let share = if owned[k] == 0 { 0.0 } else { shown as f64 / owned[k] as f64 };
            if share + 1e-9 < want {
                out.push((i, b.name.clone(), share));
            }
        }
    }
    Ok(out)
}

/// What a frame's `pose` and `reach` lines ask of the rig.
pub fn asks(ops: &[Op]) -> Vec<Ask> {
    ops.iter()
        .filter_map(|op| match op {
            Op::Pose { bone, angle, by, .. } => Some(Ask::Pose { bone: *bone, angle: *angle, by: *by }),
            Op::Reach { bone, to, onto, bend, .. } => Some(Ask::Reach { bone: *bone, to: *to, onto: *onto, bend: *bend }),
            _ => None,
        })
        .collect()
}

/// Held items (`visible=`) drawn from an angle sheet that a later operation changed: for every frame that poses
/// bones, each sheet bone's entry must show cell for cell, except where something else covers it
/// (hidden behind the body); an entry cell left empty or changed into its own bone's other char is
/// a fault. Gives (frame index, bone name, faulty cells).
pub fn rigid(s: &Sprite, name: &str) -> Result<Vec<(usize, String, usize)>, String> {
    let clip = s.clips.iter().find(|c| c.name == name).ok_or_else(|| format!("{}: no clip '{}'", s.name, name))?;
    let mut out = Vec::new();
    for (i, f) in clip.frames.iter().enumerate() {
        if asks(&f.ops).is_empty() {
            continue;
        }
        let (g, tr) = pose_tracked(s, f, clip.room)?;
        for (k, cells) in tr.drawn.iter().enumerate() {
            // Held items only: a limb from a pose sheet may be covered by a moving part.
            if s.bones[k].visible.is_none() {
                continue;
            }
            let bad = cells
                .iter()
                .filter(|&&(x, y, ch)| {
                    if x < 0 || y < 0 || x as usize >= g.w || y as usize >= g.h {
                        return false;
                    }
                    let j = y as usize * g.w + x as usize;
                    g.cells[j] != ch && (g.cells[j] == EMPTY || tr.who[j].map_or(false, |(o, _)| o == k))
                })
                .count();
            if bad > 0 {
                out.push((i, s.bones[k].name.clone(), bad));
            }
        }
    }
    Ok(out)
}

/// The bone that owns each cell of the grid (the last bone, in file order, whose selection takes
/// it), `room` (left, top) being the empty cells round the drawing.
fn owners(s: &Sprite, g: &Grid, (l, t): (i32, i32)) -> Vec<Option<usize>> {
    let w = g.w as i32;
    (0..g.cells.len())
        .map(|i| {
            let (x, y, ch) = (i as i32 % w, i as i32 / w, g.cells[i]);
            (0..s.bones.len()).rev().find(|&k| matches(s, &s.bones[k].sel, x - l, y - t, ch, 0))
        })
        .collect()
}

/// Whole pixels the bone's pivot moved: its turned cells are moved by this after turning about
/// the pivot as drawn, so every cell keeps the pixel grid.
fn bone_offset(b: &Bone, p: &bones::Posed) -> (i32, i32) {
    (js_round(p.at.0 - b.pivot.0) as i32, js_round(p.at.1 - b.pivot.1) as i32)
}

/// Poses the grid with the frame's bones: the cells of every bone that moved are taken out (the
/// holes filled by the bone's `fill`), then each such bone is drawn turned by its world angle and
/// moved to where its pivot landed, in file order (parents before children, so children are on
/// top); a `behind` bone only lands on empty cells. Smears on `pose` and `reach` lines then fill
/// the empty cells the bone swept since the frame before.
/// A bone with an angle sheet (`angles=`) is drawn from its entry for the frame (`snap`, else the
/// entry nearest its angle) instead of turned; a free turn's cells are marked in `turned`.
fn apply_bones(s: &Sprite, g: &mut Grid, ops: &[Op], snap: &[(usize, usize)], (l, t): (i32, i32), turned: &mut [bool]) -> Tracked {
    let asks = asks(ops);
    if s.bones.is_empty() || asks.is_empty() {
        return Tracked { who: Vec::new(), owned: Vec::new(), drawn: vec![Vec::new(); s.bones.len()] };
    }
    let owner = owners(s, g, (l, t));
    let mut who: Vec<Option<(usize, char)>> = owner.iter().zip(&g.cells).map(|(o, &c)| o.map(|k| (k, c))).collect();
    let mut owned: Vec<usize> = (0..s.bones.len()).map(|k| owner.iter().filter(|o| **o == Some(k)).count()).collect();
    let mut drawn: Vec<Vec<(i32, i32, char)>> = vec![Vec::new(); s.bones.len()];
    let posed = bones::solve(&s.bones, &asks);
    let moved: Vec<bool> = s
        .bones
        .iter()
        .zip(&posed)
        .map(|(b, p)| bones::norm(p.world).abs() > 1e-6 || bone_offset(b, p) != (0, 0))
        .collect();
    if !moved.iter().any(|&m| m) {
        return Tracked { who, owned, drawn };
    }
    let (w, h) = (g.w as i32, g.h as i32);
    let src = g.cells.clone();
    let hole = |i: usize| owner[i].map_or(false, |k| moved[k]);
    let free = |x: i32, y: i32| x >= 0 && x < w && y >= 0 && y < h && !hole((y * w + x) as usize) && src[(y * w + x) as usize] != EMPTY;
    for i in 0..src.len() {
        if !hole(i) {
            continue;
        }
        let (x, y) = (i as i32 % w, i as i32 / w);
        who[i] = None;
        let fill = &s.bones[owner[i].unwrap_or(0)].fill;
        let order: [(i32, i32); 3] = if *fill == Fill::Below { [(0, 1), (-1, 0), (1, 0)] } else { [(-1, 0), (1, 0), (0, 1)] };
        g.cells[i] = match fill {
            Fill::None => EMPTY,
            Fill::With(c) => *c,
            Fill::Below | Fill::Side => order.iter().find(|(ox, oy)| free(x + ox, y + oy)).map_or(EMPTY, |(ox, oy)| src[((y + oy) * w + x + ox) as usize]),
        };
    }
    let behind_now = |k: usize| {
        s.bones[k].behind
            || ops.iter().any(|op| match op {
                Op::Pose { bone, behind, .. } | Op::Reach { bone, behind, .. } => *bone == k && *behind,
                _ => false,
            })
    };
    let own = |k: usize| -> Vec<rotate::Cell> { (0..src.len()).filter(|&i| owner[i] == Some(k)).map(|i| (i as i32 % w, i as i32 / w, src[i])).collect() };
    for (k, b) in s.bones.iter().enumerate() {
        if !moved[k] {
            continue;
        }
        let (ox, oy) = bone_offset(b, &posed[k]);
        let pivot = (b.pivot.0 + l as f64, b.pivot.1 + t as f64);
        let behind = behind_now(k);
        let (cells, free) = match s.sheets.get(&k) {
            Some(sh) => {
                let e = snap.iter().find(|p| p.0 == k).map_or_else(|| sh.pick(posed[k].world), |p| p.1);
                let cells: Vec<rotate::Cell> = if e == 0 && b.view.is_none() {
                    own(k)
                } else {
                    sh.entries[e].iter().filter_map(|&(x, y, c)| s.held_char.get(&c).map(|&ch| (x + l, y + t, ch))).collect()
                };
                owned[k] = cells.len();
                (cells, false)
            }
            None if b.planted => (planted(&own(k), (ox, oy), |x, y| src[(y * w + x) as usize] != EMPTY), false),
            None => (rotate::rotate_with(&own(k), pivot, posed[k].world, b.method), rotate::quarter(posed[k].world).is_none()),
        };
        // A planted part's cells are already where they belong.
        let (ox, oy) = if b.planted { (0, 0) } else { (ox, oy) };
        for (x, y, ch) in cells {
            let (x, y) = (x + ox, y + oy);
            if s.sheets.contains_key(&k) {
                drawn[k].push((x, y, ch));
            }
            // What lies over a planted part and is not posed (a lantern on a belt) stays over it.
            if b.planted && x >= 0 && y >= 0 && x < w && y < h && src[(y * w + x) as usize] != EMPTY && !hole((y * w + x) as usize) {
                continue;
            }
            if x >= 0 && y >= 0 && x < w && y < h && !(behind && g.cells[(y * w + x) as usize] != EMPTY) {
                g.cells[(y * w + x) as usize] = ch;
                who[(y * w + x) as usize] = Some((k, ch));
                turned[(y * w + x) as usize] = free;
            }
        }
    }
    for op in ops {
        if let Op::Pose { bone, smear: Some(sm), .. } | Op::Reach { bone, smear: Some(sm), .. } = op {
            let b = &s.bones[*bone];
            let (ox, oy) = bone_offset(b, &posed[*bone]);
            let cells: Vec<rotate::Cell> = own(*bone).into_iter().map(|(x, y, c)| (x + ox, y + oy, c)).collect();
            let pivot = (b.pivot.0 + (l + ox) as f64, b.pivot.1 + (t + oy) as f64);
            smear_cells(g, &cells, pivot, sm.from, posed[*bone].world, sm.ch, sm.depth);
        }
    }
    Tracked { who, owned, drawn }
}

/// A planted part whose top went by `(dx, dy)`: its lowest row stays, the rows above lean by
/// their share of `dx`. For `dy` the part gets shorter or taller by whole rows: those most like the row
/// above them, one from each stretch of its height, so trims and hems keep their pixels. `drawn`:
/// whether the drawing has anything at a cell (what covers the part, not a gap between two feet).
fn planted(cells: &[rotate::Cell], (dx, dy): (i32, i32), drawn: impl Fn(i32, i32) -> bool) -> Vec<rotate::Cell> {
    let (Some(top), Some(low)) = (cells.iter().map(|c| c.1).min(), cells.iter().map(|c| c.1).max()) else {
        return Vec::new();
    };
    let mut rows: Vec<Vec<(i32, char)>> = vec![Vec::new(); (low - top + 1) as usize];
    for &(x, y, ch) in cells {
        rows[(y - top) as usize].push((x, ch));
    }
    // Under what covers it as drawn, the part goes on as beside it.
    for (y, row) in (top..).zip(&mut rows) {
        row.sort_unstable();
        for i in 1..row.len() {
            let ((a, ch), (b, _)) = (row[i - 1], row[i]);
            row.extend((a + 1..b).filter(|&x| drawn(x, y)).map(|x| (x, ch)));
        }
    }
    let n = rows.len();
    // The first and the last row always stay.
    let count = (dy.unsigned_abs() as usize).min(n.saturating_sub(2));
    // How many cells differ between row `a`, moved `by` across, and row `b`.
    let differ = |a: usize, by: i32, b: usize| {
        let gone = rows[a].iter().filter(|&&(x, c)| !rows[b].contains(&(x + by, c))).count();
        gone + rows[b].iter().filter(|&&(x, c)| !rows[a].contains(&(x - by, c))).count()
    };
    let picked: Vec<usize> = (0..count)
        .filter_map(|k| {
            let (from, to) = (1 + k * (n - 2) / count, 1 + (k + 1) * (n - 2) / count);
            (from..to).min_by_key(|&y| differ(y - 1, 0, y))
        })
        .collect();
    let mut order: Vec<usize> = Vec::with_capacity(n + count);
    for y in 0..n {
        match (picked.contains(&y), dy > 0) {
            (true, true) => {}
            (true, false) => order.extend([y, y]),
            (false, _) => order.push(y),
        }
    }
    let last = order.len() as i32 - 1;
    // The lean goes up in steps of a pixel, spread evenly; each falls, near its place, between the
    // two rows whose folds it breaks least.
    let (across, each) = (dx.signum(), last as f64 / dx.unsigned_abs().max(1) as f64);
    let steps: Vec<i32> = (0..dx.abs())
        .map(|k| {
            let (at, near) = ((each * (k as f64 + 0.5)) as i32, (each / 3.0) as i32);
            // `i`: the first row below the step.
            let cost = |i: i32| (differ(order[i as usize - 1], across, order[i as usize]), (i - at).abs());
            ((at - near).max(1)..=(at + near).min(last)).min_by_key(|&i| cost(i)).unwrap_or(1)
        })
        .collect();
    let mut out = Vec::with_capacity(cells.len());
    for (i, &y) in order.iter().enumerate() {
        let up = last - i as i32;
        let lean = across * steps.iter().filter(|&&s| s > i as i32).count() as i32;
        out.extend(rows[y].iter().map(|&(x, ch)| (x + lean, low - up, ch)));
    }
    // A cell the lean cut off from its fold joins the cell below or above it.
    let alone = |at: &HashMap<(i32, i32), char>, x: i32, y: i32, ch: char| {
        ![(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|(ox, oy)| at.get(&(x + ox, y + oy)) == Some(&ch))
    };
    let before: HashMap<(i32, i32), char> = rows.iter().zip(top..).flat_map(|(r, y)| r.iter().map(move |&(x, ch)| ((x, y), ch))).collect();
    let after: HashMap<(i32, i32), char> = out.iter().map(|&(x, y, ch)| ((x, y), ch)).collect();
    let drawn_at = order.iter().flat_map(|&y| rows[y].iter().map(move |&(x, _)| (x, top + y as i32)));
    for (c, (x, y)) in out.iter_mut().zip(drawn_at) {
        if !alone(&before, x, y, c.2) && alone(&after, c.0, c.1, c.2) {
            c.2 = *after.get(&(c.0, c.1 + 1)).or_else(|| after.get(&(c.0, c.1 - 1))).unwrap_or(&c.2);
        }
    }
    out
}

/// Fills the empty cells a part swept turning from `from` to `to` degrees about `pivot` with `ch`:
/// a crescent out to the part's reach, `depth` of the reach thick at the leading edge (where the
/// part is now) and thinning to a line at the trailing edge.
fn smear_cells(g: &mut Grid, cells: &[rotate::Cell], (px, py): (f64, f64), from: f64, to: f64, ch: char, depth: f64) {
    let span = (to - from).clamp(-360.0, 360.0);
    if span.abs() < 1e-9 || cells.is_empty() {
        return;
    }
    // The part's tip: the cell centre farthest from the pivot, and where it points as drawn.
    let (mut reach, mut dir) = (0.0f64, 0.0f64);
    for &(x, y, _) in cells {
        let (dx, dy) = (x as f64 + 0.5 - px, y as f64 + 0.5 - py);
        let d = dx.hypot(dy);
        if d > reach {
            reach = d;
            dir = dy.atan2(dx).to_degrees();
        }
    }
    let start = dir + from;
    let inner = reach * (1.0 - depth.clamp(0.0, 1.0));
    let (w, h) = (g.w as i32, g.h as i32);
    let r = reach.ceil() as i32 + 1;
    for y in (py.floor() as i32 - r).max(0)..=(py.floor() as i32 + r).min(h - 1) {
        for x in (px.floor() as i32 - r).max(0)..=(px.floor() as i32 + r).min(w - 1) {
            let i = (y * w + x) as usize;
            if g.cells[i] != EMPTY {
                continue;
            }
            let (dx, dy) = (x as f64 + 0.5 - px, y as f64 + 0.5 - py);
            let d = dx.hypot(dy);
            if d > reach + 0.5 {
                continue;
            }
            let th = dy.atan2(dx).to_degrees();
            let rel = if span > 0.0 { (th - start).rem_euclid(360.0) } else { (start - th).rem_euclid(360.0) };
            if rel > span.abs() {
                continue;
            }
            // 0 at the trailing edge, 1 at the leading one.
            let u = rel / span.abs();
            if d >= reach - (reach - inner) * u - 0.5 {
                g.cells[i] = ch;
            }
        }
    }
}

fn lerp(a: f64, b: f64, e: f64) -> f64 {
    if e == 1.0 {
        b
    } else if e <= 0.0 {
        a
    } else {
        a + (b - a) * e
    }
}

fn lerp_px(a: i32, b: i32, e: f64) -> i32 {
    js_round(lerp(a as f64, b as f64, e)) as i32
}

/// The amount of a tweened operation: a move's offset, a turn's angle, a pose's angle and move, a
/// reach's target.
fn amount(op: &Op) -> Option<[f64; 3]> {
    match op {
        Op::Move { dx, dy, .. } => Some([*dx as f64, *dy as f64, 0.0]),
        Op::Turn { angle, .. } => Some([*angle, 0.0, 0.0]),
        Op::Pose { angle, by, .. } => Some([*angle, by.0 as f64, by.1 as f64]),
        Op::Reach { to, onto: None, .. } => Some([to.0, to.1, 0.0]),
        _ => None,
    }
}

/// The same tweened operation (a move of the same cells, a turn of the same cells about the same
/// pivot, a pose or a reach of the same bone) in another frame.
fn same(a: &Op, b: &Op) -> bool {
    match (a, b) {
        (Op::Move { sel: s1, .. }, Op::Move { sel: s2, .. }) => s1 == s2,
        (Op::Turn { sel: s1, about: a1, .. }, Op::Turn { sel: s2, about: a2, .. }) => s1 == s2 && a1 == a2,
        (Op::Pose { bone: b1, .. }, Op::Pose { bone: b2, .. }) => b1 == b2,
        (Op::Reach { bone: b1, .. }, Op::Reach { bone: b2, .. }) => b1 == b2,
        _ => false,
    }
}

fn with_amount(op: &Op, to: [f64; 3], e: f64, from: [f64; 3]) -> Op {
    set_amount(op, [lerp(from[0], to[0], e), lerp(from[1], to[1], e), lerp(from[2], to[2], e)])
}

/// The operation with its amount set to `v` (moves rounded to whole pixels).
fn set_amount(op: &Op, v: [f64; 3]) -> Op {
    let mut op = op.clone();
    let px = |k: usize| js_round(v[k]) as i32;
    match &mut op {
        Op::Move { dx, dy, .. } => {
            *dx = px(0);
            *dy = px(1);
        }
        Op::Turn { angle, .. } => *angle = v[0],
        Op::Pose { angle, by, .. } => {
            *angle = v[0];
            *by = (px(1), px(2));
        }
        Op::Reach { to: t, .. } => *t = (v[0], v[1]),
        _ => {}
    }
    op
}

/// A cardinal spline segment from `p1` to `p2` at `t`, shaped by the points before (`p0`) and after
/// (`p3`); `tension` 0 is Catmull-Rom, 1 a straight line. Exact at t = 0 and 1.
pub fn spline(p0: f64, p1: f64, p2: f64, p3: f64, t: f64, tension: f64) -> f64 {
    if t >= 1.0 {
        return p2;
    }
    if t <= 0.0 {
        return p1;
    }
    let k = 1.0 - tension.clamp(0.0, 1.0);
    let (m1, m2) = (k * (p2 - p0) / 2.0, k * (p3 - p1) / 2.0);
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * p1 + (t3 - 2.0 * t2 + t) * m1 + (-2.0 * t3 + 3.0 * t2) * p2 + (t3 - t2) * m2
}

/// Where an operation stands in a frame that does not have it: a move or turn at rest; a bone as
/// that frame's rig puts it (its solved angle, nearest to `near`, and move; its tip).
fn rest_of(op: &Op, rig: &[Bone], posed: &[bones::Posed], near: [f64; 3]) -> [f64; 3] {
    match op {
        Op::Pose { bone, .. } => {
            let p = &posed[*bone];
            [near[0] + bones::norm(p.local - near[0]), p.by.0 as f64, p.by.1 as f64]
        }
        Op::Reach { bone, .. } => {
            let t = bones::place(rig, posed, *bone, rig[*bone].tip);
            [t.0, t.1, 0.0]
        }
        _ => [0.0; 3],
    }
}

/// The in-between frame `e` of the way from pose `a` to pose `b`: `b`'s lines, with its moves,
/// turns, bone poses and reaches, its shift and its items eased from `a`'s (one `a` lacks starts
/// from rest, or for a bone from where `a`'s rig put it); `a`'s that `b` lacks ease back to rest (a
/// bone: to where `b`'s rig puts it).
pub fn tween(a: &ClipFrame, b: &ClipFrame, e: f64, rig: &[Bone]) -> ClipFrame {
    tween_on(a, b, e, rig, None)
}

/// The keys round a spline segment: the one before `a` and the one after `b`, and the tension.
pub struct Around<'a> {
    pub before: &'a ClipFrame,
    pub after: &'a ClipFrame,
    pub tension: f64,
}

/// `tween`; with `around`, amounts and the shift follow a cardinal spline through the keys before
/// and after (`e` is then the plain fraction of the way).
pub fn tween_on(a: &ClipFrame, b: &ClipFrame, e: f64, rig: &[Bone], around: Option<&Around>) -> ClipFrame {
    let mut f = b.clone();
    f.tween = 1;
    if e == 1.0 {
        return f;
    }
    if let (Some(p), Some(q)) = (&a.stance, &b.stance) {
        let mut s = q.after(p, e);
        // A spline flows the model's joints through the keys before and after too.
        if let Some(r) = around {
            s.around = Some((r.before.stance.as_ref().map_or(p.to, |x| x.to), r.after.stance.as_ref().map_or(q.to, |x| x.to), r.tension));
        }
        f.stance = Some(s);
    }
    // A drawn pose asked by name belongs to the key.
    f.force.clear();
    let mix = |op: &Op, from: [f64; 3], to: [f64; 3]| -> [f64; 3] {
        match around {
            None => [lerp(from[0], to[0], e), lerp(from[1], to[1], e), lerp(from[2], to[2], e)],
            Some(r) => {
                let p0 = r.before.ops.iter().find(|o| same(o, op)).and_then(amount).unwrap_or(from);
                let p3 = r.after.ops.iter().find(|o| same(o, op)).and_then(amount).unwrap_or(to);
                [0, 1, 2].map(|k| spline(p0[k], from[k], to[k], p3[k], e, r.tension))
            }
        }
    };
    f.shift = match around {
        None => (lerp_px(a.shift.0, b.shift.0, e), lerp_px(a.shift.1, b.shift.1, e)),
        Some(r) => {
            let c = |p0: i32, p1: i32, p2: i32, p3: i32| js_round(spline(p0 as f64, p1 as f64, p2 as f64, p3 as f64, e, r.tension)) as i32;
            (c(r.before.shift.0, a.shift.0, b.shift.0, r.after.shift.0), c(r.before.shift.1, a.shift.1, b.shift.1, r.after.shift.1))
        }
    };
    let (pa, pb) = if rig.is_empty() { (Vec::new(), Vec::new()) } else { (bones::solve(rig, &asks(&a.ops)), bones::solve(rig, &asks(&b.ops))) };
    f.ops = b
        .ops
        .iter()
        .map(|op| match amount(op) {
            None => op.clone(),
            Some(to) => {
                let from = a.ops.iter().find(|o| same(o, op)).and_then(amount).unwrap_or_else(|| rest_of(op, rig, &pa, to));
                set_amount(op, mix(op, from, to))
            }
        })
        .collect();
    for op in &a.ops {
        if let Some(from) = amount(op) {
            if !b.ops.iter().any(|o| same(o, op)) {
                let mut op = with_amount(op, rest_of(op, rig, &pb, from), e, from);
                // A bone's smear belongs to the key that has it.
                if let Op::Pose { smear, .. } | Op::Reach { smear, .. } = &mut op {
                    *smear = None;
                }
                f.ops.push(op);
            }
        }
    }
    // A reach onto a bone (a hand taking a grip) eases from where the hand was in `a` to the grip
    // as this in-between puts it, unless the hand was on that grip in `a` already.
    if !rig.is_empty() {
        let held = |bone: usize, o: usize| {
            let t = match a.ops.iter().find(|x| matches!(x, Op::Reach { bone: b2, .. } if *b2 == bone)) {
                Some(Op::Reach { onto: Some(o2), .. }) if *o2 == o => return true,
                Some(Op::Reach { onto: Some(o2), .. }) => pa[*o2].at,
                Some(Op::Reach { to, .. }) => *to,
                _ => bones::place(rig, &pa, bone, rig[bone].tip),
            };
            (t.0 - pa[o].at.0).hypot(t.1 - pa[o].at.1) <= 1.0
        };
        let switching: Vec<usize> = (0..f.ops.len())
            .filter(|&j| match &f.ops[j] {
                Op::Reach { bone, onto: Some(o), .. } => !held(*bone, *o),
                _ => false,
            })
            .collect();
        if !switching.is_empty() {
            let rest: Vec<Op> = f.ops.iter().enumerate().filter(|(j, _)| !switching.contains(j)).map(|(_, o)| o.clone()).collect();
            let mid = bones::solve(rig, &asks(&rest));
            for j in switching {
                if let Op::Reach { bone, onto: Some(o), .. } = f.ops[j].clone() {
                    let to = mid[o].at;
                    let from = match a.ops.iter().find(|x| matches!(x, Op::Reach { bone: b2, .. } if *b2 == bone)) {
                        Some(Op::Reach { onto: Some(o2), .. }) => mid[*o2].at,
                        Some(Op::Reach { to: t, .. }) => *t,
                        _ => bones::place(rig, &pa, bone, rig[bone].tip),
                    };
                    if let Op::Reach { to: t, onto, .. } = &mut f.ops[j] {
                        *t = (lerp(from.0, to.0, e), lerp(from.1, to.1, e));
                        *onto = None;
                    }
                }
            }
        }
    }
    // Items ease too: each matched by its place in the list with one of the same kind in `a`.
    let ease_items = |to: &mut Vec<Item>, from: &[Item]| {
        for (j, it) in to.iter_mut().enumerate() {
            if let Some(x) = from.get(j).and_then(|fr| it.eased(fr, e)) {
                *it = x;
            }
        }
    };
    ease_items(&mut f.under, &a.under);
    ease_items(&mut f.back, &a.back);
    ease_items(&mut f.over, &a.over);
    ease_items(&mut f.fx, &a.fx);
    f
}

/// How heavy a clip's blow is (`clip NAME weight=W`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Weight {
    Light,
    Medium,
    Heavy,
}

/// A blow's frame data, as a fighting game counts it at 60 frames a second: the frames before
/// it hits (startup, at least 1), while it can hit (active: the first frame with an event named
/// `hit...` to the end of the last, at least 1) and after (recovery). `ms` and `hit` are the
/// frames' times and whether each hits, hit-stop holds left out (the game freezes on contact).
/// None when no frame hits.
pub fn frame_data(ms: &[f64], hit: &[bool]) -> Option<(u32, u32, u32)> {
    let first = hit.iter().position(|h| *h)?;
    let last = hit.iter().rposition(|h| *h)?;
    let edge = |i: usize| ms[..i.min(ms.len())].iter().sum::<f64>();
    let f = |t: f64| (t * 60.0 / 1000.0).round() as i64;
    let startup = f(edge(first)).max(1);
    let active = (f(edge(last + 1)) - startup).max(1);
    let recovery = (f(edge(ms.len())) - startup - active).max(0);
    Some((startup as u32, active as u32, recovery as u32))
}

/// A clip's frame data (`frame_data`), its hit-stop holds left out.
pub fn clip_frame_data(c: &Clip) -> Option<(u32, u32, u32)> {
    let kept: Vec<&ClipFrame> = c.frames.iter().filter(|f| !f.held).collect();
    let ms: Vec<f64> = kept.iter().map(|f| f.ms).collect();
    let hit: Vec<bool> = kept.iter().map(|f| f.events.iter().any(|e| e.starts_with("hit"))).collect();
    frame_data(&ms, &hit)
}

impl Weight {
    pub fn named(s: &str) -> Option<Weight> {
        match s {
            "light" => Some(Weight::Light),
            "medium" => Some(Weight::Medium),
            "heavy" => Some(Weight::Heavy),
            _ => None,
        }
    }
    /// The percent each joint waits behind its parent.
    pub fn overlap(self) -> f64 {
        match self {
            Weight::Light => 10.0,
            Weight::Medium => 18.0,
            Weight::Heavy => 25.0,
        }
    }
    /// The hit-stop of a blow that lands (`frame impact`), in ms: 3, 4 and 6 sixtieths.
    pub fn hitstop(self) -> f64 {
        match self {
            Weight::Light => 50.0,
            Weight::Medium => 70.0,
            Weight::Heavy => 100.0,
        }
    }
    /// The shake of that hit-stop, in px.
    pub fn shake(self) -> i32 {
        match self {
            Weight::Light => 0,
            Weight::Medium => 1,
            Weight::Heavy => 2,
        }
    }
    /// The settle after a hit-stop, in ms.
    pub fn settle(self) -> f64 {
        match self {
            Weight::Light => 40.0,
            Weight::Medium => 60.0,
            Weight::Heavy => 90.0,
        }
    }
}

/// A weight's defaults on a clip's keys: a frame with a hit-stop settles after it, and the last
/// key, a recovery of 3 frames or more with no ease or kind of its own, lands past the pose and back.
fn weigh(clip: &mut Clip) {
    let Some(w) = clip.weight else { return };
    for f in clip.frames.iter_mut() {
        if f.hitstop > 0.0 && f.settle.is_none() {
            f.settle = Some(w.settle());
        }
    }
    if let Some(last) = clip.frames.last_mut().filter(|f| f.tween >= 3 && f.ease.is_none() && f.kind.is_none()) {
        last.ease = Some(Ease::Back);
    }
}

/// How far `settle=` goes past a key: this much more of the move that reached it.
const OVERSHOOT: f64 = 0.1;

/// Settles a clip as read: tweens become frames, smears learn where their part turned from,
/// followers get their moves and hit-stops their frozen frames. `rig` is the sprite's bones.
/// Sheet entries are settled after the sheets are built (`snap`).
pub fn finish(clip: &mut Clip, rig: &[Bone]) {
    weigh(clip);
    // Tweens: a frame with tween=N becomes N frames from the previous frame's pose (the last one's
    // in a loop; its own for a first frame) to its own.
    let keys = std::mem::take(&mut clip.frames);
    let n = keys.len();
    let at = |i: isize| -> &ClipFrame {
        if clip.looped {
            &keys[i.rem_euclid(n as isize) as usize]
        } else {
            &keys[i.clamp(0, n as isize - 1) as usize]
        }
    };
    // A first key outside a loop comes from the clip's `from=` stance when it has one.
    let start = match (clip.from, keys.first().and_then(|k| k.stance.as_ref().map(|s| (k, s)))) {
        (Some(st), Some((k, s))) if !clip.looped => {
            let mut f = k.clone();
            f.stance = Some(crate::model::Posed { from: st, to: st, e: 1.0, yaw: s.yaw, trail: Vec::new(), around: None });
            Some(f)
        }
        _ => None,
    };
    for (i, k) in keys.iter().enumerate() {
        let steps = k.tween.max(1);
        let prev = if i > 0 { &keys[i - 1] } else if clip.looped { &keys[n - 1] } else { start.as_ref().unwrap_or(k) };
        let ease = k.spacing();
        for j in 1..=steps {
            let t = j as f64 / steps as f64;
            let f = if ease == Ease::Spline {
                let around = Around { before: at(i as isize - 2), after: at(i as isize + 1), tension: k.tension };
                tween_on(prev, k, t, rig, Some(&around))
            } else {
                tween(prev, k, ease.at(t), rig)
            };
            clip.frames.push(f);
        }
        let settle = k.settle.unwrap_or(0.0);
        if settle > 0.0 {
            // Past the key and back: the frames move, nothing else happens on them.
            let quiet = |mut f: ClipFrame| {
                f.ms = settle / 2.0;
                (f.hitstop, f.shake, f.afterimage, f.settle) = (0.0, 0, None, None);
                f.events.clear();
                if let Some(s) = f.stance.as_mut() {
                    s.trail.clear();
                }
                for op in f.ops.iter_mut() {
                    if let Op::Turn { smear, .. } | Op::Pose { smear, .. } | Op::Reach { smear, .. } = op {
                        *smear = None;
                    }
                }
                f
            };
            clip.frames.push(quiet(tween(prev, k, 1.0 + OVERSHOOT, rig)));
            clip.frames.push(quiet(tween(prev, k, 1.0, rig)));
        }
    }
    // Smears turn from the same turn's angle in the frame before (the last one's in a loop), or
    // from the drawing; a bone's from its world angle in the frame before.
    let n = clip.frames.len();
    for i in 0..n {
        let before = if i > 0 { Some(i - 1) } else if clip.looped && n > 1 { Some(n - 1) } else { None };
        let prev_ops = before.map(|p| clip.frames[p].ops.clone()).unwrap_or_default();
        let prev_rig = if rig.is_empty() { Vec::new() } else { bones::solve(rig, &asks(&prev_ops)) };
        for op in clip.frames[i].ops.iter_mut() {
            let found = prev_ops.iter().find(|o| same(o, op)).and_then(amount).map_or(0.0, |a| a[0]);
            match op {
                Op::Turn { smear: Some(sm), .. } => sm.from = found,
                Op::Pose { bone, smear: Some(sm), .. } | Op::Reach { bone, smear: Some(sm), .. } => sm.from = prev_rig[*bone].world,
                _ => {}
            }
        }
    }
    // Followers: each frame, the parent's offset some frames back, smoothed; or on a spring.
    // A spring follower naming a bone swings that bone's angle around its pinned pivot by running
    // the spring on its tip in world space; a group follower tracks its anchor point through
    // parent moves, turns and bones.
    for fo in clip.follows.clone() {
        let fbone = (fo.sel.chars.is_none() && fo.sel.not.is_none() && fo.sel.rows.is_none() && fo.sel.cols.is_none())
            .then(|| fo.sel.group.as_deref().and_then(|n| rig.iter().position(|b| b.name == n)))
            .flatten();
        if let (Some(fb), Some(sp)) = (fbone, fo.spring) {
            let solved: Vec<Vec<bones::Posed>> = clip.frames.iter().map(|f| bones::solve(rig, &asks(&f.ops))).collect();
            let piv: Vec<(f64, f64)> = clip.frames.iter().zip(&solved).map(|(f, p)| (p[fb].at.0 + f.shift.0 as f64, p[fb].at.1 + f.shift.1 as f64)).collect();
            let rest_tip: Vec<(f64, f64)> = clip
                .frames
                .iter()
                .zip(&solved)
                .map(|(f, p)| {
                    let t = bones::place(rig, p, fb, rig[fb].tip);
                    (t.0 + f.shift.0 as f64, t.1 + f.shift.1 as f64)
                })
                .collect();
            let ms: Vec<f64> = clip.frames.iter().map(|f| f.ms).collect();
            let swung = spring_float(&rest_tip, &ms, sp, fo.slack, clip.looped);
            let v0 = (rig[fb].tip.0 - rig[fb].pivot.0, rig[fb].tip.1 - rig[fb].pivot.1);
            let a0 = v0.1.atan2(v0.0).to_degrees();
            if v0.0.hypot(v0.1) > 1e-6 {
                for (i, f) in clip.frames.iter_mut().enumerate() {
                    let d = (swung[i].0 - piv[i].0, swung[i].1 - piv[i].1);
                    if d.0.hypot(d.1) <= 1e-6 {
                        continue;
                    }
                    let world = bones::norm(d.1.atan2(d.0).to_degrees() - a0);
                    let pw = if rig[fb].steady { 0.0 } else { rig[fb].parent.map_or(0.0, |pk| solved[i][pk].world) };
                    let local = bones::norm(world - pw);
                    if local.abs() < 0.25 {
                        continue;
                    }
                    if let Some(Op::Pose { angle, .. }) = f.ops.iter_mut().find(|o| matches!(o, Op::Pose { bone, .. } if *bone == fb)) {
                        *angle = local;
                    } else {
                        f.ops.push(Op::Pose { bone: fb, angle: local, by: (0, 0), smear: None, behind: fo.behind || rig[fb].behind });
                    }
                }
            }
            continue;
        }
        let bone = rig.iter().position(|b| b.name == fo.to);
        let parent: Vec<(f64, f64)> = clip
            .frames
            .iter()
            .map(|f| {
                if fo.to == "body" {
                    (f.shift.0 as f64, f.shift.1 as f64)
                } else {
                    let mut acc = (0.0, 0.0);
                    if let (Some(k), Some(_)) = (bone, fo.spring) {
                        // On a spring, follow the bone at the follower's attachment point (or the
                        // bone's pivot when no anchor is known), so turning the bone moves it too.
                        let p = bones::solve(rig, &asks(&f.ops));
                        let a = fo.anchor.unwrap_or(rig[k].pivot);
                        let q = bones::place(rig, &p, k, a);
                        acc.0 += q.0 - a.0;
                        acc.1 += q.1 - a.1;
                    }
                    for op in &f.ops {
                        match op {
                            Op::Move { sel, dx, dy, .. } if sel.group.as_deref() == Some(fo.to.as_str()) => {
                                acc.0 += *dx as f64;
                                acc.1 += *dy as f64;
                            }
                            Op::Turn { sel, about, angle, .. } if sel.group.as_deref() == Some(fo.to.as_str()) => {
                                if let Some(a) = fo.anchor {
                                    let t = angle.to_radians();
                                    let (rx, ry) = (a.0 - about.0, a.1 - about.1);
                                    let (nx, ny) = (rx * t.cos() - ry * t.sin(), rx * t.sin() + ry * t.cos());
                                    acc.0 += nx - rx;
                                    acc.1 += ny - ry;
                                }
                            }
                            // A non-spring follower of a bone moved with `pose BONE by=`: keep its offset.
                            Op::Pose { bone: bk, by, .. } if fo.spring.is_none() && rig.get(*bk).map_or(false, |b| b.name == fo.to) => {
                                acc.0 += by.0 as f64;
                                acc.1 += by.1 as f64;
                            }
                            _ => {}
                        }
                    }
                    acc
                }
            })
            .collect();
        let offsets = match fo.spring {
            Some(sp) => {
                let ms: Vec<f64> = clip.frames.iter().map(|f| f.ms).collect();
                spring_offsets(&parent, &ms, sp, fo.slack, clip.looped)
            }
            None => follow_offsets(&parent, fo.lag, fo.drag, clip.looped),
        };
        for (i, f) in clip.frames.iter_mut().enumerate() {
            // A follower of the body is carried by the shift already: it trails by the difference.
            let (mut dx, mut dy) = offsets[i];
            if fo.to == "body" {
                dx -= parent[i].0 as i32;
                dy -= parent[i].1 as i32;
            }
            if (dx, dy) != (0, 0) {
                f.ops.push(Op::Move { sel: fo.sel.clone(), dx, dy, fill: fo.fill.clone(), behind: fo.behind });
            }
        }
    }
    // Hit-stop: the frame again, held, everything frozen (no smear, no afterimage), shaken across.
    let frames = std::mem::take(&mut clip.frames);
    for f in frames {
        let stop = f.hitstop;
        let mut held = f.clone();
        clip.frames.push(f);
        if stop > 0.0 {
            held.ms = stop;
            held.hitstop = 0.0;
            held.held = true;
            held.shift.0 += held.shake;
            held.afterimage = None;
            for op in held.ops.iter_mut() {
                if let Op::Turn { smear, .. } | Op::Pose { smear, .. } | Op::Reach { smear, .. } = op {
                    *smear = None;
                }
            }
            clip.frames.push(held);
        }
    }
}

/// Settles which angle sheet entry each sheet bone takes in each frame of a clip: the one nearest
/// its angle, kept until the angle is past 0.6 of a step (drawn poses among the entries), or the
/// drawn pose a frame asks for by name.
pub fn snap(clip: &mut Clip, s: &Sprite) -> Result<(), String> {
    let rig = &s.bones;
    for (k, b) in rig.iter().enumerate() {
        let Some(sh) = s.sheets.get(&k) else {
            if let Some((_, nm)) = clip.frames.iter().flat_map(|f| f.force.iter()).find(|p| p.0 == k) {
                return Err(format!("clip {}: use={}: bone {} has no angle sheet (angles=)", clip.name, nm, b.name));
            }
            continue;
        };
        let angles: Vec<f64> = clip.frames.iter().map(|f| bones::solve(rig, &asks(&f.ops))[k].world).collect();
        let mut forced = Vec::with_capacity(clip.frames.len());
        for f in &clip.frames {
            forced.push(match f.force.iter().find(|p| p.0 == k) {
                None => None,
                Some((_, nm)) => Some(sh.names.iter().position(|x| x == nm).map(|i| sh.n + i).ok_or_else(|| format!("clip {}: use={}: bone {} has no drawn pose '{}' (pose {} {} ... end)", clip.name, nm, b.name, nm, b.name, nm))?),
            });
        }
        for (f, e) in clip.frames.iter_mut().zip(sh.hold(&angles, &forced)) {
            f.snap.retain(|p| p.0 != k);
            f.snap.push((k, e));
        }
    }
    Ok(())
}

/// A spring follower's position each frame (before rounding): second-order dynamics (as in
/// t3ssel8r's procedural animation) toward the parent's path, stepped each millisecond through the
/// frames' durations and read at the middle of each frame, kept within `slack` pixels of the
/// parent. A loop runs until it repeats (three times round), so its end leads into its start.
pub fn spring_float(parent: &[(f64, f64)], ms: &[f64], sp: Spring, slack: f64, looped: bool) -> Vec<(f64, f64)> {
    let n = parent.len();
    if n == 0 {
        return Vec::new();
    }
    let pi = std::f64::consts::PI;
    let f = sp.f.max(0.01);
    let (k1, k2, k3) = (sp.z / (pi * f), 1.0 / ((2.0 * pi * f) * (2.0 * pi * f)), sp.r * sp.z / (2.0 * pi * f));
    let h = 0.001;
    let mut y = parent[0];
    let mut v = (0.0, 0.0);
    let mut prev = parent[if looped { n - 1 } else { 0 }];
    let mut out = vec![(0.0, 0.0); n];
    for _ in 0..if looped { 3 } else { 1 } {
        for i in 0..n {
            let x = parent[i];
            let dur = (ms[i] / 1000.0).max(h);
            // The parent's speed this frame, for the response term.
            let xd = ((x.0 - prev.0) / dur, (x.1 - prev.1) / dur);
            prev = x;
            let steps = (dur / h).round().max(1.0) as usize;
            for st in 0..steps {
                y = (y.0 + h * v.0, y.1 + h * v.1);
                let a = ((x.0 + k3 * xd.0 - y.0 - k1 * v.0) / k2, (x.1 + k3 * xd.1 - y.1 - k1 * v.1) / k2);
                v = (v.0 + h * a.0, v.1 + h * a.1);
                if st + 1 == (steps + 1) / 2 {
                    out[i] = (y.0.clamp(x.0 - slack, x.0 + slack), y.1.clamp(x.1 - slack, x.1 + slack));
                }
            }
        }
    }
    out
}

/// A spring follower's whole-pixel offset each frame (`spring_float` rounded).
pub fn spring_offsets(parent: &[(f64, f64)], ms: &[f64], sp: Spring, slack: f64, looped: bool) -> Vec<(i32, i32)> {
    spring_float(parent, ms, sp, slack, looped)
        .into_iter()
        .map(|(x, y)| (js_round(x) as i32, js_round(y) as i32))
        .collect()
}

/// A follower's whole-pixel offset each frame: the parent's offset `lag` frames back (wrapping in a
/// loop, else holding the first frame's), then each frame moving only `1 - drag` of the way there.
/// A loop runs twice so its first frames start from where its end left them.
pub fn follow_offsets(parent: &[(f64, f64)], lag: usize, drag: f64, looped: bool) -> Vec<(i32, i32)> {
    let n = parent.len();
    if n == 0 {
        return Vec::new();
    }
    let target = |i: usize| {
        if looped {
            parent[(i + n * (lag / n + 1) - lag) % n]
        } else {
            parent[i.saturating_sub(lag)]
        }
    };
    let k = 1.0 - drag.clamp(0.0, 0.99);
    let mut at = target(0);
    let mut out = vec![(0, 0); n];
    for pass in 0..if looped { 2 } else { 1 } {
        for i in 0..n {
            let t = target(i);
            if i == 0 && pass == 0 {
                at = t;
            } else {
                at = (at.0 + (t.0 - at.0) * k, at.1 + (t.1 - at.1) * k);
            }
            out[i] = (js_round(at.0) as i32, js_round(at.1) as i32);
        }
    }
    out
}

/// Two clips side by side (`a` left, `gap` empty pixels, `b`), on one timeline: each loops on its
/// own and a frame lasts until either side changes.
pub fn beside(a: &[(f64, Frame)], b: &[(f64, Frame)], gap: usize) -> Vec<(f64, Frame)> {
    if a.is_empty() || b.is_empty() {
        return a.to_vec();
    }
    let total = |c: &[(f64, Frame)]| c.iter().map(|f| f.0).sum::<f64>().max(1.0);
    let (ta, tb) = (total(a), total(b));
    let end = ta.max(tb);
    let mut cuts = vec![0.0, end];
    for (c, t) in [(a, ta), (b, tb)] {
        let mut at = 0.0;
        'outer: loop {
            for f in c {
                at += f.0.max(1.0);
                if at >= end {
                    break 'outer;
                }
                cuts.push(at);
            }
            if t <= 0.0 {
                break;
            }
        }
    }
    cuts.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    cuts.dedup();
    let pick = |c: &[(f64, Frame)], t: f64, total: f64| -> usize {
        let mut at = t % total;
        for (i, f) in c.iter().enumerate() {
            if at < f.0.max(1.0) {
                return i;
            }
            at -= f.0.max(1.0);
        }
        c.len() - 1
    };
    let (wa, wb) = (a[0].1.w, b[0].1.w);
    let h = a[0].1.h.max(b[0].1.h);
    let w = wa + gap + wb;
    let mut out = Vec::new();
    for k in 0..cuts.len() - 1 {
        let t = cuts[k];
        let (fa, fb) = (&a[pick(a, t, ta)].1, &b[pick(b, t, tb)].1);
        let mut px = vec![None; w * h];
        for (f, ox) in [(fa, 0), (fb, wa + gap)] {
            for y in 0..f.h {
                for x in 0..f.w {
                    px[y * w + ox + x] = f.px[y * f.w + x];
                }
            }
        }
        out.push((cuts[k + 1] - t, Frame { w, h, px }));
    }
    out
}

/// A stable noise in 0..1 per pixel: the order a dissolving body burns away in.
pub fn noise(x: i32, y: i32) -> f64 {
    let s = (x as f64 * 12.9898 + y as f64 * 78.233).sin() * 43758.5453;
    s - s.floor()
}

/// The sprite's pieces, cut out of its main drawing as the style shades it.
fn pieces(s: &Sprite) -> Result<HashMap<String, draw::Cut>, String> {
    let mut out = HashMap::new();
    if s.pieces.is_empty() {
        return Ok(out);
    }
    let g = s.grid(None)?;
    let base = style::apply(s, &g, false);
    for (name, p) in &s.pieces {
        let mut cells = Vec::new();
        for y in 0..g.h as i32 {
            for x in 0..g.w as i32 {
                let i = (y * g.w as i32 + x) as usize;
                let ch = g.cells[i];
                if ch != EMPTY && p.chars.contains(ch) && within(y, p.rows) && within(x, p.cols) {
                    if let Some(c) = base.px[i] {
                        cells.push((x, y, c));
                    }
                }
            }
        }
        if let Some((fx, y0, y1, ch)) = p.fill {
            let at = (0..g.cells.len()).find(|&i| g.cells[i] == ch && base.px[i].is_some()).and_then(|i| base.px[i]);
            if let Some(c) = at {
                for y in y0..=y1 {
                    if !cells.iter().any(|&(x, yy, _)| x == fx && yy == y) {
                        cells.push((fx, y, c));
                    }
                }
            }
        }
        out.insert(name.clone(), draw::Cut::new(cells, p.pivot, p.angle, p.smooth));
    }
    Ok(out)
}

/// A bone's angle sheet as pictures, one per angle, each outlined in the style's ink: with
/// `compare`, each angle twice, first turned live (the bone's rotation method on its region chars,
/// shaded by the style, as a bone without a sheet is drawn), then the sheet's entry. Each picture
/// is cut to the box of every angle's cells, with a pixel round it.
pub fn angle_pictures(s: &Sprite, bone: &str, compare: bool) -> Result<Vec<(f64, bool, Frame)>, String> {
    let k = s.bones.iter().position(|b| b.name == bone).ok_or_else(|| format!("no bone '{}'", bone))?;
    let sh = s.sheets.get(&k).ok_or_else(|| format!("bone {} has no angles=", bone))?;
    let b = &s.bones[k];
    let g0 = s.grid(b.view.as_deref())?;
    let w = g0.w as i32;
    let owner = owners(s, &g0, (0, 0));
    let own: Vec<rotate::Cell> = (0..g0.cells.len()).filter(|&i| owner[i] == Some(k)).map(|i| (i as i32 % w, i as i32 / w, g0.cells[i])).collect();
    let mut sets: Vec<(f64, bool, Vec<rotate::Cell>)> = Vec::new();
    for e in 0..sh.n {
        let a = e as f64 * 360.0 / sh.n as f64;
        if compare {
            sets.push((a, false, rotate::rotate_with(&own, b.pivot, a, b.method)));
        }
        let cells = if e == 0 && b.view.is_none() { own.clone() } else { sh.entries[e].iter().filter_map(|&(x, y, c)| s.held_char.get(&c).map(|&ch| (x, y, ch))).collect() };
        sets.push((a, true, cells));
    }
    let all = sets.iter().flat_map(|s| s.2.iter());
    let (x0, y0, x1, y1) = all.fold((i32::MAX, i32::MAX, i32::MIN, i32::MIN), |b, &(x, y, _)| (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y)));
    let (gw, gh) = ((x1 - x0 + 3) as usize, (y1 - y0 + 3) as usize);
    let mut out = Vec::new();
    for (a, sheet, cells) in sets {
        let mut g = Grid::empty(gw, gh);
        for (x, y, ch) in cells {
            g.cells[(y - y0 + 1) as usize * gw + (x - x0 + 1) as usize] = ch;
        }
        out.push((a, sheet, style::apply(s, &g, false)));
    }
    Ok(out)
}

/// Each sheet bone's entries and pivot, by bone name, for `held` items.
fn held(s: &Sprite) -> HashMap<String, (Vec<Vec<(i32, i32, Rgb)>>, (f64, f64))> {
    s.sheets.iter().map(|(&k, sh)| (s.bones[k].name.clone(), (sh.entries[..sh.n].to_vec(), sh.pivot))).collect()
}

/// Every frame of a clip, with its duration in ms.
pub fn render_clip(s: &Sprite, name: &str) -> Result<Vec<(f64, Frame)>, String> {
    render_clip_with(s, name, false)
}

/// A drawing (the main one, or a view) with its bones drawn over it: see `mark_bones`.
pub fn render_bones(s: &Sprite, view: Option<&str>) -> Result<Frame, String> {
    let clip = Clip { frames: vec![ClipFrame { view: view.map(|v| v.to_string()), ..ClipFrame::default() }], ..Clip::default() };
    let pieces = pieces(s)?;
    let held = held(s);
    let lib = Library { pics: &s.pics, pieces: &pieces, held: &held };
    Ok(render_frame(s, s, &clip, &clip.frames[0], false, &lib, true)?.0)
}

/// `render_clip`; with `bones`, each frame has its bones drawn over it (`mark_bones`).
pub fn render_clip_with(s: &Sprite, name: &str, bones: bool) -> Result<Vec<(f64, Frame)>, String> {
    render_clip_full(s, name, bones, true, None)
}

/// Every frame of a clip without its afterimages or dissolve (lint judges the body's pixels; a
/// trail has no outline of its own, and dissolve shatters the body into noise pixels on purpose).
pub fn render_clip_untrailed(s: &Sprite, name: &str) -> Result<Vec<(f64, Frame)>, String> {
    render_clip_full(s, name, false, false, Some(&|c: &mut Clip| {
        for f in c.frames.iter_mut() {
            f.dissolve = None;
        }
    }))
}

/// Every frame of a clip without its afterimages, smears and effects (the motion checks measure
/// the body, not its trail or the dust it raises).
pub fn render_clip_bare(s: &Sprite, name: &str) -> Result<Vec<(f64, Frame)>, String> {
    render_clip_full(s, name, false, false, Some(&|c: &mut Clip| {
        for f in c.frames.iter_mut() {
            f.fx.clear();
            if f.bare_view.is_some() {
                f.view = f.bare_view.clone();
            }
            for op in f.ops.iter_mut() {
                match op {
                    Op::Turn { smear, .. } | Op::Pose { smear, .. } | Op::Reach { smear, .. } => *smear = None,
                    _ => {}
                }
            }
        }
    }))
}

/// A clip's frames; with `edit`, of a copy of the clip changed so (the sprite, with every
/// drawing of its model, is never copied).
fn render_clip_full(s: &Sprite, name: &str, bones: bool, trails: bool, edit: Option<&dyn Fn(&mut Clip)>) -> Result<Vec<(f64, Frame)>, String> {
    let found = s.clips.iter().find(|c| c.name == name).ok_or_else(|| {
        let names: Vec<&str> = s.clips.iter().map(|c| c.name.as_str()).collect();
        format!("{}: no clip '{}' (has: {})", s.name, name, names.join(", "))
    })?;
    let changed;
    let clip = match edit {
        Some(e) => {
            let mut c = found.clone();
            e(&mut c);
            changed = c;
            &changed
        }
        None => found,
    };
    let pieces = pieces(s)?;
    let held = held(s);
    let lib = Library { pics: &s.pics, pieces: &pieces, held: &held };
    // With room round the drawing, the style's own points (lamp, glints, sparks) move with it.
    let (l, t, _, _) = clip.room;
    let roomy;
    let look = if (l, t) == (0, 0) {
        s
    } else {
        let mut c = Sprite { clips: Vec::new(), ..s.clone() };
        if let Some(lp) = c.lamp.as_mut() {
            lp.x += l as f64;
            lp.y += t as f64;
        }
        for gl in c.glints.iter_mut() {
            gl.x += l;
            gl.y += t;
        }
        for sp in c.sparks.iter_mut() {
            for p in sp.iter_mut() {
                *p = (p.0 + l, p.1 + t);
            }
        }
        roomy = c;
        &roomy
    };
    let mut out = Vec::new();
    let mut bodies = Vec::new();
    for (i, f) in clip.frames.iter().enumerate() {
        let (fr, body) = render_frame(s, look, clip, f, i % 2 == 1, &lib, bones)?;
        out.push((f.ms, fr));
        bodies.push(body);
    }
    // Afterimages: the bodies of the frames before, as fading copies on the empty pixels, a pixel
    // clear of the frame's own figure (so its outline still meets empty space), their lower and
    // right edges in the dark tone (a trail's rim faces away from the light too).
    let n = clip.frames.len();
    for (i, f) in clip.frames.iter().enumerate() {
        let Some(ai) = f.afterimage.as_ref().filter(|_| trails) else { continue };
        let (w, h) = (out[i].1.w, out[i].1.h);
        let own: Vec<bool> = out[i].1.px.iter().map(|p| p.is_some()).collect();
        let clear = |p: usize| {
            let (x, y) = ((p % w) as i32, (p / w) as i32);
            [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(dx, dy)| {
                let (nx, ny) = (x + dx, y + dy);
                nx < 0 || ny < 0 || nx as usize >= w || ny as usize >= h || !own[ny as usize * w + nx as usize]
            })
        };
        let mut trail: Vec<Option<(usize, bool)>> = vec![None; w * h];
        for k in 1..=ai.n {
            if k >= n || (!clip.looped && k > i) {
                break;
            }
            let j = (i + n - k) % n;
            for (p, c) in bodies[j].iter().enumerate() {
                // Further copies fade: the second keeps every other row, the third one row in three.
                if (p / w) % k != 0 || trail[p].is_some() || !clear(p) {
                    continue;
                }
                if let Some(c) = c {
                    trail[p] = Some((k, super::luma(*c) >= 0.3));
                }
            }
        }
        let fr = &mut out[i].1;
        for p in 0..w * h {
            let Some((k, lit)) = trail[p] else { continue };
            let light = super::mix(ai.c, s.style.ink, 0.22 * (k - 1) as f64);
            let dark = super::mix(light, s.style.ink, 0.7);
            let (x, y) = (p % w, p / w);
            let rim = x + 1 >= w || y + 1 >= h || trail[p + 1].is_none() || trail[p + w].is_none();
            fr.px[p] = Some(if lit && !rim { light } else { dark });
        }
    }
    Ok(out)
}

/// One frame: `s` is the sprite as written (its groups and drawings), `look` the same sprite with
/// its style points moved by the clip's room.
/// Gives the frame and the body alone on the canvas (for afterimages).
fn render_frame(s: &Sprite, look: &Sprite, clip: &Clip, f: &ClipFrame, odd: bool, lib: &Library, marks: bool) -> Result<(Frame, Vec<Option<Rgb>>), String> {
    let (rl, rt, _, _) = clip.room;
    let rig = s;
    let mut g = pose(s, f, clip.room)?;
    let s = look;
    // The frame's own colours and lamp, handed to the style (no copy of the sprite).
    let recol: Vec<(char, Region)> = f.recolor.iter().map(|&(ch, rgb)| (ch, Region::Flat(rgb))).collect();
    let lit = match &f.lamp {
        Some(l) => l.as_ref(),
        None => s.lamp.as_ref(),
    };
    let (w, h) = (g.w, g.h);
    let mut body = style::apply_with(s, &g, odd, &recol, lit);
    let (dx, mut dy) = f.shift;
    // The floor holds the feet: a body shifted past the sprite's bottom keeps its lowest rows and
    // everything above them comes down onto them, measured on the shaded body (with its outline).
    if clip.floor && dy > 0 {
        let low = (0..w * h).rev().find(|&i| body.px[i].is_some()).map_or(-1, |i| (i / w) as i32);
        // The ground is the drawing's bottom row, not the room below it.
        let ground = rt + s.h as i32 - 1;
        let over = dy.min(low + dy - ground);
        if over > 0 {
            let feet = (0..h).rev().find(|&y| g.cells[y * w..(y + 1) * w].iter().any(|&c| c != EMPTY)).map_or(-1, |y| y as i32);
            let mut p = g.cells.clone();
            let mut y = feet - over;
            while y >= 0 {
                for x in 0..w {
                    let ch = g.cells[y as usize * w + x];
                    if ch != EMPTY {
                        p[(y + over) as usize * w + x] = ch;
                        if y < over || g.cells[(y - over) as usize * w + x] == EMPTY {
                            p[y as usize * w + x] = EMPTY;
                        }
                    }
                }
                y -= 1;
            }
            g.cells = p;
            dy -= over;
            body = style::apply_with(s, &g, odd, &recol, lit);
        }
    }
    if let Some((k, edge)) = f.dissolve {
        for i in 0..w * h {
            if body.px[i].is_some() {
                let n = noise((i % w) as i32 - rl, (i / w) as i32 - rt);
                if n < k {
                    body.px[i] = None;
                } else if let Some(e) = edge {
                    if n < k + 0.12 {
                        body.px[i] = Some(e);
                    }
                }
            }
        }
    }
    let (cw, chh) = clip.canvas.unwrap_or((s.w, s.h));
    let mut cv = Canvas { w: cw, h: chh, origin: clip.origin, px: vec![None; cw * chh] };
    let ink = s.style.ink;
    draw::draw(&mut cv, &f.under, (0, 0), odd, lib);
    let inked = draw::draw(&mut cv, &f.back, f.shift, odd, lib);
    cv.outline(&inked, ink);
    let mut alone = vec![None; cw * chh];
    for i in 0..w * h {
        if let Some(c) = body.px[i] {
            let x = (i % w) as i32 - rl + clip.origin.0 + dx;
            let y = (i / w) as i32 - rt + clip.origin.1 + dy;
            if x >= 0 && y >= 0 && (x as usize) < cw && (y as usize) < chh {
                cv.px[y as usize * cw + x as usize] = Some(c);
                alone[y as usize * cw + x as usize] = Some(c);
            }
        }
    }
    let inked = draw::draw(&mut cv, &f.over, f.shift, odd, lib);
    cv.outline(&inked, ink);
    draw::draw(&mut cv, &f.fx, (0, 0), odd, lib);
    if marks {
        mark_bones(rig, &f.ops, &mut cv, (clip.origin.0 + dx, clip.origin.1 + dy));
    }
    Ok((Frame { w: cw, h: chh, px: cv.px }, alone))
}

/// Colours of the bone marks: the line from pivot to tip, the tip, the pivot.
pub const BONE_LINE: Rgb = [0x3f, 0xa8, 0xff];
pub const BONE_TIP: Rgb = [0xff, 0x9a, 0x1f];
pub const BONE_PIVOT: Rgb = [0x2b, 0xff, 0x88];

/// Draws each bone as the frame poses it over the canvas: a 1-pixel line from its pivot to its
/// tip, the tip pixel and the pivot pixel (the pixel whose top-left corner is nearest the point),
/// at `at`, the drawing's top-left on the canvas.
fn mark_bones(s: &Sprite, ops: &[Op], cv: &mut Canvas, at: (i32, i32)) {
    if s.bones.is_empty() {
        return;
    }
    let posed = bones::solve(&s.bones, &asks(ops));
    let mut put = |p: (f64, f64), c: Rgb| {
        let (x, y) = (p.0.floor() as i32 + at.0, p.1.floor() as i32 + at.1);
        if x >= 0 && y >= 0 && (x as usize) < cv.w && (y as usize) < cv.h {
            cv.px[y as usize * cv.w + x as usize] = Some(c);
        }
    };
    let ends: Vec<((f64, f64), (f64, f64))> = (0..s.bones.len()).map(|k| (posed[k].at, bones::place(&s.bones, &posed, k, s.bones[k].tip))).collect();
    for &(p, q) in &ends {
        let n = ((q.0 - p.0).abs().max((q.1 - p.1).abs()).ceil() as usize).max(1);
        for k in 1..n {
            let t = k as f64 / n as f64;
            put((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t), BONE_LINE);
        }
    }
    for &(_, q) in &ends {
        put(q, BONE_TIP);
    }
    for &(p, _) in &ends {
        put(p, BONE_PIVOT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Grid {
        let w = rows[0].len();
        Grid { w, h: rows.len(), cells: rows.concat().chars().collect() }
    }

    fn text(g: &Grid) -> String {
        g.cells.chunks(g.w).map(|r| r.iter().collect::<String>()).collect::<Vec<_>>().join("/")
    }

    #[test]
    fn frame_data_counts_a_blow_at_60_a_second_and_weight_sets_the_named_times() {
        // 100 ms of wind-up (6 frames), a 50 ms hit (3), 200 ms back (12).
        assert_eq!(frame_data(&[50.0, 50.0, 50.0, 100.0, 100.0], &[false, false, true, false, false]), Some((6, 3, 12)));
        assert_eq!(frame_data(&[10.0, 10.0], &[true, false]), Some((1, 1, 0)), "at least a frame before and one hitting");
        assert_eq!(frame_data(&[50.0], &[false]), None);
        assert_eq!((Kind::Anticipation.ms(Some(Weight::Light)), Kind::Anticipation.ms(None), Kind::Anticipation.ms(Some(Weight::Heavy))), (100.0, 167.0, 250.0));
        assert_eq!((Kind::Recovery.ms(Some(Weight::Light)), Kind::Recovery.ms(Some(Weight::Heavy))), (67.0, 150.0));
        assert_eq!(Kind::Impact.ms(Some(Weight::Heavy)), 67.0, "the hit is as quick for all");
    }

    #[test]
    fn a_planted_part_keeps_its_foot_and_follows_with_its_top() {
        // Three columns, ten rows; row 6 is a trim unlike the rest.
        let cells: Vec<rotate::Cell> = (0..10).flat_map(|y| (4..7).map(move |x| (x, y, if y == 6 { 't' } else { 'a' }))).collect();
        for (dx, dy) in [(0, 0), (4, 3), (-5, -2), (3, 0), (0, 4)] {
            let out = planted(&cells, (dx, dy), |_, _| true);
            let row = |y: i32| -> Vec<i32> { out.iter().filter(|c| c.1 == y).map(|c| c.0).collect() };
            assert_eq!(row(dy), vec![4 + dx, 5 + dx, 6 + dx], "the top goes with the parent");
            assert_eq!(row(9), vec![4, 5, 6], "the foot stays");
            for y in dy..9 {
                assert_eq!(row(y).len(), 3, "no row is lost at {}", y);
                assert!((row(y)[0] - row(y + 1)[0]).abs() <= 1, "no step at {}", y);
            }
            assert_eq!(out.iter().filter(|c| c.2 == 't').count(), 3, "the trim is there once");
        }
        let covered: Vec<rotate::Cell> = cells.iter().copied().filter(|c| (c.0, c.1) != (5, 3)).collect();
        assert_eq!(planted(&covered, (4, 0), |_, _| true).len(), cells.len(), "no hole where something lay over it");
        assert_eq!(planted(&covered, (4, 0), |_, _| false).len(), covered.len(), "a gap in the drawing stays a gap");
    }

    #[test]
    fn a_moved_head_leaves_the_neck_below() {
        let mut g = grid(&[".h.", ".h.", ".b."]);
        shift_cells(&mut g, |_, _, c| c == 'h', Some((0, -1)), &Fill::Below, false);
        // The lower head cell is filled from below; the upper one falls off the top.
        assert_eq!(text(&g), ".h./.b./.b.");
    }

    #[test]
    fn a_cut_part_closes_from_the_side() {
        let mut g = grid(&["asb", "asb"]);
        shift_cells(&mut g, |_, _, c| c == 's', None, &Fill::Side, false);
        assert_eq!(text(&g), "aab/aab");
        let mut g = grid(&["asb"]);
        shift_cells(&mut g, |_, _, c| c == 's', None, &Fill::None, false);
        assert_eq!(text(&g), "a.b");
    }

    #[test]
    fn easing_hits_its_endpoints_exactly() {
        for e in [Ease::Linear, Ease::In, Ease::Out, Ease::InOut, Ease::Hold] {
            assert_eq!(e.at(0.0), 0.0, "{:?}", e);
            assert_eq!(e.at(1.0), 1.0, "{:?}", e);
        }
        assert_eq!(Ease::In.at(0.5), 0.25);
        assert_eq!(Ease::Out.at(0.5), 0.75);
        assert_eq!(Ease::InOut.at(0.5), 0.5);
        assert_eq!(Ease::Hold.at(0.99), 0.0);
        // In-out is symmetric and steady: never runs backwards.
        let mut last = 0.0;
        for k in 0..=100 {
            let v = Ease::InOut.at(k as f64 / 100.0);
            assert!(v >= last);
            assert!((v + Ease::InOut.at(1.0 - k as f64 / 100.0) - 1.0).abs() < 1e-12);
            last = v;
        }
    }

    fn turn(angle: f64) -> Op {
        Op::Turn { sel: Sel { chars: Some("s".into()), ..Sel::default() }, about: (1.0, 1.0), angle, fill: Fill::None, smear: None, behind: false, method: Method::RotSprite }
    }

    fn angle_of(f: &ClipFrame) -> f64 {
        f.ops.iter().find_map(|o| match o {
            Op::Turn { angle, .. } => Some(*angle),
            _ => None,
        }).unwrap_or(f64::NAN)
    }

    #[test]
    fn a_tween_ends_exactly_on_its_key() {
        let a = ClipFrame { ms: 100.0, ops: vec![turn(-30.0), Op::Move { sel: Sel::default(), dx: 0, dy: 0, fill: Fill::None, behind: false }], shift: (0, 0), ..ClipFrame::default() };
        let b = ClipFrame { ms: 50.0, ops: vec![turn(150.0)], shift: (3, -2), tween: 4, ease: Some(Ease::In), ..ClipFrame::default() };
        let mut clip = Clip { frames: vec![a, b.clone()], ..Clip::default() };
        finish(&mut clip, &[]);
        assert_eq!(clip.frames.len(), 5);
        // The key frames are exact; the in-betweens ease in (small steps first).
        assert_eq!(angle_of(&clip.frames[0]), -30.0);
        assert_eq!(angle_of(&clip.frames[4]), 150.0);
        assert_eq!(clip.frames[4].shift, (3, -2));
        assert_eq!(clip.frames[4].ops, b.ops);
        let steps: Vec<f64> = (1..5).map(|i| angle_of(&clip.frames[i]) - angle_of(&clip.frames[i - 1])).collect();
        assert!(steps.windows(2).all(|w| w[1] > w[0]), "{:?}", steps);
        assert!(clip.frames[1..].iter().all(|f| f.ms == 50.0));
        // The move only `a` has eases back to rest and is gone by the key.
        assert_eq!(clip.frames[4].ops.len(), 1);
    }

    #[test]
    fn a_follower_lags_its_parent() {
        let parent = vec![(0.0, 0.0), (0.0, -1.0), (0.0, -1.0), (0.0, 0.0), (0.0, 0.0)];
        assert_eq!(follow_offsets(&parent, 0, 0.0, false), vec![(0, 0), (0, -1), (0, -1), (0, 0), (0, 0)]);
        assert_eq!(follow_offsets(&parent, 1, 0.0, false), vec![(0, 0), (0, 0), (0, -1), (0, -1), (0, 0)]);
        assert_eq!(follow_offsets(&parent, 2, 0.0, false), vec![(0, 0), (0, 0), (0, 0), (0, -1), (0, -1)]);
        // In a loop the lag wraps round: the first frame shows the end's motion.
        let p = vec![(4.0, 0.0), (0.0, 0.0), (0.0, 0.0)];
        assert_eq!(follow_offsets(&p, 1, 0.0, true), vec![(0, 0), (4, 0), (0, 0)]);
        // Drag slows the follower: it gets only part of the way each frame.
        let step = vec![(0.0, 0.0), (8.0, 0.0), (8.0, 0.0), (8.0, 0.0)];
        let d: Vec<i32> = follow_offsets(&step, 0, 0.5, false).iter().map(|o| o.0).collect();
        assert_eq!(d, vec![0, 4, 6, 7]);
    }

    #[test]
    fn a_body_follower_trails_the_shift() {
        let f = |dx: i32| ClipFrame { ms: 100.0, shift: (dx, 0), ..ClipFrame::default() };
        let cape = Sel { chars: Some("c".into()), ..Sel::default() };
        let mut clip = Clip { frames: vec![f(0), f(2), f(2)], follows: vec![Follow { sel: cape.clone(), to: "body".into(), lag: 1, drag: 0.0, fill: Fill::None, behind: false, spring: None, slack: 0.0, anchor: None }], ..Clip::default() };
        finish(&mut clip, &[]);
        // Frame 1: the body jumped 2 right, the cape still where the body was.
        assert_eq!(clip.frames[1].ops, vec![Op::Move { sel: cape, dx: -2, dy: 0, fill: Fill::None, behind: false }]);
        assert!(clip.frames[0].ops.is_empty() && clip.frames[2].ops.is_empty());
    }

    #[test]
    fn a_spring_follower_lags_overshoots_once_and_settles() {
        // The parent steps 10 px right at frame 1 and stays; frames of 20 ms.
        let parent: Vec<(f64, f64)> = (0..40).map(|i| (if i == 0 { 0.0 } else { 10.0 }, 0.0)).collect();
        let ms = vec![20.0; 40];
        let o: Vec<i32> = spring_offsets(&parent, &ms, Spring { f: 4.0, z: 0.3, r: 0.0 }, 100.0, false).iter().map(|p| p.0).collect();
        // It lags: not there on the first frame after the step.
        assert!(o[1] < 10, "{:?}", o);
        // It overshoots (once past 10) and comes back to rest on 10.
        let peak = *o.iter().max().unwrap();
        assert!(peak > 10, "{:?}", o);
        assert_eq!(*o.last().unwrap(), 10);
        // The time to get there is in ms, not frames: at 40 ms a frame it is as far along at the same
        // time (frame 2 at 40 ms against frame 4 at 20 ms... within a pixel).
        let o40: Vec<i32> = spring_offsets(&parent[..20], &[40.0; 20], Spring { f: 4.0, z: 0.3, r: 0.0 }, 100.0, false).iter().map(|p| p.0).collect();
        assert!((o40[3] - o[5]).abs() <= 1, "{:?} {:?}", o40, o);
        // Slack keeps it near its parent.
        let s: Vec<i32> = spring_offsets(&parent, &ms, Spring { f: 1.0, z: 0.3, r: 0.0 }, 2.0, false).iter().map(|p| p.0).collect();
        assert!(s.iter().zip(&parent).all(|(a, p)| (*a as f64 - p.0).abs() <= 2.0), "{:?}", s);
        // A loop leads into itself: the same offsets whichever lap.
        let lp: Vec<(f64, f64)> = (0..8).map(|i| ((i % 4) as f64 * 2.0, 0.0)).collect();
        let a = spring_offsets(&lp, &[50.0; 8], Spring { f: 2.0, z: 0.5, r: 0.0 }, 10.0, true);
        assert_eq!(a[..4], a[4..]);
    }

    #[test]
    fn a_key_with_no_ease_bunches_its_in_betweens_next_to_the_keys() {
        let f = ClipFrame { tween: 4, ..ClipFrame::default() };
        assert_eq!(f.spacing(), Ease::InOut);
        // the first and last steps are the smallest
        let at: Vec<f64> = (0..=4).map(|k| f.spacing().at(k as f64 / 4.0)).collect();
        let steps: Vec<f64> = at.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(steps[0] < steps[1] && steps[3] < steps[2], "{:?}", steps);
    }

    #[test]
    fn a_spline_passes_through_its_keys_smoothly() {
        assert_eq!(spline(0.0, 1.0, 2.0, 3.0, 0.0, 0.0), 1.0);
        assert_eq!(spline(0.0, 1.0, 2.0, 3.0, 1.0, 0.0), 2.0);
        // On a straight run it is a straight line.
        assert!((spline(0.0, 1.0, 2.0, 3.0, 0.5, 0.0) - 1.5).abs() < 1e-12);
        // Tension 1 is linear whatever the neighbours; tension 0 bends toward them.
        assert!((spline(5.0, 0.0, 1.0, -4.0, 0.5, 1.0) - 0.5).abs() < 1e-12);
        assert!(spline(-5.0, 0.0, 1.0, 1.0, 0.5, 0.0) > 0.5);
    }

    #[test]
    fn require_lines_say_what_a_game_needs_and_what_is_missing() {
        let base = "sprite b 1x1\nregion a #ff0000\nrows\na\nend\nclip light\nframe 10\nframe 10 event=hit\nend\nclip heavy\nframe 10\nend\n";
        let read = |more: &str| crate::sprite::format::parse(&format!("{}{}", base, more), &|_| Err("none".into()));
        assert!(read("require clips light,heavy\nrequire event hit in light\n").unwrap().unmet().is_empty());
        let s = read("require clips light,block\nrequire event hit in light,heavy\n").unwrap();
        assert_eq!(s.unmet(), vec!["require: no clip 'block'".to_string(), "require: clip 'heavy' has no frame with event=hit".to_string()]);
        assert!(read("require hit\n").is_err());
        // A clip seen from several sides is required in each: the duelist's lunge has dirs=4.
        let duelist = crate::spec::STARTERS.iter().find(|s| s.0 == "duelist").expect("a starter").1;
        let parse = |t: &str| crate::sprite::format::parse(t, &|_| Err("none".into())).unwrap();
        assert!(parse(duelist).unmet().is_empty(), "{:?}", parse(duelist).unmet());
        let missed = parse(&duelist.replace(" event=hit", "")).unmet();
        assert_eq!(missed.len(), 4, "{:?}", missed);
        assert!(missed[0].starts_with("require: clip 'lunge-"), "{:?}", missed);
        assert_eq!(read("require colours 24\n").unwrap().colours, Some(24));
        assert!(read("require colours 1\n").is_err() && read("require colours many\n").is_err());
    }

    #[test]
    fn an_event_lasts_every_frame_its_line_makes() {
        let s = crate::sprite::format::parse("sprite b 1x1\nregion a #ff0000\nrows\na\nend\nclip c\nframe 10\nframe 10 tween=2 event=hit,step\nframe 10 hitstop=5 event=hit\nframe 10\nend\n", &|_| Err("none".into())).unwrap();
        let got: Vec<String> = s.clips[0].frames.iter().map(|f| f.events.join("+")).collect();
        assert_eq!(got, ["", "hit+step", "hit+step", "hit", "hit", ""]);
        let bad = crate::sprite::format::parse("sprite b 1x1\nregion a #ff0000\nrows\na\nend\nclip c\nframe 10 event=hit,\nend\n", &|_| Err("none".into()));
        assert!(bad.err().unwrap().contains("event=NAME"));
    }

    #[test]
    fn back_goes_past_and_settle_overshoots_after_the_freeze() {
        // ease=back: past the pose before the end, on it at the end.
        assert!(Ease::Back.at(0.85) > 1.05 && Ease::Back.at(1.0) == 1.0 && Ease::Back.at(0.0) == 0.0);
        // As gentle as in-out at the start.
        assert!(Ease::Back.at(0.15) <= Ease::InOut.at(0.15) + 0.03, "{}", Ease::Back.at(0.15));
        let a = ClipFrame { ms: 50.0, ops: vec![turn(0.0)], ..ClipFrame::default() };
        let b = ClipFrame { ms: 50.0, ops: vec![turn(90.0)], hitstop: 80.0, settle: Some(60.0), events: vec!["hit".into()], shift: (10, 0), ..ClipFrame::default() };
        let mut clip = Clip { frames: vec![a, b], ..Clip::default() };
        finish(&mut clip, &[]);
        // The start, the hit, its freeze, past it, back on it.
        let ms: Vec<f64> = clip.frames.iter().map(|f| f.ms).collect();
        assert_eq!(ms, vec![50.0, 50.0, 80.0, 30.0, 30.0]);
        let angle = |f: &ClipFrame| amount(&f.ops[0]).unwrap()[0];
        assert!((angle(&clip.frames[3]) - 99.0).abs() < 1e-9, "{}", angle(&clip.frames[3]));
        assert_eq!(clip.frames[3].shift, (11, 0));
        assert_eq!(angle(&clip.frames[4]), 90.0);
        assert!(clip.frames[3..].iter().all(|f| f.events.is_empty() && f.hitstop == 0.0 && !f.held));
    }

    #[test]
    fn a_weight_settles_its_hits_and_lands_its_recovery_unless_told() {
        let key = |hit: f64, settle: Option<f64>, tween: usize| ClipFrame { ms: 50.0, ops: vec![turn(hit)], hitstop: hit, settle, tween, ..ClipFrame::default() };
        let mut clip = Clip { weight: Some(Weight::Heavy), frames: vec![key(0.0, None, 1), key(80.0, None, 1), key(40.0, Some(0.0), 1), key(0.0, None, 4)], ..Clip::default() };
        weigh(&mut clip);
        assert_eq!(clip.frames[1].settle, Some(90.0));
        assert_eq!(clip.frames[2].settle, Some(0.0), "settle=0 says none");
        assert_eq!(clip.frames[0].settle, None);
        assert_eq!(clip.frames[3].ease, Some(Ease::Back));
        let mut light = Clip { weight: None, frames: vec![key(80.0, None, 4)], ..Clip::default() };
        weigh(&mut light);
        assert_eq!((light.frames[0].settle, light.frames[0].ease), (None, None), "no weight, no defaults");
    }

    #[test]
    fn an_impact_takes_its_hit_stop_and_shake_from_the_weight_unless_told() {
        let read = |clip: &str, frame: &str| {
            let s = crate::sprite::format::parse(&format!("sprite t 2x1\nregion a #ff0000\nrows\naa\nend\nclip c{}\nframe 40\nframe {}\nend\n", clip, frame), &|_: &str| Err("none".to_string())).unwrap();
            let k = s.clips[0].frames.iter().position(|f| f.hitstop > 0.0 || f.kind == Some(Kind::Impact));
            k.map(|k| (s.clips[0].frames[k].hitstop, s.clips[0].frames[k].shake))
        };
        assert_eq!(read(" weight=heavy", "impact"), Some((100.0, 2)));
        assert_eq!(read(" weight=light", "impact"), Some((50.0, 0)));
        assert_eq!(read("", "impact"), Some((70.0, 1)), "no weight: a medium blow");
        assert_eq!(read(" weight=heavy", "impact hitstop=30 shake=0"), Some((30.0, 0)), "the frame's own win");
        assert_eq!(read(" weight=heavy", "contact"), None, "a contact keeps none");
    }

    #[test]
    fn kinds_give_time_and_spacing_and_a_hitstop_freezes() {
        let k = |kind: Kind, hit: f64| ClipFrame { ms: kind.ms(None), kind: Some(kind), hitstop: hit, shake: 1, ops: vec![turn(90.0)], ..ClipFrame::default() };
        assert_eq!(Kind::Contact.ms(None), 67.0);
        assert_eq!(k(Kind::Contact, 0.0).spacing(), Ease::In);
        assert_eq!(k(Kind::Anticipation, 0.0).spacing(), Ease::Out);
        let cape = Sel { chars: Some("c".into()), ..Sel::default() };
        let mut a = k(Kind::Anticipation, 0.0);
        a.shift = (0, 0);
        let mut c = k(Kind::Contact, 120.0);
        c.shift = (6, 0);
        let mut clip = Clip { frames: vec![a, c], follows: vec![Follow { sel: cape, to: "body".into(), lag: 1, drag: 0.0, fill: Fill::None, behind: false, spring: Some(Spring { f: 3.0, z: 0.5, r: 0.0 }), slack: 8.0, anchor: None }], ..Clip::default() };
        finish(&mut clip, &[]);
        // The contact, then its hit-stop: the same frame (followers frozen), shaken a pixel, 120 ms.
        assert_eq!(clip.frames.len(), 3);
        assert_eq!(clip.frames[2].ms, 120.0);
        assert_eq!(clip.frames[2].shift, (7, 0));
        assert_eq!(clip.frames[2].ops, clip.frames[1].ops);
    }

    #[test]
    fn items_and_a_reach_onto_a_bone_ease_between_keys() {
        let dot = |x: f64| Item::Dots { c: [1, 2, 3], pts: vec![(x, 0.0)] };
        let a = ClipFrame { ms: 50.0, fx: vec![dot(0.0)], ..ClipFrame::default() };
        let b = ClipFrame { ms: 50.0, fx: vec![dot(8.0)], ..ClipFrame::default() };
        let m = tween(&a, &b, 0.5, &[]);
        assert_eq!(m.fx, vec![dot(4.0)]);
        // A hand that takes a grip: from its own point to the grip, not at once.
        let bone = |name: &str, pivot: (f64, f64), parent: Option<usize>, tip: (f64, f64)| Bone { name: name.into(), sel: Sel::default(), pivot, parent, tip, fill: Fill::None, behind: false, steady: false, planted: false, visible: None, method: Method::CleanEdge, angles: 0, light: false, limit: None, view: None };
        let rig = vec![bone("grip", (10.0, 0.0), None, (10.0, 4.0)), bone("up", (0.0, 0.0), None, (0.0, 5.0)), bone("lo", (0.0, 5.0), Some(1), (0.0, 10.0))];
        let a = ClipFrame { ms: 50.0, ops: vec![Op::Reach { bone: 2, to: (0.0, 10.0), onto: None, bend: None, smear: None, behind: false }], ..ClipFrame::default() };
        let b = ClipFrame { ms: 50.0, ops: vec![Op::Reach { bone: 2, to: (0.0, 0.0), onto: Some(0), bend: None, smear: None, behind: false }], ..ClipFrame::default() };
        let m = tween(&a, &b, 0.5, &rig);
        assert!(matches!(m.ops[0], Op::Reach { onto: None, to, .. } if (to.0 - 5.0).abs() < 1e-9 && (to.1 - 5.0).abs() < 1e-9), "{:?}", m.ops);
        assert_eq!(tween(&a, &b, 1.0, &rig).ops, b.ops);
    }

    #[test]
    fn a_smear_fills_the_swept_arc_behind_the_part() {
        // A blade of 6 cells pointing right from a pivot at (0.5, 6.5) on a 13x13 grid, swung from
        // pointing up (-90) to pointing right (0).
        let mut g = Grid::empty(13, 13);
        let cells: Vec<rotate::Cell> = (1..7).map(|x| (x, 6, 's')).collect();
        smear_cells(&mut g, &cells, (0.5, 6.5), -90.0, 0.0, 'z', 0.5);
        let z: Vec<(i32, i32)> = (0..g.cells.len()).filter(|&i| g.cells[i] == 'z').map(|i| ((i % 13) as i32, (i / 13) as i32)).collect();
        assert!(!z.is_empty());
        // Only in the swept quarter (up and right of the pivot), within the blade's reach.
        assert!(z.iter().all(|&(x, y)| x >= 0 && y <= 6 && ((x as f64 + 0.5 - 0.5).hypot(y as f64 + 0.5 - 6.5)) <= 6.5));
        // Thick at the leading edge (near where the blade is now), thin at the trailing one.
        let lead = z.iter().filter(|&&(_, y)| y == 5).count();
        let trail = z.iter().filter(|&&(x, _)| x == 0).count();
        assert!(lead >= 2 && trail <= 1, "lead {} trail {}", lead, trail);
        // It never covers a filled cell.
        let mut g = Grid::empty(13, 13);
        g.cells[3 * 13 + 3] = 'b';
        smear_cells(&mut g, &cells, (0.5, 6.5), -90.0, 0.0, 'z', 0.5);
        assert_eq!(g.cells[3 * 13 + 3], 'b');
    }

    #[test]
    fn beside_puts_two_clips_on_one_timeline() {
        let one = |w: usize, c: u8| Frame { w, h: 1, px: vec![Some([c, c, c]); w] };
        let a = vec![(100.0, one(1, 1)), (100.0, one(1, 2))];
        let b = vec![(150.0, one(2, 3))];
        let f = beside(&a, &b, 1);
        let ms: Vec<f64> = f.iter().map(|x| x.0).collect();
        assert_eq!(ms, vec![100.0, 50.0, 50.0]);
        assert_eq!(f[0].1.w, 4);
        assert_eq!(f[1].1.px, vec![Some([2, 2, 2]), None, Some([3, 3, 3]), Some([3, 3, 3])]);
        // At 150 ms `a` is still on its second frame and `b` (150 ms long) starts over; the whole
        // lasts as long as the longer clip.
        assert_eq!(f[2].1.px[0], Some([2, 2, 2]));
        assert_eq!(ms.iter().sum::<f64>(), 200.0);
    }

    #[test]
    fn render_clip_untrailed_omits_dissolve() {
        let text = "sprite a 6x6\nregion b #808080\nrows\n......\n.4b.\n.4b.\n.4b.\n.4b.\n......\nend\n\
clip die canvas=6x6 at=0,0\nframe 100\nframe 100\n  dissolve 0.5 edge=#ffffff\nend\n";
        let s = super::super::format::parse(text, &|_| Err(String::new())).unwrap();
        let full = render_clip(&s, "die").unwrap();
        let untrailed = render_clip_untrailed(&s, "die").unwrap();
        assert_ne!(full[0].1, full[1].1);
        assert_eq!(untrailed[0].1, untrailed[1].1);
    }

    #[test]
    fn spring_bone_follower_swings_when_parent_bone_turns_and_moves() {
        let mk_bone = |name: &str, pivot: (f64, f64), parent: Option<usize>, tip: (f64, f64)| Bone {
            name: name.into(), sel: Sel::default(), pivot, parent, tip, fill: Fill::None, behind: false, steady: false, planted: false, visible: None, method: Method::CleanEdge, angles: 0, light: false, limit: None, view: None,
        };
        // Chest pivots at (20, 30) pointing up; cape hangs from shoulder (18, 20) down to (10, 50).
        let rig = vec![
            mk_bone("chest", (20.0, 30.0), None, (20.0, 10.0)),
            mk_bone("cape", (18.0, 20.0), Some(0), (10.0, 50.0)),
        ];
        // Chest leans forward (+15 deg) and lunges right (+4, 0) from frame 1 onward, then settles.
        let mut frames = Vec::new();
        for i in 0..16 {
            let mut f = ClipFrame { ms: 50.0, ..ClipFrame::default() };
            if i >= 1 {
                f.ops.push(Op::Pose { bone: 0, angle: 15.0, by: (4, 0), smear: None, behind: false });
            }
            frames.push(f);
        }
        let cape_sel = Sel { group: Some("cape".into()), ..Sel::default() };
        let mut clip = Clip {
            frames,
            follows: vec![Follow { sel: cape_sel, to: "chest".into(), lag: 1, drag: 0.0, fill: Fill::None, behind: true, spring: Some(Spring { f: 2.0, z: 0.3, r: 0.0 }), slack: 10.0, anchor: None }],
            ..Clip::default()
        };
        finish(&mut clip, &rig);
        let cape_angles: Vec<f64> = clip
            .frames
            .iter()
            .map(|f| f.ops.iter().find_map(|o| match o { Op::Pose { bone: 1, angle, .. } => Some(*angle), _ => None }).unwrap_or(0.0))
            .collect();
        // Frame 1: cape lags the sudden lunge/lean, swinging visibly behind (non-zero local angle).
        assert!(cape_angles[1].abs() > 2.0, "{:?}", cape_angles);
        // Overshoots and settles back near 0 local deflection by the end.
        assert!(cape_angles.iter().any(|&a| a > 1.0) && cape_angles.iter().any(|&a| a < -0.5), "{:?}", cape_angles);
        assert!(cape_angles.last().unwrap().abs() < 2.0, "{:?}", cape_angles);
    }

    #[test]
    fn spring_group_follower_tracks_turning_bone_and_turn_op() {
        let mk_bone = |name: &str, pivot: (f64, f64), tip: (f64, f64)| Bone {
            name: name.into(), sel: Sel::default(), pivot, parent: None, tip, fill: Fill::None, behind: false, steady: false, planted: false, visible: None, method: Method::CleanEdge, angles: 0, light: false, limit: None, view: None,
        };
        // Chest pivots at (20, 30); plume attaches at helm crest (20, 6) — 24 px above pivot.
        let rig = vec![mk_bone("chest", (20.0, 30.0), (20.0, 6.0))];
        let mut frames = Vec::new();
        for i in 0..10 {
            let mut f = ClipFrame { ms: 60.0, ..ClipFrame::default() };
            if i >= 1 {
                // Pure rotation (+20 deg clockwise), zero translation!
                f.ops.push(Op::Pose { bone: 0, angle: 20.0, by: (0, 0), smear: None, behind: false });
            }
            frames.push(f);
        }
        let plume = Sel { group: Some("plume".into()), ..Sel::default() };
        let mut clip = Clip {
            frames,
            follows: vec![Follow { sel: plume.clone(), to: "chest".into(), lag: 1, drag: 0.0, fill: Fill::None, behind: true, spring: Some(Spring { f: 3.0, z: 0.4, r: 0.0 }), slack: 10.0, anchor: Some((20.0, 6.0)) }],
            ..Clip::default()
        };
        finish(&mut clip, &rig);
        let dxs: Vec<i32> = clip
            .frames
            .iter()
            .map(|f| f.ops.iter().find_map(|o| match o { Op::Move { dx, .. } => Some(*dx), _ => None }).unwrap_or(0))
            .collect();
        // Rotating 24 px above pivot by +20 deg moves anchor ~+8.2 px right; spring must follow right!
        assert!(dxs.iter().copied().max().unwrap() >= 6, "{:?}", dxs);
        assert!(dxs[1] < *dxs.last().unwrap(), "must lag on first frame: {:?}", dxs);

        // Also test following a `turn` op on a group.
        let mut tframes = Vec::new();
        for i in 0..10 {
            let mut f = ClipFrame { ms: 60.0, ..ClipFrame::default() };
            if i >= 1 {
                f.ops.push(Op::Turn { sel: Sel { group: Some("torso".into()), ..Sel::default() }, about: (20.0, 30.0), angle: 20.0, fill: Fill::None, smear: None, behind: false, method: Method::CleanEdge });
            }
            tframes.push(f);
        }
        let mut tclip = Clip {
            frames: tframes,
            follows: vec![Follow { sel: plume, to: "torso".into(), lag: 1, drag: 0.0, fill: Fill::None, behind: true, spring: Some(Spring { f: 3.0, z: 0.4, r: 0.0 }), slack: 10.0, anchor: Some((20.0, 6.0)) }],
            ..Clip::default()
        };
        finish(&mut tclip, &[]);
        let tdxs: Vec<i32> = tclip
            .frames
            .iter()
            .map(|f| f.ops.iter().find_map(|o| match o { Op::Move { dx, .. } => Some(*dx), _ => None }).unwrap_or(0))
            .collect();
        assert_eq!(dxs, tdxs);
    }
}
