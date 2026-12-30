use super::*;
use tools::Mask;

// Bits follow the on-screen 3 x 3 layout, with the centre reserved for the source.
const CROSS: u16 = 0b010_101_010;
const ALL: u16 = 0b111_101_111;
const HORIZONTAL: u16 = 0b000_101_000;
const VERTICAL: u16 = 0b010_000_010;

#[derive(Clone, Copy, PartialEq)]
struct Options {
    neighbors: u16,
    thickness: u32,
    inside: bool,
    color: [u8; 4],
}

pub(super) struct Outline {
    initial: Options,
    options: Options,
    rendered: Option<(Options, bool)>,
    mask: Mask,
    preview: bool,
    hue: f32,
    hex: String,
}

impl Editor {
    pub(super) fn can_outline(&self) -> bool {
        let Some(layer) = self.stack.layers.get(self.stack.active) else {
            return false;
        };
        if self.play || self.compare || layer.locked || !layer.visible {
            return false;
        }
        let c = self.cell(self.frame);
        (0..c.h).any(|y| {
            let start = ((c.y + y) * self.stack.w + c.x) as usize * 4;
            layer.bytes[start..start + c.w as usize * 4]
                .chunks_exact(4)
                .enumerate()
                .any(|(x, px)| px[3] != 0 && self.tools.allows(x as u32 / self.step, y / self.step))
        })
    }

    fn outline_mask(&self, options: Options) -> Mask {
        let c = self.cell(self.frame);
        let (w, h) = self.dims(c);
        let mut solid = vec![false; (w * h) as usize];
        let layer = &self.stack.layers[self.stack.active];
        for y in 0..c.h {
            for x in 0..c.w {
                let k = ((c.y + y) * self.stack.w + c.x + x) as usize * 4;
                if layer.bytes[k + 3] != 0 {
                    let p = (x / self.step, y / self.step);
                    if self.tools.allows(p.0, p.1) {
                        solid[(p.1 * w as u32 + p.0) as usize] = true;
                    }
                }
            }
        }
        // Read from the original occupancy map throughout. Newly outlined pixels
        // must never grow a second border in the same operation.
        let mut mask = Mask::new();
        for _ in 0..options.thickness {
            let mut band = Mask::new();
            for y in 0..h {
                for x in 0..w {
                    if !solid[(y * w + x) as usize] {
                        continue;
                    }
                    for bit in 0..9 {
                        if options.neighbors & (1 << bit) == 0 {
                            continue;
                        }
                        let (u, v) = (x + bit % 3 - 1, y + bit / 3 - 1);
                        let bounds = (0..w).contains(&u) && (0..h).contains(&v);
                        if bounds && solid[(v * w + u) as usize] {
                            continue;
                        }
                        if options.inside {
                            band.insert((x, y));
                            break;
                        } else if bounds && self.tools.allows(u as u32, v as u32) {
                            band.insert((u, v));
                        }
                    }
                }
            }
            if band.is_empty() {
                break;
            }
            // Commit each band together so all directions advance by one cell.
            for &(x, y) in &band {
                solid[(y * w + x) as usize] = !options.inside;
            }
            mask.extend(band);
        }
        mask
    }

    pub(super) fn restore_outline_preview(&mut self) {
        self.show_outline_pixels(None);
    }

    fn show_outline_pixels(&mut self, effect: Option<&Outline>) {
        let c = self.cell(self.frame);
        let mut frame = image::imageops::crop_imm(&self.flat, c.x, c.y, c.w, c.h).to_image();
        if let Some(effect) = effect {
            for &(u, v) in &effect.mask {
                let (x, y) = (u as u32 * self.step, v as u32 * self.step);
                for j in y..(y + self.step).min(c.h) {
                    for i in x..(x + self.step).min(c.w) {
                        frame[(i, j)] =
                            image::Rgba(self.stack.preview(c.x + i, c.y + j, effect.options.color));
                    }
                }
            }
        }
        self.texture.set_partial(
            [c.x as usize, c.y as usize],
            library::image_data(&frame),
            TextureOptions::NEAREST,
        );
    }
}

impl Outline {
    pub(super) fn new(color: [u8; 4]) -> Self {
        let initial = Options {
            neighbors: CROSS,
            thickness: 1,
            inside: false,
            color,
        };
        Self {
            initial,
            options: initial,
            rendered: None,
            mask: Mask::new(),
            preview: true,
            hue: 0.,
            hex: palette::hex(color),
        }
    }

