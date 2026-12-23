// The checks of a sprite gathered in one place: what `doug lint` and `doug check` look at, and for
// `doug make` one list of what to fix, worst first, with where, in what material and how.

use crate::model::vec::{len, sub, V3};
use crate::sprite::lint::{self, Grade};
use crate::sprite::{anim, motion, sheet, Frame, Rgb, Sprite};

/// One picture (a drawing or a clip's frame) or one whole clip, and what lint found in it.
pub struct Seen {
    pub label: String,
    /// The clip and, for a picture, its frame; None for a drawing.
    pub clip: Option<(String, Option<usize>)>,
    /// The picture; None for a whole clip.
    pub frame: Option<Frame>,
    pub findings: Vec<lint::Finding>,
}

/// Whether `lint allow RULE WHAT because ...` is in the file.
fn allowed<'a>(s: &'a Sprite, rule: &str, what: &str) -> Option<&'a str> {
    s.lint_allow.iter().find(|a| a.0 == rule && a.1 == what).map(|a| a.2.as_str())
}

/// Whether the clip's motion is excused: a leap on purpose, or an effect (no body at all).
fn moves_freely(s: &Sprite, clip: &str) -> bool {
    allowed(s, "motion", clip).is_some() || allowed(s, "effect", clip).is_some()
}

/// What still counts on a tile: it fills its canvas, so it has no outline, figure or edge to judge.
fn of_a_tile(f: &lint::Finding) -> bool {
    !matches!(f.rule, "gaps" | "silhouette" | "edge" | "tones" | "head")
}

/// Lints every drawing and view, then every frame of the clips named, and each clip.
pub fn look(s: &Sprite, cx: &lint::Ctx, clips: &[String]) -> Result<Vec<Seen>, String> {
    let mut out: Vec<Seen> = Vec::new();
    let mut views: Vec<Option<&str>> = vec![None];
    // A stance frame's drawing (`CLIP#I`) is linted with its clip.
    let mut named: Vec<&str> = s.views.keys().map(|v| v.as_str()).filter(|v| !v.contains('#')).collect();
    named.sort();
    views.extend(named.into_iter().map(Some));
    for v in views {
        let f = s.render(v, false)?;
        let mut findings = lint::frame(&f, cx);
        if v.is_none() {
            findings.extend(lint::head(s));
        }
        if allowed(s, "tile", v.unwrap_or("main")).is_some() {
            findings.retain(of_a_tile);
        }
        out.push(Seen { label: format!("drawing {}", v.unwrap_or("main")), clip: None, frame: Some(f), findings });
    }
    // The odd frame (flicker, sparks; the main drawing again when it has none).
    let f = s.render(None, true)?;
    let mut findings = lint::frame(&f, cx);
    if allowed(s, "tile", "main").is_some() {
        findings.retain(of_a_tile);
    }
    out.push(Seen { label: "drawing main (odd)".to_string(), clip: None, findings, frame: Some(f) });
    for n in clips {
        let c = s.clips.iter().find(|c| &c.name == n).ok_or_else(|| format!("no clip '{}'", n))?;
        let frames = anim::render_clip_untrailed(s, n)?;
        let mut whole = lint::clip(&frames, c.looped, n.starts_with("idle"), cx);
        // A clip that leaps on purpose is excused here as in `check --motion`.
        let effect = allowed(s, "effect", n).is_some();
        if effect {
            whole.clear();
        }
        if moves_freely(s, n) {
            whole.retain(|f| f.rule != "pop");
        }
        for (k, (_, f)) in frames.into_iter().enumerate() {
            let mut findings = lint::frame(&f, cx);
            // Fire and smoke have no outline to judge, and few tones as they fade.
            if effect {
                findings.retain(|f| matches!(f.rule, "stipple" | "colours"));
            }
            out.push(Seen { label: format!("clip {} frame {}", n, k), clip: Some((n.clone(), Some(k))), findings, frame: Some(f) });
        }
        out.push(Seen { label: format!("clip {}", n), clip: Some((n.clone(), None)), frame: None, findings: whole });
    }
    Ok(out)
}

