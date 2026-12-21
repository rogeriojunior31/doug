// Water: a preview of a sprite standing at a water's edge, its reflection below it.
//
// The frame is mirrored about its lowest drawn row (the feet on the waterline) into a strip of
// water below. Each reflected row is shifted sideways by a small ripple that grows away from the
// waterline and moves from frame to frame, is drawn toward the water's colour the deeper it lies,
// and every third row carries short dashes of lighter water (the glints that cut a reflection
// into bands). Pixels stay whole: a ripple moves rows by whole pixels, never blends them.

use super::{Frame, Rgb};

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let m = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round().clamp(0.0, 255.0) as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

/// The lowest drawn row of the frames (a clip's waterline stays put while the figure moves).
pub fn lowest(frames: &[&Frame]) -> usize {
    frames
        .iter()
        .filter_map(|f| (0..f.h).rev().find(|&y| (0..f.w).any(|x| f.px[y * f.w + x].is_some())))
        .max()
        .unwrap_or(0)
}

/// The frame over a strip of water `depth` rows deep holding its reflection, mirrored about row
/// `low` (the feet), at time step `t` (the frame's index in a clip: the ripple moves with it).
pub fn reflect(f: &Frame, water: Rgb, depth: usize, t: usize, low: usize) -> Frame {
    let (w, h) = (f.w, f.h);
    let low = low.min(h - 1);
    let top = low + 1;
    let out_h = top + depth;
    let mut px = vec![None; w * out_h];
    for y in 0..top {
        px[y * w..(y + 1) * w].copy_from_slice(&f.px[y * w..(y + 1) * w]);
    }
    let light = mix(water, [255, 255, 255], 0.22);
    let deep = mix(water, [0, 0, 0], 0.25);
    for k in 0..depth {
        let y = top + k;
        // The ripple: none at the waterline, up to 2 pixels deeper, a long wave moving each frame.
        let amp = (k as f64 / 6.0).min(1.6);
        let shift = ((k as f64 * 0.45 + t as f64 * 1.1).sin() * amp).round() as i32;
        let src = low as i64 - k as i64;
        let band = k > 0 && (k + t) % 3 == 0;
        let fade = 0.3 + 0.35 * k as f64 / depth.max(1) as f64;
        for x in 0..w {
            let base = if k + 1 == depth { deep } else { water };
            let mut c = base;
            if src >= 0 {
                let sx = x as i32 - shift;
                if sx >= 0 && (sx as usize) < w {
                    if let Some(s) = f.px[src as usize * w + sx as usize] {
                        c = mix(s, water, fade);
                        // A glint line: short dashes drifting along the band.
                        if band && ((x + t * 2 + k) / 2) % 4 == 0 {
                            c = mix(c, light, 0.55);
                        }
                    }
                }
            }
            if k == 0 && c == water {
                c = light; // the waterline catches the sky
            }
            px[y * w + x] = Some(c);
        }
    }
    Frame { w, h: out_h, px }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reflection_mirrors_the_feet_under_the_waterline_and_fades_toward_the_water() {
        let r = [200, 40, 40];
        let g = [40, 200, 40];
        // A red head over green feet, on a 3x4 frame with an empty bottom row.
        let px = vec![None, Some(r), None, None, Some(g), None, None, Some(g), None, None, None, None];
        let f = Frame { w: 3, h: 4, px };
        let water = [20, 40, 80];
        let out = reflect(&f, water, 4, 0, lowest(&[&f]));
        assert_eq!(out.h, 3 + 4);
        assert_eq!(out.px[1], Some(r), "the figure stays as drawn");
        // The first reflected row is the feet, toward the water: greener than the water, not equal.
        let first = out.px[3 * 3 + 1].unwrap();
        assert!(first[1] > water[1] && first != g, "{:?}", first);
        // The third reflected row is the head, redder than the water.
        let head = out.px[5 * 3 + 1].unwrap();
        assert!(head[0] > water[0], "{:?}", head);
        // Every water pixel is filled.
        assert!(out.px[3 * 3..].iter().all(|p| p.is_some()));
    }
}
