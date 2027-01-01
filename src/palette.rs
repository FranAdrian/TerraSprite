use super::*;

pub(super) fn hex([r, g, b, a]: [u8; 4]) -> String {
    if a == 255 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
    }
}

pub(super) fn swatch(ui: &Ui, rect: Rect, color: [u8; 4]) {
    draw_sample(ui.painter(), rect, color);
}

// Draw a mesh so the pixel bevel pass leaves all four corners intact.
fn draw_sample(painter: &egui::Painter, rect: Rect, [r, g, b, a]: [u8; 4]) {
    let mut mesh = Mesh::default();
    if a < 255 {
        let n = 6.;
        for i in 0..(rect.width() / n).ceil() as usize {
            for j in 0..(rect.height() / n).ceil() as usize {
                let sq =
                    Rect::from_min_size(rect.min + vec2(i as f32, j as f32) * n, Vec2::splat(n));
                mesh.add_colored_rect(
                    sq.intersect(rect),
                    Color32::from_gray(if (i + j) % 2 == 0 { 200 } else { 236 }),
                );
            }
        }
    }
    mesh.add_colored_rect(rect, Color32::from_rgba_unmultiplied(r, g, b, a));
    painter.add(Shape::mesh(mesh));
}

pub(super) fn swatch_grid(width: f32, zoom: i32) -> (usize, f32) {
    let px = pixel::UNIT;
    // A resize only changes the wrap point. Zoom controls the square size.
    let pitch = (26. + 4. * zoom as f32).clamp(5. * px, (width + px).max(5. * px));
    let cols = ((width + px) / pitch).floor().max(1.) as usize;
    (cols, pitch)
}

fn invert(color: &mut [u8; 4]) {
    for channel in &mut color[..3] {
        *channel = 255 - *channel;
    }
}

pub(super) fn parse_hex(text: &str) -> Option<[u8; 4]> {
    let text = text.trim();
    let digits = text.strip_prefix('#').unwrap_or(text);
    if !matches!(digits.len(), 6 | 8) || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok()?;
    Some(if digits.len() == 6 {
        (value << 8 | 255).to_be_bytes()
    } else {
        value.to_be_bytes()
    })
}

#[derive(Clone, Copy)]
enum ColorTarget {
    Sample(usize),
    Primary,
    Secondary,
}

pub(super) struct SampleEdit {
    target: ColorTarget,
    code: String,
    color: [u8; 4],
    hue: f32,
}

pub(super) fn channels(ui: &mut Ui, color: &mut [u8; 4], hue: &mut f32) {
    let mut rgb = [color[0], color[1], color[2]];
    pixel::channels(ui, &mut rgb, hue);
    color[..3].copy_from_slice(&rgb);
}

impl SampleEdit {
    fn new(target: ColorTarget, color: [u8; 4], hue: f32) -> Self {
        Self {
            target,
            color,
            hue,
            code: hex(color),
        }
    }

    fn properties(&mut self, ui: &mut Ui) -> bool {
        let previous = self.color;
        pixel::picker(ui, &mut self.color, &mut self.hue);
        channels(ui, &mut self.color, &mut self.hue);
        if previous != self.color {
            self.code = hex(self.color);
        }
        ui.horizontal(|ui| {
            ui.label("Hex");
            if pixel::primary_field(ui, TextEdit::singleline(&mut self.code).desired_width(124.))
                .changed()
            {
                if let Some(color) = parse_hex(&self.code) {
                    self.color = color;
                }
            }
            let valid = parse_hex(&self.code).is_some();
            if !valid {
                ui.label("RRGGBB[AA]");
            }
            valid
        })
        .inner
    }
}