/// Held items (`visible=` bones) and angle sheets over the clips named: each line, and whether it
/// is a fault or a note. `who` is what the sheets' lines call the sprite.
pub fn held(s: &Sprite, who: &str, names: &[String]) -> Result<Vec<(bool, String)>, String> {
    let mut out = Vec::new();
    for n in names {
        let mut here = Vec::new();
        for (f, bone, share) in anim::hidden(s, n)? {
            let want = s.bones.iter().find(|b| b.name == bone).and_then(|b| b.visible).unwrap_or(0.0);
            here.push(format!("{} frame {}: {} shows {:.0}% of its cells (needs {:.0}%)", n, f, bone, share * 100.0, want * 100.0));
        }
        // Held items drawn from a sheet show their entry cell for cell, but where covered.
        for (f, bone, cells) in anim::rigid(s, n)? {
            here.push(format!("{} frame {}: {} differs from its sheet entry in {} cells (cut or changed, not covered)", n, f, bone, cells));
        }
        // A clip that turns or hides its props on purpose (`lint allow props CLIP because ...`).
        let why = allowed(s, "props", n).filter(|_| !here.is_empty());
        let count = here.len();
        out.extend(here.into_iter().map(|l| (why.is_none(), l)));
        if let Some(why) = why {
            out.push((false, format!("{}: {} frames allowed: {}", n, count, why)));
        }
    }
    // Fidelity of every angle sheet: each angle against the item at rest.
    let mut sheets: Vec<(&usize, &sheet::Sheet)> = s.sheets.iter().collect();
    sheets.sort_by_key(|p| *p.0);
    for (k, sh) in sheets {
        let name = &s.bones[*k].name;
        // A held item (visible=) must be faithful at every angle; a limb's pose sheet is reported
        // (a 2- or 3-pixel limb at a diagonal reads a pixel wider or narrower).
        let held = s.bones[*k].visible.is_some();
        let mut faithful = 0;
        for e in 0..sh.n {
            let a = e as f64 * 360.0 / sh.n as f64;
            let p = sheet::measure(sh, &sh.entries[e], a).problems(sh.straight.is_some());
            if p.is_empty() {
                faithful += 1;
            } else {
                out.push((held, format!("{} at {} degrees ({}{}): {}", name, a, if sh.approved[e] { "approved" } else { "generated" }, if held { "" } else { ", a limb: reported" }, p.join(", "))));
            }
        }
        let kind = match &sh.straight {
            Some(st) => {
                let blade = st.segments.iter().filter(|g| g.long()).max_by_key(|g| g.len());
                format!("straight, redrawn: blade {} long, {} wide", blade.map_or(0, |b| b.len()), blade.map_or(0, |b| b.width()))
            }
            None => "turned with cleanEdge".to_string(),
        };
        let approved = sh.approved.iter().filter(|&&a| a).count();
        out.push((false, format!("{}: angle sheet of {} ({}; {} approved): {} of {} angles faithful (length within 1 or 5%, constant width, whole guard, same colours, no loose pixel)", who, name, kind, approved, faithful, sh.n)));
    }
    Ok(out)
}

