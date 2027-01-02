use super::*;
use std::sync::{Arc, Weak};

#[derive(PartialEq)]
struct Key {
    cell: Cell,
    step: u32,
    wand_mode: Option<SelectionMode>,
    options: ColorMatch,
    symmetry: [bool; 2],
    pivot: [Option<u32>; 2],
}

pub(super) struct Hover {
    key: Key,
    source: Weak<Vec<u8>>,
    selection: Weak<Mask>,
    seed: (u32, u32),
    image: Arc<ColorImage>,
    texture: TextureHandle,
    started: f64,
}

impl Hover {
    // A connected component is unchanged anywhere inside it with the same
    // starting RGBA. Reflected pixels need not belong to that component.
    fn reusable(&self, editor: &Editor, key: &Key, at: (u32, u32)) -> bool {
        let bytes = &editor.stack.layers[editor.stack.active].bytes;
        if &self.key != key
            || !self.source.ptr_eq(&Arc::downgrade(bytes))
            || !self.selection.ptr_eq(&Arc::downgrade(&editor.tools.mask))
        {
            return false;
        }
        if self.seed == at {
            return true;
        }
        if key.symmetry != [false; 2] || self.image[(at.0 as usize, at.1 as usize)].a() == 0 {
            return false;
        }
        let sample = |(x, y): (u32, u32)| {
            let c = key.cell;
            let offset = ((c.y + y * key.step) * editor.stack.w + c.x + x * key.step) as usize * 4;
            &bytes[offset..offset + 4]
        };
        sample(self.seed) == sample(at)
    }
}

impl Editor {
    pub(in crate::editor) fn clear_hover(&mut self) {
        self.tools.hover = None;
    }

    fn region_image(&self, key: &Key, at: (u32, u32)) -> ColorImage {
        let (w, h) = self.dims(key.cell);
        let mut mask = ColorImage::new([w as usize, h as usize], Color32::TRANSPARENT);
        let mut mark = |(x, y): Pt| mask[(x as usize, y as usize)] = Color32::WHITE;
        if let Some(mode) = key.wand_mode {
            self.visit_wand(key.cell, (at.0 as i32, at.1 as i32), |p| {
                let affected = match mode {
                    SelectionMode::Replace => true,
                    SelectionMode::Add => !self.tools.mask.contains(&p),
                    SelectionMode::Subtract | SelectionMode::Intersect => {
                        self.tools.mask.contains(&p)
                    }
                };
                if affected {
                    mark(p);
                }
            });
        } else {
            self.visit_bucket(key.cell, at, mark);
        }
        mask
    }

    pub(in crate::editor) fn preview_region(
        &mut self,
        painter: &Painter,
        rect: Rect,
        cell: Cell,
        at: (u32, u32),
    ) {
        let ctx = painter.ctx();
        let (time, shift) = ctx.input(|i| (i.time, i.modifiers.shift));
        let key = Key {
            cell,
            step: self.step,
            symmetry: self.symmetry,
            pivot: self.pivot,
            wand_mode: (self.tool == 6).then(|| self.tools.selection_mode(shift, false)),
            options: if self.tool == 6 {
                self.wand
            } else {
                self.bucket
            },
        };
        if !self
            .tools
            .hover
            .as_ref()
            .is_some_and(|h| h.reusable(self, &key, at))
        {
            let image = Arc::new(self.region_image(&key, at));
            let data = ImageData::Color(image.clone());
            let (texture, started) = if let Some(mut old) = self.tools.hover.take() {
                old.texture.set(data, TextureOptions::NEAREST);
                (old.texture, old.started)
            } else {
                (
                    ctx.load_texture("region-preview", data, TextureOptions::NEAREST),
                    time,
                )
            };
            self.tools.hover = Some(Hover {
                key,
                seed: at,
                texture,
                started,
                image,
                source: Arc::downgrade(&self.stack.layers[self.stack.active].bytes),
                selection: Arc::downgrade(&self.tools.mask),
            });
        }
        self.paint_region(painter, rect, cell, false);
    }

