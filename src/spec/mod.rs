// The language on short cards, one a topic (`doug spec TOPIC`), built into the program so an agent
// needs no other file. docs/sprites.md is the full reference.

const CARDS: &[(&str, &str)] = &[
    ("start", include_str!("start.md")),
    ("model", include_str!("model.md")),
    ("stance", include_str!("stance.md")),
    ("clip", include_str!("clip.md")),
    ("frame", include_str!("frame.md")),
    ("item", include_str!("item.md")),
    ("colour", include_str!("colour.md")),
    ("rows", include_str!("rows.md")),
    ("rig", include_str!("rig.md")),
    ("style", include_str!("style.md")),
    ("cast", include_str!("cast.md")),
    ("scene", include_str!("scene.md")),
    ("game", include_str!("game.md")),
];

/// Files of Doug's own a `.char` file includes by `doug:NAME`: shared skeletons, stances and
/// clips a body puts its own solids on.
const LIBRARY: &[(&str, &str)] = &[
    ("quadruped", include_str!("library/quadruped.char")),
    ("biped", include_str!("library/biped.char")),
    ("biped-clips", include_str!("library/biped-clips.char")),
    ("quadruped-clips", include_str!("library/quadruped-clips.char")),
];

/// A library file's text.
pub fn library(name: &str) -> Option<&'static str> {
    LIBRARY.iter().find(|l| l.0 == name).map(|l| l.1)
}

pub fn library_names() -> String {
    LIBRARY.iter().map(|l| format!("doug:{}", l.0)).collect::<Vec<_>>().join(", ")
}

/// Whole characters `doug new NAME` starts from.
pub const STARTERS: &[(&str, &str)] = &[
    ("golem", include_str!("../../skills/doug-sprites/starter/golem.char")),
    ("duelist", include_str!("../../skills/doug-sprites/starter/duelist.char")),
    ("hound", include_str!("../../skills/doug-sprites/starter/hound.char")),
    ("shrine", include_str!("../../skills/doug-sprites/starter/shrine.char")),
    ("burst", include_str!("../../skills/doug-sprites/starter/burst.char")),
    ("alchemist", include_str!("../../examples/artist/alchemist.char")),
    ("beast", include_str!("../../skills/doug-sprites/starter/beast.char")),
];

/// The starters' names, with `sep` between.
pub fn starters(sep: &str) -> String {
    STARTERS.iter().map(|s| s.0).collect::<Vec<_>>().join(sep)
}

/// The card for a topic; `all` is every one.
pub fn card(topic: &str) -> Option<String> {
    match topic {
        "fix" => Some(fixes()),
        "all" => Some(CARDS.iter().map(|c| c.1.to_string()).chain([fixes()]).collect::<Vec<_>>().join("\n")),
        _ => CARDS.iter().find(|c| c.0 == topic).map(|c| c.1.to_string()).or_else(|| library(topic.strip_prefix("doug:").unwrap_or(topic)).map(|t| t.to_string())),
    }
}

pub fn topics() -> String {
    CARDS.iter().map(|c| c.0).chain(["fix", "all"]).chain(LIBRARY.iter().map(|l| l.0)).collect::<Vec<_>>().join(", ")
}

/// What each check finds and how to fix it, from the checks' own table.
fn fixes() -> String {
    let mut out = "# fix: what each fault means\n\n`doug make` lists these; `fix.png` marks the pixels. The same advice serves rows and models\nunless `model:` says otherwise.\n\n".to_string();
    for (rule, what, rows, model) in crate::review::FIXES {
        out.push_str(&format!("- `{}`: {}. {}\n", rule, what, rows));
        if rows != model {
            out.push_str(&format!("  model: {}\n", model));
        }
    }
    out
}

