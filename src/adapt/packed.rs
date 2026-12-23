// The packed sheet (`doug export --packed`): one RGBA8 texture a shader lights and recolours.
//
// - R: the colour's index in the palette, 1 to 31 (0: nothing drawn);
// - G and B: the surface's normal, x right and y down as the image runs, -1 to 1 as 0 to 255 (z
//   is what makes it whole);
// - A: 255 less the shine (255 for no shine; on a `glow` colour, 1 for the lightest and higher as
//   the colour is darker): never 0 on a drawn pixel, so an importer that clears the colour under
//   alpha 0 keeps the index and the normal.
//
// The palette is a row of 32 colours, index 0 empty, the rest darkest first; a recolour (another
// palette of the file) is one more row, the same index for the same place.

use crate::sprite::{lint, Frame, Rgb};
use std::collections::HashMap;

/// The most colours a packed sheet holds (index 0 is nothing).
pub const MOST: usize = 31;

/// The colours drawn in `frames`, darkest first (Oklab lightness, then the colour): the palette's
/// row from index 1. Err with how many there are when over `MOST`.
pub fn palette<'a>(frames: impl Iterator<Item = &'a Frame>) -> Result<Vec<Rgb>, usize> {
    let mut all: Vec<Rgb> = frames.flat_map(|f| f.px.iter().flatten().copied()).collect();
    all.sort();
    all.dedup();
    if all.len() > MOST {
        return Err(all.len());
    }
    all.sort_by(|a, b| lint::oklab(*a).0.total_cmp(&lint::oklab(*b).0).then(a.cmp(b)));
    Ok(all)
}

/// A frame packed: (index, normal x, normal y down) per drawn pixel, from its colours and its
/// normal map (`light::normal_map`'s colours: x, y up, z); a pixel without a normal faces the
/// viewer.
pub fn pack(colour: &Frame, normal: &Frame, pal: &[Rgb]) -> Frame {
    let px = colour
        .px
        .iter()
        .zip(&normal.px)
        .map(|(c, n)| {
            c.map(|c| {
                let i = pal.iter().position(|p| *p == c).map_or(0, |i| i + 1) as u8;
                let [x, up, _] = n.unwrap_or([128, 128, 255]);
                [i, x, 255 - up]
            })
        })
        .collect();
    Frame { w: colour.w, h: colour.h, px }
}

/// How much a `glow` colour shines, 1 to 254: its Oklab lightness against the lightest of `glow`,
/// so an ember's dark rim shines less than its core and a file's lightest glow shines full.
pub fn glow_level(c: Rgb, glow: &[Rgb]) -> u8 {
    let top = glow.iter().map(|g| lint::oklab(*g).0).fold(0.0, f64::max);
    if top <= 0.0 {
        return 254;
    }
    (254.0 * lint::oklab(c).0 / top).round().clamp(1.0, 254.0) as u8
}

/// Where a frame shines and how much: a grey of `glow_level` on its pixels of a `glow` colour.
pub fn shine(colour: &Frame, glow: &[Rgb]) -> Frame {
    let px = colour.px.iter().map(|c| c.filter(|c| glow.contains(c)).map(|c| [glow_level(c, glow); 3])).collect();
    Frame { w: colour.w, h: colour.h, px }
}

/// The sheet's RGBA bytes with the shine in alpha: 255 where `mask` (laid out the same) is empty,
/// 255 less its grey where it shines.
pub fn with_shine(mut sheet: Vec<u8>, mask: &[u8]) -> Vec<u8> {
    for (p, m) in sheet.chunks_exact_mut(4).zip(mask.chunks_exact(4)) {
        if p[3] > 0 && m[3] > 0 {
            p[3] = 255 - m[0].clamp(1, 254);
        }
    }
    sheet
}

/// A recolour's row: for each colour of `pal`, the colour most of its pixels have in the recolour
/// (`pairs`: how many pixels have each colour here and there); a colour it does not cover stays.
pub fn skin_row(pal: &[Rgb], pairs: &HashMap<(Rgb, Rgb), usize>) -> Vec<Rgb> {
    pal.iter().map(|c| pairs.iter().filter(|((a, _), _)| a == c).max_by_key(|((_, b), n)| (**n, std::cmp::Reverse(*b))).map_or(*c, |((_, b), _)| *b)).collect()
}

/// Where a recolour's row is wrong: for each colour of `pal` whose pixels look, in the recolour,
/// another hue than the row gives them on a twentieth of them or more (colours the sheet made one
/// that the recolour keeps apart): its index, the row's colour, the other look and its pixels.
pub fn skin_splits(pal: &[Rgb], pairs: &HashMap<(Rgb, Rgb), usize>) -> Vec<(usize, Rgb, Rgb, usize)> {
    let row = skin_row(pal, pairs);
    let mut out = Vec::new();
    for (i, (c, got)) in pal.iter().zip(&row).enumerate() {
        let all: usize = pairs.iter().filter(|((a, _), _)| a == c).map(|(_, n)| n).sum();
        let q = lint::oklab(*got);
        let far = pairs
            .iter()
            .filter(|((a, b), n)| a == c && b != got && **n * 20 >= all && {
                let p = lint::oklab(*b);
                (p.1 - q.1).hypot(p.2 - q.2) > 0.04
            })
            .max_by_key(|((_, b), n)| (**n, std::cmp::Reverse(*b)));
        if let Some(((_, b), n)) = far {
            out.push((i + 1, *got, *b, *n));
        }
    }
    out
}

