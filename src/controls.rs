use super::*;

impl tools::ColorMatch {
    fn controls(&mut self, ui: &mut Ui) {
        let width = ui.max_rect().width().min(348.);
        if ui.available_size_before_wrap().x < width {
            ui.end_row();
        }
        let compact = width < 306.;
        ui.allocate_ui_with_layout(vec2(width, 34.), Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = if compact { 3. } else { 6. };
            pixel::checkbox(ui, &mut self.contiguous, tr("Contiguo")).on_hover_text(
                tr("Activado: solo celdas conectadas por un lado.\nDesactivado: incluye las zonas separadas.")
            );
            if !compact {
                ui.separator();
            }
            ui.label(tr("Tolerancia")).on_hover_text(
                tr("Diferencia máxima de cada canal respecto al color inicial, incluida la transparencia.\n0 exige el mismo color y 255 admite todos.")
            );
            ui.spacing_mut().slider_width = pixel::track_width(ui,"").clamp(48.,110.);
            pixel::slider(ui, &mut self.tolerance, 0., 255., "", "");
        });
    }
}

impl Editor {
    pub(super) fn tool_options(&mut self, ui: &mut Ui, keys: &Settings) -> Result<()> {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3., 4.);
            // Fit the twelve selection keys and their separators on one row when possible.
            let space_per_key = (ui.max_rect().width() - 18.) / 12.;
            let key_width = (space_per_key / pixel::UNIT).floor().clamp(13., 17.) * pixel::UNIT;
            ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
            let padding = ui.spacing().button_padding;
            ui.visuals_mut().interact_cursor = Some(CursorIcon::PointingHand);
            ui.spacing_mut().button_padding.x = 4. + pixel::UNIT;
            ui.selectable_value(&mut self.step, 2, "2×2")
                .on_hover_text(keys.hint(13));
            ui.selectable_value(&mut self.step, 1, "1×1")
                .on_hover_text(keys.hint(13));
            ui.spacing_mut().button_padding = padding;
            if self.tools.grid != self.step {
                self.pencil.reset();
                self.clear_selection();
                self.tools.grid = self.step;
            }
            if self.available(12) {
                let [hit] = pixel::labeled_strip(
                    ui,
                    [("menus/original", tr("Ver original"), self.compare)],
                );
                self.compare ^= hit.on_hover_text(keys.hint(12)).clicked();
            }
            ui.separator();
            self.symmetry_buttons(ui);