    // Both views use the same cached mask and animation clock.
    pub(in crate::editor) fn paint_region(
        &self,
        painter: &Painter,
        rect: Rect,
        cell: Cell,
        preview_panel: bool,
    ) {
        let Some(hover) = &self.tools.hover else {
            return;
        };
        let ctx = painter.ctx();
        let time = ctx.input(|i| i.time);
        let tint = if self.tool == 2 {
            let [r, g, b, a] = self.ink;
            let phase = (time - hover.started) * std::f64::consts::TAU / 2.8;
            pixel::animate_after(ctx, 1. / 30.);
            let strength = 0.65 + 0.35 * phase.cos();
            Color32::from_rgba_unmultiplied(r, g, b, (a as f64 * strength).round() as u8)
        } else {
            let interval = 0.45;
            let phase = (time - hover.started).rem_euclid(2. * interval);
            pixel::animate_after(ctx, interval - phase.rem_euclid(interval));
            let accent = ctx.style().visuals.hyperlink_color;
            if phase < interval {
                accent.gamma_multiply(0.52)
            } else {
                pixel::legible(Color32::WHITE, accent).gamma_multiply(0.18)
            }
        };
        // A joined wall preview advances by 16px for each 32px section.
        if self.connected_preview
            && self.variant == 0
            && self
                .packed_sheet()
                .and_then(|s| s.connections.as_ref())
                .is_some_and(|chart| chart.side == 32)
            && preview_panel
            && cell.w == 96
        {
            let unit = rect.width() / 4.;
            for y in 0..3 {
                for x in 0..3 {
                    let offset = vec2(x as f32, y as f32);
                    let dst = Rect::from_min_size(rect.min + offset * unit, Vec2::splat(unit * 2.));
                    let uv = Rect::from_min_size((offset / 3.).to_pos2(), Vec2::splat(1. / 3.));
                    painter.image(hover.texture.id(), dst, uv, tint);
                }
            }
            return;
        }
        // One texel per logical cell. Clip the last partial row/column on odd frames.
        let scale = rect.size() / vec2(cell.w as f32, cell.h as f32);
        let extent = hover.texture.size_vec2() * self.step as f32 * scale;
        painter.with_clip_rect(rect).image(
            hover.texture.id(),
            Rect::from_min_size(rect.min, extent),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            tint,
        );
    }
}

