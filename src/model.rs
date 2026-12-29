use crate::i18n::tr;
use anyhow::{ensure, Result};
use image::{Pixel, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path, sync::Arc};
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub opacity: u8,
    pub bytes: Arc<Vec<u8>>,
}
impl Layer {
    pub fn new(name: &str, data: Vec<u8>) -> Self {
        Self {
            name: name.into(),
            visible: true,
            locked: false,
            opacity: 255,
            bytes: Arc::new(data),
        }
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Stack {
    pub layers: Vec<Layer>,
    pub active: usize,
    pub w: u32,
    pub h: u32,
}
impl Stack {
    pub fn new(img: RgbaImage) -> Self {
        let (w, h) = img.dimensions();
        Self {
            w,
            h,
            active: 0,
            layers: vec![Layer::new("Base", img.into_raw())],
        }
    }
    pub fn preview(&self, x: u32, y: u32, ink: [u8; 4]) -> [u8; 4] {
        let mut out = Rgba([0; 4]);
        let offset = ((y * self.w + x) * 4) as usize;
        for (i, l) in self.layers.iter().enumerate() {
            if !l.visible {
                continue;
            }
            let p = if i == self.active {
                &ink[..]
            } else {
                &l.bytes[offset..offset + 4]
            };
            let a = ((p[3] as u16 * l.opacity as u16 + 127) / 255) as u8;
            if a > 0 {
                out.blend(&Rgba([p[0], p[1], p[2], a]))
            }
        }
        out.0
    }
    pub fn composite(&self) -> RgbaImage {
        let mut out = RgbaImage::new(self.w, self.h);
        for layer in self.layers.iter().filter(|l| l.visible) {
            for (dst, p) in out.pixels_mut().zip(layer.bytes.chunks_exact(4)) {
                let a = ((p[3] as u16 * layer.opacity as u16 + 127) / 255) as u8;
                if a != 0 {
                    dst.blend(&Rgba([p[0], p[1], p[2], a]))
                }
            }
        }
        out
    }
    #[cfg(test)]
    pub fn block(&mut self, x: u32, y: u32, step: u32, color: [u8; 4], fill: bool) {
        self.paint_cell(
            Cell {
                x: 0,
                y: 0,
                w: self.w,
                h: self.h,
            },
            x,
            y,
            step,
            color,
            fill,
        )
    }
    pub fn paint_cell(
        &mut self,
        cell: Cell,
        x: u32,
        y: u32,
        step: u32,
        color: [u8; 4],
        fill: bool,
    ) {
        if x >= cell.w || y >= cell.h {
            return;
        }
        let x = cell.x + x / step * step;
        let y = cell.y + y / step * step;
        let (left, top, right, bottom) = (
            cell.x as usize,
            cell.y as usize,
            (cell.x + cell.w) as usize,
            (cell.y + cell.h) as usize,
        );
        let l = &mut self.layers[self.active];
        if l.locked || !l.visible || x >= self.w || y >= self.h {
            return;
        }
        let w = self.w as usize;
        let step = step as usize;
        let i = y as usize * w + x as usize;
        let buf = Arc::make_mut(&mut l.bytes);
        let old: [u8; 4] = buf[i * 4..i * 4 + 4].try_into().unwrap();
        // Single-cell writes from the brush and tolerance fill need no heap queue.
        let mut pending = Vec::new();
        let mut first = Some(i);
        while let Some(k) = first.take().or_else(|| pending.pop()) {
            if buf[k * 4..k * 4 + 4] != old {
                continue;
            }
            for j in k / w..(k / w + step).min(bottom) {
                for u in k % w..(k % w + step).min(right) {
                    let offset = 4 * (j * w + u);
                    buf[offset..offset + 4].copy_from_slice(&color);
                }
            }
            if fill && old != color {
                let stride = w * step;
                if k >= top * w + stride {
                    pending.push(k - stride)
                }
                if k + stride < bottom * w {
                    pending.push(k + stride)
                }
                if k % w >= left + step {
                    pending.push(k - step)
                }
                if k % w + step < right {
                    pending.push(k + step)
                }
            }
        }
    }
    #[cfg(test)]
    pub fn paint(&mut self, x: u32, y: u32, color: [u8; 4], fill: bool) {
        self.block(x, y, 1, color, fill)
    }
    pub fn restore(path: &Path, img: RgbaImage) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::new(img));
        }
        let s: Self = bincode::deserialize(&fs::read(path)?)?;
        ensure!(
            (s.w, s.h) == img.dimensions()
                && s.active < s.layers.len()
                && s.layers.iter().all(|l| l.bytes.len() == img.as_raw().len()),
            tr("Capas dañadas")
        );
        ensure!(
            s.composite() == img,
            tr("PNG modificado externamente. Respalda las capas antes de importar el PNG.")
        );
        Ok(s)
    }
    pub fn save(&self, path: &Path, png: &Path) -> Result<()> {
        let mut bytes = std::io::Cursor::new(Vec::new());
        self.composite()
            .write_to(&mut bytes, image::ImageFormat::Png)?;
        let old = fs::read(path).ok();
        atomic(path, &bincode::serialize(self)?)?;
        if let Err(err) = atomic(png, bytes.get_ref()) {
            if let Some(b) = old {
                atomic(path, &b)?
            } else {
                fs::remove_file(path)?
            }
            return Err(err);
        }
        Ok(())
    }
}
pub fn atomic(path: &Path, data: &[u8]) -> Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    fs::write(&tmp, data)?;
    fs::rename(tmp, path)?;
    Ok(())
}
#[test]
fn layers() {
    let mut s = Stack::new(RgbaImage::new(4, 4));
    s.paint(0, 0, [255, 0, 0, 255], true);
    let before = s.clone();
    s.layers.push(Layer::new("Ink", vec![0; 64]));
    s.active = 1;
    s.paint(1, 1, [0, 0, 255, 255], false);
    s.layers[1].opacity = 128;
    assert_eq!(s.composite()[(1, 1)][2], 128);
    s.layers[1].visible = false;
    assert_eq!(s.composite(), before.composite());
    s.layers[1].visible = true;
    s.layers[1].locked = true;
    let snap = s.clone();
    s.paint(0, 0, [0; 4], true);
    assert!(snap == s);
    let dir = std::env::temp_dir().join(format!("terra-test-{}", std::process::id()));
    let p = dir.join("a.ts");
    let png = dir.join("a.png");
    s.save(&p, &png).unwrap();
    s.save(&p, &png).unwrap();
    assert!(Stack::restore(&p, image::open(&png).unwrap().into_rgba8()).unwrap() == s);
    fs::remove_file(p).unwrap();
    fs::remove_file(png).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn aligned_brush() {
    let mut s = Stack::new(RgbaImage::new(5, 5));
    let count = |s: &Stack| s.composite().pixels().filter(|p| p[3] > 0).count();
    s.block(3, 1, 2, [255; 4], false);
    assert_eq!(count(&s), 4);
    assert_eq!(s.composite()[(2, 0)][3], 255);
    s.block(2, 0, 2, [0; 4], false);
    assert_eq!(count(&s), 0);
    s.block(4, 4, 2, [255; 4], false);
    assert_eq!(count(&s), 1);
    s.block(1, 1, 1, [255; 4], false);
    assert_eq!(count(&s), 2);
    s.block(0, 0, 2, [255; 4], true);
    assert_eq!(count(&s), 25);
}

#[test]
fn hover_matches_paint() {
    let mut stack = Stack::new(RgbaImage::new(4, 4));
    stack.layers.push(Layer::new("Top", vec![120; 64]));
    stack.layers[0].opacity = 140;
    let before = stack.clone();
    let color = [240, 60, 180, 180];
    let preview = stack.preview(1, 1, color);
    assert!(before == stack);
    stack.block(1, 1, 2, color, false);
    assert_eq!(preview, stack.composite()[(1, 1)].0);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}
#[test]
fn isolated_fill() {
    let mut s = Stack::new(RgbaImage::new(12, 12));
    let c = Cell {
        x: 3,
        y: 3,
        w: 3,
        h: 3,
    };
    s.paint_cell(c, 2, 2, 2, [255; 4], true);
    for (x, y, p) in s.composite().enumerate_pixels() {
        assert_eq!(p[3] > 0, (3..6).contains(&x) && (3..6).contains(&y));
    }
}
