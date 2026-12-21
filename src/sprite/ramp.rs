// Ramp generators: hue-shifted colour ramps made in Oklab, so the steps are even to the eye.
//
//   ramp NAME gen=#base steps=N [hue=DEG] [sat=F] [spread=L]
//   ramp NAME from=#dark,#mid,...,#light steps=N
//
// `gen`: the base colour is the ramp's middle. Lightness runs evenly from base - spread/2 to
// base + spread/2 (spread 0.1 per step by default, so Oklab ΔL is 0.1: inside the 0.06 to 0.15
// lint window). The hue turns as the steps leave the middle: the darks toward blue (Oklch 265
// degrees) and the lights toward yellow (85 degrees), `hue` degrees at the ends (default 20), never
// past their target: shadows cool, lights warm, the painter's rule taught by Slynyrd's Pixelblog
// ("hue shifting") and Pedro Medeiros's colour tutorials, and pixelcore's ramp rules (lights warmer,
// darks cooler toward a shared near-black). Chroma peaks in the middle: the ends lose `sat` of it
// (default 0.45) by the square of their distance, the lights a little more than the darks (darks
// rich, lights desaturated, so the lightest steps read as light, not as a brighter hue).
//
// `from`: the given stops (dark to light, 2 or more) spaced evenly and interpolated in Oklab: an
// artist's hand-picked key tones, with even in-betweens.

use super::lint::{from_oklab, oklab};
use super::Rgb;

const COOL: f64 = 265.0;
const WARM: f64 = 85.0;

/// Turns hue `h` toward `target` by at most `by` degrees, the short way round.
fn toward(h: f64, target: f64, by: f64) -> f64 {
    let d = ((target - h + 540.0) % 360.0) - 180.0;
    h + d.signum() * d.abs().min(by)
}

/// A hue-shifted ramp of `steps` tones around `base` (see the module notes).
pub fn generate(base: Rgb, steps: usize, hue: f64, sat: f64, spread: Option<f64>) -> Vec<Rgb> {
    let (l0, a0, b0) = oklab(base);
    let c0 = (a0 * a0 + b0 * b0).sqrt();
    let h0 = b0.atan2(a0).to_degrees().rem_euclid(360.0);
    let n = steps.max(2);
    let spread = spread.unwrap_or(0.1 * (n - 1) as f64);
    let mut fall_end = [1.0f64, 1.0];
    loop {
        let r = make(l0, c0, h0, n, hue, sat, spread, fall_end);
        // Saturation (as the eye and the lint read it, HSV) must peak inside the ramp: a dark end
        // keeps a high HSV saturation at low chroma, so the ends lose chroma until it does.
        let sats: Vec<f64> = r.iter().map(|&c| super::lint::hue_sat(c).1).collect();
        let inner = sats[1..n - 1].iter().cloned().fold(0.0, f64::max);
        let (d, l) = (sats[0] >= inner && fall_end[0] > 0.05, sats[n - 1] >= inner && fall_end[1] > 0.05);
        if n < 3 || c0 < 1e-4 || !(d || l) {
            return r;
        }
        if d {
            fall_end[0] *= 0.8;
        }
        if l {
            fall_end[1] *= 0.8;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn make(l0: f64, c0: f64, h0: f64, n: usize, hue: f64, sat: f64, spread: f64, ends: [f64; 2]) -> Vec<Rgb> {
    (0..n)
        .map(|i| {
            // -1 at the darkest, +1 at the lightest.
            let t = 2.0 * i as f64 / (n - 1) as f64 - 1.0;
            let l = (l0 + t * spread / 2.0).clamp(0.04, 0.98);
            let h = if c0 < 1e-4 { h0 } else if t < 0.0 { toward(h0, COOL, hue * -t) } else { toward(h0, WARM, hue * t) };
            let fall = if t < 0.0 { sat * 0.8 } else { sat };
            let end = if i == 0 { ends[0] } else if i == n - 1 { ends[1] } else { 1.0 };
            let c = c0 * (1.0 - fall * t * t).max(0.0) * end;
            let r = h.to_radians();
            from_oklab((l, c * r.cos(), c * r.sin()))
        })
        .collect()
}

/// `steps` tones through the stops, evenly spaced and interpolated in Oklab.
pub fn between(stops: &[Rgb], steps: usize) -> Vec<Rgb> {
    let lab: Vec<(f64, f64, f64)> = stops.iter().map(|&c| oklab(c)).collect();
    let n = steps.max(2);
    (0..n)
        .map(|i| {
            let p = i as f64 / (n - 1) as f64 * (lab.len() - 1) as f64;
            let k = (p.floor() as usize).min(lab.len() - 2);
            let f = p - k as f64;
            let (a, b) = (lab[k], lab[k + 1]);
            from_oklab((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f, a.2 + (b.2 - a.2) * f))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite::lint::hue_sat;

    #[test]
    fn a_generated_ramp_is_even_and_hue_shifted() {
        let r = generate([0x8a, 0x5a, 0x3c], 7, 20.0, 0.45, None);
        assert_eq!(r.len(), 7);
        let ls: Vec<f64> = r.iter().map(|&c| oklab(c).0).collect();
        for w in ls.windows(2) {
            let d = w[1] - w[0];
            assert!(d > 0.06 && d < 0.15, "step {}", d);
        }
        // The lights are nearer yellow (60 degrees HSV) than the darks.
        let warm = |c: Rgb| (hue_sat(c).0 - 60.0).abs();
        assert!(warm(r[6]) < warm(r[0]), "{:?}", r);
        // Chroma peaks inside the ramp.
        let chroma = |c: Rgb| {
            let (_, a, b) = oklab(c);
            (a * a + b * b).sqrt()
        };
        let peak = (0..7).max_by(|&i, &j| chroma(r[i]).partial_cmp(&chroma(r[j])).unwrap()).unwrap();
        assert!(peak > 0 && peak < 6, "peak at {}", peak);
    }

    #[test]
    fn stops_are_kept_and_in_betweens_even() {
        let r = between(&[[0x20, 0x18, 0x28], [0xd0, 0xc0, 0xa0]], 5);
        assert_eq!(r[0], [0x20, 0x18, 0x28]);
        assert_eq!(r[4], [0xd0, 0xc0, 0xa0]);
        let ls: Vec<f64> = r.iter().map(|&c| oklab(c).0).collect();
        let d0 = ls[1] - ls[0];
        for w in ls.windows(2) {
            assert!((w[1] - w[0] - d0).abs() < 0.01);
        }
    }
}
