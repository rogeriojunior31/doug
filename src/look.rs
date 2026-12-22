// `doug look`: a few pictures of a clip, large, with rulers in the drawing's own pixels and what
// moved since the picture before, so that an agent finds what a small picture hides.

use crate::board::{close, Close};
use crate::review::{self, Todo};
use crate::sprite::{anim, lint, mix, Frame, Rgb, Sprite};

/// The longest side of the picture.
const SIDE: usize = 1560;
/// The most pictures at once: more would be small again.
pub const MOST: usize = 4;

const GONE: Rgb = [0xff, 0x5a, 0x4e];
const NEW: Rgb = [0x4e, 0xe0, 0x8a];
const TONE: Rgb = [0xf2, 0xc1, 0x4e];

/// What is asked: a drawing, or some frames of a clip, and a part of the drawing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    pub clip: Option<String>,
    pub view: Option<String>,
    /// The first and the last frame; the clip's first few when None.
    pub frames: Option<(usize, usize)>,
    /// Left, top, right, bottom, in the drawing's pixels.
    pub area: Option<[i32; 4]>,
}

/// `4` or `4-7`.
pub fn frames(s: &str) -> Result<(usize, usize), String> {
    let (a, b) = s.split_once('-').unwrap_or((s, s));
    a.trim().parse().ok().zip(b.trim().parse().ok()).filter(|(a, b)| a <= b).ok_or_else(|| format!("frames are as 4 or 4-7, not '{}'", s))
}

/// `X0,Y0,X1,Y1`.
pub fn area(s: &str) -> Result<[i32; 4], String> {
    let n: Vec<i32> = s.split(',').filter_map(|n| n.trim().parse().ok()).filter(|n| (-10_000..10_000).contains(n)).collect();
    match n[..] {
        [a, b, c, d] if s.split(',').count() == 4 && a <= c && b <= d => Ok([a, b, c, d]),
        _ => Err(format!("an area is left,top,right,bottom, as 12,20,30,44, not '{}'", s)),
    }
}

/// The picture now, faint, with what moved: gone, new, or another tone.
fn moved(was: &Frame, now: &Frame, ground: Rgb) -> (Frame, usize) {
    let mut n = 0;
    let px = was.px.iter().zip(&now.px).map(|(a, b)| {
        n += (a != b) as usize;
        match (a, b) {
            (a, b) if a == b => b.map(|c| mix(c, ground, 0.72)),
            (Some(_), None) => Some(GONE),
            (None, Some(_)) => Some(NEW),
            _ => Some(TONE),
        }
    }).collect();
    (Frame { px, ..*now }, n)
}

/// The box of some cells, as `x0,y0 to x1,y1` of the drawing.
fn at(cells: &[(i32, i32)], corner: (i32, i32)) -> String {
    let (x, y) = (cells.iter().map(|c| c.0 - corner.0), cells.iter().map(|c| c.1 - corner.1));
    match (x.clone().min(), y.clone().min(), x.max(), y.max()) {
        (Some(a), Some(b), Some(c), Some(d)) => format!(" at {},{} to {},{}", a, b, c, d),
        _ => String::new(),
    }
}

