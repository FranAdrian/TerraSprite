use super::*;
use image::imageops::{self, FilterType};
pub struct Atlas {
    pub dimensions: (u32, u32),
    pub image: ColorImage,
    pub count: usize,
    pub cols: usize,
    pub rows: usize,
}
pub fn layout(key: &Path, img: &RgbaImage) -> (u32, u32, u32) {
    let (w, h) = img.dimensions();
    let name = key.file_stem().unwrap_or_default().to_string_lossy();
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
    if h < 16
        || name.starts_with("Tiles_")
        || name.starts_with("Wall_")
        || name.starts_with("Background_")
    {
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
    if !animated && h < 2 * w {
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
    let (w, h, n) = layout(key, &img);
    let across = img.width().div_ceil(w);
    let mut cells = Vec::new();
    let (mut left, mut top, mut right, mut bottom) = (w, h, 0, 0);
    for i in 0..n {
        let (x, y) = (i % across * w, i / across * h);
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
            cells.push((x, y))
        }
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
        dimensions: img.dimensions(),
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