/// How to fix each thing the checks find: for a drawing made of rows, and for a model.
/// `doug spec fix` prints this table.
pub const FIXES: &[(&str, &str, &str, &str)] = &[
    ("magenta", "cells of a char with no `region` line", "add `region C RAMP` for the char, or correct the row", "a dots, pic or view char has no colour: add its `region`"),
    ("nothing", "a line names a group or a char that does not exist, so it selects nothing (a part that never moves)", "use a group the file defines (the note names the nearest) or a char with a `region`", "use a group or joint the file defines (the note names the nearest)"),
    ("edge", "the body is cut off at the canvas's edge", "leave an empty pixel round the drawing; in a clip give `canvas=WxH at=X,Y`, or `room=N` for a part that moves out", "make the `sprite` size bigger or move `foot=`; the biggest pose must fit too"),
    ("orphans", "pixels no neighbour shares a colour with", "join each to a cluster of 2 or more, or remove it", "fewer `folds=`, or bigger solids: a detail under 1.5 px breaks into lone pixels"),
    ("specks", "a lone dot in a flat field", "recolour the dot to its field, or make it a `glint` or `glow` if it is meant", "drop the tiny solid or grow it to 1.5 px"),
    ("stipple", "a checker of two colours", "use a flat tone between the two; keep dust (`puff`) off the body", "keep dust (`puff`) off the body and on the ground beside it"),
    ("speckle", "1-pixel tone islands inside a material", "merge tones into clusters of 2 or more; `pass despeckle`", "a bigger or rounder solid there, or two thin ones made one; 4 ramp steps, `spread=` near 0.35, fewer `folds=`"),
    ("jaggies", "a silhouette whose steps grow and shrink unevenly", "redraw the edge so step runs change steadily (1,1,2,2,3)", "nudge the solid or its angle by half a pixel or a few degrees; round a `box`"),
    ("doubles", "corners the outline does not need", "remove the corner pixel of the L", "nudge the solid by half a pixel; `pass outline mode=selective`"),
    ("banding", "tone bands that run beside the outline", "shade by the light, not by the distance to the edge: break or widen the band", "fewer steps, or turn the part so its light is not even along it; a blade may keep it"),
    ("pillow", "a mass dark on every side", "light the side toward the light, darken the other", "raise the ramp's base colour, or turn the body so a lit side shows"),
    ("gaps", "the outline is open on the shadow side", "close it there with ink; only the lit side may open", "`soften=0.0` on `pass outline`, or a darker first step in the ramp"),
    ("flat", "a part all in one tone", "give it a light and a dark side: two tones or more", "more `spread=` in its ramp, or a rounder shape"),
    ("tones", "too few tones to show form", "4 or more steps a material", "4 or more steps a material"),
    ("colours", "too many colours", "share dark steps between ramps, drop a ramp or a step", "fewer `steps=` (4 or 5 a material), share ramps between solids"),
    ("hidden", "a solid that no view and no frame shows, or barely", "", "move it out of what covers it, or remove it; under clothes it may be meant"),
    ("narrow", "a small detail (an eye) turned to a sliver 1 pixel wide", "", "move it toward the middle of the face, make it wider, or turn the view less (`yaw=`)"),
    ("head", "the head is too small to hold a face", "draw it 7 px wide or more", "make the head's solids 7 px wide or more"),
    ("silhouette", "the figure is a blob in black", "open space between limbs, weapon and body", "move hands and weapon out of the body (`reach`, `aim`), feet apart"),
    ("ground", "the edge melts into the background", "a lighter edge material, or `pass rim`", "a lighter edge material, or `pass rim`"),
    ("ramp", "a ramp that breaks the palette rules", "`gen=#base steps=5`; if it is meant (a small glow), `lint allow hue RAMP because ...` covers the hue rule", "`gen=#base steps=5`; if it is meant (a small glow), `lint allow hue RAMP because ...` covers the hue rule"),
    ("boil", "shading that flickers while the part is still", "move whole groups by whole pixels, parents before children", "fewer in-betweens (`tween=1` or 2) and a slightly bigger move"),
    ("pop", "the trunk jumps between two frames", "add an in-between (`tween=N`) or a smaller move; if it is a leap on purpose, `lint allow motion CLIP because ...`", "add an in-between (`tween=N`) or a nearer stance; if it is a lunge on purpose, `lint allow motion CLIP because ...`"),
    ("eye", "the head jumps", "smaller head moves, or an in-between; `lint allow motion` for a roll", "turn the head against the chest so it stays level, or add an in-between"),
    ("prop", "something appears from nowhere", "start it beside the body the frame before, or as `fx`", "start it beside the body the frame before, or as `fx`"),
    ("torn", "the body comes apart: its upper half slides over the lower", "make the lower part (a robe's skirt) a bone with `planted` under the one that moves, or move both; if a part flies off on purpose, `lint allow motion CLIP because ...`", "move both, or make the lower part `planted`"),
    ("still", "the idle holds one picture too long", "hold a picture 300 ms at most, the loop's last and first together: add a small move (cloth, eyes)", "hold a picture 300 ms at most; equal pictures in a row count as one, the loop's last and first too"),
    ("cadence", "frame times alternate and judder", "give the in-betweens one time", "give the in-betweens one time"),
    ("wrap", "the loop does not close", "end on a pose one step from the first", "end on the first stance with `tween=`"),
    ("held", "a held item is hidden or changes shape", "move the hand with `reach` so it shows; `angles=16` on its bone; `lint allow props CLIP because ...` if meant", "move the hand with `reach` so it shows"),
];

/// A thing to fix: one rule over all the places it was found.
pub struct Todo {
    pub rule: &'static str,
    pub grade: Grade,
    pub places: Vec<String>,
    /// The materials the found pixels are in, most first.
    pub parts: Vec<String>,
    /// In a model: the solids they are on, most first, as the file writes them.
    pub solids: Vec<String>,
    /// What was measured, where a sentence says more than the rule's name.
    pub notes: Vec<String>,
    /// The worst picture (an index into what `look` saw) and its cells.
    pub worst: Option<(usize, Vec<(i32, i32)>)>,
    /// Every picture it was found in (indices as `worst`), with its cells.
    pub spots: Vec<(usize, Vec<(i32, i32)>)>,
    value: f64,
}

