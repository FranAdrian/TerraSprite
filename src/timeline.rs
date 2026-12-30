use super::*;
use crate::model::Cell;
impl Editor {
    pub(super) fn cell(&self, index: u32) -> Cell {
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
        self.frame = n % self.layout.2;
        self.last = None;
        self.play = false;
    }
    pub(super) fn change_layout(&mut self, layout: (u32, u32, u32)) {
        self.switch(0);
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
                self.frame = (self.frame + delta % n) % n;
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
            ui.add(DragValue::new(&mut self.fps).range(1..=60).suffix(" fps"));
            ui.separator();
            if ui
                .add_enabled(
                    self.available(14),
                    Button::new(if self.tools.mask.is_empty() {
                        tr("Copiar cuadro")
                    } else {
                        tr("Copiar selección")
                    }),
                )
                .on_hover_text(keys.hint(14))
                .clicked()
            {
                self.copy_cells()?;
            }
            if ui
                .add_enabled(self.available(15), Button::new(tr("Pegar")))
                .on_hover_text(keys.hint(15))
                .clicked()
            {
                self.paste_cells()?;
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
                    for i in 0..n {
                        let (r, res) = ui.allocate_exact_size(vec2(55., 66.), Sense::click());
                        if res.clicked() {
                            self.switch(i);
                        }
                        let selected = self.frame == i;
                        pixel::bevel(ui.painter(), r, selected, res.hovered());
                        let c = self.cell(i);
                        let sz = vec2(c.w as f32, c.h as f32);
                        let slot = Rect::from_center_size(
                            r.center() - vec2(0., 8.),
                            sz * (39. / sz.max_elem()),
                        );
                        ui.painter()
                            .image(self.texture.id(), slot, self.uv(c), Color32::WHITE);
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
                    self.change_layout(self.detected);
                    ui.memory_mut(|m| m.close_popup());
                }
                if ui.button(tr("Hoja completa")).clicked() {
                    self.change_layout((self.stack.w, self.stack.h, 1));
                    ui.memory_mut(|m| m.close_popup());
                }
                ui.separator();
                ui.label(tr("División manual"));
                ui.add(
                    DragValue::new(&mut self.cols)
                        .range(1..=self.stack.w.min(128))
                        .prefix(tr("Columnas")),
                );
                ui.add(
                    DragValue::new(&mut self.rows)
                        .range(1..=self.stack.h.min(256))
                        .prefix(tr("Filas")),
                );
                let valid = self.stack.w % self.cols == 0
                    && self.stack.h % self.rows == 0
                    && self.rows * self.cols <= 512;
                if !valid {
                    ui.label(tr("Usa divisores exactos y hasta 512 cuadros."));
                }
                if ui.add_enabled(valid, Button::new(tr("Aplicar"))).clicked() {
                    self.change_layout((
                        self.stack.w / self.cols,
                        self.stack.h / self.rows,
                        self.cols * self.rows,
                    ));
                    ui.memory_mut(|m| m.close_popup());
                }
            },
        );
    }
}