            // Keep the tool options together, with the same row height when
            // switching tools so a fitted sprite stays under the pointer.
            if ui.available_size_before_wrap().x < 332. {
                ui.end_row();
                ui.allocate_space(vec2(0., 34.));
            }
            if !self.play {
                // Keep the canvas in place while comparing the same pixels.
                if self.compare {
                    ui.disable();
                }
                let selection_controls = self.selecting() || self.tool == 7;
                if selection_controls {
                    if ui.available_size_before_wrap().x < 12. * key_width + 18. {
                        ui.end_row();
                    }
                    self.selection_buttons(ui, keys, key_width);
                }
                if matches!(self.tool, 8..=10) {
                    ui.menu_button(tr("Alfa"), |ui| {
                        ui.spacing_mut().slider_width = 110.;
                        for (label, value) in [
                            (tr("Izq."), &mut self.ink[3]),
                            (tr("Der."), &mut self.secondary[3]),
                        ] {
                            ui.horizontal(|ui| {
                                ui.add_sized(vec2(44., 24.), Label::new(label));
                                pixel::slider(ui, value, 0., 255., "", "");
                            });
                        }
                    })
                    .response
                    .on_hover_text(tr("Transparencia de los colores principal y secundario"));
                }
                if matches!(self.tool, 0 | 1) {
                    self.brush_controls(ui, &keys.hint(EditCommand::Brush.index()))?;
                    let [preview] = pixel::icon_strip(
                        ui,
                        [(
                            "ui/eye",
                            tr("Previsualizar el trazo antes de pintar"),
                            28.,
                            self.brush_preview,
                        )],
                    );
                    self.brush_preview ^= preview.clicked();
                    if self.tool == 0 {
                        pixel::checkbox(ui, &mut self.pencil.perfect, tr("Pixel Perfect"))
                            .on_hover_text(tr(
                                "Evita píxeles extra en las esquinas al dibujar a mano alzada.",
                            ));
                    }
                }
                if matches!(self.tool, 9 | 10) {
                    let label = if self.tool == 9 {
                        tr("Cuadrado")
                    } else {
                        tr("Círculo")
                    };
                    ui.toggle_value(&mut self.constrain_shape, label)
                        .on_hover_text(tr("Mantener el mismo ancho y alto · Shift"));
                }
                if selection_controls || !self.tools.mask.is_empty() {
                    if ui.available_size_before_wrap().x < 8. * key_width + 18. {
                        ui.end_row();
                    }
                    ui.separator();
                    let enabled = !self.tools.mask.is_empty();
                    let row = Layout::left_to_right(Align::Center);
                    ui.allocate_ui_with_layout(vec2(5. * key_width, 34.), row, |ui| {
                        if !enabled || !self.editable() {
                            ui.disable();
                        }
                        self.transform_bar(ui, keys, key_width);
                    });
                    let [save_brush, invert] = ui
                        .allocate_ui_with_layout(vec2(3. * key_width, 34.), row, |ui| {
                            if !enabled {
                                ui.disable();
                            }
                            let [create, deselect, invert] = pixel::icon_strip(
                                ui,
                                [
                                    (
                                        "ui/brush_add",
                                        keys.hint(EditCommand::Brush.index()),
                                        key_width,
                                        false,
                                    ),
                                    ("ui/deselect", keys.hint(27), key_width, false),
                                    (
                                        "ui/selection_invert",
                                        keys.hint(EditCommand::InvertMask.index()),
                                        key_width,
                                        false,
                                    ),
                                ],
                            );
                            if deselect.clicked() {
                                self.clear_selection();
                            }
                            [create.clicked(), invert.clicked()]
                        })
                        .inner;
                    if invert {
                        self.run_command(EditCommand::InvertMask)?;
                    }
                    if save_brush {
                        self.brush_from_selection()?;
                    }
                }
                // Keep the selection and transform strips together for the wand.
                match self.tool {
                    2 => self.bucket.controls(ui),
                    6 => self.wand.controls(ui),
                    _ => {}
                }
            }
            Ok(())
        })
        .inner
    }

    pub(super) fn canvas_notice(&mut self, ui: &Ui, canvas: Rect) -> bool {
        let ctx = ui.ctx();
        let layer = &self.stack.layers[self.stack.active];
        let label = match (self.compare, layer.visible, layer.locked) {
            (true, _, _) => tr("Viendo original   ×"),
            (false, false, true) => tr("Capa oculta y bloqueada"),
            (false, false, false) => tr("Capa oculta"),
            (false, true, true) => tr("Capa bloqueada"),
            _ => return false,
        };
        let interval = if self.compare { 0.9 } else { 0.45 };
        let phase = ctx.input(|i| i.time).rem_euclid(interval * 2.);
        let wait = interval - phase.rem_euclid(interval);
        pixel::animate_after(ctx, wait);
        let accent = ui.visuals().hyperlink_color;
        let secondary = pixel::legible(ui.visuals().text_color(), accent);
        let (bg, fg) = if phase < interval {
            (accent, secondary)
        } else {
            (secondary, accent)
        };
        let stroke = Stroke::new(pixel::UNIT, secondary);
        let top = canvas.center_top() + vec2(0., 12.);
        if !self.compare {
            // A passive warning never captures a pointer or interrupts a drag.
            let p = ui.painter_at(canvas);
            let text = p.layout_no_wrap(label.into(), FontId::proportional(pixel::TYPE), fg);
            let rect = Align2::CENTER_TOP.anchor_size(top, vec2(text.size().x + 18., 32.));
            if rect.contains(ctx.pointer_hover_pos().unwrap_or(Pos2::ZERO)) {
                ctx.set_cursor_icon(CursorIcon::Default);
            }
            p.rect(rect, 0., bg, stroke, StrokeKind::Inside);
            p.galley(rect.center() - text.size() * 0.5, text, fg);
            return ctx.pointer_hover_pos().is_some_and(|p| rect.contains(p));
        }
        Area::new(Id::new("original-notice"))
            .order(Order::Foreground)
            .movable(false)
            .pivot(Align2::CENTER_TOP)
            .fixed_pos(top)
            .show(ctx, |ui| {
                let hit = ui.add(
                    Button::new(RichText::new(label).color(fg))
                        .fill(bg)
                        .stroke(stroke)
                        .min_size(vec2(0., 32.)),
                );
                let hovered = hit.hovered();
                if hit
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(tr("Volver a la edición"))
                    .clicked()
                {
                    self.compare = false;
                }
                hovered
            })
            .inner
    }
    pub(super) fn preview_panel(
        &mut self,
        ui: &mut Ui,
        canvas: &settings::CanvasPrefs,
    ) -> (Painter, Rect) {
        let cell = self.cell(self.frame);
        let connected = self.packed_sheet().is_some_and(|s| s.connections.is_some());
        let slopes = self.packed_sheet().and_then(|s| s.slopes);
        if connected || slopes.is_some() {
            pixel::checkbox(ui, &mut self.connected_preview, tr("Bloques conectados"));
        }
        let linked = !self.compare && (self.sheet.is_none() || self.packed_sheet().is_some());
        if let Some(other) = self.companion.as_mut().filter(|_| linked) {
            pixel::checkbox(ui, &mut other.enabled, &other.name);
        }
        let chart = self
            .sheet
            .as_ref()
            .filter(|_| connected)
            .and_then(|s| s.connections.as_ref())
            .filter(|_| self.connected_preview);
        let slopes = slopes.filter(|_| self.connected_preview);
        let size = chart.map_or(
            if slopes.is_some() {
                Vec2::splat(32.)
            } else {
                vec2(cell.w as f32, cell.h as f32)
            },
            |c| Vec2::splat(c.extent() as f32),
        );
        ui.spacing_mut().slider_width = pixel::track_width(ui, "%");
        pixel::slider(ui, &mut self.preview_zoom, 10., 800., "", "%");
        let (area, res) = ui.allocate_exact_size(
            ui.available_size().max(Vec2::splat(1.)),
            Sense::click_and_drag(),
        );
        if res.hovered() {
            let wheel = ui.input(|i| i.raw_scroll_delta.y);
            if wheel != 0. {
                let z = self.preview_zoom as f32;
                self.preview_zoom = (if wheel > 0. { z * 1.2 } else { z / 1.2 })
                    .round()
                    .clamp(10., 800.) as u32;
            }
        }
        if res.double_clicked() {
            self.preview_zoom = 100;
            self.preview_pan = Vec2::ZERO;
        }
        let fit = (area.width() / size.x).min(area.height() / size.y);
        let extent = size * (fit * self.preview_zoom as f32 / 100.);
        let limit = ((extent - area.size()) * 0.5).max(Vec2::ZERO);
        self.preview_pan = (self.preview_pan + res.drag_delta()).clamp(-limit, limit);
        let rect = Rect::from_center_size(area.center() + self.preview_pan, extent);
        let painter = ui.painter_at(area);
        checker(&painter, rect.intersect(area), area.min, canvas);
        let texture = if self.compare {
            self.original.id()
        } else {
            self.texture.id()
        };
        let other = self
            .companion
            .as_ref()
            .filter(|o| linked && o.enabled && (!o.plasma || self.variant == 0));
        let mut tick = self.frame;
        if other.is_some_and(|o| o.plasma) {
            tick = (ui.input(|i| i.time) * self.fps as f64) as u32;
            pixel::animate_after(ui.ctx(), 1. / self.fps as f64);
        }
        let draw = |c: crate::model::Cell, r: Rect| {
            let overlay = |o: &frames::CompanionView| {
                painter.image(o.texture.id(), r, o.uv(c, tick), Color32::WHITE)
            };
            if let Some(o) = other.filter(|o| o.behind) {
                overlay(o);
            }
            painter.image(texture, r, self.uv(c), Color32::WHITE);
            if let Some(o) = other.filter(|o| !o.behind) {
                overlay(o);
            }
        };
        let mut target = rect;
        if let Some(chart) = chart {
            let scale = extent.x / size.x;
            for (part, x, y) in chart.parts(self.variant, self.frame) {
                let r = Rect::from_min_size(
                    rect.min + vec2(x as f32, y as f32) * scale,
                    Vec2::splat(part.w as f32 * scale),
                );
                draw(part, r);
                if part == cell {
                    target = r;
                }
            }
        } else if let Some(order) = slopes {
            for (i, v) in order.into_iter().enumerate() {
                let part = self.sheet.as_ref().unwrap().cell(v, 0);
                let r = Rect::from_min_size(
                    rect.min + vec2((i % 2) as f32, (i / 2) as f32) * extent * 0.5,
                    extent * 0.5,
                );
                draw(part, r);
                if v == self.variant {
                    target = r;
                }
            }
        } else {
            draw(cell, rect);
        }
        res.on_hover_text(tr("Rueda: zoom · Arrastrar: mover · Doble clic: ajustar"));
        (painter, target)
    }
}

