use super::*;
use crate::model::Cell;
pub(super) const DEFAULT_FPS: u32 = 8;
impl Editor {
    fn can_transfer(&self, index: u32, delta: i32) -> bool {
        !self.compare
            && !self.play
            && index < self.layout.2
            && index
                .checked_add_signed(delta)
                .is_some_and(|dest| dest < self.layout.2)
            && self.stack.layers.iter().any(|l| l.visible && !l.locked)
    }
    fn transfer_frame(&mut self, index: u32, delta: i32) {
        if !self.can_transfer(index, delta) {
            return;
        }
        let from = self.cell(index);
        let dest = index.checked_add_signed(delta).unwrap();
        let to = self.cell(dest);
        let stride = self.stack.w;
        let before = self.stack.clone();
        for layer in &mut self.stack.layers {
            if layer.locked || !layer.visible {
                continue;
            }
            for y in 0..from.h.min(to.h) {
                for x in 0..from.w.min(to.w) {
                    let src = (((from.y + y) * stride + from.x + x) * 4) as usize;
                    let dst = (((to.y + y) * stride + to.x + x) * 4) as usize;
                    if layer.bytes[src + 3] != 0
                        && layer.bytes[src..src + 4] != layer.bytes[dst..dst + 4]
                    {
                        std::sync::Arc::make_mut(&mut layer.bytes).copy_within(src..src + 4, dst);
                    }
                }
            }
        }
        if self.stack != before {
            self.record(before);
            self.tools.clear();
            self.refresh();
        }
        self.switch(dest);
    }