impl Todo {
    pub fn what(&self) -> &'static str {
        FIXES.iter().find(|f| f.0 == self.rule).map_or("", |f| f.1)
    }
    pub fn fix(&self, model: bool) -> &'static str {
        FIXES.iter().find(|f| f.0 == self.rule).map_or("", |f| if model { f.3 } else { f.2 })
    }
}

/// `0,1,2,5` as `0-2, 5`.
fn spans(v: &[usize]) -> String {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for &i in v {
        match out.last_mut() {
            Some(l) if i <= l.1 + 1 => l.1 = l.1.max(i),
            _ => out.push((i, i)),
        }
    }
    out.iter().map(|(a, b)| if a == b { a.to_string() } else { format!("{}-{}", a, b) }).collect::<Vec<_>>().join(", ")
}

/// Everything to fix in what `look` saw, with the motion and held-item checks: worst first.
pub fn todos(s: &Sprite, cx: &lint::Ctx, seen: &[Seen], clips: &[String]) -> Result<Vec<Todo>, String> {
    struct Found {
        rule: &'static str,
        grade: Grade,
        /// Drawings as named; a clip's frames gathered.
        at: (Option<String>, Vec<usize>),
        cells: Vec<(i32, i32)>,
        seen: Option<usize>,
        value: f64,
        note: Option<String>,
    }
    let mut all: Vec<Found> = Vec::new();
    for (i, l) in seen.iter().enumerate() {
        let at = match &l.clip {
            Some((c, k)) => (Some(c.clone()), k.iter().copied().collect()),
            None => (None, vec![i]),
        };
        // A clip's own rules are shown on its first frame.
        let pic = if l.frame.is_some() { Some(i) } else { seen.iter().position(|o| o.frame.is_some() && o.clip.as_ref().map(|c| &c.0) == l.clip.as_ref().map(|c| &c.0)) };
        for f in l.findings.iter().filter(|f| f.grade() != Grade::Ok && !(l.frame.is_none() && matches!(f.rule, "pop" | "still" | "wrap"))) {
            all.push(Found { rule: f.rule, grade: f.grade(), at: at.clone(), cells: f.cells.clone(), seen: pic, value: f.value, note: None });
        }
        if let Some(f) = &l.frame {
            let cells: Vec<(i32, i32)> = (0..f.px.len()).filter(|&j| f.px[j] == Some([255, 0, 255])).map(|j| ((j % f.w) as i32, (j / f.w) as i32)).collect();
            if !cells.is_empty() {
                all.push(Found { rule: "magenta", grade: Grade::Fail, at: at.clone(), value: cells.len() as f64, cells, seen: pic, note: None });
            }
        }
        if let (None, Some(f)) = (&l.clip, &l.frame) {
            let cells = cut_off(f, cx, s.model.is_some());
            let tile = allowed(s, "tile", l.label.trim_start_matches("drawing ").trim_end_matches(" (odd)")).is_some();
            if !cells.is_empty() && !tile {
                all.push(Found { rule: "edge", grade: Grade::Warn, at, value: cells.len() as f64, cells, seen: pic, note: None });
            }
        }
    }
    for n in clips {
        let first = seen.iter().position(|o| o.clip.as_ref().map_or(false, |c| &c.0 == n && c.1 == Some(0)));
        // The body alone: an effect may run off the canvas.
        for (k, (_, f)) in anim::render_clip_bare(s, n)?.iter().enumerate() {
            let cells = cut_off(f, cx, s.model.is_some());
            if !cells.is_empty() {
                all.push(Found { rule: "edge", grade: Grade::Warn, at: (Some(n.clone()), vec![k]), value: cells.len() as f64, cells, seen: first.map(|i| i + k), note: None });
            }
        }
        if !moves_freely(s, n) {
            for fault in motion::check(s, n)?.faults {
                let (name, text) = fault.split_once(": ").unwrap_or((&fault, ""));
                let rule = FIXES.iter().find(|f| f.0 == name).map_or("pop", |f| f.0);
                let at: Vec<usize> = text.strip_prefix("frame ").map_or(Vec::new(), |t| t.split(':').next().unwrap_or("").split(' ').filter_map(|w| w.parse().ok()).take(2).collect());
                all.push(Found { rule, grade: Grade::Fail, seen: at.last().and_then(|k| first.map(|i| i + k)).or(first), at: (Some(n.clone()), at), cells: Vec::new(), value: 0.0, note: Some(format!("{} {}", n, text)) });
            }
        }
    }
    for (rule, i, cells, note) in solids_lost(s, seen) {
        let at = match seen[i].clip.as_ref() {
            Some((c, k)) => (Some(c.clone()), k.iter().copied().collect()),
            None => (None, vec![i]),
        };
        // A hidden solid is nowhere: only its name says something.
        let at = if rule == "hidden" { (None, Vec::new()) } else { at };
        let pic = (rule != "hidden").then_some(i);
        all.push(Found { rule, grade: Grade::Warn, at, value: cells.len() as f64, cells, seen: pic, note });
    }
    // Selections that select nothing: a misspelt group in a clip or a follower (sprite::validate).
    for p in crate::sprite::validate::problems(s).into_iter().filter(|p| p.kind != "undefined-char") {
        all.push(Found { rule: "nothing", grade: Grade::Warn, at: (None, Vec::new()), cells: Vec::new(), seen: None, value: 0.0, note: Some(p.message) });
    }
    for (_, line) in held(s, &s.name, clips)?.into_iter().filter(|l| l.0) {
        all.push(Found { rule: "held", grade: Grade::Fail, at: (None, Vec::new()), cells: Vec::new(), seen: None, value: 0.0, note: Some(line) });
    }
    let mut out: Vec<Todo> = Vec::new();
    for (rule, ..) in FIXES {
        let mut here: Vec<Found> = Vec::new();
        let mut rest = Vec::new();
        for f in all.drain(..) {
            if f.rule == *rule { here.push(f) } else { rest.push(f) }
        }
        all = rest;
        if here.is_empty() {
            continue;
        }
        let low = lint::RULES.iter().any(|r| r.name == *rule && r.low);
        let mut places: Vec<String> = here.iter().filter(|f| f.at.0.is_none()).flat_map(|f| f.at.1.iter().map(|&i| seen[i].label.clone())).collect();
        let mut once = std::collections::HashSet::new();
        places.retain(|p| once.insert(p.clone()));
        for n in clips {
            let mut k: Vec<usize> = here.iter().filter(|f| f.at.0.as_ref() == Some(n)).flat_map(|f| f.at.1.iter().copied()).collect();
            k.sort();
            k.dedup();
            if !k.is_empty() {
                places.push(format!("clip {} frame{} {}", n, if k.len() > 1 { "s" } else { "" }, spans(&k)));
            } else if here.iter().any(|f| f.at.0.as_ref() == Some(n)) {
                places.push(format!("clip {}", n));
            }
        }
        // The same drawing on its odd frame says nothing new.
        if places.iter().any(|p| p == "drawing main") {
            places.retain(|p| p != "drawing main (odd)");
        }
        let mut count: Vec<(String, usize)> = Vec::new();
        let mut on: Vec<(String, usize)> = Vec::new();
        for f in &here {
            let Some(pic) = f.seen.and_then(|i| seen[i].frame.as_ref()) else { continue };
            for name in f.seen.map_or(Vec::new(), |i| solids_of(s, &seen[i], &f.cells)) {
                match on.iter_mut().find(|c| c.0 == name) {
                    Some(c) => c.1 += 1,
                    None => on.push((name, 1)),
                }
            }
            for &(x, y) in f.cells.iter().filter(|c| c.0 >= 0 && c.1 >= 0 && (c.0 as usize) < pic.w && (c.1 as usize) < pic.h) {
                if let Some(name) = pic.px[y as usize * pic.w + x as usize].and_then(|c| material(s, cx, c)) {
                    match count.iter_mut().find(|c| c.0 == name) {
                        Some(c) => c.1 += 1,
                        None => count.push((name, 1)),
                    }
                }
            }
        }
        count.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        on.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let better = |a: &Found, b: &Found| (a.grade, if low { -a.value } else { a.value }).partial_cmp(&(b.grade, if low { -b.value } else { b.value })) == Some(std::cmp::Ordering::Greater);
        let mut worst = 0;
        for i in 1..here.len() {
            if better(&here[i], &here[worst]) {
                worst = i;
            }
        }
        out.push(Todo {
            rule,
            grade: here[worst].grade,
            places,
            parts: count.into_iter().take(3).map(|c| c.0).collect(),
            solids: on.into_iter().take(3).map(|c| c.0).collect(),
            notes: here.iter().filter_map(|f| f.note.clone()).collect(),
            worst: here[worst].seen.map(|i| (i, here[worst].cells.clone())),
            spots: here.iter().filter_map(|f| f.seen.map(|i| (i, f.cells.clone()))).collect(),
            value: here.len() as f64,
        });
    }
    let ramps: Vec<_> = lint::ramps(s).into_iter().filter(|r| !r.warn.is_empty()).collect();
    if !ramps.is_empty() {
        let notes = ramps.iter().map(|r| format!("{}: {}", r.name, r.warn.join("; "))).collect();
        out.push(Todo { rule: "ramp", grade: Grade::Warn, places: ramps.iter().map(|r| format!("ramp {}", r.name)).collect(), parts: Vec::new(), solids: Vec::new(), notes, worst: None, spots: Vec::new(), value: 0.0 });
    }
    out.sort_by(|a, b| b.grade.cmp(&a.grade).then(b.value.partial_cmp(&a.value).unwrap_or(std::cmp::Ordering::Equal)));
    Ok(out)
}

