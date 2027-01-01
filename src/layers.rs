use super::*;
use std::sync::{Arc, Weak};
use EditCommand::*;

pub(super) const CELL: f32 = 26.;
pub(super) const FOOTER: f32 = 28.;
const THUMB: usize = 22;

pub(super) struct LayerThumbnail {
    source: Weak<Vec<u8>>,
    cell: model::Cell,
    stride: u32,
    texture: TextureHandle,
}

// Sample only the current frame. A thumbnail never needs the full sheet on the GPU.
fn layer_image(layer: &Layer, cell: model::Cell, stride: u32) -> ColorImage {
    let size = vec2(cell.w as f32, cell.h as f32);
    let size = (size * (THUMB as f32 / size.max_elem()))
        .round()
        .max(Vec2::splat(1.));
    let (w, h) = (size.x as u32, size.y as u32);
    let mut image = ColorImage::new([w as usize, h as usize], Color32::TRANSPARENT);
    for y in 0..h {
        let sy = cell.y + (2 * y + 1) * cell.h / (2 * h);
        for x in 0..w {
            let sx = cell.x + (2 * x + 1) * cell.w / (2 * w);
            let offset = ((sy * stride + sx) * 4) as usize;
            let px = &layer.bytes[offset..offset + 4];
            image[(x as usize, y as usize)] =
                Color32::from_rgba_unmultiplied(px[0], px[1], px[2], px[3]);
        }
    }
    image
}

fn draw_thumbnail(
    ui: &Ui,
    area: Rect,
    cache: &mut Option<LayerThumbnail>,
    layer: &Layer,
    cell: model::Cell,
    stride: u32,
) {
    // Arc::make_mut detaches this weak reference on the first pixel change.
    let current = cache.as_ref().is_some_and(|c| {
        c.cell == cell && c.stride == stride && c.source.as_ptr() == Arc::as_ptr(&layer.bytes)
    });
    if !current {
        let image = layer_image(layer, cell, stride);
        let texture = if let Some(mut prev) = cache.take() {
            prev.texture.set(image, TextureOptions::NEAREST);
            prev.texture
        } else {
            ui.ctx()
                .load_texture("layer-thumbnail", image, TextureOptions::NEAREST)
        };
        *cache = Some(LayerThumbnail {
            source: Arc::downgrade(&layer.bytes),
            cell,
            stride,
            texture,
        });
    }
    let tex = &cache.as_ref().unwrap().texture;
    let paint = ui.painter_at(area);
    let shades = if ui.visuals().dark_mode {
        [68, 94]
    } else {
        [190, 224]
    };
    let mut mesh = Mesh::default();
    for y in 0..THUMB.div_ceil(4) {
        for x in 0..THUMB.div_ceil(4) {
            let square =
                Rect::from_min_size(area.min + vec2(x as f32, y as f32) * 4., Vec2::splat(4.));
            mesh.add_colored_rect(
                square.intersect(area),
                Color32::from_gray(shades[(x + y) % 2]),
            );
        }
    }
    paint.add(Shape::mesh(mesh));
    let size = tex.size_vec2();
    paint.image(
        tex.id(),
        Rect::from_min_size((area.center() - size / 2.).round(), size),
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        Color32::WHITE,
    );
}