impl Editor {
    pub(super) fn palette_panel(
        &mut self,
        ui: &mut Ui,
        lib: &mut Library,
        panels: &mut dock::LayoutState,
    ) -> bool {
        let zoom = panels.palette_zoom(ui);
        let book = &mut lib.palettes;
        let previous = book.active;
        ui.spacing_mut().item_spacing = Vec2::splat(4.);
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 36.).max(42.);
            ui.spacing_mut().button_padding = vec2(6., 3.);
            ComboBox::from_id_salt("project-palettes")
                .width(width)
                .truncate()
                .selected_text(&book.current().name)
                .icon(|ui, rect, visuals, _, _| {
                    for (y, w) in [10., 6., 2.].into_iter().enumerate() {
                        let p = rect.center().round() + vec2(0., y as f32 * 2. - 2.);
                        ui.painter().rect_filled(
                            Rect::from_center_size(p, vec2(w, 2.)),
                            0.,
                            visuals.fg_stroke.color,
                        );
                    }
                })
                .show_ui(ui, |ui| {
                    ui.set_min_width(width);
                    for (i, palette) in book.items.iter().enumerate() {
                        ui.selectable_value(&mut book.active, i, &palette.name)
                            .on_hover_text(format!(
                                "{} · {} {}",
                                palette.name,
                                palette.colors.len(),
                                tr("colores")
                            ));
                    }
                })
                .response
                .on_hover_text(format!(
                    "{}\n{}",
                    book.current().name,
                    tr("Ctrl + rueda: tamaño de las muestras")
                ));
            ui.spacing_mut().button_padding.x = 10.;
            ui.menu_button("...", |ui| {
                if let Some(action) = PaletteAction::menu(ui) {
                    self.palette_action = Some(action);
                }
            })
            .response
            .on_hover_text(tr("Gestionar paletas"));
        });
        let switched = previous != book.active;
        if switched {
            self.drag_sample = None;
            ui.ctx().request_repaint();
        }
        ui.spacing_mut().scroll.floating = false;
        // Decide from the full panel, never from the scroll area's animated
        // inner width. Otherwise shrinking the squares can hide the scrollbar,
        // making them expand again on the very next frame.
        let count = book.current().colors.len();
        let width = ui.available_width();
        let (cols, pitch) = swatch_grid(width, zoom);
        let full_height = count.div_ceil(cols) as f32 * pitch - pixel::UNIT;
        let grid = if full_height > ui.available_height() {
            swatch_grid(width - ui.spacing().scroll.allocated_width(), zoom)
        } else {
            (cols, pitch)
        };
        let changed = ScrollArea::vertical()
            .id_salt(("samples", &lib.state, book.active))
            .min_scrolled_height(0.)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if lib.palettes.current().colors.is_empty() {
                    ui.label(tr("Paleta vacía"));
                    if ui.button(tr("Generar desde la textura…")).clicked() {
                        self.palette_action = Some(PaletteAction::Generate);
                    }
                    if ui.button(tr("Importar paleta…")).clicked() {
                        self.palette_action = Some(PaletteAction::Import);
                    }
                }
                self.swatches(ui, lib, grid)
            })
            .inner;
        switched || changed
    }

    fn swatches(&mut self, ui: &mut Ui, lib: &mut Library, (cols, pitch): (usize, f32)) -> bool {
        let px = pixel::UNIT;
        let width = ui.available_width();
        let side = pitch - px;
        let count = lib.palettes.current().colors.len();
        let rows = count.div_ceil(cols);
        let (_, area) = ui.allocate_space(vec2(width, (rows as f32 * pitch - px).max(0.)));
        let clip = ui.clip_rect();
        let first = ((clip.top() - area.top()) / pitch).floor().max(0.) as usize * cols;
        let last = ((clip.bottom() - area.top()) / pitch).ceil().max(0.) as usize * cols;
        let mut remove = None;
        let drop_slot = ui
            .input(|i| i.pointer.interact_pos())
            .filter(|p| clip.contains(*p) && area.contains(*p) && count > 0)
            .map(|p| {
                let local = (p - area.min) / pitch;
                let slot = local.y as usize * cols + (local.x as usize).min(cols - 1);
                slot.min(count - 1)
            });
        let drag = self.drag_sample.filter(|&index| index < count);
        // Draw the proposed order without changing the project until release.
        for i in first..last.min(count) {
            let target = vec2((i % cols) as f32, (i / cols) as f32) * pitch;
            let id = ui.id().with(("wrap", i, pitch.to_bits()));
            let pos = area.min
                + vec2(
                    ui.ctx().animate_value_with_time(id.with(0), target.x, 0.13),
                    ui.ctx().animate_value_with_time(id.with(1), target.y, 0.13),
                )
                .round();
            let rect = Rect::from_min_size(pos, Vec2::splat(side));
            let hit = ui.interact(rect, ui.id().with(("sample", i)), Sense::click_and_drag());
            if hit.drag_started_by(PointerButton::Primary) {
                self.drag_sample = Some(i);
                ui.ctx().request_repaint();
            }
            let index = match drag.zip(drop_slot) {
                Some((from, to)) if i == to => from,
                Some((from, to)) if from <= i && i < to => i + 1,
                Some((from, to)) if to < i && i <= from => i - 1,
                _ => i,
            };
            let c = lib.palettes.current().colors[index];
            swatch(ui, rect, c);
            // A white sample on the light panel would otherwise look like an empty slot.
            if c == ui.visuals().window_fill.to_array() {
                let edge = ui
                    .visuals()
                    .window_fill
                    .lerp_to_gamma(ui.visuals().text_color(), 0.28);
                ui.painter()
                    .rect_stroke(rect, 0., Stroke::new(px, edge), StrokeKind::Inside);
            }
            let active = if self.edit_secondary {
                self.secondary
            } else {
                self.ink
            };
            let landing = drag.is_some() && drop_slot == Some(i);
            if landing || hit.hovered() || c == active {
                let color = if hit.hovered() && !landing {
                    Color32::WHITE
                } else {
                    ui.visuals().hyperlink_color
                };
                ui.painter().rect_stroke(
                    rect,
                    0.,
                    Stroke::new(px, Color32::BLACK),
                    StrokeKind::Inside,
                );
                ui.painter().rect_stroke(
                    rect.shrink(px),
                    0.,
                    Stroke::new(px, color),
                    StrokeKind::Inside,
                );
            }
            hit.context_menu(|ui| {
                ui.visuals_mut().interact_cursor = Some(CursorIcon::PointingHand);
                if ui.button(tr("Modificar color…")).clicked() {
                    self.sample_edit = Some(SampleEdit::new(ColorTarget::Sample(i), c, self.hue));
                    ui.close_menu();
                }
                if pixel::destructive(ui, tr("Eliminar color")).clicked() {
                    remove = Some(i);
                    ui.close_menu();
                }
                ui.separator();
                ui.menu_button(tr("Paleta"), |ui| {
                    if let Some(action) = PaletteAction::menu(ui) {
                        self.palette_action = Some(action);
                    }
                });
            });
            if drag.is_none() && hit.clicked() {
                self.pick_started = None;
                if self.edit_secondary {
                    self.secondary = c;
                } else {
                    self.ink = c;
                }
            }
            let hint = if self.edit_secondary {
                tr("Asignar al color secundario")
            } else {
                tr("Asignar al color principal")
            };
            hit.on_hover_text(format!(
                "{} · {hint}\n{}",
                hex(c),
                tr("Arrastra para reordenar · Clic derecho para más opciones")
            ));
        }
        if let Some(from) = drag {
            let (down, released, pointer) = ui.input(|i| {
                (
                    i.pointer.primary_down(),
                    i.pointer.primary_released(),
                    i.pointer.interact_pos(),
                )
            });
            if !down {
                self.drag_sample = None;
                if let Some(to) = drop_slot.filter(|&to| released && from != to) {
                    let color = lib.palettes.current_mut().colors.remove(from);
                    lib.palettes.current_mut().colors.insert(to, color);
                    return true;
                }
            } else if let Some(p) = pointer {
                if clip.contains(p) {
                    let dy = (clip.top() + 16. - p.y).max(0.) - (p.y - clip.bottom() + 16.).max(0.);
                    if dy != 0. {
                        ui.scroll_with_delta_animation(
                            vec2(0., dy * 0.5),
                            egui::style::ScrollAnimation::none(),
                        );
                        ui.ctx().request_repaint();
                    }
                }
                let ghost = ui
                    .ctx()
                    .layer_painter(LayerId::new(Order::Tooltip, ui.id().with("drag-color")));
                let r = Rect::from_min_size(p + vec2(8., 8.), Vec2::splat(side));
                ghost.rect_filled(r.expand(px), 0., ui.visuals().hyperlink_color);
                draw_sample(&ghost, r, lib.palettes.current().colors[from]);
            }
        }
        if let Some(index) = remove {
            lib.palettes.current_mut().colors.remove(index);
            true
        } else {
            false
        }
    }

    pub(super) fn sample_dialog(&mut self, ctx: &Context, lib: &mut Library) -> bool {
        let Some(mut edit) = self.sample_edit.take() else {
            return false;
        };
        let (title, old) = match edit.target {
            ColorTarget::Sample(index) => {
                let Some(&color) = lib.palettes.current().colors.get(index) else {
                    return false;
                };
                (tr("Modificar color"), color)
            }
            ColorTarget::Primary => (tr("Color principal"), self.ink),
            ColorTarget::Secondary => (tr("Color secundario"), self.secondary),
        };
        let mut save = false;
        let mut cancel = false;
        let modal = Modal::new("palette-sample".into()).show(ctx, |ui| {
            ui.set_width(330.);
            ui.heading(title);
            ui.columns(2, |columns| {
                for (ui, (label, color)) in columns
                    .iter_mut()
                    .zip([(tr("Antes"), old), (tr("Después"), edit.color)])
                {
                    ui.label(label);
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(26.), Sense::hover());
                        swatch(ui, r, color);
                        ui.label(hex(color));
                    });
                }
            });
            let valid = edit.properties(ui);
            ui.separator();
            ui.horizontal(|ui| {
                save = ui.add_enabled(valid, Button::new(tr("Aplicar"))).clicked();
                cancel = ui.button(tr("Cancelar")).clicked();
            });
        });
        if save {
            match edit.target {
                ColorTarget::Sample(index) => {
                    lib.palettes.current_mut().colors[index] = edit.color;
                    return edit.color != old;
                }
                ColorTarget::Primary => self.ink = edit.color,
                ColorTarget::Secondary => self.secondary = edit.color,
            }
            self.hue = edit.hue;
            return false;
        }
        if !cancel
            && !ctx.input(|i| i.key_pressed(Key::Escape))
            && !(modal.backdrop_response.clicked() && edit.color == old)
        {
            self.sample_edit = Some(edit);
        }
        false
    }

    pub(super) fn colors(&mut self, ui: &mut Ui, lib: &mut Library) -> bool {
        let mut changed = false;
        ui.spacing_mut().item_spacing.y = 4.;
        let now = ui.input(|i| i.time);
        for (secondary, label) in [(false, tr("Principal")), (true, tr("Secundario"))] {
            let (rect, res) =
                ui.allocate_exact_size(vec2(ui.available_width(), 30.), Sense::click());
            // egui counts nearby clicks in time across widgets, including swatches.
            if (res.double_clicked() || res.triple_clicked())
                && self.edit_secondary == secondary
                && self.pick_started.is_some_and(|start| {
                    now - start <= ui.ctx().options(|o| o.input_options.max_double_click_delay)
                })
            {
                self.edit_secondary = secondary;
                self.pick_started = None;
                let (target, value) = if secondary {
                    (ColorTarget::Secondary, self.secondary)
                } else {
                    (ColorTarget::Primary, self.ink)
                };
                self.sample_edit = Some(SampleEdit::new(target, value, self.hue));
            } else if res.clicked() {
                self.pick_started = Some(now);
                self.edit_secondary = secondary;
                ui.ctx().request_repaint();
            }
            let color = if secondary {
                &mut self.secondary
            } else {
                &mut self.ink
            };
            // A transient hint can still cover the swatch on the press frame.
            // Do not let a real window or menu above the panel pass clicks through.
            let middle = ui.input(|i| {
                i.pointer
                    .button_pressed(PointerButton::Middle)
                    .then(|| i.pointer.interact_pos())
                    .flatten()
            });
            if ui.is_enabled()
                && middle.is_some_and(|p| {
                    res.interact_rect.contains(p)
                        && ui
                            .ctx()
                            .layer_id_at(p)
                            .is_some_and(|l| l == ui.layer_id() || l.order == Order::Tooltip)
                })
            {
                ui.ctx().copy_text(hex(*color));
                self.pick_started = None;
            }
            res.context_menu(|ui| {
                ui.visuals_mut().interact_cursor = Some(CursorIcon::PointingHand);
                if ui
                    .add_enabled(
                        !lib.palettes.current().colors.contains(color),
                        Button::new(tr("Añadir a la paleta")),
                    )
                    .clicked()
                {
                    lib.palettes.current_mut().colors.push(*color);
                    changed = true;
                    ui.close_menu();
                }
                if ui
                    .button(tr("Invertir color"))
                    .on_hover_text(tr("Invertir RGB y conservar el alfa"))
                    .clicked()
                {
                    invert(color);
                    self.pick_started = None;
                    ui.close_menu();
                }
                if secondary && ui.button(tr("Volver transparente")).clicked() {
                    *color = [0; 4];
                    self.pick_started = None;
                    ui.close_menu();
                }
            });
            let [r, g, b, a] = *color;
            let mix = |v: u8| ((v as u32 * a as u32 + 218 * (255 - a as u32)) / 255) as u8;
            let bg = Color32::from_rgb(mix(r), mix(g), mix(b));
            ui.painter().rect_filled(rect, 0., bg);
            swatch(ui, rect, *color);
            let fg = pixel::legible(Color32::BLACK, bg);
            let compact = rect.width() < 182.;
            let title = if compact {
                if secondary {
                    tr("Der.")
                } else {
                    tr("Izq.")
                }
            } else {
                label
            };
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                format!("{} {}", title, hex(*color)),
                FontId::proportional(pixel::TYPE),
                fg,
            );
            if self.edit_secondary == secondary {
                ui.painter()
                    .rect_stroke(rect, 0., Stroke::new(2f32, fg), StrokeKind::Inside);
                if let Some(start) = self.pick_started {
                    // Only repaint at the transition. Never interpolate the swatch color.
                    let phase = (now - start).max(0.) % 1.8;
                    let on = phase < 0.9;
                    let delay = if on { 0.9 } else { 1.8 } - phase;
                    pixel::animate_after(ui.ctx(), delay.max(0.01));
                    let accent = ui.visuals().hyperlink_color;
                    let edge = if on {
                        accent
                    } else {
                        pixel::legible(Color32::BLACK, accent)
                    };
                    ui.painter().rect_stroke(
                        rect.shrink(2.),
                        0.,
                        Stroke::new(3f32, edge),
                        StrokeKind::Inside,
                    );
                }
            } else if res.hovered() {
                ui.painter()
                    .rect_stroke(rect, 0., Stroke::new(1f32, fg), StrokeKind::Inside);
            }
            res.on_hover_text(format!(
                "{label} · {}",
                tr("Clic para activar · Doble clic para editar\nClic derecho para más opciones")
            ));
        }
        let ink = if self.edit_secondary {
            &mut self.secondary
        } else {
            &mut self.ink
        };
        let before = *ink;
        pixel::picker(ui, ink, &mut self.hue);
        channels(ui, ink, &mut self.hue);
        if *ink != before {
            self.pick_started = None;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Intercambiar")).clicked() {
                std::mem::swap(&mut self.ink, &mut self.secondary);
                self.pick_started = None;
            }
        });
        changed
    }
}