/// The figure's pixels on the left, top or right side of the frame, where its outline is cut off
/// (a drawing may stand on the bottom, a model leaves a row for its outline there; the outline itself may touch the side).
fn cut_off(f: &Frame, cx: &lint::Ctx, model: bool) -> Vec<(i32, i32)> {
    let body = |c: Rgb| c != cx.ink && cx.tone.get(&c).map_or(true, |t| t.1 > 0);
    (0..f.px.len()).filter(|&j| f.px[j].is_some_and(body)).map(|j| (j % f.w, j / f.w)).filter(|&(x, y)| x == 0 || y == 0 || x + 1 == f.w || (model && y + 1 == f.h)).map(|(x, y)| (x as i32, y as i32)).collect()
}

/// The view of the model a picture shows, and where the drawing's corner is on it; None when the
/// frame's operations moved cells about.
fn drawing<'a>(s: &'a Sprite, l: &Seen) -> Option<(&'a (f64, Vec<crate::model::Who>), i32, i32)> {
    let own = s.owners.as_ref()?;
    match &l.clip {
        None => own.pics.get(match l.label.strip_prefix("drawing ")? {
            "main" | "main (odd)" => "",
            v => v,
        }).map(|p| (p, 0, 0)),
        Some((c, k)) => {
            let c = s.clips.iter().find(|x| &x.name == c)?;
            let f = c.frames.get((*k)?).filter(|f| f.ops.is_empty())?;
            Some((own.pics.get(f.bare_view.as_ref()?)?, c.origin.0 + f.shift.0, c.origin.1 + f.shift.1))
        }
    }
}