impl Editor {
    pub(super) fn layers(&mut self, ui: &mut Ui, panels: &mut dock::LayoutState, keys: &Settings) {
        let bounds = ui.available_rect_before_wrap();
        let footer = Rect::from_min_max(
            pos2(bounds.left(), (bounds.bottom() - FOOTER).max(bounds.top())),
            bounds.max,
        );
        let mut list = bounds;
        list.max.y = (footer.top() - 4.).max(list.top());
        if list.is_positive() {
            let mut rows = ui.new_child(UiBuilder::new().id_salt("rows").max_rect(list));
            rows.set_clip_rect(list.intersect(ui.clip_rect()));
            rows.spacing_mut().scroll.floating = false;
            ScrollArea::vertical()
                .id_salt(("layers", &self.key))
                .auto_shrink([false, false])
                .show(&mut rows, |ui| self.layer_rows(ui, list, panels));
        } else {
            self.layer_reorder = None;
        }
        let mut bar = ui.new_child(
            UiBuilder::new()
                .id_salt("layer-actions")
                .max_rect(footer)
                .layout(Layout::left_to_right(Align::Center)),
        );
        let button_width = ((footer.width() - 8.) / 3.).floor().clamp(24., 32.);
        bar.spacing_mut().item_spacing.x = 4.;
        bar.spacing_mut().button_padding = vec2(4., 2.);
        for (op, icon) in [
            (NewLayer, "ui/plus"),
            (DuplicateLayer, "ui/copy"),
            (DeleteLayer, "ui/trash"),
        ] {
            let enabled = self.can_run(op) && self.layer_reorder.is_none();
            let image = icons::image(&bar, icon, bar.visuals().text_color());
            let hint = keys.hint(op.index());
            let hit = pixel::command_button(
                &mut bar,
                enabled,
                op == DeleteLayer,
                Button::image(image).min_size(vec2(button_width, FOOTER)),
            );
            hit.widget_info(|| {
                WidgetInfo::labeled(WidgetType::Button, enabled, settings::label(op.index()))
            });
            if hit
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(&hint)
                .on_disabled_hover_text(hint)
                .clicked()
            {
                self.layer_command(op);
                ui.ctx().request_repaint();
            }
        }
    }

