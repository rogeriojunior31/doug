// Light: normal maps for engines with 2D lights, and a preview of a sprite relit.
//
// A frame holds colours only; the lint context says which colours are steps of which ramp (a
// material). Each pixel gets a height: a dome over the whole figure (its distance from the
// silhouette's edge) plus a smaller dome over its material (its distance from another material or
// the ink), so a sleeve rounds apart from the coat it lies on. The normal is the slope of that
// height. It is worked out from the finished frame, so every clip frame, turned weapon and smear
// gets one with nothing to draw by hand.
//
// The relit preview multiplies each pixel by an ambient colour plus the light's colour times
// N.L, in four steps (pixel art lights in bands, never in gradients). Two touches on top: a rim,
// the outer pixel on the side away from the light mixed toward a rim colour (a backlight, the
// neon edge of Katana ZERO), and the glowing colours lighting what lies within a few pixels of
// them (a lantern on its coat, a baton's tip on the hand), in bands too.

use super::lint::Ctx;
use super::{Frame, Rgb};
use std::collections::{HashMap, VecDeque};

/// A light: where it comes from (x right, y down, z toward the viewer), its colour, the ambient
/// colour, and the colour of a rim on the side away from it.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub dir: (f64, f64, f64),
    pub colour: [f64; 3],
    pub ambient: [f64; 3],
    /// The rim colour (0..1), or None for no rim.
    pub rim: Option<[f64; 3]>,
}

impl Light {
    /// The presets: day (white, high on the right), dusk (orange, low on the right, violet
    /// shade), night (moonlight, cool and dim, high on the left), neon (a city at
    /// night: a magenta sign low on the right, a cyan rim on the left, deep violet shade).
    pub fn preset(name: &str) -> Option<Light> {
        Some(match name {
            "day" => Light { dir: (0.5, -0.7, 0.5), colour: [1.0, 0.97, 0.9], ambient: [0.62, 0.64, 0.7], rim: None },
            "dusk" => Light { dir: (0.85, -0.25, 0.45), colour: [1.25, 0.75, 0.45], ambient: [0.45, 0.38, 0.55], rim: None },
            "night" => Light { dir: (-0.45, -0.75, 0.5), colour: [0.55, 0.7, 1.0], ambient: [0.22, 0.26, 0.42], rim: None },
            "neon" => Light { dir: (0.8, -0.2, 0.55), colour: [1.15, 0.45, 0.95], ambient: [0.2, 0.16, 0.36], rim: Some([0.35, 0.95, 1.0]) },
            _ => return None,
        })
    }

    pub const NAMES: [&'static str; 4] = ["day", "dusk", "night", "neon"];
}

/// Distance (4-neighbour steps) from each pixel to the nearest pixel where `edge` holds, capped.
fn distance(w: usize, h: usize, edge: impl Fn(i32, i32) -> bool, inside: impl Fn(i32, i32) -> bool, cap: u32) -> Vec<u32> {
    let mut d = vec![u32::MAX; w * h];
    let mut q = VecDeque::new();
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            if !inside(x, y) {
                continue;
            }
            if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| edge(x + dx, y + dy)) {
                d[y as usize * w + x as usize] = 1;
                q.push_back((x, y));
            }
        }
    }
    while let Some((x, y)) = q.pop_front() {
        let here = d[y as usize * w + x as usize];
        if here >= cap {
            continue;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 || !inside(nx, ny) {
                continue;
            }
            let k = ny as usize * w + nx as usize;
            if d[k] > here + 1 {
                d[k] = here + 1;
                q.push_back((nx, ny));
            }
        }
    }
    d.iter().map(|&v| v.min(cap)).collect()
}