/// The solid each cell is on, or beside (the outline lies next to its solid).
fn solids_of(s: &Sprite, l: &Seen, cells: &[(i32, i32)]) -> Vec<String> {
    let (Some(own), Some(((_, pic), dx, dy))) = (s.owners.as_ref(), drawing(s, l)) else { return Vec::new() };
    let at = |x: i32, y: i32| if x < 0 || y < 0 || x >= s.w as i32 || y >= s.h as i32 { None } else { pic[y as usize * s.w + x as usize].map(usize::from) };
    const NEAR: [(i32, i32); 9] = [(0, 0), (0, 1), (1, 0), (-1, 0), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)];
    cells.iter().filter_map(|&(x, y)| NEAR.iter().find_map(|n| at(x - dx + n.0, y - dy + n.1))).map(|k| own.names[k].clone()).collect()
}

/// Pixels of one picture, for a person's note about them.
pub struct Spot {
    pub frame: Frame,
    /// Their box on the drawing (left, top, right, bottom), of those that are on it.
    pub on: Option<(i32, i32, i32, i32)>,
    /// The solids and the materials there, most first.
    pub solids: Vec<String>,
    pub materials: Vec<String>,
}

/// What some pixels of a drawing, or of a clip's frame, are; None when the file has no such picture.
pub fn spot(s: &Sprite, name: &str, still: bool, k: usize, cells: &[(i32, i32)]) -> Option<Spot> {
    let (label, clip, frame, corner) = if still {
        (format!("drawing {}", name), None, s.render((name != "main").then_some(name), false).ok()?, (0, 0))
    } else {
        let c = s.clips.iter().find(|c| c.name == name)?;
        let f = c.frames.get(k)?;
        let frame = anim::render_clip_untrailed(s, name).ok()?.into_iter().nth(k)?.1;
        (String::new(), Some((name.to_string(), Some(k))), frame, (c.origin.0 + f.shift.0, c.origin.1 + f.shift.1))
    };
    let l = Seen { label, clip, frame: None, findings: Vec::new() };
    let on = cells.iter().map(|c| (c.0 - corner.0, c.1 - corner.1)).filter(|c| c.0 >= 0 && c.1 >= 0 && c.0 < s.w as i32 && c.1 < s.h as i32);
    let on = on.fold(None, |b: Option<(i32, i32, i32, i32)>, c| Some(b.map_or((c.0, c.1, c.0, c.1), |b| (b.0.min(c.0), b.1.min(c.1), b.2.max(c.0), b.3.max(c.1)))));
    let cx = lint::Ctx::of(s);
    let inside = cells.iter().filter(|c| c.0 >= 0 && c.1 >= 0 && (c.0 as usize) < frame.w && (c.1 as usize) < frame.h);
    let materials = inside.filter_map(|c| frame.px[c.1 as usize * frame.w + c.0 as usize]).filter_map(|c| material(s, &cx, c)).collect();
    // An area takes some of the outline with it; that says nothing.
    let mut materials = most(materials);
    if materials.len() > 1 {
        materials.retain(|m| m != "ink");
    }
    Some(Spot { on, solids: most(solids_of(s, &l, cells)), materials, frame })
}