    fn layer_rows(&mut self, ui: &mut Ui, list: Rect, panels: &mut dock::LayoutState) {
        let v = ui.visuals();
        let fg = v.text_color();
        let base = v.extreme_bg_color.lerp_to_gamma(fg, 0.09);
        let selected = v.hyperlink_color.lerp_to_gamma(fg, 0.28);
        let hover = v.widgets.hovered.bg_fill;
        let separator = v.window_fill;
        let width = ui.available_width();
        let gap = pixel::UNIT;
        let origin = ui.next_widget_position();
        let mut viewport = list.intersect(ui.clip_rect());
        viewport.max.x = viewport.right().min(origin.x + width);
        ui.spacing_mut().item_spacing.y = gap;
        ui.painter().rect_filled(ui.max_rect(), 0., base);
        let mut command = None;
        let mut toggle = None;
        let enabled = self.can_run(Visibility);
        // egui's double-click count is global, including clicks on other widgets.
        let previous = if ui.input(|i| i.pointer.any_released()) {
            self.last_layer_click.take()
        } else {
            None
        };
        let cell = self.cell(self.frame);
        let thumbnails = !panels.hide_layer_thumbnails;
        self.layer_thumbnails.resize_with(
            if thumbnails {
                self.stack.layers.len()
            } else {
                0
            },
            || None,
        );
        for i in (0..self.stack.layers.len()).rev() {
            let (id, row) = ui.allocate_space(vec2(width, CELL));
            if self.reveal_layer && i == self.stack.active {
                ui.scroll_to_rect_animation(row, None, egui::style::ScrollAnimation::none());
                self.reveal_layer = false;
            }
            if !ui.is_rect_visible(row.expand(gap)) {
                continue;
            }
            let layer = &self.stack.layers[i];
            let selected_row = i == self.layer_reorder.unwrap_or(self.stack.active);
            let fill = if selected_row { selected } else { base };
            let ink = if selected_row { Color32::WHITE } else { fg };
            let cells = [
                (
                    Visibility,
                    if layer.visible {
                        "ui/eye"
                    } else {
                        "ui/eye_slash"
                    },
                    if layer.visible {
                        tr("Ocultar capa")
                    } else {
                        tr("Mostrar capa")
                    },
                ),
                (
                    Lock,
                    if layer.locked {
                        "ui/lock"
                    } else {
                        "ui/lock_open"
                    },
                    if layer.locked {
                        tr("Desbloquear capa")
                    } else {
                        tr("Bloquear capa")
                    },
                ),
            ];
            let mut x = row.left();
            for (op, icon, hint) in cells {
                let rect = Rect::from_min_size(pos2(x, row.top()), Vec2::splat(CELL));
                let hit = ui.interact(
                    rect,
                    id.with(op.index()),
                    if enabled {
                        Sense::click()
                    } else {
                        Sense::hover()
                    },
                );
                let hot = enabled && hit.hovered();
                let bg = if hot { hover } else { fill };
                ui.painter().rect_filled(rect, 0., bg);
                icons::draw(
                    &ui.painter_at(rect),
                    icon,
                    rect.center(),
                    if hot { fg } else { ink },
                );
                if enabled && hit.clicked() {
                    toggle = Some((i, op));
                }
                if self.layer_reorder.is_none() {
                    hit.on_hover_text(hint);
                }
                x += CELL;
                ui.painter().rect_filled(
                    Rect::from_min_size(pos2(x, row.top()), vec2(gap, CELL)),
                    0.,
                    separator,
                );
                x += gap;
            }

            let rect = Rect::from_min_max(pos2(x, row.top()), row.max);
            let movable = enabled && self.stack.layers.len() > 1;
            let hit = ui.interact(
                rect,
                id.with("name"),
                if movable {
                    Sense::click_and_drag()
                } else {
                    Sense::click()
                },
            );
            if movable && hit.drag_started_by(PointerButton::Primary) {
                self.layer_reorder = Some(i);
                ui.ctx().request_repaint();
            }
            let bg = if hit.hovered() && !selected_row {
                hover
            } else {
                fill
            };
            ui.painter().rect_filled(rect, 0., bg);
            let mut name_clip = rect.shrink2(vec2(6., 0.));
            if thumbnails {
                let area =
                    Rect::from_min_size(rect.min + Vec2::splat(gap), Vec2::splat(THUMB as f32));
                draw_thumbnail(
                    ui,
                    area,
                    &mut self.layer_thumbnails[i],
                    layer,
                    cell,
                    self.stack.w,
                );
                name_clip.min.x = area.right() + 6.;
            }
            ui.painter_at(name_clip).text(
                name_clip.left_center(),
                Align2::LEFT_CENTER,
                &layer.name,
                FontId::proportional(pixel::TYPE),
                ink,
            );
            ui.painter().rect_filled(
                Rect::from_min_size(row.left_bottom(), vec2(width, gap)),
                0.,
                separator,
            );
            if hit.clicked() || hit.secondary_clicked() {
                self.stack.active = i;
                ui.ctx().request_repaint();
            }
            if hit.clicked()
                && hit
                    .interact_pointer_pos()
                    .is_some_and(|p| rect.intersect(viewport).contains(p))
            {
                let now = ui.input(|input| input.time);
                let delay = ui.ctx().options(|o| o.input_options.max_double_click_delay);
                if previous.is_some_and(|(row, time)| row == i && now - time < delay) {
                    command = Some(LayerProperties);
                } else {
                    self.last_layer_click = Some((i, now));
                }
            }
            hit.context_menu(|ui| {
                ui.visuals_mut().interact_cursor = Some(CursorIcon::PointingHand);
                for op in [
                    LayerProperties,
                    NewLayer,
                    DuplicateLayer,
                    LayerUp,
                    LayerDown,
                    DeleteLayer,
                ] {
                    if matches!(op, NewLayer | LayerUp | DeleteLayer) {
                        ui.separator();
                    }
                    if pixel::command_button(
                        ui,
                        self.can_run(op),
                        op == DeleteLayer,
                        Button::new(settings::label(op.index())),
                    )
                    .clicked()
                    {
                        command = Some(op);
                        ui.close_menu();
                    }
                }
                ui.separator();
                panels.layer_thumbnail_option(ui);
            });
            if self.layer_reorder.is_none() {
                hit
                .on_hover_text(format!(
                "{} · {}%\n{}",
                layer.name,
                (layer.opacity as f32 / 2.55).round(),tr("Arrastra para reordenar · Doble clic para editar\nClic derecho para más opciones")
            ));
            }
        }
        let empty = ui.available_rect_before_wrap().intersect(viewport);
        if empty.is_positive() {
            ui.interact(empty, ui.id().with("empty-layers"), Sense::click())
                .context_menu(|ui| {
                    ui.visuals_mut().interact_cursor = Some(CursorIcon::PointingHand);
                    panels.layer_thumbnail_option(ui);
                });
        }
        if let Some(from) = self.layer_reorder {
            self.drop_layer(ui, viewport, origin.y, from);
            return;
        }
        if let Some((idx, op)) = toggle {
            // The eye and padlock act on their own row without changing the drawing layer.
            self.record(self.stack.clone());
            let layer = &mut self.stack.layers[idx];
            if op == Visibility {
                layer.visible = !layer.visible;
            } else {
                layer.locked = !layer.locked;
            }
            self.refresh();
        }
        if let Some(op) = command {
            self.layer_command(op);
        }
    }

