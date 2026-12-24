// Picture files: PNG (with its own deflate) and animated GIF, written from frames.

use crate::sprite::{Frame, Rgb};

/// Writes `bytes` to `path` whole or not at all, its folder made if missing: a uniquely named
/// `.NAME.PID.N.tmp` beside it, renamed over it. A program watching the file (Godot's editor
/// reimporting) never reads half of it. On Windows a reader or an antivirus may hold the file
/// for a moment: the rename is tried a few times before giving up.
pub fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let name = path.file_name().map_or_else(|| "out".into(), |n| n.to_string_lossy().into_owned());
    let tmp = path.with_file_name(format!(".{}.{}.{}.tmp", name, std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    std::fs::write(&tmp, bytes)?;
    let mut tries = 0;
    loop {
        match std::fs::rename(&tmp, path) {
            Ok(()) => return Ok(()),
            Err(_) if tries < 4 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(25 * tries));
            }
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                return Err(e);
            }
        }
    }
}

/// A frame enlarged `scale` times (nearest neighbour) as RGBA bytes, empty pixels transparent.
pub fn rgba(f: &Frame, scale: usize) -> (usize, usize, Vec<u8>) {
    let (w, h) = (f.w * scale, f.h * scale);
    let mut px = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            if let Some(c) = f.px[(y / scale) * f.w + x / scale] {
                let o = (y * w + x) * 4;
                px[o..o + 3].copy_from_slice(&c);
                px[o + 3] = 255;
            }
        }
    }
    (w, h, px)
}

/// Frames in rows of `cols`, `gap` empty pixels between them, on `bg` when given (all frames share
/// a size).
pub fn tile(frames: &[&Frame], cols: usize, gap: usize, bg: Option<Rgb>) -> Frame {
    let (fw, fh) = (frames[0].w, frames[0].h);
    let cols = cols.max(1).min(frames.len());
    let rows = (frames.len() + cols - 1) / cols;
    let (w, h) = (cols * fw + (cols - 1) * gap, rows * fh + (rows - 1) * gap);
    let mut out = Frame { w, h, px: vec![bg; w * h] };
    for (k, f) in frames.iter().enumerate() {
        let (ox, oy) = ((k % cols) * (fw + gap), (k / cols) * (fh + gap));
        for y in 0..fh.min(f.h) {
            for x in 0..fw.min(f.w) {
                if let Some(c) = f.px[y * f.w + x] {
                    out.px[(oy + y) * w + ox + x] = Some(c);
                }
            }
        }
    }
    out
}

// ---- PNG ----

/// The CRC of each byte value, so the checksum takes one step a byte instead of eight.
const CRC: [u32; 256] = {
    let mut t = [0u32; 256];
    let mut n = 0;
    while n < 256 {
        let mut c = n as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        t[n] = c;
        n += 1;
    }
    t
};

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in data {
        c = CRC[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8);
    }
    !c
}

fn adler32(data: &[u8]) -> u32 {
    if data.len() <= PIECE {
        return adler32_one(data);
    }
    // Side by side, then joined: the second piece's sums as if its `a` had started at the
    // first's (`b` gains that start once a byte).
    const M: u64 = 65521;
    let parts: Vec<&[u8]> = data.chunks(PIECE).collect();
    let sums = crate::par::each(&parts, |p| (adler32_one(p), p.len()));
    let (mut a, mut b) = (1u64, 0u64);
    for (s, n) in sums {
        let (a2, b2) = ((s & 0xffff) as u64, (s >> 16) as u64);
        b = (b + b2 + (n as u64 % M) * ((a + M - 1) % M)) % M;
        a = (a + a2 + M - 1) % M;
    }
    ((b << 16) | a) as u32
}

fn adler32_one(data: &[u8]) -> u32 {
    // 5552 bytes is the most that can be summed before `b` could overflow, so one `%` a block.
    let (mut a, mut b) = (1u32, 0u32);
    for block in data.chunks(5552) {
        for &x in block {
            a += x as u32;
            b += a;
        }
        a %= 65521;
        b %= 65521;
    }
    (b << 16) | a
}

/// Writes bits least significant first, as deflate wants.
struct Bits {
    out: Vec<u8>,
    acc: u32,
    n: u32,
}

impl Bits {
    fn put(&mut self, v: u32, n: u32) {
        self.acc |= v << self.n;
        self.n += n;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
    /// A Huffman code, which deflate stores most significant bit first.
    fn code(&mut self, code: u32, len: u32) {
        self.put(code.reverse_bits() >> (32 - len), len);
    }
    fn finish(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.out.push(self.acc as u8);
        }
        self.out
    }
}