    pub(super) fn packed_sheet(&self) -> Option<&frames::Sheet> {
        self.sheet
            .as_ref()
            .filter(|_| self.layout != (self.stack.w, self.stack.h, 1))
    }
    pub(super) fn cell(&self, index: u32) -> Cell {
        if let Some(s) = self.packed_sheet() {
            return s.cell(self.variant, index);
        }
        let (w, h, _) = self.layout;
        let cols = self.stack.w.div_ceil(w);
        let x = index % cols * w;
        let y = index / cols * h;
        Cell {
            x,
            y,
            w: w.min(self.stack.w - x),
            h: h.min(self.stack.h - y),
        }
    }
    pub(super) fn uv(&self, c: Cell) -> Rect {
        let size = self.texture.size_vec2();
        Rect::from_min_size(
            pos2(c.x as f32 / size.x, c.y as f32 / size.y),
            vec2(c.w as f32, c.h as f32) / size,
        )
    }
    pub(super) fn switch(&mut self, n: u32) {
        self.pencil.reset();
        self.clear_selection();
        self.reverse = false;
        self.frame = n % self.layout.2;
        self.last = None;
        self.play = false;
    }
    pub(super) fn change_layout(&mut self, layout: (u32, u32, u32)) {
        self.play = false;
        self.switch(0);
        if let Some(s) = &self.sheet {
            let pack = layout != (self.stack.w, self.stack.h, 1);
            if pack != self.packed_sheet().is_some() {
                s.stack(&mut self.stack, pack);
                s.stack(&mut self.saved_stack, pack);
                s.image(&mut self.original_pixels, pack);
                self.original.set(
                    library::image_data(&self.original_pixels),
                    TextureOptions::NEAREST,
                );
                self.refresh();
            }
        }
        self.layout = layout;
        self.pivot = [None; 2];
        self.fit = true;
        self.zoom = 0.;
        self.pan = Vec2::ZERO;
    }
    fn toggle_play(&mut self, now: f64) {
        self.clear_selection();
        self.play = !self.play;
        self.tick = now;
        self.last = None;
    }
    pub(super) fn update_timeline(&mut self, ctx: &Context, shortcut: Option<usize>) {
        let n = self.layout.2;
        let now = ctx.input(|i| i.time);
        match shortcut {
            Some(8) => self.switch(self.frame + n - 1),
            Some(9) => self.switch(self.frame + 1),
            Some(settings::PLAYBACK) => self.toggle_play(now),
            _ => {}
        }
        if self.play {
            let delta = ((now - self.tick) * self.fps as f64).floor() as u32;
            if delta > 0 {
                let phase = if self.reverse {
                    2 * (n - 1) - self.frame
                } else {
                    self.frame
                };
                (self.frame, self.reverse) =
                    frames::playback(&self.key, n, phase.wrapping_add(delta));
                self.tick += delta as f64 / self.fps as f64;
            }
            // Playback stays live when the editor is visible on another monitor.
            if ctx.input(|i| i.viewport().minimized != Some(true)) {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                    (self.tick + 1. / self.fps as f64 - now).max(0.001),
                ));
            }
        }
    }
    pub(super) fn timeline(&mut self, ui: &mut Ui, keys: &Settings, previous: u32) -> Result<()> {
        let n = self.layout.2;
        ui.visuals_mut().interact_cursor = Some(CursorIcon::PointingHand);
        ui.horizontal_wrapped(|ui| -> Result<()> {
            ui.add(icons::image(
                ui,
                "ui/film_strip",
                ui.visuals().hyperlink_color,
            ));
            ui.colored_label(
                ui.visuals().hyperlink_color,
                format!("{} / {}", self.frame + 1, n),
            );
            ui.add_enabled_ui(n > 1, |ui| {
                if icon(ui, "ui/skip_back", &keys.hint(8)) {
                    self.switch(self.frame + n - 1);
                }
                if icon(
                    ui,
                    if self.play { "ui/pause" } else { "ui/play" },
                    if self.play {
                        tr("Pausar")
                    } else {
                        tr("Reproducir")
                    },
                ) {
                    self.toggle_play(ui.input(|i| i.time));
                    ui.ctx().request_repaint();
                }
                if icon(ui, "ui/skip_forward", &keys.hint(9)) {
                    self.switch(self.frame + 1);
                }
                ui.add(DragValue::new(&mut self.fps).range(1..=60).suffix(" fps"))
                    .context_menu(|ui| {
                        if ui
                            .button(format!(
                                "{} ({} fps)",
                                tr("Restablecer velocidad"),
                                DEFAULT_FPS
                            ))
                            .clicked()
                        {
                            self.fps = DEFAULT_FPS;
                            self.tick = ui.input(|i| i.time);
                            ui.close_menu();
                        }
                    });
            });
            ui.separator();
            let popup = ui.make_persistent_id("frame-layout");
            let [hit] = pixel::labeled_strip(
                ui,
                [(
                    "ui/film_strip",
                    tr("Fotogramas"),
                    ui.memory(|m| m.is_popup_open(popup)),
                )],
            );
            self.layout_options(ui, popup, hit);
            if let Some(s) = self.packed_sheet().filter(|s| s.variants() > 1) {
                let mut v = self.variant;
                let label = |i: usize| {
                    format!(
                        "{} {} / {} · {} f",
                        tr("Variante"),
                        i + 1,
                        s.variants(),
                        s.layout(i).2
                    )
                };
                ui.separator();
                if let Some(chart) = &s.connections {
                    let caption = if v == 0 {
                        "3×3".to_owned()
                    } else {
                        format!(
                            "{},{}",
                            (v - 1) % chart.cols as usize + 1,
                            (v - 1) / chart.cols as usize + 1
                        )
                    };
                    ui.menu_button(format!("Autotiles · {caption}"), |ui| {
                        if ui
                            .selectable_label(v == 0, tr("Bloques conectados"))
                            .clicked()
                        {
                            v = 0;
                            ui.close_menu();
                        }
                        ui.separator();
                        ui.spacing_mut().item_spacing = Vec2::splat(pixel::UNIT);
                        let side = (((ui.ctx().screen_rect().width() - 72.) / chart.cols as f32)
                            .min(28.)
                            / 2.)
                            .floor()
                            .max(6.)
                            * 2.;
                        ScrollArea::vertical()
                            .max_height((ui.ctx().screen_rect().height() * 0.53).min(460.))
                            .show(ui, |ui| {
                                for y in 0..chart.rows {
                                    ui.horizontal(|ui| {
                                        for x in 0..chart.cols {
                                            let i = (x + chart.cols * y) as usize + 1;
                                            let c = chart.cell(i, self.frame);
                                            let (r, hit) = ui.allocate_exact_size(
                                                Vec2::splat(side),
                                                Sense::click(),
                                            );
                                            let p = ui.painter();
                                            p.rect_filled(r, 0., ui.visuals().extreme_bg_color);
                                            p.image(
                                                if self.compare {
                                                    self.original.id()
                                                } else {
                                                    self.texture.id()
                                                },
                                                r.shrink(2.),
                                                self.uv(c),
                                                Color32::WHITE,
                                            );
                                            if hit.hovered() || v == i {
                                                p.rect_stroke(
                                                    r,
                                                    0.,
                                                    Stroke::new(
                                                        pixel::UNIT,
                                                        ui.visuals().hyperlink_color,
                                                    ),
                                                    StrokeKind::Inside,
                                                );
                                            }
                                            if hit.clicked() {
                                                v = i;
                                                ui.close_menu();
                                            }
                                            hit.on_hover_cursor(CursorIcon::PointingHand)
                                                .on_hover_text(format!(
                                                    "{} · {},{}",
                                                    tr("Conexión"),
                                                    x + 1,
                                                    y + 1
                                                ));
                                        }
                                    });
                                }
                            });
                    });
                } else {
                    ComboBox::from_id_salt("tile-variant")
                        .selected_text(label(v))
                        .show_ui(ui, |ui| {
                            for i in 0..s.variants() {
                                ui.selectable_value(&mut v, i, label(i));
                            }
                        });
                }
                if v != self.variant {
                    let layout = s.layout(v);
                    let (frame, playing) = (self.frame, self.play);
                    self.change_layout(layout);
                    self.variant = v;
                    self.frame = frame.min(layout.2 - 1);
                    self.play = playing && layout.2 > 1;
                }
            }
            Ok(())
        })
        .inner?;
        ScrollArea::horizontal()
            .id_salt(&self.key)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 3.;
                ui.horizontal(|ui| {
                    for i in 0..self.layout.2 {
                        let (r, res) = ui.allocate_exact_size(vec2(55., 66.), Sense::click());
                        let res = res.on_hover_cursor(CursorIcon::PointingHand);
                        if res.clicked() {
                            self.switch(i);
                        }
                        res.context_menu(|ui| {
                            for (delta, label) in [
                                (1, tr("Transferir al siguiente fotograma")),
                                (-1, tr("Transferir al fotograma anterior")),
                            ] {
                                if ui
                                    .add_enabled(self.can_transfer(i, delta), Button::new(label))
                                    .clicked()
                                {
                                    self.transfer_frame(i, delta);
                                    ui.close_menu();
                                    ui.ctx().request_repaint();
                                }
                            }
                        });
                        let selected = self.frame == i;
                        pixel::bevel(ui.painter(), r, selected, res.hovered());
                        let c = self.cell(i);
                        let sz = vec2(c.w as f32, c.h as f32);
                        let slot = Rect::from_center_size(
                            r.center() - vec2(0., 8.),
                            sz * (39. / sz.max_elem()),
                        );
                        ui.painter().image(
                            if self.compare {
                                self.original.id()
                            } else {
                                self.texture.id()
                            },
                            slot,
                            self.uv(c),
                            Color32::WHITE,
                        );
                        ui.painter().text(
                            r.center_bottom() - vec2(0., 12.),
                            Align2::CENTER_CENTER,
                            (i + 1).to_string(),
                            FontId::proportional(pixel::TYPE),
                            if selected {
                                ui.visuals().extreme_bg_color
                            } else {
                                ui.visuals().text_color()
                            },
                        );
                        if selected && previous != i {
                            res.scroll_to_me(None);
                        }
                    }
                });
            });
        Ok(())
    }
    pub(super) fn layout_options(&mut self, ui: &mut Ui, popup: Id, hit: Response) {
        let hit = hit.on_hover_text(tr(
            "Dividir la hoja en fotogramas o ver la textura completa",
        ));
        if hit.clicked() {
            ui.memory_mut(|m| m.toggle_popup(popup));
        }
        egui::popup::popup_below_widget(
            ui,
            popup,
            &hit,
            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.set_min_width(212.);
                if ui.button(tr("Detección automática")).clicked() {
                    self.change_layout(
                        self.sheet
                            .as_ref()
                            .map_or(self.detected, |s| s.layout(self.variant)),
                    );
                    ui.memory_mut(|m| m.close_popup());
                }
                if ui.button(tr("Hoja completa")).clicked() {
                    self.change_layout((self.stack.w, self.stack.h, 1));
                    ui.memory_mut(|m| m.close_popup());
                }
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup(ctx: &Context, root: &Path) -> Result<App> {
        let mut app = App::new(ctx);
        app.state = root.join("data");
        app.root = root.join("packs");
        app.source = root.join("src");
        app.open_canvas(ctx, app.root.join("test"), ICON.into())?;
        let e = &mut app.tabs[0].editor;
        e.key = "sample.xnb".into();
        e.stack = Stack::new(RgbaImage::new(16, 8));
        e.layout = (8, 8, 2);
        e.step = 2;
        e.stack.block(2, 2, 2, [255, 0, 0, 255], false);
        e.refresh();
        Ok(app)
    }

    #[test]
    fn original_timeline_and_tool_shortcuts() -> Result<()> {
        let ctx = Context::default();
        let tmp = tempfile::tempdir()?;
        let mut app = setup(&ctx, tmp.path())?;
        let e = &mut app.tabs[0].editor;
        e.compare = true;
        let out = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default()
                .show(ctx, |ui| e.timeline(ui, &Settings::default(), 0).unwrap());
        });
        assert_eq!(
            out.shapes
                .iter()
                .filter(|s| s.shape.texture_id() == e.original.id())
                .count(),
            2
        );
        assert!(!out
            .shapes
            .iter()
            .any(|s| s.shape.texture_id() == e.texture.id()));
        let before = e.stack.clone();
        let _ = ctx.run(
            RawInput {
                events: vec![Event::Key {
                    key: Key::M,
                    physical_key: None,
                    modifiers: Modifiers::NONE,
                    pressed: true,
                    repeat: false,
                }],
                ..Default::default()
            },
            |ctx| app.view(ctx).unwrap(),
        );
        let e = &app.tabs[0].editor;
        assert!(e.compare && e.tool == 4 && e.stack == before);
        let frame = |app: &mut App, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 800.))),
                    events,
                    ..Default::default()
                },
                |ctx| app.view(ctx).unwrap(),
            )
        };
        let output = frame(&mut app, vec![]);
        let original = app.tabs[0].editor.original.id();
        let pos = output
            .shapes
            .iter()
            .filter(|s| s.shape.texture_id() == original)
            .map(|s| s.shape.visual_bounding_rect())
            .max_by(|a, b| a.width().total_cmp(&b.width()))
            .unwrap()
            .center();
        let out = frame(&mut app, vec![Event::PointerMoved(pos)]);
        assert!(out.shapes.iter().any(|s| ctx
            .tex_manager()
            .read()
            .meta(s.shape.texture_id())
            .is_some_and(|t| t.name == "cursor-tools/select")));
        let click = |app: &mut App| {
            for pressed in [true, false] {
                frame(
                    app,
                    vec![Event::PointerButton {
                        pos,
                        pressed,
                        button: PointerButton::Primary,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
        };
        app.tabs[0].editor.original_pixels =
            RgbaImage::from_pixel(16, 8, image::Rgba([11, 22, 33, 255]));
        let ink = app.tabs[0].editor.ink;
        click(&mut app);
        assert_eq!(app.tabs[0].editor.ink, ink);
        assert!(app.tabs[0].editor.tools.mask.is_empty());
        app.tabs[0].editor.choose_tool(3);
        click(&mut app);
        assert_eq!(app.tabs[0].editor.ink, [11, 22, 33, 255]);
        assert!(app.tabs[0].editor.stack == before);
        Ok(())
    }

    #[test]
    fn edge_nudges_recover_pixels_and_selection() -> Result<()> {
        let ctx = Context::default();
        let tmp = tempfile::tempdir()?;
        let mut app = setup(&ctx, tmp.path())?;
        let e = &mut app.tabs[0].editor;
        e.stack.block(0, 2, 2, [12, 22, 44, 255], false);
        e.refresh();
        let before = e.stack.clone();
        e.set_selection([(0, 1), (1, 1)].into_iter().collect());
        e.nudge((-1, 0));
        assert_eq!(e.flat[(0, 2)].0, [255, 0, 0, 255]);
        e.nudge((-1, 0));
        assert!(e.tools.mask.is_empty());
        e.nudge((1, 0));
        e.nudge((1, 0));
        assert!(e.stack == before);
        assert_eq!(e.tools.mask.len(), 2);
        e.history(false);
        assert_eq!(e.flat[(0, 2)].0, [255, 0, 0, 255]);
        Ok(())
    }

    #[test]
    fn timeline_context_menus() -> Result<()> {
        let ctx = Context::default();
        let tmp = tempfile::tempdir()?;
        let mut app = setup(&ctx, tmp.path())?;
        let e = &mut app.tabs[0].editor;
        e.fps = 24;
        let frame = |e: &mut Editor, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 500.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default()
                        .show(ctx, |ui| e.timeline(ui, &Settings::default(), 0).unwrap());
                },
            )
        };
        let find = |e: &mut Editor, label: &str| {
            frame(e, vec![]);
            frame(e, vec![])
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.job.text == label => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing {label}"))
        };
        let click = |e: &mut Editor, pos, button| {
            frame(e, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(
                    e,
                    vec![Event::PointerButton {
                        pos,
                        button,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
        };
        for (field, option) in [
            ("24 fps", "Restablecer velocidad (8 fps)"),
            ("1", "Transferir al siguiente fotograma"),
        ] {
            let pos = find(e, field);
            click(e, pos, PointerButton::Secondary);
            let item = find(e, option);
            click(e, item, PointerButton::Primary);
        }
        assert_eq!(e.fps, DEFAULT_FPS);
        assert_eq!(e.frame, 1);
        assert_eq!(e.flat[(10, 2)].0, [255, 0, 0, 255]);
        Ok(())
    }

    #[test]
    fn transfer_keeps_layers_and_undo() -> Result<()> {
        let ctx = Context::default();
        let tmp = tempfile::tempdir()?;
        let mut app = setup(&ctx, tmp.path())?;
        let e = &mut app.tabs[0].editor;
        e.stack.block(8, 0, 2, [33; 4], false);
        for i in 1..=3 {
            e.stack.layers.push(Layer::new("test", vec![0; 16 * 8 * 4]));
            e.stack.active = i;
            e.stack.block(0, 0, 2, [i as u8; 4], false);
        }
        e.stack.layers[2].locked = true;
        e.stack.layers[3].visible = false;
        e.refresh();
        let before = e.stack.clone();
        e.transfer_frame(0, 1);
        assert_eq!(e.frame, 1);
        assert!(!e.can_transfer(1, 1));
        assert_eq!(&e.stack.layers[0].bytes[32..36], &[33; 4]);
        assert_eq!(&e.stack.layers[0].bytes[168..172], &[255, 0, 0, 255]);
        assert_eq!(&e.stack.layers[1].bytes[32..36], &[1; 4]);
        assert!(e.stack.layers[2..] == before.layers[2..]);
        e.history(false);
        assert!(e.stack == before);
        assert!(!e.can_transfer(0, -1));
        e.transfer_frame(1, -1);
        assert_eq!(e.frame, 0);
        assert_eq!(&e.stack.layers[0].bytes[..4], &[33; 4]);
        assert!(e.stack.layers[2..] == before.layers[2..]);
        e.history(false);
        assert!(e.stack == before);
        Ok(())
    }

    #[test]
    fn selection_arrows_and_clipboard_away_from_canvas() -> Result<()> {
        let ctx = Context::default();
        let tmp = tempfile::tempdir()?;
        let mut app = setup(&ctx, tmp.path())?;
        let frame = |app: &mut App, events| {
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 800.))),
                    events,
                    ..Default::default()
                },
                |ctx| app.view(ctx).unwrap(),
            );
        };
        let key = |key| {
            [true, false]
                .map(|pressed| Event::Key {
                    key,
                    physical_key: None,
                    modifiers: Modifiers::NONE,
                    pressed,
                    repeat: false,
                })
                .to_vec()
        };
        frame(&mut app, vec![Event::PointerMoved(pos2(4., 4.))]);
        app.tabs[0]
            .editor
            .set_selection([(1, 1)].into_iter().collect());
        frame(&mut app, key(Key::C));
        assert!(!app.tabs[0].editor.available(15));
        frame(&mut app, vec![Event::Copy]);
        assert!(app.tabs[0].editor.available(15));
        for (k, p) in [
            (Key::ArrowRight, (2, 1)),
            (Key::ArrowDown, (2, 2)),
            (Key::ArrowLeft, (1, 2)),
            (Key::ArrowUp, (1, 1)),
        ] {
            frame(&mut app, key(k));
            let e = &app.tabs[0].editor;
            assert_eq!(e.frame, 0);
            assert!(e.tools.mask.contains(&p));
            assert_eq!(e.flat[(p.0 as u32 * 2, p.1 as u32 * 2)].0, [255, 0, 0, 255]);
        }
        app.tabs[0].editor.clear_selection();
        frame(&mut app, key(Key::ArrowRight));
        assert_eq!(app.tabs[0].editor.frame, 1);
        frame(&mut app, vec![Event::Paste(String::new())]);
        assert_eq!(app.tabs[0].editor.flat[(10, 2)].0, [255, 0, 0, 255]);
        Ok(())
    }
}
