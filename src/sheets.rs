use super::*;
use crate::model::{Cell, Stack};
use std::sync::Arc;

// A sequence is a run of rows in one style column. Static states get their
// own single-frame run, never an extra frame at the end of a looping effect.
pub struct Sheet {
    pub connections: Option<super::connections::Connections>,
    pub slopes: Option<[usize; 4]>,
    strip: Option<Vec<(u32, u32, u32)>>,
    horizontal: bool,
    cols: u32,
    runs: Vec<(u32, u32)>,
    width: u32,
    height: u32,
    xs: Vec<u32>,
    ys: Vec<u32>,
}

// Unknown multi-tile strips: only infer an axis for regular 18px tiles
// with transparent gutters and a repeated, partially changing foreground.
fn infer(img: &RgbaImage) -> Option<(u32, u32, u32, bool)> {
    let (w, h) = img.dimensions();
    let horizontal = w > h;
    let (long, short) = if horizontal { (w, h) } else { (h, w) };
    if !(34..=108).contains(&short)
        || long < 106
        || ![w, h].iter().all(|d| matches!(d % 18, 0 | 16))
    {
        return None;
    }
    if img
        .enumerate_pixels()
        .any(|(x, y, p)| p[3] != 0 && (x % 18 >= 16 || y % 18 >= 16))
    {
        return None;
    }
    let sample = |x, y| if horizontal { img[(x, y)] } else { img[(y, x)] };
    for pitch in (36..=108u32).step_by(18) {
        let n = long.div_ceil(pitch);
        if !(3..=32).contains(&n) || n * pitch - long > 2 {
            continue;
        }
        if (1..n).all(|i| {
            let (mut visible, mut same, mut changed) = (0, 0, 0);
            for y in 0..short {
                for x in 0..pitch - 2 {
                    let a = sample(x, y);
                    let b = sample(x + i * pitch, y);
                    if a[3] != 0 || b[3] != 0 {
                        visible += 1;
                        if a == b {
                            same += 1;
                        } else {
                            changed += 1;
                        }
                    }
                }
            }
            visible >= 128 && same * 100 >= visible * 65 && changed >= 4
        }) {
            let side = short.div_ceil(18) * 18;
            return Some(if horizontal {
                (pitch, side, n, true)
            } else {
                (side, pitch, n, false)
            });
        }
    }
    None
}
impl Sheet {
    fn special(w: u32, h: u32, width: u32, height: u32, strip: Vec<(u32, u32, u32)>) -> Self {
        Self {
            connections: None,
            slopes: None,
            strip: Some(strip),
            horizontal: false,
            cols: 1,
            runs: vec![],
            width,
            height,
            xs: (0..w).collect(),
            ys: (0..h).collect(),
        }
    }
    pub fn detect(key: &Path, img: &RgbaImage) -> Option<Self> {
        if key.components().count() != 1 {
            return None;
        }
        let stem = key.file_stem()?.to_str()?;
        let name = super::base_name(stem).unwrap_or(stem);
        let (w, h) = img.dimensions();
        if let Some(chart) = super::connections::Connections::detect(name, w, h) {
            let mut s = Self::special(w, h, chart.side, chart.side, vec![]);
            s.strip = None;
            s.connections = Some(chart);
            return Some(s);
        }
        // A liquid has one body tile and a horizontal run of surface frames.
        // A slope has four orientations, not a four-frame animation.
        if name.starts_with("Liquid_") && w == 306 && matches!(h, 16 | 72) {
            let mut runs = vec![];
            let pitch = if h == 72 { 36 } else { 18 };
            for row in 0..h.div_ceil(pitch) {
                runs.push((18, row * pitch, 16));
                runs.push((0, row * pitch, 1));
            }
            return Some(Self::special(w, h, 16, pitch - 2, runs));
        }
        if name.starts_with("LiquidSlope_") && (w, h) == (72, 16) {
            let mut s = Self::special(w, h, 16, 16, (0..4).map(|x| (x * 18, 0, 1)).collect());
            // Face the opaque side of each slope towards the centre of the preview.
            let mut order = [usize::MAX; 4];
            for i in 0..4 {
                let (mut dx, mut dy) = (0, 0);
                for y in 0..16 {
                    for x in 0..16 {
                        if img[(18 * i + x, y)][3] > 0 {
                            dx += x as i32 * 2 - 15;
                            dy += y as i32 * 2 - 15;
                        }
                    }
                }
                order[usize::from(dx < 0) + 2 * usize::from(dy < 0)] = i as usize;
            }
            s.slopes = Some(if order.contains(&usize::MAX) {
                [2, 3, 0, 1]
            } else {
                order
            });
            return Some(s);
        }
        if name.starts_with("Waterfall_") {
            return match (w, h) {
                (512, 40 | 124) => Some(Self::special(
                    w,
                    h,
                    32,
                    40,
                    (0..h.div_ceil(42)).map(|y| (0, 42 * y, 16)).collect(),
                )),
                (142 | 144, 18) => Some(Self::special(w, h, 16, 18, vec![(0, 0, 8)])),
                _ => None,
            };
        }
        if stem == "Glow_267" && (w, h) == (36, 1296) {
            return Self::objects(w, h, 36, 36, 36, 0, 0, false);
        }
        let id = name.strip_prefix("Tiles_")?.parse::<u32>().ok()?;

        // Tile ID, object pitch, animation length, static row before/after.
        // The last two pixels of a sheet may be omitted by the exporter.
        let mut horizontal = false;
        let (pw, ph, count, before, after) = match id {
            // Cages: different-sized terrariums have different row heights.
            275..=281
            | 296
            | 297
            | 309
            | 358
            | 359
            | 413
            | 414
            | 542
            | 550
            | 551
            | 553
            | 554
            | 558
            | 559
            | 599..=612
            | 632
            | 640
            | 643..=645
            | 710
                if w % 108 == 0 && h % 54 == 0 =>
            {
                (108, 54, h / 54, 0, 0)
            }
            285
            | 286
            | 298
            | 310
            | 339
            | 361..=364
            | 391..=394
            | 532
            | 533
            | 538
            | 544
            | 555
            | 556
            | 582
            | 619
            | 629
                if w == 54 && h % 36 == 0 =>
            {
                (54, 36, h / 36, 0, 0)
            }
            282 | 288..=295 | 360 | 505 | 521..=527 | 543 | 568..=570 | 580 | 598 | 620
                if w == 36 && h % 36 == 0 =>
            {
                (36, 36, h / 36, 0, 0)
            }
            12 | 639 => (36, 36, 11, 0, 0),
            133 => (54, 38, 6, 0, 0),
            217 => (54, 36, 5, 0, 0),
            218 => (54, 36, 2, 0, 0),
            220 => (54, 54, 4, 0, 0),
            231 | 300 => (54, 54, 7, 0, 0),
            243 => (54, 54, 6, 0, 0),
            247 | 301 | 308 | 354 => (54, 54, 8, 0, 0),
            270 | 271 | 581 | 660 if h == 36 && matches!(w, 90 | 108) => {
                horizontal = true;
                (18, 36, w / 18, 0, 0)
            }
            305 | 306 => (54, 54, 12, 0, 0),
            307 => (54, 54, 2, 0, 0),
            377 => (54, 38, 4, 0, 0),
            390 => (18, 36, 7, 0, 0),
            405 if (w, h) == (108, 306) => (54, 38, 8, 0, 0),
            410 => (36, 56, 8, 1, 0),
            480 | 509 | 657 => (36, 54, 8, 1, 0),
            564 => (36, 36, 1, 0, 0),
            592 => (36, 54, 8, 0, 0),
            642 => (54, 54, 6, 0, 0),
            215 => (54, 36, 8, 0, 1),      // Campfires
            207 => (36, 72, 6, 1, 0),      // Water fountains
            17 | 77 => (54, 38, 12, 0, 0), // Furnaces, 16 + 18 high
            35 => (36, 36, 9, 0, 0),
            219 => (54, 54, 10, 0, 0),
            228 => (54, 54, 3, 0, 0),
            238 => (36, 36, 4, 0, 0),

            299 => (54, 36, 20, 0, 0),
            302 => (54, 54, 4, 0, 0),
            303 => (54, 54, 5, 0, 0),
            316..=318 => (36, 36, 10, 0, 0),
            355 => (54, 54, 8, 0, 0),
            455 => (54, 54, 6, 1, 0),
            // Static furniture: select styles without playing them as frames.
            55 | 142 | 143 | 287 | 319 | 444 => (36, 36, 1, 0, 0),
            86 | 237 => (54, 36, 1, 0, 0),
            94 | 97 | 98 | 99 | 125 | 445 => (36, 36, 1, 0, 0),
            304 | 283 => (54, 54, 1, 0, 0),
            245 => (36, 54, 1, 0, 0),
            246 => (54, 36, 1, 0, 0),

            _ => {
                let (pw, ph, n, across) = infer(img)?;
                horizontal = across;
                (pw, ph, n, 0, 0)
            }
        };
        Self::objects(w, h, pw, ph, count, before, after, horizontal)
    }
    #[allow(clippy::too_many_arguments)]
    fn objects(
        w: u32,
        h: u32,
        pw: u32,
        ph: u32,
        count: u32,
        before: u32,
        after: u32,
        horizontal: bool,
    ) -> Option<Self> {
        let rows = if ph == 38 && h == 306 {
            8
        } else {
            h.div_ceil(ph)
        };
        let cols = w.div_ceil(pw);
        if cols == 0
            || rows == 0
            || !matches!(cols * pw - w, 0 | 2)
            || !matches!((rows * ph).abs_diff(h), 0 | 2)
            || (count > 1 && (if horizontal { cols } else { rows }) != count + before + after)
        {
            return None;
        }
        let mut runs = vec![(before, count)];
        if count == 1 {
            runs.extend((1..rows).map(|y| (y, 1)))
        }
        if before != 0 {
            runs.push((0, 1))
        }
        if after != 0 {
            runs.push((count, 1))
        }
        // Stable partition each axis. Keep even non-transparent padding in
        // the unused tail so the inverse is lossless for every layer.
        let axis = |len: u32, pitch: u32| {
            let gap = |i: u32| {
                let a = i % pitch;
                a >= pitch - 2 || (a < pitch - 4 && a % 18 >= 16)
            };
            (0..len)
                .filter(|&i| !gap(i))
                .chain((0..len).filter(|&i| gap(i)))
                .collect()
        };
        Some(Self {
            connections: None,
            slopes: None,
            strip: None,
            horizontal,
            cols: if horizontal { rows } else { cols },
            runs,
            width: pw / 18 * 16,
            height: ph - 2 * (ph / 18),
            xs: axis(w, pw),
            ys: axis(h, ph),
        })
    }
    pub fn variants(&self) -> usize {
        if let Some(c) = &self.connections {
            return c.variants();
        }
        if let Some(r) = &self.strip {
            return r.len();
        }
        self.cols as usize * self.runs.len()
    }
    pub fn layout(&self, v: usize) -> (u32, u32, u32) {
        if let Some(c) = &self.connections {
            let cell = c.cell(v, 0);
            return (cell.w, cell.h, c.frames);
        }
        if let Some(r) = &self.strip {
            return (self.width, self.height, r[v].2);
        }
        (self.width, self.height, self.runs[v / self.cols as usize].1)
    }
    pub fn cell(&self, v: usize, i: u32) -> Cell {
        if let Some(c) = &self.connections {
            return c.cell(v, i);
        }
        let (w, h, _) = self.layout(v);
        if let Some(r) = &self.strip {
            let (x, y, _) = r[v];
            return Cell {
                x: x + i * (if w == 16 { 18 } else { w }),
                y,
                w,
                h,
            };
        }
        if self.horizontal {
            return Cell {
                x: i * w,
                y: v as u32 * h,
                w,
                h,
            };
        }
        Cell {
            x: v as u32 % self.cols * w,
            y: (self.runs[v / self.cols as usize].0 + i) * h,
            w,
            h,
        }
    }
    fn remap(&self, src: &[u8], pack: bool) -> Vec<u8> {
        let mut out = vec![0; src.len()];
        let w = self.xs.len();
        if let Some(chart) = &self.connections {
            let side = chart.side as usize;
            let pitch = side + side / 8;
            // Leave padding in the tail, including hidden RGB from user layers.
            let mut next = 0;
            for y in 0..self.ys.len() {
                for x in 0..w {
                    if x % pitch >= side || y % pitch >= side {
                        let dest_y = chart.frames as usize * chart.rows as usize * side;
                        let end = chart.cols as usize * side;
                        let tail = (w - end) * dest_y;
                        let index = if next < tail {
                            next / (w - end) * w + end + next % (w - end)
                        } else {
                            dest_y * w + next - tail
                        };
                        next += 1;
                        let (a, b) = ((y * w + x) * 4, index * 4);
                        let (from, to) = if pack { (a, b) } else { (b, a) };
                        out[to..to + 4].copy_from_slice(&src[from..from + 4]);
                    }
                }
            }
            for y in 0..chart.rows * chart.frames {
                for x in 0..chart.cols {
                    let (a, b) = chart.raw_tile(x, y);
                    for row in 0..side {
                        let raw = ((b as usize * pitch + row) * w + a as usize * pitch) * 4;
                        let compact = ((y as usize * side + row) * w + x as usize * side) * 4;
                        let (from, to) = if pack { (raw, compact) } else { (compact, raw) };
                        out[to..to + side * 4].copy_from_slice(&src[from..from + side * 4]);
                    }
                }
            }
            return out;
        }
        for (y, &b) in self.ys.iter().enumerate() {
            for (x, &a) in self.xs.iter().enumerate() {
                let raw = (b as usize * w + a as usize) * 4;
                let packed = (y * w + x) * 4;
                let (from, to) = if pack { (raw, packed) } else { (packed, raw) };
                out[to..to + 4].copy_from_slice(&src[from..from + 4]);
            }
        }
        out
    }
    pub fn stack(&self, s: &mut Stack, pack: bool) {
        if self.strip.is_some() {
            return;
        }
        for l in &mut s.layers {
            l.bytes = Arc::new(self.remap(&l.bytes, pack));
        }
    }
    pub fn image(&self, img: &mut RgbaImage, pack: bool) {
        if self.strip.is_some() {
            return;
        }
        *img =
            RgbaImage::from_raw(img.width(), img.height(), self.remap(img.as_raw(), pack)).unwrap();
    }
}