/// Each name once, the most frequent first, three at most.
fn most(all: Vec<String>) -> Vec<String> {
    let mut n: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for a in all {
        *n.entry(a).or_default() += 1;
    }
    let mut n: Vec<_> = n.into_iter().collect();
    n.sort_by(|a, b| b.1.cmp(&a.1));
    n.into_iter().take(3).map(|a| a.0).collect()
}

/// The solids that hardly show in any picture, and the small paired ones (eyes) that a view turned
/// 60 degrees or less narrows to 1 pixel: the rule, the picture, the cells and what to say.
fn solids_lost(s: &Sprite, seen: &[Seen]) -> Vec<(&'static str, usize, Vec<(i32, i32)>, Option<String>)> {
    let mut out = Vec::new();
    let (Some(own), Some(m)) = (s.owners.as_ref(), s.model.as_ref()) else { return out };
    let mut most: std::collections::HashMap<&str, (usize, usize)> = std::collections::HashMap::new();
    for (k, name) in own.names.iter().enumerate() {
        let n = own.pics.values().map(|p| p.1.iter().filter(|o| o.map(usize::from) == Some(k)).count()).max().unwrap_or(0);
        let e = most.entry(name).or_default();
        *e = (e.0.max(n), e.1.max(own.alone[k]));
    }
    let mut told: Vec<&str> = Vec::new();
    for name in &own.names {
        let (n, alone) = most[name.as_str()];
        if alone > 0 && n * 10 < alone && !told.contains(&name.as_str()) {
            told.push(name);
            out.push(("hidden", 0, Vec::new(), Some(format!("{}: {} of its {} pixels show at most", name, n, alone))));
        }
    }
    // An eye: the small paired solids of a joint in the middle that lie on one another (its white,
    // its light), one group a side.
    let mut eyes: Vec<(V3, usize, Vec<usize>)> = Vec::new();
    for (k, solid) in m.solids.iter().enumerate() {
        let (c, r) = solid.shape.bound();
        let sided = m.joints[solid.joint].name.ends_with(".L") || m.joints[solid.joint].name.ends_with(".R");
        if sided || r * m.scale > 2.6 || own.names.iter().filter(|n| **n == own.names[k]).count() != 2 {
            continue;
        }
        match eyes.iter_mut().find(|e| e.1 == solid.joint && len(sub(e.0, c)) < 1.6) {
            Some(e) => e.2.push(k),
            None => eyes.push((c, solid.joint, vec![k])),
        }
    }
    let shows = |pic: &[crate::model::Who], eye: &[usize]| -> Vec<(i32, i32)> { pic.iter().enumerate().filter(|o| o.1.map_or(false, |k| eye.contains(&usize::from(k)))).map(|(j, _)| ((j % s.w) as i32, (j / s.w) as i32)).collect() };
    let wide = |c: &[(i32, i32)]| c.iter().map(|c| c.0).max().zip(c.iter().map(|c| c.0).min()).map_or(0, |(b, a)| b - a + 1);
    for (_, _, eye) in &eyes {
        if own.pics.values().all(|p| wide(&shows(&p.1, eye)) < 2) {
            continue;
        }
        for (i, l) in seen.iter().enumerate().filter(|l| !l.1.label.ends_with("(odd)")) {
            let Some(((yaw, pic), dx, dy)) = drawing(s, l) else { continue };
            let turned = (yaw + 180.0).rem_euclid(360.0) - 180.0;
            let cells = shows(pic, eye);
            if turned.abs() <= 60.0 && wide(&cells) == 1 {
                out.push(("narrow", i, cells.iter().map(|c| (c.0 + dx, c.1 + dy)).collect(), None));
            }
        }
    }
    out
}

