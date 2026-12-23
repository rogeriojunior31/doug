// Authoring mistakes that render without an error: a char with no region (drawn magenta), a
// selection naming a group that does not exist (it selects nothing), a selection's char that no
// region has. Each is easy to make by hand and hard to see; an agent writing a file needs them
// said out loud, with where they are.

use super::anim::Sel;
use super::grid::EMPTY;
use super::Sprite;

/// One problem: a short kind, a sentence, and the first cells it was seen on (drawing coordinates).
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    /// `undefined-char`, `unknown-group` or `unknown-char`.
    pub kind: &'static str,
    pub message: String,
    pub cells: Vec<(i32, i32)>,
}

/// Every problem in the file: undefined chars in each drawing, then unknown groups and chars in
/// groups, bones, clips and followers.
pub fn problems(s: &Sprite) -> Vec<Problem> {
    let mut out = Vec::new();
    let mut drawings: Vec<Option<&str>> = vec![None];
    let mut views: Vec<&String> = s.views.keys().collect();
    views.sort();
    drawings.extend(views.into_iter().map(|v| Some(v.as_str())));
    for v in drawings {
        let g = match s.grid(v) {
            Ok(g) => g,
            Err(_) => continue,
        };
        // Per char, in first-seen order: its count and first cells.
        let mut seen: Vec<(char, usize, Vec<(i32, i32)>)> = Vec::new();
        for y in 0..g.h {
            for x in 0..g.w {
                let ch = g.cells[y * g.w + x];
                if ch == EMPTY || s.regions.contains_key(&ch) {
                    continue;
                }
                match seen.iter_mut().find(|e| e.0 == ch) {
                    Some(e) => {
                        e.1 += 1;
                        if e.2.len() < 8 {
                            e.2.push((x as i32, y as i32));
                        }
                    }
                    None => seen.push((ch, 1, vec![(x as i32, y as i32)])),
                }
            }
        }
        for (ch, n, cells) in seen {
            out.push(Problem {
                kind: "undefined-char",
                message: format!(
                    "{}: char '{}' has no region line ({} cells, drawn magenta); add `region {} RAMP` or use a defined char",
                    v.map_or("drawing".to_string(), |v| format!("view {}", v)),
                    ch,
                    n,
                    if ch == '#' { "\"#\"".to_string() } else { ch.to_string() }
                ),
                cells,
            });
        }
    }
    let mut groups: Vec<&String> = s.groups.keys().collect();
    groups.sort();
    for g in groups {
        sel_problems(s, &s.groups[g], &format!("group {}", g), &mut out);
    }
    for b in &s.bones {
        sel_problems(s, &b.sel, &format!("bone {}", b.name), &mut out);
    }
    for c in &s.clips {
        for f in &c.follows {
            // A follower may name a bone (it swings on a spring about its pivot).
            if f.sel.group.as_ref().is_some_and(|g| s.bones.iter().any(|b| &b.name == g)) {
                continue;
            }
            sel_problems(s, &f.sel, &format!("clip {}: follow", c.name), &mut out);
        }
        for f in &c.frames {
            for op in &f.ops {
                use super::anim::Op;
                let sel = match op {
                    Op::Move { sel, .. } | Op::Cut { sel, .. } | Op::Set { sel, .. } | Op::Turn { sel, .. } => sel,
                    _ => continue,
                };
                sel_problems(s, sel, &format!("clip {}", c.name), &mut out);
            }
        }
    }
    // One report per distinct message: a clip repeats a frame's lines in every frame.
    let mut uniq: Vec<Problem> = Vec::new();
    for p in out {
        if !uniq.iter().any(|q| q.message == p.message) {
            uniq.push(p);
        }
    }
    uniq
}

fn sel_problems(s: &Sprite, sel: &Sel, at: &str, out: &mut Vec<Problem>) {
    if let Some(g) = &sel.group {
        if !s.groups.contains_key(g) {
            let mut known: Vec<&String> = s.groups.keys().collect();
            known.sort();
            let near = known.iter().find(|k| close(k, g));
            out.push(Problem {
                kind: "unknown-group",
                message: format!(
                    "{}: no group '{}', so it selects nothing{}",
                    at,
                    g,
                    match near {
                        Some(k) => format!(" (did you mean '{}'?)", k),
                        None if known.is_empty() => String::new(),
                        None => format!(" (groups: {})", known.iter().map(|k| k.as_str()).collect::<Vec<_>>().join(", ")),
                    }
                ),
                cells: Vec::new(),
            });
        }
    }
    for chars in [&sel.chars, &sel.not].into_iter().flatten() {
        for ch in chars.chars() {
            if ch != EMPTY && !s.regions.contains_key(&ch) {
                out.push(Problem {
                    kind: "unknown-char",
                    message: format!("{}: char '{}' is in no region, so it selects nothing", at, ch),
                    cells: Vec::new(),
                });
            }
        }
    }
}

/// Two names one edit apart (a typo), or one the start of the other.
fn close(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    // Edit distance, bounded at 1.
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + usize::from(a[i - 1] != b[j - 1]));
        }
        prev = cur;
    }
    prev[b.len()] <= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sprite(text: &str) -> Sprite {
        let load = |n: &str| -> Result<String, String> { Err(format!("no file {}", n)) };
        super::super::format::parse(text, &load).unwrap_or_else(|e| panic!("{}", e))
    }

    const BASE: &str = "sprite t 4x3\nramp skin #331100 #663300 #996600\nregion a skin\nrows\n....\n.aa.\n.az.\nend\n";

    #[test]
    fn an_undefined_char_is_reported_with_its_cells() {
        let p = problems(&sprite(BASE));
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].kind, "undefined-char");
        assert_eq!(p[0].cells, vec![(2, 2)]);
    }

    #[test]
    fn a_misspelt_group_is_reported_with_a_suggestion() {
        let text = format!("{}group chest chars=a\nclip idle\nframe 200\n  move chst by=0,-1\nframe 200\nend\n", BASE.replace(".az.", ".aa."));
        let p = problems(&sprite(&text));
        assert_eq!(p.len(), 1, "{:?}", p);
        assert_eq!(p[0].kind, "unknown-group");
        assert!(p[0].message.contains("did you mean 'chest'"), "{}", p[0].message);
    }

    #[test]
    fn a_clean_file_has_no_problems() {
        assert!(problems(&sprite(&BASE.replace(".az.", ".aa."))).is_empty());
    }

    #[test]
    fn a_follower_may_name_a_bone() {
        let text = format!("{}bone tail chars=a pivot=1,1\nclip idle loop\nfollow tail to=body f=2 z=0.5\nframe 200\nframe 200\nend\n", BASE.replace(".az.", ".aa."));
        let s = sprite(&text);
        assert!(s.clips[0].follows.iter().any(|f| f.sel.group.as_deref() == Some("tail")), "{:?}", s.clips[0].follows);
        assert!(problems(&s).is_empty(), "{:?}", problems(&s));
    }

    #[test]
    fn close_names() {
        assert!(close("chest", "chst"));
        assert!(close("arm", "arms"));
        assert!(!close("head", "legs"));
    }
}