/// Each pixel's unit normal (x right, y down, z toward the viewer); `None` where empty.
pub fn normals(f: &Frame, cx: &Ctx) -> Vec<Option<[f64; 3]>> {
    let (w, h) = (f.w, f.h);
    let at = |x: i32, y: i32| if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { None } else { f.px[y as usize * w + x as usize] };
    // A material: a ramp's index, a flat colour its own; the ink none (it parts materials).
    let mut flat: HashMap<Rgb, usize> = HashMap::new();
    let mat = |c: Rgb, flat: &mut HashMap<Rgb, usize>| -> Option<usize> {
        if c == cx.ink {
            return None;
        }
        Some(match cx.tone.get(&c) {
            Some(&(r, _)) => r,
            None => {
                let n = flat.len();
                1000 + *flat.entry(c).or_insert(n)
            }
        })
    };
    let m: Vec<Option<usize>> = f.px.iter().map(|p| p.and_then(|c| mat(c, &mut flat))).collect();
    let mat_at = |x: i32, y: i32| if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { None } else { m[y as usize * w + x as usize] };
    let sil = distance(w, h, |x, y| at(x, y).is_none(), |x, y| at(x, y).is_some(), 8);
    // Distance to another material: by flooding each material from its border.
    let mut dm = vec![0u32; w * h];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let Some(k) = mat_at(x, y) else { continue };
            // A small local search is enough: the cap is 4.
            let mut best = 4u32;
            for r in 1..4i32 {
                let ring = (-r..=r).flat_map(|d| [(d, -r), (d, r), (-r, d), (r, d)]);
                if ring.into_iter().any(|(dx, dy)| dx.abs() + dy.abs() <= r && mat_at(x + dx, y + dy) != Some(k)) {
                    best = r as u32;
                    break;
                }
            }
            dm[y as usize * w + x as usize] = best;
        }
    }
    let height: Vec<f64> = (0..w * h)
        .map(|k| if f.px[k].is_none() { 0.0 } else { 1.3 * (sil[k] as f64).sqrt() + 0.7 * (dm[k] as f64).sqrt() })
        .collect();
    let ht = |x: i32, y: i32| if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { 0.0 } else { height[y as usize * w + x as usize] };
    (0..w * h)
        .map(|k| {
            f.px[k]?;
            let (x, y) = ((k % w) as i32, (k / w) as i32);
            let nx = (ht(x - 1, y) - ht(x + 1, y)) / 2.0;
            let ny = (ht(x, y - 1) - ht(x, y + 1)) / 2.0;
            let l = (nx * nx + ny * ny + 1.0).sqrt();
            Some([nx / l, ny / l, 1.0 / l])
        })
        .collect()
}

