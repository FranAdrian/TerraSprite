use super::*;
use crate::model::Cell;

// Coordinates in Terraria's connection chart. West/east faces, corners and the
// interior are not adjacent in the file. Move nine unique cells together in
// memory, keeping a reverse lookup for every other slot (including empty ones).
const PATCH: [(u32, u32); 9] = [
    (0, 3),
    (1, 0),
    (1, 3),
    (0, 0),
    (1, 1),
    (4, 0),
    (0, 4),
    (1, 2),
    (1, 4),
];
pub struct Connections {
    pub cols: u32,
    pub rows: u32,
    pub side: u32,
    pub frames: u32,
    order: Vec<usize>,
    inverse: Vec<usize>,
}
impl Connections {
    pub fn detect(name: &str, w: u32, h: u32) -> Option<Self> {
        let (kind, id) = name.split_once('_')?;
        let id = id.parse::<u32>().ok()?;
        let (side, frames) = match (kind, id, w, h) {
            (
                "Wall",
                136 | 137 | 168 | 169 | 172 | 226 | 227 | 242 | 243 | 347 | 357 | 365,
                468,
                1440,
            ) => (32, 8),
            ("Wall", 144, 468, 1620) => (32, 9),
            ("Wall", _, 468, 180 | 252) => (32, 1),
            ("Tiles", 326..=329 | 345 | 458 | 459 | 507 | 508 | 708 | 748, 234, 720) => (16, 8),
            ("Tiles", 336 | 340..=344, 234, 360) => (16, 4),
            ("Tiles", 739, 324, 360) => (16, 4),
            ("Tiles", _, 288, 270 | 396) => (16, 1),
            ("Tiles", _, 234 | 324, 90) => (16, 1),
            _ => return None,
        };
        let pitch = side + side / 8;
        let cols = w / pitch;
        let rows = h / pitch / frames;
        let mut order: Vec<_> = (0..(cols * rows) as usize).collect();
        for (i, (x, y)) in PATCH.into_iter().enumerate() {
            let src = order
                .iter()
                .position(|slot| *slot == (y * cols + x) as usize)?;
            order.swap(src, i / 3 * cols as usize + i % 3);
        }
        let mut inverse = vec![0; order.len()];
        for (dest, &src) in order.iter().enumerate() {
            inverse[src] = dest;
        }
        Some(Self {
            cols,
            rows,
            side,
            frames,
            order,
            inverse,
        })
    }
    pub fn variants(&self) -> usize {
        self.order.len() + 1
    }
    pub fn cell(&self, v: usize, frame: u32) -> Cell {
        let index = if v == 0 {
            0
        } else {
            self.inverse[v - 1] as u32
        };
        let size = if v == 0 { 3 * self.side } else { self.side };
        Cell {
            x: index % self.cols * self.side,
            y: (index / self.cols + self.rows * frame) * self.side,
            w: size,
            h: size,
        }
    }
    pub fn raw_tile(&self, x: u32, y: u32) -> (u32, u32) {
        let idx = self.order[((y % self.rows) * self.cols + x) as usize] as u32;
        (idx % self.cols, y / self.rows * self.rows + idx / self.cols)
    }
    pub fn extent(&self) -> u32 {
        self.side + 32
    }
    // Wall graphics overlap by eight pixels on each edge. The canvas keeps
    // all 32 pixels editable; only the joined preview uses a 16px advance.
    pub fn parts(&self, v: usize, frame: u32) -> Vec<(Cell, u32, u32)> {
        let selected = v.saturating_sub(1) as u32;
        let (x, y) = (selected % self.cols, selected / self.cols);
        // Ends and isolated pieces must not be surrounded by solid neighbours.
        if v != 0 {
            let at = |a, b| self.cell((b * self.cols + a + 1u32) as usize, frame);
            let selected = self.cell(v, frame);
            match (x, y) {
                (9..=11, 3) => return vec![(selected, 16, 16)],
                (6..=8, 0 | 3) | (5, 0..=2) => {
                    let mut parts = vec![
                        (at(6u32, 0u32), 16, 0),
                        (at(5, 0), 16, 16),
                        (at(6, 3), 16, 32),
                    ];
                    parts[match (x, y) {
                        (5, _) => 1,
                        (_, 0) => 0,
                        _ => 2,
                    }]
                    .0 = selected;
                    return parts;
                }
                (9 | 12, 0..=2) | (6..=8, 4) => {
                    let mut parts =
                        vec![(at(9, 0), 0, 16), (at(6, 4), 16, 16), (at(12, 0), 32, 16)];
                    parts[match x {
                        9 => 0,
                        12 => 2,
                        _ => 1,
                    }]
                    .0 = selected;
                    return parts;
                }
                _ => {}
            }
        }
        let target = match (x, y) {
            (0 | 2 | 4, 3) => 0,
            (1..=3, 0) => 1,
            (1 | 3 | 5, 3) => 2,
            (0, 0..=2) => 3,
            (4, 0..=2) => 5,
            (0 | 2 | 4, 4) => 6,
            (1..=3, 2) => 7,
            (1 | 3 | 5, 4) => 8,
            _ => 4,
        };
        (0..9)
            .map(|i| {
                let (a, b) = PATCH[i];
                let slot = if v > 0 && i == target {
                    v
                } else {
                    (b * self.cols + a + 1) as usize
                };
                (self.cell(slot, frame), i as u32 % 3 * 16, i as u32 / 3 * 16)
            })
            .collect()
    }
    pub fn atlas(&self, img: &RgbaImage, dimensions: (u32, u32)) -> Atlas {
        let size = self.extent();
        let cols = (self.frames as f32).sqrt().ceil() as u32;
        let rows = self.frames.div_ceil(cols);
        let mut out = RgbaImage::new(size * cols, size * rows);
        for f in 0..self.frames {
            for (c, x, y) in self.parts(0, f) {
                let tile = imageops::crop_imm(img, c.x, c.y, c.w, c.h);
                imageops::overlay(
                    &mut out,
                    &*tile,
                    (f % cols * size + x) as i64,
                    (f / cols * size + y) as i64,
                );
            }
        }
        Atlas {
            cover: 0,
            dimensions,
            image: library::image_data(&out),
            count: self.frames as usize,
            cols: cols as usize,
            rows: rows as usize,
        }
    }
}