    pub(super) fn changed(&self) -> bool {
        self.options != self.initial || self.hex != palette::hex(self.options.color)
    }

    fn neighbors(&mut self, ui: &mut Ui) {
        ui.set_width(208.);
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let presets = [
            (CROSS, tr("Sin esquinas")),
            (ALL, tr("Con esquinas")),
            (HORIZONTAL, tr("Horizontal")),
            (VERTICAL, tr("Vertical")),
        ];
        let mut caption = "";
        for (row, pair) in presets.chunks(2).enumerate() {
            ui.horizontal(|ui| {
                for &(bits, label) in pair {
                    let (r, hit) = ui.allocate_exact_size(Vec2::splat(42.), Sense::click());
                    if hit.clicked() {
                        self.options.neighbors = bits;
                    }
                    let bg = pixel::bevel(
                        ui.painter(),
                        r,
                        self.options.neighbors == bits,
                        hit.hovered(),
                    );
                    let fg = pixel::legible(ui.visuals().text_color(), bg);
                    for i in 0..9 {
                        let at = r.center() + vec2((i % 3) as f32 - 1., (i / 3) as f32 - 1.) * 10.;
                        let sq = Rect::from_center_size(at, Vec2::splat(8.));
                        if i == 4 {
                            ui.painter().rect_stroke(
                                sq,
                                0.,
                                Stroke::new(2_f32, fg),
                                StrokeKind::Inside,
                            );
                        } else {
                            let fill = if bits & (1 << i) != 0 {
                                fg
                            } else {
                                fg.gamma_multiply(0.16)
                            };
                            ui.painter().rect_filled(sq, 0., fill);
                        }
                    }
                    if hit.hovered() || hit.has_focus() {
                        caption = label;
                    }
                }
                ui.add_space(12.);
                let inside = row == 1;
                let label = if inside {
                    tr("Interior")
                } else {
                    tr("Exterior")
                };
                let (r, hit) = ui.allocate_exact_size(vec2(112., 42.), Sense::click());
                if hit.clicked() {
                    self.options.inside = inside;
                }
                let bg = pixel::bevel(
                    ui.painter(),
                    r,
                    self.options.inside == inside,
                    hit.hovered(),
                );
                ui.painter().text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    label,
                    FontId::proportional(pixel::TYPE),
                    pixel::legible(ui.visuals().text_color(), bg),
                );
            });
        }
        ui.add_space(12.);
        for y in 0..3 {
            ui.horizontal(|ui| {
                ui.add_space(44.);
                for x in 0..3 {
                    let bit = 1 << (y * 3 + x);
                    let center = bit == 1 << 4;
                    let (r, hit) = ui.allocate_exact_size(
                        Vec2::splat(40.),
                        if center {
                            Sense::hover()
                        } else {
                            Sense::click()
                        },
                    );
                    if !center && hit.clicked() {
                        self.options.neighbors ^= bit;
                    }
                    let on = self.options.neighbors & bit != 0;
                    let bg = pixel::bevel(ui.painter(), r, on, !center && hit.hovered());
                    let fg = pixel::legible(ui.visuals().text_color(), bg);
                    let dot = Rect::from_center_size(r.center(), Vec2::splat(14.));
                    if on {
                        ui.painter().rect_filled(dot, 0., fg);
                    } else if center {
                        ui.painter().rect_stroke(
                            dot,
                            0.,
                            Stroke::new(2_f32, fg),
                            StrokeKind::Inside,
                        );
                    }
                }
            });
        }
        ui.add_space(6.);
        ui.add_sized(vec2(208., 24.), Label::new(caption).truncate());
    }

    fn color_controls(&mut self, ui: &mut Ui) {
        ui.set_width(330.);
        let before = self.options.color;
        pixel::picker(ui, &mut self.options.color, &mut self.hue);
        palette::channels(ui, &mut self.options.color, &mut self.hue);
        if before != self.options.color {
            self.hex = palette::hex(self.options.color);
        }
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(28.), Sense::hover());
            palette::swatch(ui, r, self.options.color);
            ui.label("Hex");
            if ui
                .add(
                    TextEdit::singleline(&mut self.hex)
                        .char_limit(9)
                        .desired_width(126.),
                )
                .changed()
            {
                if let Some(color) = palette::parse_hex(&self.hex) {
                    self.options.color = color;
                }
            }
        });
    }

    fn update_preview(&mut self, editor: &mut Editor) {
        let next = (self.options, self.preview);
        if self.rendered == Some(next) {
            return;
        }
        if self.rendered.is_none_or(|(old, _)| {
            old.thickness != self.options.thickness
                || old.inside != self.options.inside
                || old.neighbors != self.options.neighbors
        }) {
            self.mask = editor.outline_mask(self.options);
        }
        if self.preview || self.rendered.is_some_and(|(_, was)| was) {
            editor.show_outline_pixels(self.preview.then_some(self));
        }
        self.rendered = Some(next);
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        editor: &mut Editor,
        canvas: &settings::CanvasPrefs,
    ) -> bool {
        ui.set_width(776.);
        ui.horizontal(|ui| {
            ui.heading(tr("Contorno…").trim_end_matches('…'));
            ui.separator();
            ui.label(format!("{} {}", tr("Fotograma"), editor.frame + 1));
            ui.separator();
            ui.label(tr("Tamaño"));
            ui.add(
                DragValue::new(&mut self.options.thickness)
                    .range(1..=64)
                    .speed(0.2),
            );
            ui.label(format!("{} px", self.options.thickness * editor.step));
        });
        ui.separator();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| self.neighbors(ui));
            ui.add_space(8.);
            ui.vertical(|ui| self.color_controls(ui));
            ui.add_space(8.);
            ui.vertical(|ui| {
                ui.set_width(168.);
                let cell = editor.cell(editor.frame);
                let (area, _) = ui.allocate_exact_size(Vec2::splat(168.), Sense::hover());
                let size = vec2(cell.w as f32, cell.h as f32);
                let r = Rect::from_center_size(area.center(), size * (160. / size.max_elem()));
                pixel::bevel(ui.painter(), area, false, false);
                checker(ui.painter(), area.shrink(4.), area.min, canvas);
                ui.painter()
                    .image(editor.texture.id(), r, editor.uv(cell), Color32::WHITE);
                pixel::checkbox(ui, &mut self.preview, tr("Vista previa"));
                ui.label(if editor.tools.mask.is_empty() {
                    tr("Capa activa")
                } else {
                    tr("Selección activa")
                });
            });
        });
        self.update_preview(editor);
        ui.separator();
        let mut apply = false;
        let mut cancel = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        ui.horizontal(|ui| {
            if ui.button(tr("Restablecer")).clicked() {
                *self = Self::new(self.initial.color);
                self.update_preview(editor);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let valid = !self.mask.is_empty()
                    && editor.editable()
                    && palette::parse_hex(&self.hex).is_some();
                ui.add_enabled_ui(valid, |ui| apply = action(ui, tr("Aplicar").into()));
                cancel |= ui.button(tr("Cancelar")).clicked();
            });
        });
        if cancel {
            editor.restore_outline_preview();
        } else if apply {
            editor.paint_mask(editor.cell(editor.frame), &self.mask, self.options.color);
        }
        cancel || apply
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const INK: [u8; 4] = [190, 35, 95, 255];

    fn fixture(ctx: &Context, step: u32) -> Result<Editor> {
        let root = tempfile::tempdir()?;
        let dir = root.path();
        let lib = Library::new(
            dir.join("pack"),
            dir.join("source"),
            dir.join("data"),
            ctx.clone(),
        );
        let mut editor = Editor::open(&lib, ICON.into(), ctx)?;
        editor.key = "test.xnb".into();
        editor.layout = (12, 12, 2);
        editor.frame = 1;
        editor.step = step;
        editor.stack = Stack::new(RgbaImage::new(12, 24));
        editor
            .stack
            .layers
            .push(Layer::new("active", vec![0; 12 * 24 * 4]));
        editor.stack.active = 1;
        let cell = editor.cell(1);
        editor
            .stack
            .paint_cell(cell, step * 2, step * 2, step, [220, 210, 240, 255], false);
        editor.ink = INK;
        editor.refresh();
        editor.saved_stack = editor.stack.clone();
        editor.dirty = false;
        Ok(editor)
    }

    #[test]
    fn directions_selection_and_frame_bounds() -> Result<()> {
        let ctx = Context::default();
        for step in [1, 2] {
            let mut e = fixture(&ctx, step)?;
            assert!(e.can_run(EditCommand::Outline));
            let mut opt = Outline::new(INK).options;
            let h = Mask::from([(1, 2), (3, 2)]);
            let v = Mask::from([(2, 1), (2, 3)]);
            for (bits, expected) in [
                (HORIZONTAL, h.clone()),
                (VERTICAL, v.clone()),
                (CROSS, &h | &v),
                (1 << 8, Mask::from([(3, 3)])),
                (0, Mask::new()),
            ] {
                opt.neighbors = bits;
                assert_eq!(e.outline_mask(opt), expected);
            }
            opt.neighbors = ALL;
            assert_eq!(e.outline_mask(opt).len(), 8);
            opt.thickness = 2;
            assert_eq!(e.outline_mask(opt).len(), 24);
            opt.thickness = 1;
            opt.inside = true;
            assert_eq!(e.outline_mask(opt), Mask::from([(2, 2)]));
            let cell = e.cell(1);
            for y in 1..=3 {
                for x in 1..=3 {
                    e.stack
                        .paint_cell(cell, x * step, y * step, step, [255; 4], false);
                }
            }
            assert_eq!(e.outline_mask(opt).len(), 8);
            assert!(!e.outline_mask(opt).contains(&(2, 2)));
            opt.inside = false;
            e.set_selection(Mask::from([(3, 2), (4, 2)]));
            assert_eq!(e.outline_mask(opt), Mask::from([(4, 2)]));
            e.set_selection(Mask::from([(5, 5)]));
            assert!(!e.can_run(EditCommand::Outline));
            e.clear_selection();
            e.stack.layers[1].locked = true;
            assert!(!e.can_run(EditCommand::Outline));
            e.stack.layers[1].locked = false;
            e.stack.layers[1].visible = false;
            assert!(!e.can_run(EditCommand::Outline));
            e.stack.layers[1].visible = true;
            e.switch(0);
            assert!(!e.can_run(EditCommand::Outline));
            e.stack.layers.clear();
            assert!(!e.can_run(EditCommand::Outline));
        }
        Ok(())
    }

    #[test]
    fn dialog_preview_cancel_and_apply_once() -> Result<()> {
        let ctx = Context::default();
        let mut e = fixture(&ctx, 2)?;
        let prefs = Settings::default();
        let original = e.stack.clone();
        let frame = |e: &mut Editor, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 540.))),
                    events,
                    ..Default::default()
                },
                |ctx| e.command_dialog(ctx, &prefs.canvas),
            )
        };
        let click = |e: &mut Editor, pos| {
            frame(e, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(
                    e,
                    vec![Event::PointerButton {
                        pos,
                        pressed,
                        button: PointerButton::Primary,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
        };
        for apply in [false, true] {
            e.run_command(EditCommand::Outline)?;
            for _ in 0..3 {
                frame(&mut e, vec![]);
            }
            let out = frame(&mut e, vec![]);
            let rects: Vec<_> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    Shape::Rect(r) if r.rect.size() == Vec2::splat(42.) => Some(r.rect),
                    _ => None,
                })
                .collect();
            assert_eq!(rects.len(), 4);
            click(&mut e, rects[1].center());
            let out = frame(&mut e, vec![]);
            let Some(commands::Dialog::Outline(effect)) = &e.edit_dialog else {
                panic!()
            };
            assert_eq!(effect.mask.len(), 8);
            let cells: Vec<_> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    Shape::Rect(r) if r.rect.size() == Vec2::splat(40.) => Some(r.rect),
                    _ => None,
                })
                .collect();
            assert_eq!(cells.len(), 9);
            click(&mut e, cells[0].center());
            assert!(
                matches!(&e.edit_dialog,Some(commands::Dialog::Outline(effect)) if effect.mask.len()==7)
            );
            click(&mut e, cells[0].center());
            assert!(e.stack == original && e.undo.is_empty() && !e.dirty);
            let name = tr(if apply { "Aplicar" } else { "Cancelar" });
            let pos = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.job.text == name => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap();
            assert!(ctx.screen_rect().contains(pos));
            click(&mut e, pos);
            assert!(e.edit_dialog.is_none());
            if !apply {
                assert!(e.stack == original && e.undo.is_empty());
            }
        }
        assert_eq!(e.undo.len(), 1);
        assert!(e.stack.layers[0] == original.layers[0]);
        assert_eq!(e.flat.pixels().filter(|p| p.0 == INK).count(), 32);
        assert!(e.flat.rows().take(12).flatten().all(|p| p[3] == 0));
        e.history(false);
        assert!(e.stack == original && !e.dirty);
        Ok(())
    }
}