/// The normal map as a picture, in the usual encoding: red right, green up, blue toward the
/// viewer (each -1..1 as 0..255; the OpenGL convention Godot and Unity read).
pub fn normal_map(f: &Frame, cx: &Ctx) -> Frame {
    let enc = |v: f64| ((v * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
    let px = normals(f, cx).into_iter().map(|n| n.map(|n| [enc(n[0]), enc(-n[1]), enc(n[2])])).collect();
    Frame { w: f.w, h: f.h, px }
}

/// How strongly a glowing pixel lights a pixel `d` pixels away when its light reaches `reach`:
/// full beside it, then fading in bands to nothing past its reach. A glow reaches further and
/// lights more the more glowing pixels are around it (a lantern's pane, not an eye's slit), up to
/// `GLOW_REACH`.
const GLOW_REACH: f64 = 6.5;
fn glow_band(d: f64, reach: f64) -> f64 {
    if d > reach {
        0.0
    } else {
        ((1.0 - d / (reach + 1.0)) * 4.0).round() / 4.0
    }
}

/// How far a pixel beside a glow is pulled toward the glow's colour in the dark (its value kept:
/// a dark coat stays darker than a pale one), the way a painter pools a lantern's warmth.
const GLOW_MIX: f64 = 0.85;

/// The frame relit by a light: each colour times ambient plus light times N.L, the N.L taken in
/// four bands; a rim on the edge away from the light; the glowing colours lighting their
/// neighbourhood.
pub fn relight(f: &Frame, cx: &Ctx, light: &Light) -> Frame {
    let (lx, ly, lz) = light.dir;
    let ll = (lx * lx + ly * ly + lz * lz).sqrt();
    let l = [lx / ll, ly / ll, lz / ll];
    let lxy = (l[0] * l[0] + l[1] * l[1]).sqrt().max(1e-9);
    let ns = normals(f, cx);
    // The level at which a colour stays as drawn: a surface facing the viewer under the day light.
    const KEEP: f64 = 1.1;
    // A glow shows as the scene darkens: none by day, half at dusk, in full at night.
    let dark = ((1.0 - light.ambient.iter().sum::<f64>() / 3.0 / 0.64) / 0.53).clamp(0.0, 1.0);
    let (w, h) = (f.w as i32, f.h as i32);
    let at = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && f.px[(y * w + x) as usize].is_some();
    // The light each pixel takes from the glowing colours: the strongest one near it, and how much.
    let mut glow = vec![([0.0f64; 3], 0.0f64); f.px.len()];
    let r = GLOW_REACH.ceil() as i32;
    for (k, p) in f.px.iter().enumerate() {
        let Some(c) = p.filter(|c| cx.glow.contains(c)) else { continue };
        let (gx, gy) = (k as i32 % w, k as i32 / w);
        let near = (gy - 2..=gy + 2)
            .flat_map(|y| (gx - 2..=gx + 2).map(move |x| (x, y)))
            .filter(|&(x, y)| at(x, y) && f.px[(y * w + x) as usize].is_some_and(|c| cx.glow.contains(&c)))
            .count() as f64;
        let reach = (1.5 * near).min(GLOW_REACH);
        let power = (near / 4.0).min(1.0).powf(0.75);
        for y in (gy - r).max(0)..(gy + r + 1).min(h) {
            for x in (gx - r).max(0)..(gx + r + 1).min(w) {
                let b = power * glow_band((((x - gx) * (x - gx) + (y - gy) * (y - gy)) as f64).sqrt(), reach);
                let g = &mut glow[(y * w + x) as usize];
                if b * dark > g.1 {
                    *g = (c.map(|v| v as f64), b * dark);
                }
            }
        }
    }
    let px = f
        .px
        .iter()
        .zip(ns)
        .enumerate()
        .map(|(k, (p, n))| {
            let (c, n) = (p.as_ref()?, n?);
            // Glints, sparks and flicker give light: they stay as drawn.
            if cx.skip.contains(c) {
                return Some(*c);
            }
            let d = (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]).max(0.0);
            let d = (d * 4.0).round() / 4.0;
            let mut o = [0f64; 3];
            let (gc, gt) = glow[k];
            let value = 0.5 + 0.5 * (0.3 * c[0] as f64 + 0.59 * c[1] as f64 + 0.11 * c[2] as f64) / 255.0;
            for ch in 0..3 {
                let m = (light.ambient[ch] + light.colour[ch] * d) / KEEP;
                o[ch] = c[ch] as f64 * m;
                o[ch] += (gc[ch] * value - o[ch]) * gt * GLOW_MIX;
            }
            // The rim: an outer pixel whose normal points away from the light (and not down: a
            // backlight catches the top and sides, never the soles), mixed toward the rim colour.
            if let Some(rim) = light.rim {
                let (x, y) = (k as i32 % w, k as i32 / w);
                let edge = !at(x - 1, y) || !at(x + 1, y) || !at(x, y - 1) || !at(x, y + 1);
                let nxy = (n[0] * n[0] + n[1] * n[1]).sqrt();
                if edge && nxy > 0.2 && n[1] < 0.35 * nxy {
                    let away = -(n[0] * l[0] + n[1] * l[1]) / (nxy * lxy);
                    let m = if away > 0.6 { 0.7 } else if away > 0.25 { 0.4 } else { 0.0 };
                    for ch in 0..3 {
                        o[ch] += (rim[ch] * 255.0 - o[ch]) * m;
                    }
                }
            }
            Some(o.map(|v| v.round().clamp(0.0, 255.0) as u8))
        })
        .collect();
    Frame { w: f.w, h: f.h, px }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    fn ctx() -> Ctx {
        Ctx { ink: [0, 0, 0], skip: HashSet::new(), tone: HashMap::new(), right: true, ground: None, glow: HashSet::new(), model: false }
    }

    fn disc() -> Frame {
        let (w, h) = (9usize, 9usize);
        let px = (0..w * h)
            .map(|k| {
                let (x, y) = ((k % w) as f64 - 4.0, (k / w) as f64 - 4.0);
                (x * x + y * y <= 16.0).then_some([150, 150, 150])
            })
            .collect();
        Frame { w, h, px }
    }

    #[test]
    fn a_discs_normals_point_out_from_its_centre_and_face_the_viewer_inside() {
        let f = disc();
        let n = normals(&f, &ctx());
        let at = |x: usize, y: usize| n[y * 9 + x].unwrap();
        assert!(at(8, 4)[0] > 0.3, "right edge points right: {:?}", at(8, 4));
        assert!(at(0, 4)[0] < -0.3);
        assert!(at(4, 0)[1] < -0.3, "top edge points up (y down): {:?}", at(4, 0));
        assert!(at(4, 4)[2] > 0.95, "centre faces the viewer: {:?}", at(4, 4));
        let m = normal_map(&f, &ctx());
        assert_eq!(m.px[4 * 9 + 4], Some([128, 128, 255]));
        assert!(m.px[0].is_none());
    }

    #[test]
    fn a_light_from_the_right_lights_the_right_side_and_night_is_darker_than_day() {
        let f = disc();
        let day = relight(&f, &ctx(), &Light::preset("day").unwrap());
        let r = day.px[4 * 9 + 8].unwrap()[0] as i32;
        let l = day.px[4 * 9].unwrap()[0] as i32;
        assert!(r > l, "right {} left {}", r, l);
        let night = relight(&f, &ctx(), &Light::preset("night").unwrap());
        let sum = |f: &Frame| f.px.iter().flatten().map(|c| c.iter().map(|&v| v as u32).sum::<u32>()).sum::<u32>();
        assert!(sum(&night) < sum(&day));
    }

    #[test]
    fn a_rim_lights_the_edge_away_from_the_light_and_a_glow_lights_its_neighbours() {
        let mut f = disc();
        // A glowing pixel at the centre's left; the neon light comes from the right.
        for k in [4 * 9 + 2, 4 * 9 + 1, 3 * 9 + 2, 3 * 9 + 1] {
            f.px[k] = Some([255, 200, 80]);
        }
        let mut cx = ctx();
        cx.glow.insert([255, 200, 80]);
        let lit = relight(&f, &cx, &Light::preset("neon").unwrap());
        let unrimmed = relight(&f, &cx, &Light { rim: None, ..Light::preset("neon").unwrap() });
        let left = lit.px[4 * 9].unwrap();
        assert!(left[1] > unrimmed.px[4 * 9].unwrap()[1] + 40, "cyan rim on the left edge: {:?}", left);
        assert_eq!(lit.px[4 * 9 + 8], unrimmed.px[4 * 9 + 8], "no rim on the lit side");
        let unlit = relight(&f, &ctx(), &Light::preset("neon").unwrap());
        let gain = |k: usize| lit.px[k].unwrap()[0] as i32 - unlit.px[k].unwrap()[0] as i32;
        let (near, far) = (4 * 9 + 3, 4 * 9 + 7);
        assert!(gain(near) > 30, "the glow lights its neighbour: {}", gain(near));
        assert!(gain(near) > gain(far), "and less further off: {} {}", gain(near), gain(far));
        assert_eq!(glow_band(GLOW_REACH + 0.5, GLOW_REACH), 0.0, "and nothing past its reach");
    }
}

/// A gradient map: each colour replaced by the step of `ramp` (dark to light) at its Oklab
/// lightness, the frame's darkest colour on the first step and its lightest on the last, so the
/// values the artist placed keep their order and contrast in the new colours (a biome, a mood, a
/// curse). The ink and the glowing colours stay as drawn.
pub fn gradient(f: &Frame, cx: &Ctx, ramp: &[Rgb]) -> Frame {
    use super::lint::oklab;
    let keep = |c: &Rgb| *c == cx.ink || cx.skip.contains(c);
    let ls: Vec<f64> = f.px.iter().flatten().filter(|c| !keep(c)).map(|&c| oklab(c).0).collect();
    let (lo, hi) = ls.iter().fold((f64::MAX, f64::MIN), |(a, b), &l| (a.min(l), b.max(l)));
    let n = ramp.len();
    let px = f
        .px
        .iter()
        .map(|p| {
            let c = (*p)?;
            if keep(&c) || n == 0 {
                return Some(c);
            }
            let u = if hi > lo { (oklab(c).0 - lo) / (hi - lo) } else { 0.5 };
            Some(ramp[((u * n as f64).floor() as usize).min(n - 1)])
        })
        .collect();
    Frame { w: f.w, h: f.h, px }
}

#[cfg(test)]
mod gradient_tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn a_gradient_map_keeps_the_order_of_values_and_the_ink() {
        let ink = [0, 0, 0];
        let cx = Ctx { ink, skip: HashSet::new(), tone: HashMap::new(), right: true, ground: None, glow: HashSet::new(), model: false };
        let f = Frame { w: 4, h: 1, px: vec![Some([40, 40, 40]), Some([120, 120, 120]), Some([230, 230, 230]), Some(ink)] };
        let ramp = [[30, 10, 40], [90, 40, 80], [200, 150, 120]];
        let g = gradient(&f, &cx, &ramp);
        assert_eq!(g.px, vec![Some(ramp[0]), Some(ramp[1]), Some(ramp[2]), Some(ink)]);
    }
}

/// The frame flipped left to right: the facing the other way. Light from the top left falls on
/// the other side then; for a sprite lit from above that reads as the same light.
pub fn mirror(f: &Frame) -> Frame {
    let px = (0..f.h).flat_map(|y| (0..f.w).rev().map(move |x| (x, y))).map(|(x, y)| f.px[y * f.w + x]).collect();
    Frame { w: f.w, h: f.h, px }
}
