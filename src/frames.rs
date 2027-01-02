use super::*;
#[path = "companions.rs"]
mod companions;
#[path = "connections.rs"]
mod connections;
#[path = "frame_data.rs"]
mod data;
pub use companions::{base_name, Companion, CompanionView};

#[path = "sheets.rs"]
mod sheets;
use image::imageops::{self, FilterType};
pub use sheets::Sheet;
pub fn related(key: &Path, other: &Path) -> bool {
    let Some(a) = key.file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    let Some(b) = other.file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    base_name(a) == Some(b)
        || base_name(b) == Some(a)
        || matches!(
            (a, b),
            ("Tiles_564", "Glow_267") | ("Glow_267", "Tiles_564")
        )
        || (b.starts_with("CageTop_") && a.starts_with("Tiles_"))
}
// Rune walls play forwards then backwards; the endpoint is not repeated.
pub fn playback(key: &Path, frames: u32, tick: u32) -> (u32, bool) {
    if key == Path::new("Wall_144.xnb") && frames == 9 {
        let phase = tick % 16;
        (phase.min(16 - phase), phase >= 8)
    } else {
        (tick % frames, false)
    }
}
pub struct Atlas {
    pub dimensions: (u32, u32),
    pub image: ColorImage,
    pub count: usize,
    pub cover: usize,
    pub cols: usize,
    pub rows: usize,
}
// Require regular gutters and similar silhouettes, not just a wide image.
// Compare with the first cell so unrelated parts cannot chain together.
fn grid(img: &RgbaImage) -> Option<(u32, u32, u32)> {
    let (w, h) = img.dimensions();
    if w < 16 || h < 8 || h > 2 * w {
        return None;
    }
    let mut xs = vec![false; w as usize];
    let mut ys = vec![false; h as usize];
    for (x, y, p) in img.enumerate_pixels() {
        if p[3] != 0 {
            xs[x as usize] = true;
            ys[y as usize] = true;
        }
    }
    let pitches = |axis: &[bool]| {
        let len = axis.len() as u32;
        (2..=64.min(len / 8))
            .rev()
            .filter_map(|n| {
                let d = len.div_ceil(n);
                (d % 2 == 0
                    && d * n - len <= 2
                    && (1..n).all(|i| {
                        let k = (i * d) as usize;
                        !axis[k - 2..k].contains(&true) || !axis[k..k + 2].contains(&true)
                    }))
                .then_some((n, d))
            })
            .collect::<Vec<_>>()
    };
    let cols = pitches(&xs);
    if cols.is_empty() {
        return None;
    }
    let mut rows = pitches(&ys);
    rows.push((1, h));
    for (nx, dx) in cols {
        for &(ny, dy) in &rows {
            if nx * ny > 128 || dx > dy * 3 || dy > dx * 3 {
                continue;
            }
            let compatible = (1..nx * ny).all(|i| {
                let (x0, y0) = (i % nx * dx, i / nx * dy);
                let (mut union, mut common) = (0, 0);
                for y in 0..dy.min(h - y0) {
                    for x in 0..dx.min(w - x0) {
                        let a = img[(x, y)][3] != 0;
                        let b = img[(x + x0, y + y0)][3] != 0;
                        union += u32::from(a || b);
                        common += u32::from(a && b);
                    }
                }
                common >= 12 && common * 2 >= union
            });
            if compatible {
                return Some((dx, dy, nx * ny));
            }
        }
    }
    None
}
#[cfg(test)]
fn layout(key: &Path, img: &RgbaImage) -> (u32, u32, u32) {
    resolve(key, img, Sheet::detect(key, img).as_ref())
}
pub fn resolve(key: &Path, img: &RgbaImage, sheet: Option<&Sheet>) -> (u32, u32, u32) {
    if let Some(sheet) = sheet {
        return sheet.layout(0);
    }
    let (w, h) = img.dimensions();
    let stem = key.file_stem().and_then(|n| n.to_str()).unwrap_or("");
    let name = base_name(stem).unwrap_or(stem);
    if key.components().count() == 1 {
        if name.starts_with("Moon_") && (w, h) == (50, 400) {
            return (50, 50, 8);
        }
        if name.starts_with("Wings_") {
            let count = match (w, h) {
                (120, 1034) => 11,
                (86, 434) | (70, 210) => 7,
                (86, 372) => 6,
                (80, 420) => 7,
                (86, 1204) => 14,
                (90, 512) | (86, 496) => 8,
                _ => 0,
            };
            if count != 0 {
                return (w, h / count, count);
            }
        }
        if let Some((kind, id)) = name.split_once('_') {
            let table = match kind {
                "NPC" => data::NPC,
                "Projectile" => data::PROJECTILE,
                _ => &[],
            };
            if let Ok(id) = id.parse::<u16>() {
                if let Ok(index) = table.binary_search_by_key(&id, |row| row.0) {
                    let (_, iw, ih, n) = table[index];
                    if (w, h) == (iw.into(), ih.into()) {
                        return (w, h / u32::from(n), n.into());
                    }
                }
            }
        }
        match (name, w, h) {
            ("Projectile_824" | "Projectile_839" | "Projectile_840", 456, 78) => {
                return (114, 78, 4)
            }
            ("Projectile_826", 336, 80) => return (112, 80, 3),
            ("Projectile_908", 288, 28) => return (24, 28, 12),
            ("Projectile_316", 20, 62) => return (20, 16, 4),
            ("Projectile_1092", 240, 360) => return (40, 40, 54),
            _ => {}
        }
    }

    let equipment = ["Acc_", "Armor_", "Player_", "Female_"]
        .iter()
        .any(|s| name.starts_with(s));
    if equipment && (w == 360 || w == 358) && (h == 224 || h == 222) {
        return (40, 56, 36);
    }
    if equipment && (w == 40 || w == 38) && (h == 1120 || h == 1118) {
        return (40, 56, 20);
    }
    if w == 40 && h == 1456 {
        return (40, 56, 26);
    }
    if name.starts_with("Wings_") && h % 4 == 0 {
        return (w, h / 4, 4);
    }
    if name.starts_with("Tiles_") || name.starts_with("Wall_") || name.starts_with("Background_") {
        return (w, h, 1);
    }
    let animated = [
        "NPC_",
        "Projectile_",
        "Item_",
        "Gore_",
        "Extra_",
        "Mount_",
        "Buff_",
    ]
    .iter()
    .any(|s| name.starts_with(s))
        || key.starts_with("TownNPCs");
    if animated {
        if let Some(cells) = grid(img) {
            return cells;
        }
    }
    if h < 16 || (!animated && h < 2 * w) {
        return (w, h, 1);
    }
    let mut prefix = vec![0u32];
    for mut row in img.rows() {
        prefix.push(prefix.last().unwrap() + u32::from(row.any(|p| p[3] != 0)))
    }
    let occupied = |a: u32, b: u32| prefix[b.min(h) as usize] - prefix[a as usize];
    for n in (2..=64.min(h / 8)).rev() {
        let stride = h.div_ceil(n);
        if stride * n - h > 2 || stride % 2 != 0 || stride * 4 < w || stride > w * 4 {
            continue;
        }
        if !animated && n < 3 {
            continue;
        }
        if !(1..n).all(|i| {
            let y = i * stride;
            occupied(y - 2, y) == 0 || occupied(y, y + 2) == 0
        }) {
            continue;
        }
        let heights: Vec<_> = (0..n)
            .map(|i| occupied(i * stride, (i + 1) * stride))
            .collect();
        let max = *heights.iter().max().unwrap();
        if max < 4 || heights.iter().any(|v| v * 3 < max) {
            continue;
        }
        return (w, stride, n);
    }
    (w, h, 1)
}
pub fn make(key: &Path, img: RgbaImage) -> Atlas {
    make_from(key, img, None)
}
pub fn make_from(key: &Path, mut img: RgbaImage, original: Option<&RgbaImage>) -> Atlas {
    let dimensions = img.dimensions();
    let source = original
        .filter(|im| im.dimensions() == dimensions)
        .unwrap_or(&img);
    let sheet = Sheet::detect(key, source);
    let (w, h, n) = resolve(key, source, sheet.as_ref());
    if let Some(s) = &sheet {
        s.image(&mut img, true);
        if let Some(slopes) = s.slopes {
            let mut out = RgbaImage::new(32, 32);
            for (i, v) in slopes.into_iter().enumerate() {
                let c = s.cell(v, 0);
                imageops::replace(
                    &mut out,
                    &*imageops::crop_imm(&img, c.x, c.y, c.w, c.h),
                    i as i64 % 2 * 16,
                    i as i64 / 2 * 16,
                );
            }
            return Atlas {
                dimensions,
                image: library::image_data(&out),
                count: 1,
                cover: 0,
                cols: 1,
                rows: 1,
            };
        }
        if let Some(chart) = &s.connections {
            return chart.atlas(&img, dimensions);
        }
    }

    let across = img.width().div_ceil(w);
    let mut cells = Vec::new();
    let mut cover = None;
    let (mut left, mut top, mut right, mut bottom) = (w, h, 0, 0);
    for i in 0..n {
        let (x, y) = sheet
            .as_ref()
            .map_or((i % across * w, i / across * h), |s| {
                let c = s.cell(0, i);
                (c.x, c.y)
            });
        let mut visible = false;
        for j in 0..h.min(img.height() - y) {
            for k in 0..w.min(img.width() - x) {
                if img[(x + k, y + j)][3] > 0 {
                    visible = true;
                    left = left.min(k);
                    top = top.min(j);
                    right = right.max(k + 1);
                    bottom = bottom.max(j + 1);
                }
            }
        }
        if visible {
            cover.get_or_insert(cells.len());
        }
        if visible || n > 1 {
            cells.push((x, y))
        }
    }
    if !cells.is_empty() && right == 0 {
        left = 0;
        top = 0;
        right = w;
        bottom = h;
    }
    if cells.is_empty() {
        cells.push((0, 0));
        left = 0;
        top = 0;
        right = 1;
        bottom = 1;
    }
    let count = cells.len();
    let cols = (count as f32).sqrt().ceil() as usize;
    let rows = count.div_ceil(cols);
    let (cw, ch) = (right - left, bottom - top);
    let scale = (cw.max(ch) as f32 / 96.).max(1.);
    let (tw, th) = (
        ((cw as f32 / scale).round() as u32).max(1),
        ((ch as f32 / scale).round() as u32).max(1),
    );
    let mut out = RgbaImage::new(tw * cols as u32, th * rows as u32);
    for (i, (x, y)) in cells.into_iter().enumerate() {
        if x + left >= img.width() || y + top >= img.height() {
            continue;
        }
        let crop = imageops::crop_imm(
            &img,
            x + left,
            y + top,
            cw.min(img.width() - x - left),
            ch.min(img.height() - y - top),
        );
        let tile = imageops::resize(&*crop, tw, th, FilterType::Nearest);
        imageops::replace(
            &mut out,
            &tile,
            (i % cols) as i64 * tw as i64,
            (i / cols) as i64 * th as i64,
        );
    }
    Atlas {
        dimensions,
        cover: cover.unwrap_or(0),
        image: library::image_data(&out),
        count,
        cols,
        rows,
    }
}
#[test]
#[ignore]
fn samples() {
    for (key, n) in [
        ("Acc_Back_1", 20),
        ("Accessories/Acc_HandsOn_1", 36),
        ("Armor/Armor_1", 36),
        ("Player_0_0", 20),
        ("NPC_1", 2),
        ("NPC_3", 3),
        ("NPC_4", 6),
        ("NPC_22", 26),
        ("Wings_1", 4),
        ("Item_1", 1),
        ("Projectile_1", 1),
        ("NPC_50", 6),
    ] {
        let p = PathBuf::from(format!("{key}.xnb"));
        let img = xnb::read(&Path::new(SOURCE).join(&p)).unwrap();
        assert_eq!(layout(&p, &img).2, n, "{key}");
        let a = make(&p, img);
        assert_eq!(a.count > 1, n > 1, "{key}");
    }
}
#[test]
fn horizontal_and_grid_detection() {
    for rows in [1, 2] {
        let mut img = RgbaImage::new(48, 16 * rows);
        for (x, y, p) in img.enumerate_pixels_mut() {
            if x % 16 < 14 && y % 16 < 14 {
                *p = image::Rgba([x as u8, y as u8, 0, 255])
            }
        }
        let key = Path::new("Projectile_999.xnb");
        assert_eq!(layout(key, &img), (16, 16, 3 * rows));
        assert_eq!(make(key, img.clone()).count, 3 * rows as usize);
        assert_eq!(layout(Path::new("Tiles_1.xnb"), &img).2, 1);
    }
}
#[test]
fn packing_is_a_bijection() {
    for (id, w, h) in [
        (215, 108, 324),
        (17, 54, 456),
        (207, 36, 504),
        (86, 52, 34),
        (238, 34, 144),
    ] {
        let raw = RgbaImage::from_fn(w, h, |x, y| {
            image::Rgba([x as u8, y as u8, (y / 256) as u8, 255])
        });
        let sheet = Sheet::detect(Path::new(&format!("Tiles_{id}.xnb")), &raw).unwrap();
        let mut img = raw.clone();
        sheet.image(&mut img, true);
        for v in 0..sheet.variants() {
            for i in 0..sheet.layout(v).2 {
                let c = sheet.cell(v, i);
                assert!(c.x + c.w <= w && c.y + c.h <= h);
            }
        }
        sheet.image(&mut img, false);
        assert!(raw == img);
    }
}
#[test]
#[ignore]
fn installed_multitiles() {
    for id in [
        17, 35, 77, 207, 215, 219, 228, 238, 299, 302, 303, 316, 317, 318, 355, 455,
    ] {
        let path = PathBuf::from(format!("Tiles_{id}.xnb"));
        let img = xnb::read(&Path::new(SOURCE).join(&path)).unwrap();
        let sheet = Sheet::detect(&path, &img).unwrap();
        assert_eq!(make(&path, img).count as u32, sheet.layout(0).2, "{id}");
    }
}
#[test]
fn horizontal_multitile_strip() {
    let mut img = RgbaImage::from_fn(162, 36, |x, y| {
        image::Rgba([0, 0, 0, if x % 18 < 16 && y % 18 < 16 { 255 } else { 0 }])
    });
    let key = Path::new("Tiles_9999.xnb");
    assert!(Sheet::detect(key, &img).is_none());
    for i in 0..3 {
        for y in 0..4 {
            img[(54 * i, y)][0] = i as u8;
        }
    }
    let sheet = Sheet::detect(key, &img).unwrap();
    assert_eq!(sheet.layout(0), (48, 32, 3));
    assert_eq!(sheet.cell(0, 2).x, 96);
    assert_eq!(make(key, img).count, 3);
}
#[cfg(test)]
#[path = "frame_tests.rs"]
mod frame_tests;