/// The card about a line that starts with this word, for an error's advice.
pub fn about(word: &str) -> Option<&'static str> {
    Some(match word {
        "model" | "joint" | "solid" | "cut" | "show" => "model",
        "stance" | "turn" | "aim" | "reach" | "move" | "size" => "stance",
        "clip" | "frame" | "follow" => "clip",
        "view" | "set" | "pose" | "shift" | "recolor" | "lamp" | "dissolve" | "afterimage" => "frame",
        "under" | "back" | "over" | "fx" | "pic" | "piece" => "item",
        "ramp" | "glow" | "palette" | "ink" | "lint" => "colour",
        "region" | "rows" | "group" | "glint" | "mark" => "rows",
        "bone" | "angle" => "rig",
        "slot" | "variant" | "extends" | "parts" | "place" => "cast",
        "pass" | "style" => "style",
        "require" | "sheet" => "game",
        "part" | "use" | "include" | "build" | "point" | "face" => "model",
        "sprite" => "start",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review;
    use crate::sprite::lint::{Ctx, Grade};

    /// The text of a card's blocks of a kind.
    fn blocks(text: &str, kind: &str) -> Vec<String> {
        text.split(&format!("```{}\n", kind)).skip(1).map(|b| b.split("```").next().unwrap_or("").to_string()).collect()
    }

    /// The file as written, and every variant it names, draw with nothing failing.
    fn passes(name: &str, text: &str) {
        let load = |_: &str| Err("no files".to_string());
        one(name, text, &[], None);
        for v in crate::sprite::template::variants(text, &load).expect("variants") {
            one(&format!("{} {}", name, v.name), text, &v.sets, v.palette.as_deref());
        }
    }

    fn one(name: &str, text: &str, sets: &[(String, String)], palette: Option<&str>) {
        let s = crate::sprite::format::parse_in(text, &|_: &str| Err("no files".to_string()), sets, palette).unwrap_or_else(|e| panic!("{}: {}", name, e));
        let clips: Vec<String> = s.clips.iter().map(|c| c.name.clone()).collect();
        let cx = Ctx::of(&s);
        let seen = review::look(&s, &cx, &clips).expect("renders");
        for t in review::todos(&s, &cx, &seen, &clips).expect("lists") {
            assert!(t.grade != Grade::Fail, "{}: {} in {:?} {:?}", name, t.rule, t.places, t.notes);
        }
    }

    #[test]
    fn every_whole_file_on_a_card_draws_with_nothing_failing() {
        let mut n = 0;
        for (name, text) in CARDS {
            for b in blocks(text, "char") {
                passes(name, &b);
                n += 1;
            }
        }
        assert!(n >= 3);
        for (name, text) in STARTERS {
            passes(name, text);
        }
    }

    #[test]
    fn the_scene_on_its_card_plays_with_the_starters() {
        let s = crate::scene::parse(&blocks(card("scene").expect("a card").as_str(), "scene")[0]).expect("reads");
        let load = |u: &crate::scene::Use| {
            let text = STARTERS.iter().find(|k| format!("{}.char", k.0) == u.file).expect("a starter").1;
            let v = crate::sprite::template::variants(text, &|_: &str| Err("no files".to_string()))?.into_iter().find(|v| Some(&v.name) == u.variant.as_ref());
            crate::sprite::format::parse_in(text, &|_: &str| Err("no files".to_string()), &v.map_or(Vec::new(), |v| v.sets), None)
        };
        assert!(crate::scene::play(&s, &load).expect("plays").len() > 20);
    }

    #[test]
    fn the_guard_takes_the_cards_stances_clip_and_items() {
        let body = &blocks(card("model").unwrap().as_str(), "char")[0];
        let stances = &blocks(card("stance").unwrap().as_str(), "text")[0];
        let clip = &blocks(card("clip").unwrap().as_str(), "text")[0];
        let item = &blocks(card("item").unwrap().as_str(), "text")[0];
        let whole = format!("{}{}end\nlint allow motion slash because a lunge\nlint allow motion hit because one frame\n{}clip hit\n{}end\n", body.trim_end().strip_suffix("end").expect("a model's end"), stances, clip, item);
        passes("guard", &whole);
        if let Ok(p) = std::env::var("DOUG_GUARD") {
            let _ = std::fs::write(p, whole);
        }
    }

    /// Words the program reads that are not for an agent: legacy app lines and internals, each
    /// with why. Add one here only with its reason.
    const NOT_ON_A_CARD: &[(&str, &str)] = &[
        ("f", "a spring's frequency, written f=HZ on the frame card"),
        ("z", "a spring's damping, written z=DAMPING on the frame card"),
        ("r", "a spring's or disc's radius, written r=R"),
        ("use", "pose/reach use=NAME and model `use NAME`, on the frame and model cards"),
        ("sparks", "the `sparks` pass, on the style card"),
        ("glints", "the `glints` pass, on the style card"),
        ("color", "glints/sparks color=, on the style card"),
        ("--help", "doug help"),
        ("--version", "doug --version"),
        ("--check", "doug update --check: installing doug, not drawing (docs/getting-started.md)"),
        ("--out", "the long form of -o"),
        ("--dir", "doug setup's folder"),
        ("--json", "a machine report, for tools"),
        ("--summary", "a short report, for tools"),
        ("--port", "doug live's port"),
        ("--no-open", "doug live without a browser"),
        ("--done", "doug notes --done, in the skill"),
        ("--odd", "doug lint for odd frames"),
        ("--strict", "doug lint as fails"),
    ];

    /// The words a source file's `match` arms take (`"word" =>`, at a block's depth).
    fn arms(src: &str) -> Vec<String> {
        let mut out = Vec::new();
        for l in src.lines() {
            let t = l.trim_start();
            let depth = l.len() - t.len();
            if (depth == 8 || depth == 12) && t.starts_with('"') {
                if let Some((head, _)) = t.split_once(" =>") {
                    if head.split(" | ").all(|w| w.len() > 2 && w.starts_with('"') && w.ends_with('"')) {
                        out.extend(head.split(" | ").map(|w| w.trim_matches('"').to_string()));
                    }
                }
            }
        }
        out
    }

    /// The settings a source file reads by name (`kv.get("k")`, `known(&["k", ...])`).
    fn settings(src: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (open, close) in [("kv.get(\"", "\""), ("known(&[", "]")] {
            for part in src.split(open).skip(1) {
                let inner = part.split(close).next().unwrap_or("");
                let quoted = |w: &&str| open.starts_with("kv") || (w.starts_with('"') && w.ends_with('"'));
                out.extend(inner.split(',').map(|w| w.trim()).filter(quoted).map(|w| w.trim_matches('"').to_string()).filter(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase() || c == '-')));
            }
        }
        out
    }

    #[test]
    fn every_line_setting_and_option_the_program_reads_is_on_a_card() {
        let all = card("all").unwrap();
        let on = |w: &str| {
            let b = all.as_bytes();
            all.match_indices(w).any(|(i, _)| {
                let before = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'-');
                let j = i + w.len();
                let after = j >= b.len() || !(b[j].is_ascii_alphanumeric() || b[j] == b'-');
                before && after
            })
        };
        let excused = |w: &str| NOT_ON_A_CARD.iter().any(|e| e.0 == w);
        let mut missing = Vec::new();
        for src in [include_str!("../model/parse.rs"), include_str!("../sprite/format.rs")] {
            for w in arms(src) {
                if !on(&w) && !excused(&w) {
                    missing.push(format!("line or pass `{}`", w));
                }
            }
            for k in settings(src) {
                if !all.contains(&format!("{}=", k)) && !excused(&k) {
                    missing.push(format!("setting `{}=`", k));
                }
            }
        }
        let usage = crate::cli::USAGE;
        for f in usage.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).filter(|w| w.starts_with("--") && w.len() > 3) {
            if !on(f) && !excused(f) {
                missing.push(format!("option `{}`", f));
            }
        }
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "on no card (put each on the card an agent reads for it, or in NOT_ON_A_CARD with why): {:?}", missing);
    }

    #[test]
    fn a_body_on_the_shared_skeleton_takes_its_clips_and_another_build_keeps_them_whole() {
        let wolf = STARTERS.iter().find(|s| s.0 == "beast").expect("the beast starter").1;
        let none = |_: &str| Err("no files".to_string());
        let s = crate::sprite::format::parse(wolf, &none).expect("reads doug:quadruped and its clips");
        let names: Vec<&str> = s.clips.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["idle", "walk", "bite", "pounce", "hurt", "die"]);
        assert!(crate::sprite::anim::clip_frame_data(s.clips.iter().find(|c| c.name == "bite").unwrap()).is_some(), "the bite hits");
        // Short and heavy, long in the leg: the same clips, nothing failing.
        passes("boar", include_str!("../../examples/beasts/boar.char"));
        passes("stag", include_str!("../../examples/beasts/stag.char"));
        assert!(crate::sprite::format::parse("sprite x 8x8\ninclude doug:nothing\n", &none).unwrap_err().contains("doug:quadruped"), "an unknown name lists what there is");
    }

    #[test]
    fn a_person_takes_the_shared_reactions_at_its_own_size_and_side() {
        let none = |_: &str| Err("no files".to_string());
        let duelist = STARTERS.iter().find(|s| s.0 == "duelist").expect("the duelist").1;
        // The duelist without its own hurt and die, the library's in their place.
        let mut text = String::new();
        let mut skip = false;
        for l in duelist.lines() {
            if l.starts_with("clip hurt") || l.starts_with("clip die") {
                skip = true;
            }
            if !skip {
                text.push_str(l);
                text.push('\n');
            }
            if skip && l == "end" {
                skip = false;
            }
        }
        let at = text.find("\n  show main").expect("a main view");
        text.insert_str(at, "\n  stance ready from=guard\n  include doug:biped");
        let with = |more: &str| crate::sprite::format::parse(&format!("{}\ninclude doug:biped-clips{}\n", text, more), &none);
        let s = with("").expect("reads doug:biped and its clips");
        for c in ["run", "hurt", "recoil", "guardbreak", "dazed", "juggle", "fall", "getup", "die"] {
            assert!(s.clips.iter().any(|k| k.name == c || k.name.starts_with(&format!("{}-", c))), "{} is there", c);
        }
        let side = with(" yaw=0").expect("a yaw");
        assert_ne!(format!("{:?}", s.clips.iter().find(|c| c.name == "fall").unwrap().frames[0]), format!("{:?}", side.clips.iter().find(|c| c.name == "fall").unwrap().frames[0]), "the yaw the include gives");
        assert!(with(" spin=3").unwrap_err().contains("takes: yaw"), "a value the file does not take");
        // `h` is the hips' height: lying down puts the duelist's hips near the ground, as a body
        // twice as tall's.
        let m = s.model.as_ref().unwrap();
        let flat = m.stances.iter().find(|st| st.name == "fall-flat").unwrap();
        let hips = m.joints[0].at[1];
        let down = flat.shift.iter().find(|x| x.0 == 0).unwrap().1[1];
        assert!(((hips + down) / hips - 0.2).abs() < 1e-9, "{} {}", hips, down);
    }

    #[test]
    fn every_topic_an_error_names_is_there() {
        for w in ["joint", "stance", "frame", "set", "fx", "ramp", "region", "bone", "pass", "sprite"] {
            assert!(card(about(w).unwrap()).is_some(), "{}", w);
        }
        assert!(topics().split(", ").all(|t| card(t).is_some()));
    }
}