/// The name of the ramp a colour is in, or `ink`.
fn material(s: &Sprite, cx: &lint::Ctx, c: Rgb) -> Option<String> {
    if c == cx.ink {
        return Some("ink".to_string());
    }
    let mut names: Vec<&String> = s.ramps.iter().filter(|r| r.1.contains(&c)).map(|r| r.0).collect();
    names.sort();
    names.first().map(|n| n.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_is_not_judged_as_a_figure() {
        let of = |allow: &str| {
            let rows = "aaaabbbb\n".repeat(8);
            let s = crate::sprite::format::parse(&format!("sprite t 8x8\nink #101010\n{}region a #405030\nregion b #607040\nrows\n{}end\n", allow, rows), &|p: &str| Err(p.to_string())).unwrap();
            let cx = lint::Ctx::of(&s);
            look(&s, &cx, &[]).unwrap().iter().flat_map(|p| p.findings.iter().map(|f| f.rule)).collect::<Vec<_>>()
        };
        assert!(of("").contains(&"gaps"));
        assert!(!of("lint allow tile main because it covers the ground\n").iter().any(|r| matches!(*r, "gaps" | "silhouette" | "edge" | "tones")));
    }

    fn read(text: &str) -> Sprite {
        crate::sprite::format::parse(text, &|_: &str| Err("none".to_string())).expect("parses")
    }

    fn list(s: &Sprite) -> Vec<Todo> {
        let cx = lint::Ctx::of(s);
        let clips: Vec<String> = s.clips.iter().map(|c| c.name.clone()).collect();
        let seen = look(s, &cx, &clips).expect("looks");
        todos(s, &cx, &seen, &clips).expect("lists")
    }

    #[test]
    fn every_rule_has_its_fix() {
        for r in lint::RULES {
            assert!(FIXES.iter().any(|f| f.0 == r.name && !f.2.is_empty() && !f.3.is_empty()), "{}", r.name);
        }
    }

    #[test]
    fn a_char_with_no_region_and_a_cut_edge_are_found_with_their_place() {
        let t = list(&read("sprite t 6x6\nregion a #808080\nrows\n6a\n1. 4a\n1. 1a 1z 2a\n1. 4a\n1. 4a\n.\nend\n"));
        assert_eq!((t[0].rule, t[0].grade), ("magenta", Grade::Fail));
        assert_eq!(t[0].places, ["drawing main"]);
        assert_eq!(t[0].worst.as_ref().unwrap().1, [(2, 2)]);
        assert!(t.iter().any(|t| t.rule == "edge"));
    }

    #[test]
    fn a_leap_is_listed_unless_the_file_allows_it() {
        let rows = "sprite a 12x15\nregion b #808080\ngroup all chars=b\nrows\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\n12b\nend\n";
        let clip = "clip jump canvas=40x40 at=14,12\nframe 100\nframe 100\n  shift 0,-6\nend\n";
        let pop = |s: &str| list(&read(s)).into_iter().find(|t| t.rule == "pop");
        let t = pop(&format!("{}{}", rows, clip)).expect("a pop");
        assert_eq!(t.places, ["clip jump frames 0-1"]);
        assert!(pop(&format!("{}lint allow motion jump because it leaps\n{}", rows, clip)).is_none());
    }

    #[test]
    fn a_model_s_faults_name_their_solid() {
        let t = |eye: &str| list(&read(&format!(
            "sprite m 30x30\nramp a gen=#6a6470 steps=4\nmodel foot=15,26\njoint head 0,0,0\nsolid head a ball 0,12,0 r=9\n\
             solid head a ball 0,12,0 r=3,2,2\nsolid head #ff0000 ball {} r=1.3 mirror\nshow main\nshow turned yaw=50\nend\n", eye)));
        let find = |t: &[Todo], r: &str| t.iter().find(|t| t.rule == r).map(|t| (t.places.clone(), t.solids.clone(), t.notes.clone()));
        // The ball inside the head; and an eye far out on it, a sliver when it turns.
        let far = t("5.5,12,7.2");
        assert!(find(&far, "hidden").expect("hidden").2[0].starts_with("solid head a ball 0,12,0 r=3,2,2: 0 of"));
        let narrow = find(&far, "narrow").expect("narrow");
        assert_eq!((narrow.0, narrow.1), (vec!["drawing turned".to_string()], vec!["solid head #ff0000 ball 5.5,12,7.2 r=1.3".to_string()]));
        assert!(find(&t("2,12,8.6"), "narrow").is_none());
    }

    #[test]
    fn frames_in_a_row_are_a_span() {
        assert_eq!(spans(&[0, 1, 2, 5, 7, 8]), "0-2, 5, 7-8");
    }
}