    fn drop_layer(&mut self, ui: &mut Ui, viewport: Rect, top: f32, from: usize) {
        let (pointer, down, released, cancel) = ui.input(|i| {
            (
                i.pointer.interact_pos(),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
                i.key_pressed(Key::Escape) || !i.focused,
            )
        });
        let count = self.stack.layers.len();
        if cancel || from >= count || !self.can_run(Visibility) {
            self.layer_reorder = None;
            return;
        }
        if !down {
            self.layer_reorder = None;
            ui.ctx().request_repaint();
        }
        let Some(p) = pointer else { return };
        if !viewport.contains(p) || !ui.rect_contains_pointer(viewport) {
            return;
        }
        // Snap to the nearest gap, then account for removing the dragged row.
        // Display order runs from the topmost layer down to index zero.
        let pitch = CELL + pixel::UNIT;
        let source_row = count - 1 - from;
        let row = (((p.y - top) / pitch).floor() as usize).min(count - 1);
        let center = top + row as f32 * pitch + CELL * 0.5;
        let after = p.y > center || (p.y == center && row > source_row);
        let insert_at = row + usize::from(after);
        let target_row = insert_at - usize::from(insert_at > source_row);
        let to = count - 1 - target_row;
        if !down {
            if released && from != to {
                self.record(self.stack.clone());
                let layer = self.stack.layers.remove(from);
                self.stack.layers.insert(to, layer);
                self.stack.active = to;
                self.reveal_layer = true;
                self.refresh();
            }
            return;
        }
        let edge = 20_f32.min(viewport.height() / 3.);
        let dy = (viewport.top() + edge - p.y).max(0.) - (p.y - viewport.bottom() + edge).max(0.);
        if dy != 0. {
            ui.scroll_with_delta_animation(
                vec2(0., dy * 0.5),
                egui::style::ScrollAnimation::none(),
            );
            ui.ctx().request_repaint();
        }
        if from == to {
            return;
        }
        let y = top + insert_at as f32 * pitch - pixel::UNIT;
        let accent = ui.visuals().hyperlink_color;
        let painter = ui.painter_at(viewport);
        painter.rect_filled(
            Rect::from_min_size(
                pos2(viewport.left(), y),
                vec2(viewport.width(), pixel::UNIT * 2.),
            ),
            0.,
            accent,
        );
        for x in [viewport.left(), viewport.right() - 6.] {
            painter.rect_filled(
                Rect::from_min_size(pos2(x, y - 2.), vec2(6., 8.)),
                0.,
                accent,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const HEIGHT: f32 = 220.;
    fn editor(ctx: &Context) -> Result<Editor> {
        let _app = App::new(ctx);
        let root = std::env::temp_dir().join(format!("ts-rows-{}", std::process::id()));
        let lib = Library::new(
            root.join("pack"),
            root.join("src"),
            root.join("data"),
            ctx.clone(),
        );
        Editor::open(&lib, ICON.into(), ctx)
    }
    fn frame(ctx: &Context, editor: &mut Editor, events: Vec<Event>) -> FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 640.))),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    let mut panels = std::mem::take(&mut editor.dock);
                    let mut panel = ui.new_child(
                        UiBuilder::new()
                            .max_rect(Rect::from_min_size(Pos2::ZERO, vec2(300., HEIGHT))),
                    );
                    panel.set_clip_rect(panel.max_rect());
                    editor.layers(&mut panel, &mut panels, &Settings::default());
                    editor.dock = panels;
                });
            },
        )
    }

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        }
    }

    fn click(ctx: &Context, editor: &mut Editor, pos: Pos2) {
        frame(ctx, editor, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(ctx, editor, vec![button(pos, pressed)]);
        }
    }

    #[test]
    fn thumbnail_frame_and_visibility_menu() -> Result<()> {
        let ctx = Context::default();
        let mut e = editor(&ctx)?;
        e.key = "test.xnb".into();
        e.stack = Stack::new(RgbaImage::new(4, 8));
        e.layout = (4, 4, 2);
        e.stack.block(0, 0, 4, [255, 0, 0, 255], false);
        e.stack.block(0, 4, 4, [0, 255, 0, 255], false);
        e.refresh();
        e.layer_command(NewLayer);
        let out = frame(&ctx, &mut e, vec![]);
        let base = e.layer_thumbnails[0].as_ref().unwrap().texture.id();
        let top = e.layer_thumbnails[1].as_ref().unwrap().texture.id();
        let color = |out: &FullOutput, texture| {
            out.textures_delta
                .set
                .iter()
                .find_map(|(id, delta)| match &delta.image {
                    ImageData::Color(c) if *id == texture => Some(c.pixels[0]),
                    _ => None,
                })
        };
        assert_eq!(color(&out, base), Some(Color32::RED));
        assert_eq!(color(&out, top), Some(Color32::TRANSPARENT));
        let still = frame(&ctx, &mut e, vec![]);
        assert_eq!(color(&still, base), None);
        e.switch(1);
        let next = frame(&ctx, &mut e, vec![]);
        assert_eq!(color(&next, base), Some(Color32::GREEN));
        e.stack.block(0, 4, 4, [0, 0, 255, 255], false);
        let edited = frame(&ctx, &mut e, vec![]);
        assert_eq!(color(&edited, top), Some(Color32::BLUE));
        assert_eq!(color(&edited, base), None);

        let toggle = |e: &mut Editor, p: Pos2, name: &str| {
            frame(&ctx, e, vec![Event::PointerMoved(p)]);
            for pressed in [true, false] {
                frame(
                    &ctx,
                    e,
                    vec![Event::PointerButton {
                        pos: p,
                        button: PointerButton::Secondary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
            frame(&ctx, e, vec![]);
            let out = frame(&ctx, e, vec![]);
            let center = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.job.text == name => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Falta la opción {name}"));
            click(&ctx, e, center);
            frame(&ctx, e, vec![]);
        };
        let stack = e.stack.clone();
        toggle(&mut e, pos2(64., 13.), "Ocultar miniaturas de capas");
        assert!(e.layer_thumbnails.is_empty());
        let saved: dock::LayoutState = serde_json::from_slice(&serde_json::to_vec(&e.dock)?)?;
        assert!(saved.hide_layer_thumbnails);
        toggle(&mut e, pos2(80., 120.), "Mostrar miniaturas de capas");
        assert_eq!(e.layer_thumbnails.len(), 2);
        assert!(e.stack == stack);
        Ok(())
    }

    #[test]
    fn footer_border_stays_inside_panel_on_hover_and_press() -> Result<()> {
        let ctx = Context::default();
        let mut e = editor(&ctx)?;
        let rect = Rect::from_min_size(pos2(0., HEIGHT - FOOTER), vec2(32., FOOTER));
        let pos = rect.center();
        for events in [
            vec![],
            vec![Event::PointerMoved(pos)],
            vec![button(pos, true)],
        ] {
            let out = frame(&ctx, &mut e, events);
            let border = out
                .shapes
                .iter()
                .find(|s| {
                    matches!(&s.shape, Shape::Mesh(m) if m.texture_id == TextureId::default()
                    && m.calc_bounds().contains(pos))
                })
                .expect("Marco de Nueva capa");
            assert_eq!(border.shape.visual_bounding_rect(), rect);
            assert!(border.clip_rect.contains_rect(rect));
        }
        Ok(())
    }

    #[test]
    fn reorder_and_footer() -> Result<()> {
        let ctx = Context::default();
        let mut e = editor(&ctx)?;
        let create = pos2(16., HEIGHT - FOOTER / 2.);
        let copy = create + vec2(36., 0.);
        let delete = copy + vec2(36., 0.);
        frame(&ctx, &mut e, vec![]);
        click(&ctx, &mut e, delete);
        assert_eq!(e.stack.layers.len(), 1);
        click(&ctx, &mut e, create);
        assert_eq!(e.stack.layers.len(), 2);
        e.stack.block(0, 0, 2, [38, 97, 200, 255], false);
        click(&ctx, &mut e, copy);
        assert_eq!(e.stack.layers[2].name, "Capa 2 copia");
        assert_eq!(e.stack.layers[2].bytes, e.stack.layers[1].bytes);
        e.stack.block(0, 0, 2, [200, 25, 74, 255], false);
        e.refresh();
        let initial = e.stack.clone();
        let depth = e.undo.len();
        let top = pos2(120., CELL / 2.);
        let bottom = top + vec2(0., 2. * (CELL + pixel::UNIT));
        let drag = |e: &mut Editor, from: Pos2, to: Pos2, cancel: bool| {
            let original = e.stack.clone();
            frame(&ctx, e, vec![Event::PointerMoved(from)]);
            frame(&ctx, e, vec![button(from, true)]);
            frame(&ctx, e, vec![Event::PointerMoved(to)]);
            assert!(e.layer_reorder.is_some());
            assert!(e.stack == original);
            if cancel {
                frame(
                    &ctx,
                    e,
                    vec![Event::Key {
                        key: Key::Escape,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
            frame(&ctx, e, vec![button(to, false)]);
            assert!(e.layer_reorder.is_none());
        };
        drag(&mut e, top, bottom, true);
        drag(&mut e, top, delete, false);
        assert!(e.stack == initial);
        assert_eq!(e.undo.len(), depth);
        drag(&mut e, top, bottom, false);
        assert_eq!(e.stack.active, 0);
        assert_eq!(e.undo.len(), depth + 1);
        assert_eq!(e.stack.layers[0].name, "Capa 2 copia");
        assert_eq!(e.stack.layers[1].name, "Base");
        assert_eq!(e.flat[(0, 0)].0, [38, 97, 200, 255]);
        let reordered = e.stack.clone();
        e.history(false);
        assert!(e.stack == initial);
        assert_eq!(e.flat[(0, 0)].0, [200, 25, 74, 255]);
        e.history(true);
        assert!(e.stack == reordered);
        drag(&mut e, bottom, top, false);
        assert!(e.stack == initial);
        e.layer_command(Lock);
        click(&ctx, &mut e, delete);
        assert_eq!(e.stack.layers.len(), 3);
        e.layer_command(Lock);
        click(&ctx, &mut e, delete);
        assert_eq!(e.stack.layers.len(), 2);
        for _ in 0..15 {
            e.layer_command(NewLayer);
        }
        frame(&ctx, &mut e, vec![]);
        click(&ctx, &mut e, copy);
        assert_eq!(e.stack.layers.len(), 18);
        // Continue dragging while the source row scrolls out of view.
        let edge = pos2(top.x, HEIGHT - FOOTER - 6.);
        frame(&ctx, &mut e, vec![Event::PointerMoved(top)]);
        frame(&ctx, &mut e, vec![button(top, true)]);
        frame(&ctx, &mut e, vec![Event::PointerMoved(edge)]);
        for _ in 0..52 {
            frame(&ctx, &mut e, vec![]);
        }
        frame(&ctx, &mut e, vec![button(edge, false)]);
        assert_eq!(e.stack.active, 0);
        assert_eq!(e.stack.layers[0].name, "Capa 17 copia");
        click(&ctx, &mut e, delete);
        assert_eq!(e.stack.layers.len(), 17);
        Ok(())
    }

    #[test]
    fn double_click_requires_two_clicks_in_the_same_layer_content() -> Result<()> {
        let ctx = Context::default();
        let mut e = editor(&ctx)?;
        e.layer_command(NewLayer);
        frame(&ctx, &mut e, vec![]);
        let y = CELL * 1.5 + pixel::UNIT;
        let name = pos2(120., y);
        for other in [
            pos2(320., y),
            pos2(CELL / 2., y),
            pos2(y, y),
            pos2(120., CELL / 2.),
        ] {
            click(&ctx, &mut e, other);
            click(&ctx, &mut e, name);
            assert!(e.edit_dialog.is_none());
        }
        click(&ctx, &mut e, name);
        assert!(matches!(
            e.edit_dialog,
            Some(commands::Dialog::Layer { .. })
        ));
        Ok(())
    }

    #[test]
    fn layer_properties_focus_name_once_and_use_text_cursor() -> Result<()> {
        let ctx = Context::default();
        let mut e = editor(&ctx)?;
        e.layer_command(LayerProperties);
        let dialog = |e: &mut Editor, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 640.))),
                    events,
                    ..Default::default()
                },
                |ctx| e.command_dialog(ctx, &settings::CanvasPrefs::default()),
            )
        };
        // Let the modal finish measuring and centering before targeting its field.
        for _ in 0..3 {
            dialog(&mut e, vec![]);
        }
        assert!(ctx.wants_keyboard_input());
        let id = ctx.memory(|m| m.focused()).unwrap();
        let pos = ctx.read_response(id).unwrap().rect.center();
        let out = dialog(&mut e, vec![Event::PointerMoved(pos)]);
        assert_eq!(out.platform_output.cursor_icon, CursorIcon::Text);
        dialog(&mut e, vec![Event::Text("Capa".into())]);
        dialog(&mut e, vec![Event::Text(" nueva".into())]);
        assert!(
            matches!(&e.edit_dialog, Some(commands::Dialog::Layer { name,.. }) if name == "Capa nueva")
        );
        ctx.memory_mut(|m| m.surrender_focus(id));
        dialog(&mut e, vec![]);
        assert!(!ctx.wants_keyboard_input());
        Ok(())
    }

    #[test]
    fn canvas_size_focuses_width_but_keeps_numeric_cursor() -> Result<()> {
        let ctx = Context::default();
        let mut e = editor(&ctx)?;
        e.request_size();
        let dialog = |e: &mut Editor, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 640.))),
                    events,
                    ..Default::default()
                },
                |ctx| e.size_dialog(ctx),
            )
        };
        for _ in 0..4 {
            dialog(&mut e, vec![]);
        }
        let id = ctx.memory(|m| m.focused()).unwrap();
        let pos = ctx.read_response(id).unwrap().rect.center();
        let out = dialog(
            &mut e,
            vec![Event::PointerMoved(pos), Event::Text("42".into())],
        );
        assert_eq!(out.platform_output.cursor_icon, CursorIcon::Default);
        assert_eq!(e.resize.unwrap().0, 42);
        Ok(())
    }

    #[test]
    fn layer_panel_rows() -> Result<()> {
        let ctx = Context::default();
        let mut editor = editor(&ctx)?;
        editor.layer_command(NewLayer);
        let out = frame(&ctx, &mut editor, vec![]);
        let labels: Vec<_> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) => Some(t.galley.job.text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(labels, ["Capa 2", "Base"]);
        let y = CELL * 1.5 + pixel::UNIT;
        click(&ctx, &mut editor, pos2(CELL / 2., y));
        assert!(!editor.stack.layers[0].visible);
        click(&ctx, &mut editor, pos2(y, y));
        assert!(editor.stack.layers[0].locked);
        assert_eq!(editor.stack.active, 1);
        editor.history(false);
        assert!(!editor.stack.layers[0].locked);
        assert!(!editor.stack.layers[0].visible);
        editor.history(true);
        assert!(editor.stack.layers[0].locked);
        click(&ctx, &mut editor, pos2(100., y));
        assert_eq!(editor.stack.active, 0);
        assert!(!editor.editable());
        editor.layer_command(LayerProperties);
        assert!(matches!(
            editor.edit_dialog,
            Some(commands::Dialog::Layer { .. })
        ));
        Ok(())
    }
}
