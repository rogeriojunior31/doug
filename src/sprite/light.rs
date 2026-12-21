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
// N.L, in four steps (pixel art lights in bands, never in gradients).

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
}

impl Light {
    /// The presets: day (white, high on the right), dusk (orange, low on the right, violet
    /// shade), night (moonlight, cool and dim, high on the left).
    pub fn preset(name: &str) -> Option<Light> {
        Some(match name {
            "day" => Light { dir: (0.5, -0.7, 0.5), colour: [1.0, 0.97, 0.9], ambient: [0.62, 0.64, 0.7] },
            "dusk" => Light { dir: (0.85, -0.25, 0.45), colour: [1.25, 0.75, 0.45], ambient: [0.45, 0.38, 0.55] },
            "night" => Light { dir: (-0.45, -0.75, 0.5), colour: [0.55, 0.7, 1.0], ambient: [0.22, 0.26, 0.42] },
            _ => return None,
        })
    }

    pub const NAMES: [&'static str; 3] = ["day", "dusk", "night"];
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

/// The frame relit by a light: each colour times ambient plus light times N.L, the N.L taken in
/// four bands.
pub fn relight(f: &Frame, cx: &Ctx, light: &Light) -> Frame {
    let (lx, ly, lz) = light.dir;
    let ll = (lx * lx + ly * ly + lz * lz).sqrt();
    let l = [lx / ll, ly / ll, lz / ll];
    let ns = normals(f, cx);
    // The level at which a colour stays as drawn: a surface facing the viewer under the day light.
    const KEEP: f64 = 1.1;
    let px = f
        .px
        .iter()
        .zip(ns)
        .map(|(p, n)| {
            let (c, n) = (p.as_ref()?, n?);
            // Glints, sparks and flicker give light: they stay as drawn.
            if cx.skip.contains(c) {
                return Some(*c);
            }
            let d = (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]).max(0.0);
            let d = (d * 4.0).round() / 4.0;
            let mut o = [0u8; 3];
            for ch in 0..3 {
                let k = (light.ambient[ch] + light.colour[ch] * d) / KEEP;
                o[ch] = (c[ch] as f64 * k).round().clamp(0.0, 255.0) as u8;
            }
            Some(o)
        })
        .collect();
    Frame { w: f.w, h: f.h, px }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    fn ctx() -> Ctx {
        Ctx { ink: [0, 0, 0], skip: HashSet::new(), tone: HashMap::new(), right: true, ground: None }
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
        let cx = Ctx { ink, skip: HashSet::new(), tone: HashMap::new(), right: true, ground: None };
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