/// A literal or length symbol in the fixed Huffman code.
fn fixed(b: &mut Bits, sym: u32) {
    match sym {
        0..=143 => b.code(0x30 + sym, 8),
        144..=255 => b.code(0x190 + sym - 144, 9),
        256..=279 => b.code(sym - 256, 7),
        _ => b.code(0xc0 + sym - 280, 8),
    }
}

const LEN_BASE: [u32; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEN_EXTRA: [u32; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DIST_BASE: [u32; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const DIST_EXTRA: [u32; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];

/// Bytes deflated as one piece: more are cut into pieces of this size, done side by side.
const PIECE: usize = 1 << 20;

/// Deflate (RFC 1951) in the fixed Huffman code, with matches found through a hash of each 3-byte
/// run's latest position. Plain, but pixel art repeats a lot, so it packs well. Past `PIECE`
/// bytes the data is cut into pieces deflated on the cores, a block each: a piece still matches
/// back into the one before (deflate's window runs across blocks), so it packs as one would.
pub fn deflate(data: &[u8]) -> Vec<u8> {
    if data.len() <= PIECE {
        return deflate_part(data, 0, data.len());
    }
    let parts: Vec<usize> = (0..data.len().div_ceil(PIECE)).collect();
    crate::par::each(&parts, |&k| deflate_part(data, k * PIECE, ((k + 1) * PIECE).min(data.len()))).concat()
}

/// The bytes `from..to` of `data` as deflate blocks, matching back into what comes before; the
/// last piece ends the stream, any other ends on a whole byte (an empty stored block), so the
/// pieces join as they are.
fn deflate_part(data: &[u8], from: usize, to: usize) -> Vec<u8> {
    const WINDOW: usize = 32768;
    let last = to == data.len();
    let mut b = Bits { out: Vec::new(), acc: 0, n: 0 };
    b.put(last as u32, 1);
    b.put(1, 2); // fixed codes
    let mut head = vec![usize::MAX; 1 << 15];
    // The chain of earlier positions with the same hash, kept for the last 64K bytes only: a
    // match never reaches back past the 32K window, so older entries are never followed.
    const RING: usize = 1 << 16;
    let mut prev = vec![usize::MAX; RING];
    let hash = |i: usize| ((data[i] as usize) << 10 ^ (data[i + 1] as usize) << 5 ^ data[i + 2] as usize) & 0x7fff;
    // The window before the piece, known as it would be had it been read on the way.
    for k in from.saturating_sub(WINDOW)..from {
        if k + 3 <= data.len() {
            let h = hash(k);
            prev[k & (RING - 1)] = head[h];
            head[h] = k;
        }
    }
    let mut i = from;
    while i < to {
        let (mut best_len, mut best_dist) = (0, 0);
        if i + 3 <= to {
            let h = hash(i);
            let mut cand = head[h];
            let mut tries = 64;
            while cand != usize::MAX && i - cand <= WINDOW && tries > 0 {
                let max = (to - i).min(258);
                // Eight bytes at a time while they agree, then byte by byte.
                let mut l = 0;
                while l + 8 <= max && data[cand + l..cand + l + 8] == data[i + l..i + l + 8] {
                    l += 8;
                }
                while l < max && data[cand + l] == data[i + l] {
                    l += 1;
                }
                if l > best_len {
                    best_len = l;
                    best_dist = i - cand;
                    if l == max {
                        break;
                    }
                }
                cand = prev[cand & (RING - 1)];
                tries -= 1;
            }
        }
        let step = if best_len >= 3 {
            let li = LEN_BASE.iter().rposition(|&v| v <= best_len as u32).unwrap_or(0);
            fixed(&mut b, 257 + li as u32);
            b.put(best_len as u32 - LEN_BASE[li], LEN_EXTRA[li]);
            let di = DIST_BASE.iter().rposition(|&v| v <= best_dist as u32).unwrap_or(0);
            b.code(di as u32, 5);
            b.put(best_dist as u32 - DIST_BASE[di], DIST_EXTRA[di]);
            best_len
        } else {
            fixed(&mut b, data[i] as u32);
            1
        };
        for k in i..i + step {
            if k + 3 <= data.len() {
                let h = hash(k);
                prev[k & (RING - 1)] = head[h];
                head[h] = k;
            }
        }
        i += step;
    }
    fixed(&mut b, 256);
    if !last {
        // An empty stored block: the piece ends on a whole byte.
        b.put(0, 3);
        if b.n > 0 {
            b.put(0, 8 - b.n);
        }
        b.out.extend([0, 0, 0xff, 0xff]);
    }
    b.finish()
}

/// An 8-bit RGBA PNG.
pub fn png(w: usize, h: usize, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w * 4 + 1) * h);
    for y in 0..h {
        raw.push(0); // no filter
        raw.extend_from_slice(&rgba[y * w * 4..(y + 1) * w * 4]);
    }
    png_rows(w, h, &raw)
}

/// As `png`, taking the pixels to work in: each row moves over to make room for its filter byte
/// in the same memory, so a big sheet is not held twice (give it room for `h` bytes more, or it
/// grows once).
pub fn png_owned(w: usize, h: usize, mut rgba: Vec<u8>) -> Vec<u8> {
    let row = w * 4;
    rgba.resize((row + 1) * h, 0);
    for y in (0..h).rev() {
        rgba.copy_within(y * row..(y + 1) * row, y * (row + 1) + 1);
        rgba[y * (row + 1)] = 0; // no filter
    }
    png_rows(w, h, &rgba)
}

/// The PNG of rows that each start with their filter byte.
fn png_rows(w: usize, h: usize, raw: &[u8]) -> Vec<u8> {
    let mut z = vec![0x78, 0x01];
    z.extend(deflate(raw));
    z.extend(adler32(raw).to_be_bytes());
    let mut ihdr = Vec::new();
    ihdr.extend((w as u32).to_be_bytes());
    ihdr.extend((h as u32).to_be_bytes());
    ihdr.extend([8, 6, 0, 0, 0]);
    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    for (kind, body) in [(b"IHDR", ihdr), (b"IDAT", z), (b"IEND", Vec::new())] {
        out.extend((body.len() as u32).to_be_bytes());
        let mut chunk = kind.to_vec();
        chunk.extend(&body);
        out.extend(&chunk);
        out.extend(crc32(&chunk).to_be_bytes());
    }
    out
}

/// A frame as a PNG, enlarged `scale` times.
pub fn frame_png(f: &Frame, scale: usize) -> Vec<u8> {
    let (w, h, px) = rgba(f, scale);
    png(w, h, &px)
}

// ---- GIF ----

/// LZW for GIF (8-bit symbols, codes up to 12 bits), packed least significant bit first.
fn lzw(idx: &[u8]) -> Vec<u8> {
    let (clear, end) = (256u32, 257u32);
    let mut b = Bits { out: Vec::new(), acc: 0, n: 0 };
    // The dictionary as a flat table: child code of (prefix code, symbol), 0 for none (code 0 is
    // never a child, children start at 258). Reset clears only the rows in use.
    let mut dict: Vec<u16> = vec![0; 4096 * 256];
    let mut used: Vec<usize> = Vec::with_capacity(4096);
    let mut next = 258u32;
    let mut width = 9u32;
    b.put(clear, width);
    let mut cur: Option<u32> = None;
    for &s in idx {
        match cur {
            None => cur = Some(s as u32),
            Some(c) => match dict[(c as usize) << 8 | s as usize] {
                code if code != 0 => cur = Some(code as u32),
                _ => {
                    b.put(c, width);
                    if next < 4096 {
                        dict[(c as usize) << 8 | s as usize] = next as u16;
                        used.push((c as usize) << 8 | s as usize);
                        next += 1;
                        if next > (1 << width) && width < 12 {
                            width += 1;
                        }
                    } else {
                        b.put(clear, width);
                        for k in used.drain(..) {
                            dict[k] = 0;
                        }
                        next = 258;
                        width = 9;
                    }
                    cur = Some(s as u32);
                }
            },
        }
    }
    if let Some(c) = cur {
        b.put(c, width);
    }
    b.put(end, width);
    b.finish()
}

const CLEAR_INDEX: u8 = 255;

/// An animated GIF: each frame with its own exact colour table (up to 255 colours; a frame with
/// more keeps the first 255 and maps the rest to the nearest), empty pixels transparent, looping.
/// `ms` is each frame's duration; GIF counts in hundredths, at least 2. Frames with no empty pixel (a
/// scene) store only the part that changed since the one before.
pub fn gif(frames: &[(f64, Frame)], scale: usize) -> Vec<u8> {
    let (w, h) = (frames[0].1.w * scale, frames[0].1.h * scale);
    let mut out = b"GIF89a".to_vec();
    out.extend([w as u8, (w >> 8) as u8, h as u8, (h >> 8) as u8, 0, 0, 0]);
    out.extend(b"\x21\xff\x0bNETSCAPE2.0\x03\x01\x00\x00\x00");
    let whole = frames.iter().all(|(_, f)| f.w == frames[0].1.w && f.px.iter().all(|p| p.is_some()));
    for (i, (ms, f)) in frames.iter().enumerate() {
        let before = (whole && i > 0).then(|| &frames[i - 1].1);
        let same = |p: usize| before.map_or(false, |b| b.px[p] == f.px[p]);
        let [x0, y0, x1, y1] = before.map_or([0, 0, f.w, f.h], |_| changed(f, &same)).map(|v| v * scale);
        let mut table: Vec<Rgb> = Vec::new();
        let mut idx = Vec::with_capacity((x1 - x0) * (y1 - y0));
        for y in y0..y1 {
            for x in x0..x1 {
                let p = (y / scale) * f.w + x / scale;
                idx.push(match f.px[p].filter(|_| !same(p)) {
                    None => CLEAR_INDEX,
                    Some(c) => match table.iter().position(|t| *t == c) {
                        Some(k) => k as u8,
                        None if table.len() < 255 => {
                            table.push(c);
                            (table.len() - 1) as u8
                        }
                        None => nearest(&table, c),
                    },
                });
            }
        }
        let cs = ((ms / 10.0).round() as usize).max(2);
        // Disposal 2 (clear to transparent before the next frame) or 1 (leave it there), transparency on.
        let after = if whole { 1 } else { 2 };
        out.extend([0x21, 0xf9, 4, (after << 2) | 1, cs as u8, (cs >> 8) as u8, CLEAR_INDEX, 0]);
        out.push(0x2c);
        for v in [x0, y0, x1 - x0, y1 - y0] {
            out.extend((v as u16).to_le_bytes());
        }
        out.push(0x87);
        for k in 0..256 {
            out.extend(table.get(k).copied().unwrap_or([0, 0, 0]));
        }
        out.push(8);
        for ch in lzw(&idx).chunks(255) {
            out.push(ch.len() as u8);
            out.extend_from_slice(ch);
        }
        out.push(0);
    }
    out.push(0x3b);
    out
}

/// The box of a frame's pixels that are not the `same`, as `[x0, y0, x1, y1]`; one pixel when all are.
fn changed(f: &Frame, same: &dyn Fn(usize) -> bool) -> [usize; 4] {
    let at = (0..f.px.len()).filter(|p| !same(*p)).map(|p| (p % f.w, p / f.w));
    at.fold(None, |b: Option<[usize; 4]>, (x, y)| Some(b.map_or([x, y, x + 1, y + 1], |b| [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)]))).unwrap_or([0, 0, 1, 1])
}