/// The picture to look at, and what is on it.
pub fn look(s: &Sprite, ask: &Ask) -> Result<(Frame, String), String> {
    let cx = lint::Ctx::of(s);
    let names: Vec<String> = ask.clip.iter().cloned().collect();
    let ways = || s.clips.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ");
    let clip = match &ask.clip {
        Some(n) => Some(s.clips.iter().find(|c| &c.name == n).ok_or_else(|| format!("no clip '{}' (this file has: {})", n, ways()))?),
        None => None,
    };
    let seen = review::look(s, &cx, &names)?;
    let todo = review::todos(s, &cx, &seen, &names)?;
    // A motion fault says in words where it is.
    let said = |t: &Todo, i: usize| {
        let k = seen[i].clip.as_ref().and_then(|c| c.1)?;
        t.notes.iter().find_map(|n| n.split_once(&format!(" frame {}: ", k)).map(|n| format!(": {}", n.1)))
    };
    let found = |i: usize, corner: (i32, i32)| -> String {
        let one = |t: &Todo| t.spots.iter().filter(|p| p.0 == i).map(|p| format!("\n   {} {}: {}{}{}", t.grade.word(), t.rule, t.what(), at(&p.1, corner), said(t, i).unwrap_or_default())).next();
        todo.iter().filter_map(one).collect()
    };
    let mut out = String::new();
    // Each picture, its corner on the drawing, its label.
    let mut pics: Vec<(Frame, (i32, i32), String)> = Vec::new();
    if let Some(c) = clip {
        let all = anim::render_clip(s, &c.name)?;
        let (from, to) = ask.frames.unwrap_or((0, all.len().min(MOST) - 1));
        // Steps of 4 may ask past the end.
        let to = to.min(all.len() - 1);
        if from > to {
            return Err(format!("{} has frames 0-{}", c.name, all.len() - 1));
        }
        if to - from >= MOST {
            return Err(format!("{} frames at once at most: more would be small; go through the clip in steps", MOST));
        }
        out.push_str(&format!("{} {}, frames {}-{} of 0-{}\n", s.name, c.name, from, to, all.len() - 1));
        let first = seen.iter().position(|l| l.clip.as_ref().is_some_and(|k| k.0 == c.name && k.1 == Some(0))).unwrap_or(0);
        for k in from..=to {
            let shift = c.frames.get(k).map_or((0, 0), |f| f.shift);
            let corner = (c.origin.0 + shift.0, c.origin.1 + shift.1);
            out.push_str(&format!("frame {}, {:.0} ms", k, all[k].0));
            pics.push((all[k].1.clone(), corner, format!("F{}", k)));
            let before = if k > 0 { Some(k - 1) } else if c.looped && all.len() > 1 { Some(all.len() - 1) } else { None };
            if let Some(b) = before {
                let (f, n) = moved(&all[b].1, &all[k].1, crate::board::GROUND);
                out.push_str(&format!(", {} pixels changed since frame {}", n, b));
                pics.push((f, corner, format!("F{} SINCE F{}", k, b)));
            }
            out.push_str(&found(first + k, corner));
            out.push('\n');
        }
        out.push_str("beside each frame, what moved: green is new, red is gone, yellow changed tone\n");
        if to + 1 < all.len() {
            out.push_str(&format!("next: frames {}-{}\n", to + 1, (to + MOST).min(all.len() - 1)));
        }
    } else {
        let v = ask.view.as_deref().filter(|v| *v != "main");
        let name = v.unwrap_or("main");
        let i = seen.iter().position(|l| l.label == format!("drawing {}", name)).ok_or_else(|| format!("no view '{}'", name))?;
        out.push_str(&format!("{} drawing {}, {}x{}{}\n", s.name, name, s.w, s.h, found(i, (0, 0))));
        if !s.clips.is_empty() {
            out.push_str(&format!("clips to look at: {}\n", ways()));
        }
        pics.push((s.render(v, false)?, (0, 0), name.to_string()));
    }
    out.push_str("the rulers count the drawing's pixels, as every report and note does\n");
    let marks = |corner: (i32, i32)| ask.area.map(|a| (a[0] + corner.0, a[1] + corner.1, a[2] + corner.0, a[3] + corner.1));
    let all: Vec<Close> = pics.iter().map(|(f, c, l)| Close { label: l.clone(), frame: f, corner: *c, part: marks(*c) }).collect();
    Ok((close(&all, SIDE, 24), out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::MARK;

    const DOT: &str = "sprite dot 4x4\nramp r #101010 #404040 #808080 #c0c0c0\nregion a r\nrows\n4.\n. 2a .\n. 2a .\n4.\nend\nclip go canvas=8x6 at=2,1 loop\nframe 100\nframe 100\n  shift 1,0\nframe 100\nframe 100\nframe 100\nend\n";

    fn dot() -> Sprite {
        crate::sprite::format::parse(DOT, &|_: &str| Err("none".to_string())).expect("parses")
    }

    #[test]
    fn reads_what_is_asked() {
        assert_eq!((frames("4"), frames("4-7")), (Ok((4, 4)), Ok((4, 7))));
        assert!(frames("7-4").is_err() && frames("a").is_err() && frames("").is_err());
        assert_eq!(area("1, 2,3,4"), Ok([1, 2, 3, 4]));
        assert!(area("1,2,3").is_err() && area("5,2,3,4").is_err() && area("1,2,x,3,4").is_err());
    }

    #[test]
    fn goes_through_a_clip_in_steps() {
        let s = dot();
        let ask = |f| Ask { clip: Some("go".into()), frames: f, ..Ask::default() };
        let (pic, t) = look(&s, &ask(None)).unwrap();
        assert!(t.contains("frames 0-3 of 0-4") && t.contains("next: frames 4-4"), "{}", t);
        // The square moves one to the right: a column of it is gone, one is new.
        assert!(pic.px.contains(&Some(GONE)) && pic.px.contains(&Some(NEW)));
        assert!(pic.w <= SIDE && pic.h <= SIDE);
        assert!(!look(&s, &ask(Some((4, 4)))).unwrap().1.contains("next:"));
        assert!(look(&s, &ask(Some((4, 7)))).unwrap().1.contains("frames 4-4 of 0-4"));
        assert!(look(&s, &ask(Some((5, 7)))).is_err() && look(&s, &ask(Some((0, 4)))).is_err());
        assert!(look(&s, &Ask { clip: Some("no".into()), ..Ask::default() }).unwrap_err().contains("go"));
    }

    #[test]
    fn a_part_is_larger_and_outlined() {
        let s = dot();
        let whole = look(&s, &Ask::default()).unwrap();
        let part = look(&s, &Ask { area: Some([1, 1, 2, 2]), ..Ask::default() }).unwrap();
        assert!(part.0.px.contains(&Some(MARK)) && !whole.0.px.contains(&Some(MARK)));
        assert!(whole.1.contains("clips to look at: go"));
    }
}
