use super::*;

#[test]
fn charts_preserve_every_byte_and_expose_each_slot() {
    for (key, w, h, n) in [
        ("Tiles_1", 288, 270, 1),
        ("Tiles_336", 234, 360, 4),
        ("Tiles_326", 234, 720, 8),
        ("Tiles_739", 324, 360, 4),
        ("Wall_144", 468, 1620, 9),
        ("Wall_354", 468, 360, 0),
    ] {
        let key = PathBuf::from(format!("{key}.xnb"));
        let source = RgbaImage::from_fn(w, h, |x, y| {
            image::Rgba([x as u8, y as u8, (y / 256) as u8, (x / 256) as u8])
        });
        let sheet = Sheet::detect(&key, &source);
        if n == 0 {
            assert!(sheet.is_none());
            continue;
        }
        let sheet = sheet.unwrap();
        let chart = sheet.connections.as_ref().unwrap();
        let mut img = source.clone();
        sheet.image(&mut img, true);
        let pitch = chart.side + chart.side / 8;
        assert_eq!(chart.frames, n);
        for i in 0..n {
            for v in 1..sheet.variants() {
                let c = sheet.cell(v, i);
                let x = (v - 1) as u32 % chart.cols * pitch;
                let y = ((v - 1) as u32 / chart.cols + i * chart.rows) * pitch;
                assert_eq!(img[(c.x, c.y)], source[(x, y)]);
                assert_eq!(
                    img[(c.x + c.w - 1, c.y + c.h - 1)],
                    source[(x + c.w - 1, y + c.h - 1)]
                );
            }
        }
        sheet.image(&mut img, false);
        assert!(source == img, "{}", key.display());
    }
}
#[test]
fn atlas_connected_patch_uses_same_clock_for_all_nine_parts() {
    let mut source = RgbaImage::new(234, 720);
    for (x, y, p) in source.enumerate_pixels_mut() {
        *p = image::Rgba([(x / 18) as u8, (y % 90 / 18) as u8, (y / 90) as u8, 255]);
    }
    let a = make(Path::new("Tiles_326.xnb"), source);
    assert_eq!(a.dimensions, (234, 720));
    assert_eq!(a.count, 8);
    assert_eq!(a.image.size, [144, 144]);
    for f in 0..a.count {
        let p = |x: usize, y: usize| a.image[(f % a.cols * 48 + x, f / a.cols * 48 + y)];
        assert_eq!(p(0, 0), Color32::from_rgb(0, 3, f as u8));
        assert_eq!(p(16, 16), Color32::from_rgb(1, 1, f as u8));
        assert_eq!(p(47, 47), Color32::from_rgb(1, 4, f as u8));
    }
    let walls = make(Path::new("Wall_136.xnb"), RgbaImage::new(468, 1440));
    assert_eq!(walls.image.size, [192, 192]);
    assert_eq!(walls.count, 8);
}
#[test]
fn counts_depend_on_dimensions_and_static_orientations_are_not_animated() {
    for (key, w, h, cw, ch, n) in [
        ("Waterfall_0", 512, 40, 32, 40, 16),
        ("Waterfall_12", 142, 18, 16, 18, 8),
        ("Liquid_0", 306, 16, 16, 16, 16),
        ("LiquidSlope_0", 72, 16, 16, 16, 1),
        ("Wings_50", 120, 1034, 120, 94, 11),
        ("Moon_3", 50, 400, 50, 50, 8),
        ("Tiles_275", 108, 1188, 96, 48, 22),
        ("Tiles_564", 72, 36, 32, 32, 1),
        ("Glow_267", 36, 1296, 32, 32, 36),
        ("Tiles_326", 100, 200, 100, 200, 1),
    ] {
        assert_eq!(
            layout(Path::new(&format!("{key}.xnb")), &RgbaImage::new(w, h)),
            (cw, ch, n),
            "{key}"
        );
    }
    for table in [data::NPC, data::PROJECTILE] {
        assert!(table.windows(2).all(|p| p[0].0 < p[1].0));
    }
}
#[test]
#[ignore]
fn installed_connection_charts_and_companions() -> Result<()> {
    let source = Path::new(SOURCE);
    let pack = tempfile::tempdir()?;
    for key in Library::catalog(source)
        .iter()
        .filter(|key| key.components().count() == 1)
    {
        let stem = key.file_stem().unwrap().to_string_lossy();
        if ![
            "Tiles_",
            "Wall_",
            "Flame_",
            "Liquid",
            "Glow_",
            "Waterfall_",
            "Moon_",
            "CageTop_",
            "NPC_",
            "Projectile_",
            "Wings_",
        ]
        .iter()
        .any(|s| stem.starts_with(s))
        {
            continue;
        }
        let img = xnb::read(&source.join(key))?;
        let dims = img.dimensions();
        let sheet = Sheet::detect(key, &img);
        if let Some(s) = &sheet {
            for v in 0..s.variants() {
                let (w, h, n) = s.layout(v);
                assert!(w > 0 && h > 0 && n > 0, "{key:?}");
                for f in 0..n {
                    let c = s.cell(v, f);
                    assert!(
                        c.x + c.w <= dims.0 && c.y + c.h <= dims.1,
                        "{key:?} {v} {f}"
                    );
                }
            }
        }
        let expected = layout(key, &img);
        let a = if let Some(layer) = Companion::load(key, source, pack.path(), dims) {
            layer.atlas(key, img, None)
        } else {
            make(key, img)
        };
        assert_eq!(a.dimensions, dims);
        assert!(a.count > 0 && !a.image.pixels.is_empty(), "{key:?}");
        if stem == "Tiles_564" {
            assert_eq!(a.count, 36);
        }
        if sheet.as_ref().is_some_and(|s| s.connections.is_some()) {
            assert_eq!(a.count, expected.2 as usize, "{key:?}");
        }
    }
    Ok(())
}
#[test]
fn isolated_and_line_connections_use_only_matching_neighbours() {
    let img = RgbaImage::new(234, 720);
    let s = Sheet::detect(Path::new("Tiles_326.xnb"), &img).unwrap();
    let c = s.connections.unwrap();
    assert_eq!(c.parts(3 * 13 + 9 + 1, 2).len(), 1);
    assert_eq!(c.parts(5 + 1, 4).len(), 3);
    assert_eq!(c.parts(4 * 13 + 6 + 1, 3).len(), 3);
    for v in 1..c.variants() {
        assert!(c
            .parts(v, 7)
            .iter()
            .any(|(part, _, _)| *part == c.cell(v, 7)));
    }
}
#[test]
fn empty_first_frame_and_rune_reversal() {
    let mut wings = RgbaImage::new(120, 1034);
    wings[(3, 95)] = image::Rgba([50; 4]);
    let a = make(Path::new("Wings_50.xnb"), wings);
    assert_eq!((a.cover, a.count), (1, 11));
    let key = Path::new("Wall_144.xnb");
    assert_eq!(
        (7..=10).map(|i| playback(key, 9, i).0).collect::<Vec<_>>(),
        [7, 8, 7, 6]
    );
    assert_eq!(playback(key, 9, 16).0, 0);
}
#[test]
fn paired_previews_use_project_files_without_writing_them() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let folder = tmp.path().join("Content/Images");
    fs::create_dir_all(&folder)?;
    let mask = RgbaImage::from_pixel(36, 1296, image::Rgba([16, 32, 45, 255]));
    let path = folder.join("Glow_267.png");
    mask.save(&path)?;
    let before = fs::read(&path)?;
    let key = Path::new("Tiles_564.xnb");
    let layer = Companion::load(key, tmp.path(), tmp.path(), (72, 36)).unwrap();
    let atlas = layer.atlas(key, RgbaImage::new(72, 36), None);
    assert_eq!(atlas.count, 36);
    assert_eq!(atlas.image[(0, 0)], Color32::from_rgb(16, 32, 45));
    assert!(before == fs::read(&path)? && !folder.join("Tiles_564.png").exists());
    Ok(())
}