#[test]
fn color_controls_remember_each_tool_independently() -> Result<()> {
    let ctx = Context::default();
    let root = std::env::temp_dir().join(format!("ts-color-controls-{}", std::process::id()));
    let lib = Library::new(
        root.join("pack"),
        root.join("src"),
        root.join("data"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
    let keys = Settings::default();
    let frame = |e: &mut Editor, events| {
        ctx.run(
            RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(650., 380.))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| e.tool_options(ui, &keys).unwrap());
            },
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
    for tool in [6, 2] {
        e.tool = tool;
        let out = frame(&mut e, vec![]);
        let check = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.job.text == "Contiguo" => {
                    Some(t.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap();
        let rail = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Rect(r) if r.rect.height() == 12. && r.rect.width() >= 48. => Some(r.rect),
                _ => None,
            })
            .unwrap();
        if tool == 6 {
            click(&mut e, check);
            click(&mut e, rail.right_center() - vec2(2., 0.));
            assert!(!e.wand.contiguous);
            assert_eq!(e.wand.tolerance, 255);
        } else {
            assert!(e.bucket.contiguous);
            assert_eq!(e.bucket.tolerance, 0);
            click(&mut e, rail.center());
            assert_eq!(e.bucket.tolerance, 128);
            assert!(!e.wand.contiguous);
            assert_eq!(e.wand.tolerance, 255);
        }
    }
    assert!(!e.dirty && e.undo.is_empty());
    Ok(())
}