fn nearest(table: &[Rgb], c: Rgb) -> u8 {
    let d = |t: &Rgb| (0..3).map(|i| (t[i] as i32 - c[i] as i32).pow(2)).sum::<i32>();
    table.iter().enumerate().min_by_key(|(_, t)| d(t)).map_or(0, |(k, _)| k as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal inflate for fixed-code blocks, to check `deflate` round-trips.
    fn inflate_fixed(z: &[u8]) -> Vec<u8> {
        let mut pos = 0usize;
        let bit = |pos: &mut usize| -> u32 {
            let v = (z[*pos / 8] >> (*pos % 8)) & 1;
            *pos += 1;
            v as u32
        };
        let bits = |pos: &mut usize, n: u32| -> u32 { (0..n).fold(0, |a, i| a | bit(pos) << i) };
        let mut out: Vec<u8> = Vec::new();
        // Blocks in the fixed code, and empty stored ones between them.
        loop {
            let last = bit(&mut pos) == 1;
            match bits(&mut pos, 2) {
                0 => {
                    pos = pos.div_ceil(8) * 8;
                    let n = bits(&mut pos, 16);
                    assert_eq!(bits(&mut pos, 16), !n & 0xffff);
                    for _ in 0..n {
                        out.push(bits(&mut pos, 8) as u8);
                    }
                }
                1 => fixed_block(z, &mut pos, &mut out),
                k => panic!("block type {}", k),
            }
            if last {
                return out;
            }
        }
    }

    fn fixed_block(z: &[u8], pos: &mut usize, out: &mut Vec<u8>) {
        let bit = |pos: &mut usize| -> u32 {
            let v = (z[*pos / 8] >> (*pos % 8)) & 1;
            *pos += 1;
            v as u32
        };
        let bits = |pos: &mut usize, n: u32| -> u32 { (0..n).fold(0, |a, i| a | bit(pos) << i) };
        let rev = |pos: &mut usize, n: u32| -> u32 { (0..n).fold(0, |a, _| a << 1 | bit(pos)) };
        let pos = pos;
        loop {
            let mut c = rev(pos, 7);
            let sym = if c <= 0x17 {
                c + 256
            } else {
                c = c << 1 | bit(pos);
                if (0x30..=0xbf).contains(&c) {
                    c - 0x30
                } else if (0xc0..=0xc7).contains(&c) {
                    c - 0xc0 + 280
                } else {
                    (c << 1 | bit(pos)) - 0x190 + 144
                }
            };
            if sym < 256 {
                out.push(sym as u8);
            } else if sym == 256 {
                return;
            } else {
                let li = (sym - 257) as usize;
                let len = LEN_BASE[li] + bits(pos, LEN_EXTRA[li]);
                let di = rev(pos, 5) as usize;
                let dist = DIST_BASE[di] + bits(pos, DIST_EXTRA[di]);
                for _ in 0..len {
                    out.push(out[out.len() - dist as usize]);
                }
            }
        }
    }

    #[test]
    fn a_png_written_in_place_is_the_same_png() {
        let (w, h) = (7, 5);
        let px: Vec<u8> = (0..w * h * 4).map(|i| (i * 37 % 251) as u8).collect();
        assert_eq!(super::png_owned(w, h, px.clone()), super::png(w, h, &px));
    }

    #[test]
    fn deflate_round_trips() {
        let mut data: Vec<u8> = (0..5000u32).map(|i| (i % 7 * 31 + i / 300) as u8).collect();
        data.extend(std::iter::repeat(9).take(1000));
        data.extend((0..=255u8).collect::<Vec<_>>());
        assert_eq!(inflate_fixed(&deflate(&data)), data);
        assert_eq!(inflate_fixed(&deflate(&[])), Vec::<u8>::new());
    }

    #[test]
    fn a_big_stream_is_deflated_in_pieces_that_join() {
        // Three and a half pieces of a picture-like pattern, repeating across piece ends.
        let n = PIECE * 7 / 2;
        let data: Vec<u8> = (0..n).map(|i| ((i / 4 % 97) as u8).wrapping_mul((i / 400 % 3) as u8 + 1)).collect();
        let z = deflate(&data);
        assert_eq!(inflate_fixed(&z), data);
        // The checksum joined from pieces is the one of the whole.
        assert_eq!(adler32(&data), adler32_one(&data));
        // Under a piece, one block as before.
        assert_eq!(deflate(&data[..1000]), deflate_part(&data[..1000], 0, 1000));
    }

    #[test]
    fn png_has_its_chunks() {
        let f = Frame { w: 2, h: 1, px: vec![Some([1, 2, 3]), None] };
        let p = frame_png(&f, 1);
        assert_eq!(&p[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert_eq!(&p[12..16], b"IHDR");
        assert_eq!(&p[p.len() - 8..p.len() - 4], b"IEND");
    }

    #[test]
    fn a_gif_with_no_empty_pixel_stores_what_changed() {
        let a = Frame { w: 4, h: 3, px: vec![Some([1, 2, 3]); 12] };
        let mut b = a.clone();
        b.px[6] = Some([9, 9, 9]);
        let g = gif(&[(100.0, a), (100.0, b)], 2);
        // The second picture is the one pixel at 2,1, enlarged, left over the first.
        let second = [0x21, 0xf9, 4, 5, 10, 0, CLEAR_INDEX, 0, 0x2c, 4, 0, 2, 0, 2, 0, 2, 0, 0x87, 9, 9, 9];
        assert!(g.windows(second.len()).any(|w| w == second));
    }

    #[test]
    fn gif_frames_keep_exact_colours() {
        let f = Frame { w: 2, h: 2, px: vec![Some([10, 20, 30]), None, Some([200, 1, 2]), Some([10, 20, 30])] };
        let g = gif(&[(100.0, f.clone()), (50.0, f)], 1);
        assert_eq!(&g[..6], b"GIF89a");
        assert_eq!(*g.last().unwrap(), 0x3b);
        let t = g.windows(3).position(|w| w == [10, 20, 30]).unwrap();
        assert_eq!(&g[t + 3..t + 6], &[200, 1, 2]);
    }
}