#[test]
fn blinking_mask_matches_click_without_editing_the_document() -> Result<()> {
    let ctx = Context::default();
    let root = std::env::temp_dir().join(format!("ts-region-preview-{}", std::process::id()));
    let lib = Library::new(
        root.join("pack"),
        root.join("source"),
        root.join("data"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
    e.key = "test.xnb".into();
    e.stack = Stack::new(RgbaImage::new(22, 5));
    e.layout = (11, 5, 2);
    e.frame = 1;
    e.step = 2;
    let c = e.cell(1);
    for (x, red) in [40, 40, 45, 180, 41, 40].into_iter().enumerate() {
        e.stack
            .paint_cell(c, 2 * x as u32, 0, 2, [red, 55, 20, 255], false);
    }
    e.refresh();
    let before = e.stack.clone();
    let show = |e: &mut Editor, time, at| {
        let output = ctx.run(
            RawInput {
                time: Some(time),
                ..Default::default()
            },
            |ctx| {
                e.preview_region(
                    &ctx.debug_painter(),
                    Rect::from_min_size(Pos2::ZERO, vec2(110., 50.)),
                    c,
                    at,
                );
            },
        );
        let hover = e.tools.hover.as_ref().unwrap();
        let tint = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Mesh(mesh) if mesh.texture_id == hover.texture.id() => {
                    Some(mesh.vertices[0].color)
                }
                _ => None,
            })
            .unwrap();
        (hover.image.clone(), tint)
    };
    e.tool = 6;
    let (a, bright) = show(&mut e, 0., (0, 0));
    assert_eq!(show(&mut e, 0.25, (1, 0)).1, bright);
    let (b, dim) = show(&mut e, 0.5, (1, 0));
    assert!(Arc::ptr_eq(&a, &b));
    assert_ne!(bright, dim);
    assert_eq!(a.pixels.iter().filter(|p| p.a() != 0).count(), 2);
    e.wand.tolerance = 5;
    let (local, _) = show(&mut e, 0.6, (0, 0));
    assert_eq!(local.pixels.iter().filter(|p| p.a() != 0).count(), 3);
    e.wand.contiguous = false;
    let (all, _) = show(&mut e, 0.7, (0, 0));
    assert_eq!(all.pixels.iter().filter(|p| p.a() != 0).count(), 5);
    assert!(e.undo.is_empty() && e.tools.mask.is_empty() && e.stack == before);
    e.gesture(c, (0, 0), false);
    e.finish_gesture(c);
    for x in 0..6 {
        assert_eq!(all[(x, 0)].a() > 0, e.tools.mask.contains(&(x as i32, 0)));
    }
    e.tool = 2;
    e.bucket = e.wand;
    e.symmetry = [true, false];
    e.set_selection(Mask::from([(0, 0), (3, 0), (4, 0), (5, 0)]));
    e.ink = [225, 40, 90, 255];
    let (preview, tint) = show(&mut e, 1., (0, 0));
    assert!(tint.r() > tint.b() && tint.b() > tint.g());
    assert_ne!(show(&mut e, 1.1, (0, 0)).1, tint);
    assert_eq!(preview.pixels.iter().filter(|p| p.a() != 0).count(), 3);
    assert!(e.stack == before);
    e.fill_at(c, (0, 0), [255; 4]);
    for y in 0..c.h {
        for x in 0..c.w {
            assert_eq!(
                e.flat[(x + c.x, y + c.y)].0 == [255; 4],
                preview[((x / 2) as usize, (y / 2) as usize)].a() > 0
            );
        }
    }
    let (new, _) = show(&mut e, 1.2, (0, 0));
    assert!(!Arc::ptr_eq(&new, &preview));
    Ok(())
}

#[test]
fn inactive_layer_notice_and_hover_follow_the_pointer() -> Result<()> {
    let ctx = Context::default();
    let root = std::env::temp_dir().join(format!("ts-layer-warning-{}", std::process::id()));
    let mut lib = Library::new(
        root.join("pack"),
        root.join("src"),
        root.join("data"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
    e.dock = Default::default();
    e.tool = 2;
    let mut frame = |e: &mut Editor, pos| {
        ctx.run(
            RawInput {
                events: vec![Event::PointerMoved(pos)],
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1240., 720.))),
                ..Default::default()
            },
            |ctx| e.show(ctx, &mut lib, &Settings::default(), None).unwrap(),
        )
    };
    let at = pos2(512., 320.);
    frame(&mut e, at);
    let out = frame(&mut e, at);
    let texture = e.tools.hover.as_ref().unwrap().texture.id();
    let overlays: Vec<_> = out
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Mesh(mesh) if mesh.texture_id == texture => {
                Some((mesh.calc_bounds(), mesh.vertices[0].color))
            }
            _ => None,
        })
        .collect();
    assert_eq!(overlays.len(), 2);
    assert_ne!(overlays[0].0, overlays[1].0);
    assert_eq!(overlays[0].1, overlays[1].1);
    for (visible, locked, label) in [
        (true, true, "Capa bloqueada"),
        (false, true, "Capa oculta y bloqueada"),
        (false, false, "Capa oculta"),
    ] {
        e.stack.layers[0].visible = visible;
        e.stack.layers[0].locked = locked;
        frame(&mut e, at);
        let output = frame(&mut e, at);
        assert!(e.tools.hover.is_none());
        let labels: Vec<_> = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) => Some(t.galley.job.text.as_str()),
                _ => None,
            })
            .collect();
        assert!(labels.contains(&label), "Missing {label} among {labels:?}");
    }
    let out = frame(&mut e, Pos2::ZERO);
    assert!(!out.shapes.iter().any(
        |s| matches!(&s.shape,Shape::Text(t) if t.galley.job.text.starts_with("Capa oculta"))
    ));
    assert!(!e.dirty && e.undo.is_empty());
    Ok(())
}