#[test]
fn swatches_stay_still_at_the_scrollbar_threshold() -> Result<()> {
    let ctx = Context::default();
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let mut lib = Library::new(
        root.join("pack"),
        root.join("src"),
        root.join("data"),
        ctx.clone(),
    );
    let mut editor = Editor::open(&lib, ICON.into(), &ctx)?;
    let mut state = serde_json::to_value(dock::LayoutState::default())?;
    state["swatch_zoom"] = 10.into();
    let mut panels = serde_json::from_value(state)?;
    let first = lib.palettes.current().colors[0];
    // Two columns of four large samples. At these heights, the wide layout
    // overflows but the same layout with room for a scrollbar fits.
    for width in [169., 171., 168., 170.] {
        for height in (281..310).step_by(3) {
            let mut sizes = Vec::new();
            for _ in 0..6 {
                let output = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            Pos2::ZERO,
                            vec2(width, height as f32),
                        )),
                        predicted_dt: 0.25,
                        ..Default::default()
                    },
                    |ctx| {
                        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                            editor.palette_panel(ui, &mut lib, &mut panels);
                        });
                    },
                );
                let side = output
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        Shape::Mesh(m)
                            if m.vertices.len() == 4 && m.vertices[0].color.to_array() == first =>
                        {
                            Some(m.calc_bounds().width())
                        }
                        _ => None,
                    })
                    .unwrap();
                sizes.push(side);
            }
            assert!(
                sizes.iter().all(|s| *s == sizes[0]),
                "{width} x {height}: {sizes:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn ctrl_wheel_scales_only_swatches_under_pointer() -> Result<()> {
    let ctx = Context::default();
    let root = std::env::temp_dir().join(format!("ts-palette-zoom-{}", std::process::id()));
    let mut lib = Library::new(
        root.join("pack"),
        root.join("src"),
        root.join("data"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
    let mut panels = dock::LayoutState::default();
    let colors = lib.palettes.current().colors.clone();
    let sample = |panels: &mut dock::LayoutState,
                  lib: &mut Library,
                  e: &mut Editor,
                  pos,
                  modifiers,
                  amount| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1240., 720.))),
            modifiers,
            events: vec![
                Event::PointerMoved(pos),
                Event::MouseWheel {
                    unit: MouseWheelUnit::Line,
                    delta: vec2(0., amount),
                    modifiers,
                },
            ],
            ..Default::default()
        };
        let out = ctx.run(input, |ctx| {
            panels.show(ctx, false, |id, ui, panels| {
                if id == 1 {
                    assert!(!e.palette_panel(ui, lib, panels));
                }
            })
        });
        let rects: Vec<_> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Mesh(m)
                    if m.vertices.len() == 4
                        && colors.contains(&m.vertices[0].color.to_array()) =>
                {
                    Some(m.calc_bounds())
                }
                _ => None,
            })
            .collect();
        assert_eq!(rects[0].width(), rects[0].height());
        assert_eq!(rects[1].left() - rects[0].right(), pixel::UNIT);
        rects[0].width()
    };
    let at = pos2(62., 85.);
    let start = sample(&mut panels, &mut lib, &mut e, at, Modifiers::NONE, 0.);
    let bigger = sample(&mut panels, &mut lib, &mut e, at, Modifiers::CTRL, 2.);
    assert!(bigger > start);
    let mut panels: dock::LayoutState = serde_json::from_slice(&serde_json::to_vec(&panels)?)?;
    for (pos, mods) in [(at, Modifiers::NONE), (pos2(520., 330.), Modifiers::CTRL)] {
        assert_eq!(
            sample(&mut panels, &mut lib, &mut e, pos, mods, -1.),
            bigger
        );
    }
    assert_eq!(
        sample(&mut panels, &mut lib, &mut e, at, Modifiers::CTRL, -2.),
        start
    );
    assert_eq!(lib.palettes.current().colors, colors);
    Ok(())
}

