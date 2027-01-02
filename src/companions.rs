use super::*;
use crate::model::Cell;

// Companion files are only composited for previews, never into the document.
const FLAMES: &[(u16, &str)] = &[
    (0, "Tiles_4"),
    (1, "Tiles_33"),
    (2, "Tiles_100"),
    (3, "Tiles_34"),
    (4, "Tiles_93"),
    (6, "Tiles_98"),
    (7, "Tiles_35"),
    (9, "Tiles_300"),
    (10, "Tiles_302"),
    (11, "Tiles_303"),
    (12, "Tiles_307"),
    (15, "Tiles_215"),
];
pub fn base_name(name: &str) -> Option<&'static str> {
    let (kind, n) = name.split_once('_')?;
    let id = n.parse::<u16>().ok()?;
    let pairs = match kind {
        "Glow" => data::GLOW,
        "Flame" => FLAMES,
        _ => return None,
    };
    pairs.iter().find(|(i, _)| *i == id).map(|x| x.1)
}
fn link(name: &str) -> Option<(String, bool)> {
    if name == "Glow_267" {
        return Some(("Tiles_564".into(), true));
    }
    if name == "Tiles_564" {
        return Some(("Glow_267".into(), false));
    }
    if let Some(base) = base_name(name) {
        return Some((base.into(), true));
    }
    for (prefix, table) in [("Flame", FLAMES), ("Glow", data::GLOW)] {
        if let Some((id, _)) = table.iter().find(|(_, base)| *base == name) {
            return Some((format!("{prefix}_{id}"), false));
        }
    }
    None
}
pub struct Companion {
    image: RgbaImage,
    pub behind: bool,
    pub name: String,
    pub plasma: bool,
}
impl Companion {
    pub fn load(key: &Path, source: &Path, pack: &Path, dims: (u32, u32)) -> Option<Self> {
        if key.components().count() != 1 {
            return None;
        }
        let stem = key.file_stem()?.to_str()?;
        let cap = match stem
            .strip_prefix("Tiles_")
            .and_then(|i| i.parse::<u32>().ok())
        {
            Some(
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
                | 643..=645,
            ) => Some(0),
            Some(
                285
                | 286
                | 298
                | 299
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
                | 629,
            ) => Some(3),
            _ => None,
        };
        let (name, behind) = link(stem).or_else(|| Some((format!("CageTop_{}", cap?), false)))?;
        let png = pack.join("Content/Images").join(format!("{name}.png"));
        let mut image = library::art(&if png.is_file() {
            png
        } else {
            source.join(format!("{name}.xnb"))
        })
        .ok()?;
        let plasma = stem == "Tiles_564";
        if plasma {
            if dims != (72, 36) || image.dimensions() != (36, 1296) {
                return None;
            }
        } else if stem == "Glow_267" {
            if dims != (36, 1296) || image.dimensions() != (72, 36) {
                return None;
            }
            image = lamp_base(&image);
        } else if name.starts_with("CageTop_") {
            let mut caps = RgbaImage::new(dims.0, dims.1);
            let stride = if dims.0 == 108 { 54 } else { 36 };
            for y in (0..dims.1).step_by(stride) {
                imageops::overlay(&mut caps, &image, 0, y as i64);
            }
            image = caps;
        } else if dims != image.dimensions() {
            return None;
        }
        Some(Self {
            image,
            name,
            behind,
            plasma,
        })
    }
    pub fn atlas(self, key: &Path, mut img: RgbaImage, original: Option<&RgbaImage>) -> Atlas {
        if self.plasma {
            let dimensions = img.dimensions();
            let mut combined = lamp_base(&img);
            imageops::overlay(&mut combined, &self.image, 0, 0);
            let mut result = make(Path::new("Glow_267.xnb"), combined);
            result.dimensions = dimensions;
            return result;
        }
        let base = original.or_else(|| self.behind.then_some(&self.image));
        // Use original geometry even if a mask occupies only a few pixels.
        if self.behind {
            let mut combined = self.image.clone();
            imageops::overlay(&mut combined, &img, 0, 0);
            make_from(key, combined, base)
        } else {
            let src = original.is_none().then(|| img.clone());
            imageops::overlay(&mut img, &self.image, 0, 0);
            make_from(key, img, original.or(src.as_ref()))
        }
    }
    pub fn texture(mut self, ctx: &Context, sheet: Option<&Sheet>) -> CompanionView {
        if self.plasma {
            if let Some(s) = Sheet::detect(Path::new("Glow_267.xnb"), &self.image) {
                s.image(&mut self.image, true);
            }
        } else if let Some(s) = sheet {
            s.image(&mut self.image, true);
        }
        CompanionView {
            texture: ctx.load_texture(
                &self.name,
                library::image_data(&self.image),
                TextureOptions::NEAREST,
            ),
            behind: self.behind,
            plasma: self.plasma,
            name: self.name,
            enabled: true,
        }
    }
}
fn lamp_base(img: &RgbaImage) -> RgbaImage {
    RgbaImage::from_fn(36, 1296, |x, y| *img.get_pixel(x, y % 36))
}
pub struct CompanionView {
    pub texture: TextureHandle,
    pub name: String,
    pub behind: bool,
    pub plasma: bool,
    pub enabled: bool,
}
impl CompanionView {
    pub fn uv(&self, c: Cell, frame: u32) -> Rect {
        let dims = self.texture.size_vec2();
        let start = if self.plasma {
            vec2(0., (frame % 36 * 32) as f32)
        } else {
            vec2(c.x as f32, c.y as f32)
        };
        Rect::from_min_size(
            (start / dims).to_pos2(),
            vec2(c.w as f32, c.h as f32) / dims,
        )
    }
}