/// The palette texture: 32 columns, a row per palette (`rows`, each the colours for indexes 1 on),
/// index 0 and the unused ones empty.
pub fn palette_image(rows: &[Vec<Rgb>]) -> (usize, usize, Vec<u8>) {
    let mut px = vec![0u8; 32 * 4 * rows.len().max(1)];
    for (y, row) in rows.iter().enumerate() {
        for (i, c) in row.iter().take(MOST).enumerate() {
            let at = (y * 32 + i + 1) * 4;
            px[at..at + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    (32, rows.len().max(1), px)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(px: Vec<Option<Rgb>>) -> Frame {
        Frame { w: px.len(), h: 1, px }
    }

    #[test]
    fn a_frame_packs_to_its_index_and_its_normal_y_down() {
        let (dark, light) = ([20, 20, 30], [230, 220, 200]);
        let c = frame(vec![None, Some(light), Some(dark)]);
        let pal = palette([&c].into_iter()).unwrap();
        assert_eq!(pal, vec![dark, light]);
        // A normal leaning right and up: y up 200 is y down 55.
        let n = frame(vec![None, Some([200, 200, 180]), None]);
        let p = pack(&c, &n, &pal);
        assert_eq!(p.px, vec![None, Some([2, 200, 55]), Some([1, 128, 127])]);
        // Glow shines: alpha 1 there, 255 elsewhere, 0 where nothing is drawn.
        let mask = shine(&c, &[light]);
        let rgba = |f: &Frame| f.px.iter().flat_map(|p| p.map_or([0; 4], |c| [c[0], c[1], c[2], 255])).collect::<Vec<u8>>();
        let a: Vec<u8> = with_shine(rgba(&p), &rgba(&mask)).chunks(4).map(|p| p[3]).collect();
        assert_eq!(a, vec![0, 1, 255]);
    }

    #[test]
    fn a_darker_glow_colour_shines_less_and_the_lightest_full() {
        let (core, rim, steel) = ([255, 240, 190], [200, 90, 30], [120, 120, 130]);
        let glow = [core, rim];
        let f = frame(vec![Some(core), Some(rim), Some(steel), None]);
        let g = shine(&f, &glow);
        assert_eq!(g.px[0], Some([254; 3]), "the lightest glow shines full");
        let r = g.px[1].unwrap()[0];
        assert!(r > 100 && r < 220, "the rim shines, less: {}", r);
        assert_eq!((g.px[2], g.px[3]), (None, None), "steel and nothing do not");
        let sheet = with_shine(vec![9, 0, 0, 255, 9, 0, 0, 255, 9, 0, 0, 255, 0, 0, 0, 0], &crate::io::rgba(&g, 1).2);
        assert_eq!(sheet.iter().skip(3).step_by(4).copied().collect::<Vec<_>>(), vec![1, 255 - r, 255, 0]);
    }

    #[test]
    fn over_31_colours_does_not_pack_and_the_palette_row_is_32_wide() {
        let many = frame((0..32u8).map(|i| Some([i, i, i])).collect());
        assert_eq!(palette([&many].into_iter()), Err(32));
        let (w, h, px) = palette_image(&[vec![[1, 2, 3]], vec![[4, 5, 6]]]);
        assert_eq!((w, h), (32, 2));
        assert_eq!(&px[0..8], &[0, 0, 0, 0, 1, 2, 3, 255]);
        assert_eq!(&px[32 * 4 + 4..32 * 4 + 8], &[4, 5, 6, 255]);
    }

    #[test]
    fn a_skin_row_takes_each_colours_most_common_look() {
        let (a, b) = ([10, 10, 10], [200, 200, 200]);
        // a is red on 5 pixels and orange on 2; b is not in the skin's drawing.
        let pairs: HashMap<(Rgb, Rgb), usize> = [((a, [200, 0, 0]), 5), ((a, [220, 120, 0]), 2)].into_iter().collect();
        assert_eq!(skin_row(&[a, b], &pairs), vec![[200, 0, 0], b]);
        // The orange is another hue on 2 of 7 pixels: a split, said at index 1.
        assert_eq!(skin_splits(&[a, b], &pairs), vec![(1, [200, 0, 0], [220, 120, 0], 2)]);
        let alike: HashMap<(Rgb, Rgb), usize> = [((a, [200, 0, 0]), 5), ((a, [190, 0, 0]), 2)].into_iter().collect();
        assert!(skin_splits(&[a, b], &alike).is_empty());
    }
}