#[test]
fn color_targets_and_palette_menus() -> Result<()> {
    let ctx = Context::default();
    let _app = App::new(&ctx);
    let root = std::env::temp_dir().join(format!("ts-palette-{}", std::process::id()));
    let mut lib = Library::new(
        root.join("pack"),
        root.join("src"),
        root.join("state"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
    e.dock = Default::default();
    e.tool = 8;
    let frame = |e: &mut Editor, lib: &mut Library, events| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 760.))),
                events,
                ..Default::default()
            },
            |ctx| e.show(ctx, lib, &Settings::default(), None).unwrap(),
        )
    };
    let click = |e: &mut Editor, lib: &mut Library, pos, button| {
        frame(e, lib, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                e,
                lib,
                vec![Event::PointerButton {
                    pos,
                    pressed,
                    button,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
    };
    let label = |e: &mut Editor, lib: &mut Library, prefix: &str| {
        frame(e, lib, vec![]);
        frame(e, lib, vec![])
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.job.text.starts_with(prefix) => {
                    Some(t.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Falta {prefix}"))
    };
    let out = frame(&mut e, &mut lib, vec![]);
    let sample = |color: [u8; 4]| {
        out.shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Mesh(m)
                    if m.vertices.len() == 4
                        && m.vertices[0].color.to_array() == color
                        && m.calc_bounds().width() > 20. =>
                {
                    Some(m.calc_bounds())
                }
                _ => None,
            })
            .unwrap()
    };
    let a = sample(lib.palettes.current().colors[1]);
    let b = sample(lib.palettes.current().colors[2]);
    assert_eq!(a.width(), a.height());
    assert_eq!(b.left() - a.right(), pixel::UNIT);
    let primary = label(&mut e, &mut lib, "Principal ");
    let secondary = label(&mut e, &mut lib, "Secundario ");
    for (pos, value) in [(primary, e.ink), (secondary, e.secondary)] {
        frame(&mut e, &mut lib, vec![Event::PointerMoved(pos)]);
        let event = |pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Middle,
            modifiers: Modifiers::NONE,
        };
        let output = frame(&mut e, &mut lib, vec![event(true)]);
        frame(&mut e, &mut lib, vec![event(false)]);
        assert!(
            output
                .platform_output
                .commands
                .iter()
                .any(|cmd| matches!(cmd,OutputCommand::CopyText(text) if text==&hex(value))),
            "{pos:?} expected {} got {:?}",
            hex(value),
            output.platform_output.commands
        );
    }
    let left = PointerButton::Primary;
    let right = PointerButton::Secondary;
    let drag = |e: &mut Editor, lib: &mut Library, from: Pos2, to: Pos2| {
        let event = |pos, pressed| Event::PointerButton {
            pos,
            button: left,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let initial = lib.palettes.current().colors.clone();
        frame(e, lib, vec![Event::PointerMoved(from)]);
        frame(e, lib, vec![event(from, true)]);
        frame(e, lib, vec![Event::PointerMoved(to)]);
        frame(e, lib, vec![]);
        assert_eq!(lib.palettes.current().colors, initial);
        frame(e, lib, vec![event(to, false)]);
    };
    let original_order = lib.palettes.current().colors.clone();
    let end = sample(lib.palettes.current().colors[7]).center();
    drag(&mut e, &mut lib, a.center(), end);
    let mut expected = original_order.clone();
    expected[1..].rotate_left(1);
    assert_eq!(lib.palettes.current().colors, expected);
    let stored = palettes::Palettes::load(&lib.state)
        .current()
        .colors
        .clone();
    assert_eq!(stored, expected);
    drag(&mut e, &mut lib, end, a.center());
    drag(&mut e, &mut lib, a.center(), pos2(480., 300.));
    assert_eq!(lib.palettes.current().colors, original_order);
    assert!(e.drag_sample.is_none());
    assert!(!out.shapes.iter().any(|s| matches!(&s.shape, Shape::Text(t) if matches!(t.galley.job.text.as_str(),"PALETA" | "COLOR"))));
    click(&mut e, &mut lib, a.center(), left);
    assert_eq!(e.ink, original_order[1]);
    click(&mut e, &mut lib, secondary, left);
    assert!(e.pick_started.is_some());
    click(&mut e, &mut lib, a.center(), left);
    assert!(e.pick_started.is_none());
    assert_eq!(e.secondary, lib.palettes.current().colors[1]);
    click(&mut e, &mut lib, b.center(), left);
    assert_eq!(e.secondary, original_order[2]);
    assert_eq!(e.ink, original_order[1]);
    click(&mut e, &mut lib, primary, left);
    click(&mut e, &mut lib, b.center(), left);
    assert_eq!(e.ink, lib.palettes.current().colors[2]);
    assert_eq!(e.tool, 8);
    let saved_secondary = e.secondary;
    let action = |e: &mut Editor, lib: &mut Library, pos, name| {
        click(e, lib, pos, right);
        let button = label(e, lib, name);
        click(e, lib, button, left);
        frame(e, lib, vec![]);
    };
    action(&mut e, &mut lib, b.center(), "Modificar color");
    let new_color = [16, 32, 48, 99];
    e.sample_edit.as_mut().unwrap().color = new_color;
    let apply = label(&mut e, &mut lib, "Aplicar");
    click(&mut e, &mut lib, apply, left);
    assert_eq!(lib.palettes.current().colors[2], new_color);
    assert_eq!(e.secondary, saved_secondary);
    action(&mut e, &mut lib, b.center(), "Eliminar color");
    assert!(!lib.palettes.current().colors.contains(&new_color));
    assert_eq!(e.secondary, saved_secondary);
    e.ink = new_color;
    action(&mut e, &mut lib, primary, "Invertir color");
    assert_eq!(e.ink, [239, 223, 207, 99]);
    action(&mut e, &mut lib, primary, "Añadir a la paleta");
    assert_eq!(lib.palettes.current().colors.last(), Some(&e.ink));
    let stored = palettes::Palettes::load(&lib.state)
        .current()
        .colors
        .clone();
    assert_eq!(stored, lib.palettes.current().colors);
    let generated: std::collections::HashSet<_> =
        e.flat.pixels().filter(|p| p[3] != 0).map(|p| p.0).collect();
    for name in ["Cancelar", "Añadir nuevos", "Reemplazar"] {
        e.palette_action = Some(PaletteAction::Generate);
        let button = label(&mut e, &mut lib, name);
        assert!(e.incoming.is_some());
        click(&mut e, &mut lib, button, left);
        assert!(e.incoming.is_none());
        if name == "Cancelar" {
            assert_eq!(lib.palettes.current().colors, stored);
        } else {
            assert!(generated
                .iter()
                .all(|c| lib.palettes.current().colors.contains(c)));
            if name == "Añadir nuevos" {
                assert!(lib.palettes.current().colors.starts_with(&stored));
            } else {
                assert_eq!(lib.palettes.current().colors.len(), generated.len());
            }
        }
    }
    assert!(!e.dirty);
    let choose = |e: &mut Editor, lib: &mut Library, name: &str| {
        let pos = label(e, lib, name);
        click(e, lib, pos, left);
    };
    let menu = |e: &mut Editor, lib: &mut Library, name: &str| {
        choose(e, lib, "...");
        choose(e, lib, name);
        frame(e, lib, vec![]);
    };
    let initial = lib.palettes.current().colors.clone();
    menu(&mut e, &mut lib, "Duplicar paleta");
    assert_eq!(lib.palettes.active, 1);
    assert_eq!(lib.palettes.current().colors, initial);
    menu(&mut e, &mut lib, "Renombrar paleta");
    frame(&mut e, &mut lib, vec![Event::Text("Océano".into())]);
    choose(&mut e, &mut lib, "Guardar");
    assert_eq!(lib.palettes.current().name, "Océano");
    menu(&mut e, &mut lib, "Nueva paleta");
    choose(&mut e, &mut lib, "Crear");
    assert_eq!(lib.palettes.active, 2);
    assert!(lib.palettes.current().colors.is_empty());
    choose(&mut e, &mut lib, "Paleta 3");
    choose(&mut e, &mut lib, "Océano");
    assert_eq!(palettes::Palettes::load(&lib.state).active, 1);
    menu(&mut e, &mut lib, "Eliminar paleta");
    choose(&mut e, &mut lib, "Cancelar");
    assert_eq!(lib.palettes.items.len(), 3);
    menu(&mut e, &mut lib, "Eliminar paleta");
    choose(&mut e, &mut lib, "Sí, eliminar");
    assert_eq!(lib.palettes.items.len(), 2);
    assert_eq!(lib.palettes.current().name, "Paleta 3");
    choose(&mut e, &mut lib, "Generar desde la textura");
    choose(&mut e, &mut lib, "Nueva paleta");
    choose(&mut e, &mut lib, "Crear");
    let saved = palettes::Palettes::load(&lib.state);
    assert_eq!(saved.items.len(), 3);
    assert_eq!(saved.current().colors, initial);
    assert_eq!(saved.items[0].colors, initial);
    assert!(saved.items[1].colors.is_empty());
    let before_properties = lib.palettes.current().colors.clone();
    action(&mut e, &mut lib, secondary, "Volver transparente");
    assert_eq!(e.secondary, [0; 4]);
    let old = e.ink;
    for (pos, title, button) in [
        (primary, "Color principal", "Cancelar"),
        (secondary, "Color secundario", "Aplicar"),
    ] {
        click(&mut e, &mut lib, pos, left);
        assert!(e.sample_edit.is_none());
        click(&mut e, &mut lib, pos, left);
        let _ = label(&mut e, &mut lib, title);
        for field in ["HSV", "RGB", "Alfa", "Hex"] {
            let _ = label(&mut e, &mut lib, field);
        }
        e.sample_edit.as_mut().unwrap().color = new_color;
        choose(&mut e, &mut lib, button);
        frame(&mut e, &mut lib, vec![]);
        assert!(e.sample_edit.is_none());
    }
    assert_eq!(e.ink, old);
    assert_eq!(e.secondary, new_color);
    assert_eq!(lib.palettes.current().colors, before_properties);
    assert_eq!(parse_hex("#FeAa0180"), Some([254, 170, 1, 128]));
    assert_eq!(parse_hex("feaA01"), Some([254, 170, 1, 255]));
    assert!(parse_hex("gg00aa").is_none());
    assert!(!e.dirty);
    assert!(root.starts_with(std::env::temp_dir()));
    fs::remove_dir_all(root)?;
    Ok(())
}
