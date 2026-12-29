use super::*;
use crate::model::Cell;
use std::collections::HashSet;

type Stamp = Vec<(i32, i32)>;

pub(super) struct Shelf {
    path: PathBuf,
    items: Vec<Stamp>,
    active: [usize; 2],
    pub(super) pending_delete: Option<Stamp>,
}

impl Shelf {
    pub(super) fn new(lib: &Library) -> Self {
        let mut state = lib.state.parent().unwrap();
        if lib.dir == icons::root() {
            state = state.parent().unwrap_or(state);
        }
        let mut shelf = Self {
            path: state.join("brushes.json"),
            items: vec![],
            active: [0; 2],
            pending_delete: None,
        };
        // A damaged preset file must not block opening a sprite. Report it on use.
        shelf.items = shelf.read().unwrap_or_default();
        shelf.active = [shelf.items.len().saturating_sub(1); 2];
        shelf
    }

    fn read(&self) -> Result<Vec<Stamp>> {
        use anyhow::Context as _;
        let items: Vec<Stamp> = match fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .context(tr("No se pudieron leer los pinceles guardados"))?,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => vec![],
            Err(err) => return Err(err.into()),
        };
        anyhow::ensure!(
            items.iter().all(|s| !s.is_empty()
                && s.iter()
                    .all(|(x, y)| x.unsigned_abs() < 65536 && y.unsigned_abs() < 65536)),
            tr("Hay una punta de pincel no válida.")
        );
        Ok(items)
    }

    fn update(&mut self, items: Vec<Stamp>, tips: &mut [Brush; 2]) {
        // Indices can change when a different document deletes a preset.
        for (index, tip) in self.active.iter_mut().zip(tips) {
            let old = self.items.get(*index);
            if let Some(i) = old.and_then(|stamp| items.iter().position(|s| s == stamp)) {
                *index = i;
            } else {
                *index = (*index).min(items.len().saturating_sub(1));
                if tip.shape == Tip::Custom {
                    tip.shape = Tip::Square;
                }
            }
        }
        self.items = items;
    }

    pub(super) fn reload(&mut self, tips: &mut [Brush; 2]) -> Result<()> {
        self.update(self.read()?, tips);
        Ok(())
    }

    fn remove(&mut self, stamp: &Stamp, tips: &mut [Brush; 2]) -> Result<()> {
        let mut items = self.read()?;
        if let Some(index) = items.iter().position(|s| s == stamp) {
            items.remove(index);
            model::atomic(&self.path, &serde_json::to_vec(&items)?)?;
        }
        self.update(items, tips);
        Ok(())
    }

    pub(super) fn points(&self, tool: usize) -> &[(i32, i32)] {
        self.items.get(self.active[tool]).map_or(&[], Vec::as_slice)
    }

    fn add(&mut self, mut points: Stamp) -> Result<()> {
        points.sort_unstable();
        let selected = if let Some(index) = self.items.iter().position(|s| s == &points) {
            index
        } else {
            self.items.push(points);
            if let Err(error) = model::atomic(&self.path, &serde_json::to_vec(&self.items)?) {
                self.items.pop();
                return Err(error);
            }
            self.items.len() - 1
        };
        self.active[0] = selected;
        Ok(())
    }
}

fn stamp_preview(ui: &Ui, points: &[(i32, i32)], center: Pos2, extent: i32, color: Color32) {
    if points.is_empty() {
        return;
    }
    let (mut lo, mut hi) = (points[0], points[0]);
    for &(x, y) in points {
        lo = (lo.0.min(x), lo.1.min(y));
        hi = (hi.0.max(x), hi.1.max(y));
    }
    let (w, h) = (hi.0 - lo.0 + 1, hi.1 - lo.1 + 1);
    let largest = w.max(h);
    let scale = (extent / largest).clamp(1, 4);
    let div = largest.max(extent);
    let project = |v: i32| v * extent / div * scale;
    let n = vec2(
        (project(w - 1) + scale) as f32,
        (project(h - 1) + scale) as f32,
    );
    let px = pixel::UNIT;
    let origin = ((center.to_vec2() / px - n * 0.5).round() * px).to_pos2();
    let mut mesh = Mesh::default();
    let mut drawn = HashSet::new();
    for &(x, y) in points {
        let at = (project(x - lo.0), project(y - lo.1));
        if drawn.insert(at) {
            let p = origin + vec2(at.0 as f32, at.1 as f32) * px;
            mesh.add_colored_rect(
                Rect::from_min_size(p, Vec2::splat(scale as f32 * px)),
                color,
            );
        }
    }
    ui.painter().add(Shape::mesh(mesh));
}

impl Editor {
    pub(super) fn brush_from_selection(&mut self) -> Result<()> {
        let m = &self.tools.mask;
        if m.is_empty() {
            return Ok(());
        }
        let center = |axis: fn(&(i32, i32)) -> i32| {
            (m.iter().map(axis).min().unwrap() + m.iter().map(axis).max().unwrap()) / 2
        };
        let (cx, cy) = (center(|p| p.0), center(|p| p.1));
        self.brushes.reload(&mut self.tips)?;
        self.brushes
            .add(m.iter().map(|&(x, y)| (x - cx, y - cy)).collect())?;
        self.clear_selection();
        self.tool = 0;
        self.tips[0].shape = Tip::Custom;
        self.tips[0].scale = 1;
        Ok(())
    }

    fn brush_popup(&mut self, ui: &mut Ui, hit: Response, shortcut: &str) -> Result<()> {
        let id = hit.id.with("brushes");
        if hit.secondary_clicked() && !self.brushes.items.is_empty() {
            self.brushes.pending_delete = Some(self.brushes.points(self.tool).to_vec());
            ui.memory_mut(|m| m.close_popup());
            return Ok(());
        }
        if hit.clicked() {
            self.brushes.reload(&mut self.tips)?;
            ui.memory_mut(|m| m.toggle_popup(id));
        }
        egui::popup::popup_below_widget(
            ui,
            id,
            &hit,
            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                let tool = self.tool;
                let count = self.brushes.items.len();
                ui.set_width(264.);
                ui.label(format!("{} ({count})", tr("Pinceles guardados")));
                ui.separator();
                if count > 0 {
                    ui.spacing_mut().item_spacing = Vec2::splat(4.);
                    ScrollArea::vertical().max_height(246.).show_rows(
                        ui,
                        48.,
                        count.div_ceil(5),
                        |ui, rows| {
                            for row in rows {
                                ui.horizontal(|ui| {
                                    for i in row * 5..((row + 1) * 5).min(count) {
                                        let points = &self.brushes.items[i];
                                        let (rect, res) = ui
                                            .allocate_exact_size(Vec2::splat(48.), Sense::click());
                                        let active = self.tips[tool].shape == Tip::Custom
                                            && self.brushes.active[tool] == i;
                                        let bg =
                                            pixel::bevel(ui.painter(), rect, active, res.hovered());
                                        stamp_preview(
                                            ui,
                                            points,
                                            rect.center(),
                                            17,
                                            pixel::legible(ui.visuals().text_color(), bg),
                                        );
                                        let res = res
                                            .on_hover_cursor(CursorIcon::PointingHand)
                                            .on_hover_text(format!(
                                                "{} {} · {} {}\n{}",
                                                tr("Pincel"),
                                                i + 1,
                                                points.len(),
                                                tr("celdas"),
                                                tr("Clic derecho para eliminar")
                                            ));
                                        if res.secondary_clicked() {
                                            self.brushes.pending_delete = Some(points.clone());
                                            ui.memory_mut(|m| m.close_popup());
                                        } else if res.clicked() {
                                            self.brushes.active[tool] = i;
                                            self.tips[tool].shape = Tip::Custom;
                                            self.tips[tool].scale = 1;
                                            ui.memory_mut(|m| m.close_popup());
                                        }
                                    }
                                });
                            }
                        },
                    );
                    ui.separator();
                }
                ui.label(tr("Selecciona una zona y crea una punta con el atajo."));
                ui.label(shortcut);
            },
        );
        Ok(())
    }

    pub(super) fn confirm_brush_delete(&mut self, ctx: &Context) -> Result<()> {
        let Some(stamp) = self.brushes.pending_delete.as_ref() else {
            return Ok(());
        };
        let mut cancel = false;
        let mut delete = false;
        let modal = Modal::new("delete-brush".into()).show(ctx, |ui| {
            ui.set_width(334.);
            ui.heading(tr("¿Eliminar este pincel?"));
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(58.), Sense::hover());
                let bg = pixel::bevel(ui.painter(), rect, false, false);
                stamp_preview(
                    ui,
                    stamp,
                    rect.center(),
                    21,
                    pixel::legible(ui.visuals().text_color(), bg),
                );
                ui.add(Label::new(tr("Se quitará de todos los proyectos.")).wrap());
            });
            ui.add_space(6.);
            ui.horizontal(|ui| {
                cancel = ui.button(tr("Cancelar")).clicked();
                delete = ui
                    .add(
                        Button::new(RichText::new(tr("Eliminar")).color(Color32::WHITE))
                            .fill(Color32::from_rgb(194, 38, 53)),
                    )
                    .clicked();
            });
        });
        if delete {
            let stamp = self.brushes.pending_delete.take().unwrap();
            self.brushes.remove(&stamp, &mut self.tips)?;
            ctx.request_repaint();
        } else if cancel || modal.should_close() {
            self.brushes.pending_delete = None;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tip {
    Square,
    Circle,
    Custom,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Brush {
    pub(super) shape: Tip,
    size: u32,
    pub(super) scale: u32,
}

impl Default for Brush {
    fn default() -> Self {
        Self {
            shape: Tip::Square,
            size: 1,
            scale: 1,
        }
    }
}

impl Brush {
    fn dimension(&mut self) -> &mut u32 {
        if self.shape == Tip::Custom {
            &mut self.scale
        } else {
            &mut self.size
        }
    }

    fn offsets(self) -> impl Iterator<Item = (i32, i32)> {
        let n = self.size as i32;
        let anchor = (n - 1) / 2;
        (0..n).flat_map(move |y| {
            (0..n).filter_map(move |x| {
                // Twice the distance from the center also handles even diameters.
                // Exclude the outer corners of the 3-cell circle.
                let dx = 2 * x + 1 - n;
                let dy = 2 * y + 1 - n;
                let inside = dx * dx + dy * dy <= (n * n - 2).max(0);
                (self.shape == Tip::Square || inside).then_some((x - anchor, y - anchor))
            })
        })
    }
}

impl Editor {
    // Keep Ctrl+click for moving layers. A Ctrl+wheel gesture previews the
    // resized tip until Ctrl is released or a layer drag starts.
    pub(super) fn brush_wheel(&mut self, ctx: &Context) -> bool {
        if self.play || self.compare || self.tools.layer_start.is_some() {
            return false;
        }
        let Some(tip) = self.tips.get_mut(self.tool) else {
            return false;
        };
        let steps = pixel::ctrl_wheel_steps(ctx);
        if steps == 0 {
            return false;
        }
        let size = tip.dimension();
        *size = size.saturating_add_signed(steps).clamp(1, 64);
        self.sizing_brush = true;
        ctx.request_repaint();
        true
    }

    pub(super) fn brush_controls(&mut self, ui: &mut Ui, shortcut: &str) -> Result<()> {
        let tip = &mut self.tips[self.tool];
        let has_tip = !self.brushes.points(self.tool).is_empty();
        let [square, circle, saved] = pixel::icon_strip(
            ui,
            [
                (
                    "tools/rectangle",
                    tr("Punta cuadrada"),
                    28.,
                    tip.shape == Tip::Square,
                ),
                (
                    "tools/ellipse",
                    tr("Punta circular · Se distingue a partir de 3 celdas"),
                    28.,
                    tip.shape == Tip::Circle,
                ),
                (
                    if has_tip { "" } else { "tools/pencil" },
                    if has_tip {
                        tr("Pinceles guardados · Clic derecho para eliminar")
                    } else {
                        tr("Pinceles guardados")
                    },
                    28.,
                    tip.shape == Tip::Custom,
                ),
            ],
        );
        if square.clicked() {
            tip.shape = Tip::Square;
        }
        if circle.clicked() {
            tip.shape = Tip::Circle;
        }
        if has_tip {
            let down = tip.shape == Tip::Custom;
            let v = ui.visuals();
            let fg = if down {
                v.extreme_bg_color
            } else {
                v.text_color()
            };
            let fill = if down {
                v.hyperlink_color
            } else if saved.hovered() {
                v.widgets.hovered.bg_fill
            } else {
                v.window_fill.lerp_to_gamma(v.text_color(), 0.20)
            };
            let fg = if pixel::auto_contrast(ui.ctx()) {
                pixel::legible(fg, fill)
            } else {
                fg
            };
            stamp_preview(
                ui,
                self.brushes.points(self.tool),
                saved.rect.center() + vec2(0., if down { 1. } else { -1. }),
                10,
                fg,
            );
        }
        self.brush_popup(ui, saved, shortcut)?;
        let tip = &mut self.tips[self.tool];
        let custom = tip.shape == Tip::Custom;
        let size = ui.add(
            DragValue::new(tip.dimension())
                .range(1..=64)
                .speed(0.2)
                .suffix(if custom { "×" } else { "px" }),
        );
        let units = if custom {
            format!(
                "{} · {} × {} px",
                tr("Pincel"),
                tip.scale * self.step,
                tip.scale * self.step
            )
        } else {
            let px = tip.size * self.step;
            format!(
                "{px} × {px} px · {} {}×{}",
                tr("celdas"),
                self.step,
                self.step
            )
        };
        size.on_hover_text(format!(
            "{units}\n{}",
            tr("Ctrl + rueda en el lienzo, arrastra o haz clic para escribir")
        ));
        Ok(())
    }

    // All offsets, clipping, selection and symmetry operate in logical cells.
    pub(super) fn brush_points(&self, cell: Cell, (x, y): (u32, u32)) -> Vec<(u32, u32)> {
        let Some(tip) = self.tips.get(self.tool) else {
            return self.reflections(cell, (x, y)).collect();
        };
        let (w, h) = self.dims(cell);
        let stamp = |(dx, dy): (i32, i32)| {
            let (u, v) = (x as i32 + dx, y as i32 + dy);
            (u >= 0 && v >= 0 && u < w && v < h).then_some((u as u32, v as u32))
        };
        let mut points = Vec::new();
        let mut add = |p| {
            if let Some(cell_pos) = stamp(p) {
                points.extend(
                    self.reflections(cell, cell_pos)
                        .filter(|&(u, v)| self.tools.allows(u, v)),
                );
            }
        };
        if tip.shape == Tip::Custom {
            let scale = tip.scale as i32;
            let anchor = (scale - 1) / 2;
            for &(dx, dy) in self.brushes.points(self.tool) {
                let left = dx * scale - anchor;
                let top = dy * scale - anchor;
                // Clip before expanding a large stamp at the edges of a frame.
                for v in top.max(-(y as i32))..(top + scale).min(h - y as i32) {
                    for u in left.max(-(x as i32))..(left + scale).min(w - x as i32) {
                        add((u, v));
                    }
                }
            }
        } else {
            tip.offsets().for_each(&mut add);
        }
        points
    }

    pub(super) fn preview_brush(
        &self,
        painter: &Painter,
        rect: Rect,
        cell: Cell,
        at: (u32, u32),
        ink: [u8; 4],
        canvas: &settings::CanvasPrefs,
    ) {
        let points: HashSet<_> = self.brush_points(cell, at).into_iter().collect();
        let preview = self.tool < 2
            && self.brush_preview
            && self.editable()
            && !painter.ctx().input(|i| i.pointer.middle_down());
        let ink = if self.tool == 1 { [0; 4] } else { ink };
        let opaque = ink[3] == 255 && self.stack.layers[self.stack.active].opacity == 255;
        let pitch = self.step as f32 * self.zoom;
        let visible = painter.clip_rect().intersect(rect);
        let mut pixels = Mesh::default();
        let mut edges = Vec::new();
        for &(x, y) in &points {
            let origin = rect.min + vec2(x as f32, y as f32) * pitch;
            let r = Rect::from_min_size(origin, Vec2::splat(pitch)).intersect(rect);
            if !visible.intersects(r) {
                continue;
            }
            if preview {
                let (x0, y0) = (x * self.step, y * self.step);
                if !opaque {
                    checker(painter, r, visible.min, canvas);
                }
                for j in y0..(y0 + self.step).min(cell.h) {
                    for i in x0..(x0 + self.step).min(cell.w) {
                        let [r, g, b, a] = self.stack.preview(i + cell.x, j + cell.y, ink);
                        if a == 0 {
                            continue;
                        }
                        pixels.add_colored_rect(
                            Rect::from_min_size(
                                rect.min + vec2(i as f32, j as f32) * self.zoom,
                                Vec2::splat(self.zoom),
                            ),
                            Color32::from_rgba_unmultiplied(r, g, b, a),
                        );
                    }
                }
            }
            // Draw only the outer contour, never a border around every cell.
            if pitch >= 6. {
                for (neighbor, edge) in [
                    ((x.wrapping_sub(1), y), [r.left_top(), r.left_bottom()]),
                    ((x + 1, y), [r.right_top(), r.right_bottom()]),
                    ((x, y.wrapping_sub(1)), [r.left_top(), r.right_top()]),
                    ((x, y + 1), [r.left_bottom(), r.right_bottom()]),
                ] {
                    if !points.contains(&neighbor) {
                        edges.push(edge);
                    }
                }
            }
        }
        if !pixels.is_empty() {
            painter.add(Shape::mesh(pixels));
        }
        for stroke in [
            Stroke::new(3f32, Color32::BLACK),
            Stroke::new(1f32, Color32::WHITE),
        ] {
            for &edge in &edges {
                painter.line_segment(edge, stroke);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_and_round_cell_offsets() {
        for n in 1..=64 {
            let square = Brush {
                size: n,
                ..Brush::default()
            };
            let round = Brush {
                shape: Tip::Circle,
                ..square
            };
            let cells: HashSet<_> = round.offsets().collect();
            assert_eq!(square.offsets().count(), (n * n) as usize);
            assert!(cells.contains(&(0, 0)));
            let shift = 1 - n as i32 % 2;
            for &(x, y) in &cells {
                assert!(cells.contains(&(shift - x, y)));
                assert!(cells.contains(&(x, shift - y)));
                assert!(cells.contains(&(y, x)));
            }
            if n >= 3 {
                assert!(cells.len() < (n * n) as usize);
            }
        }
    }

    #[test]
    fn saved_tips_survive_reopening_and_switch_in_popup() -> Result<()> {
        let ctx = Context::default();
        let root = std::env::temp_dir().join(format!("ts-shelf-{}", std::process::id()));
        let lib = Library::new(
            root.join("pack"),
            root.join("src"),
            root.join("data"),
            ctx.clone(),
        );
        let mut first = Editor::open(&lib, ICON.into(), &ctx)?;
        let mut other = Editor::open(&lib, ICON.into(), &ctx)?;
        for n in 1..=30 {
            let e = if n % 2 == 0 { &mut other } else { &mut first };
            e.set_selection((0..n).map(|x| (x, 2)).collect());
            e.brush_from_selection()?;
        }
        first.set_selection([(4, 5), (5, 5)].into_iter().collect());
        first.brush_from_selection()?;
        let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
        assert_eq!(e.brushes.items.len(), 30);
        assert_eq!(e.brushes.points(0).len(), 30);
        let frame = |e: &mut Editor, events| {
            ctx.run(
                RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600., 560.))),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                        ui.horizontal(|ui| e.brush_controls(ui, "Ctrl+B").unwrap());
                    });
                    e.confirm_brush_delete(ctx).unwrap();
                },
            )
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
        frame(&mut e, vec![]);
        let preview = pos2(69., 16.);
        click(&mut e, preview, PointerButton::Primary);
        frame(&mut e, vec![]);
        let open = frame(&mut e, vec![]);
        assert!(open.shapes.iter().any(
            |s| matches!(&s.shape,Shape::Text(t) if t.galley.job.text=="Pinceles guardados (30)")
        ));
        let tile = open
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Rect(r) if r.rect.size() == Vec2::splat(48.) => Some(r.rect.center()),
                _ => None,
            })
            .nth(1)
            .unwrap();
        click(&mut e, tile, PointerButton::Primary);
        assert!(e.tips[0].shape == Tip::Custom);
        assert_eq!(e.brush_points(e.cell(0), (5, 5)).len(), 2);
        assert!(!ctx.memory(|m| m.any_popup_open()));
        assert_eq!(e.brushes.points(1).len(), 30);
        let respond = |e: &mut Editor, label: &str| {
            assert!(e.has_command_dialog());
            frame(e, vec![]);
            let out = frame(e, vec![]);
            let button = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.job.text == label => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap();
            click(e, button, PointerButton::Primary);
            frame(e, vec![]);
            assert!(!e.has_command_dialog());
        };
        click(&mut e, preview, PointerButton::Secondary);
        respond(&mut e, "Cancelar");
        assert_eq!(e.brushes.read()?.len(), 30);
        click(&mut e, preview, PointerButton::Primary);
        frame(&mut e, vec![]);
        click(&mut e, tile, PointerButton::Secondary);
        assert_eq!(e.brushes.read()?.len(), 30);
        respond(&mut e, "Eliminar");
        assert_eq!(e.brushes.read()?.len(), 29);
        assert!(e.tips[0].shape == Tip::Square);
        assert_eq!(e.brushes.points(1).len(), 30);
        first.resume(&ctx);
        assert!(first.tips[0].shape == Tip::Square);
        other.resume(&ctx);
        assert!(other.tips[0].shape == Tip::Custom);
        assert_eq!(other.brushes.points(0).len(), 30);
        click(&mut e, preview, PointerButton::Secondary);
        respond(&mut e, "Eliminar");
        assert_eq!(Shelf::new(&lib).items.len(), 28);
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn ctrl_wheel_changes_only_the_current_tip() -> Result<()> {
        let ctx = Context::default();
        let root = std::env::temp_dir().join(format!("ts-wheel-{}", std::process::id()));
        let mut lib = Library::new(
            root.join("pack"),
            root.join("src"),
            root.join("state"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
        e.dock = Default::default();
        let mut frame = |e: &mut Editor, modifiers, delta| {
            let mut events = vec![Event::PointerMoved(pos2(560., 350.))];
            if delta != 0. {
                events.push(Event::MouseWheel {
                    unit: MouseWheelUnit::Line,
                    delta: vec2(0., delta),
                    modifiers,
                });
            }
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 720.))),
                    events,
                    modifiers,
                    ..Default::default()
                },
                |ctx| e.show(ctx, &mut lib, &Settings::default(), None).unwrap(),
            );
        };
        frame(&mut e, Modifiers::NONE, 0.);
        let zoom = e.zoom;
        frame(&mut e, Modifiers::CTRL, 2.);
        assert_eq!(e.tips[0].size, 3);
        frame(&mut e, Modifiers::CTRL, -1.);
        assert_eq!(e.tips[0].size, 2);
        e.tool = 1;
        frame(&mut e, Modifiers::CTRL, 90.);
        assert_eq!(e.tips[1].size, 64);
        frame(&mut e, Modifiers::CTRL, -90.);
        assert_eq!(e.tips[1].size, 1);
        assert_eq!(e.tips[0].size, 2);
        e.set_selection([(2, 2)].into_iter().collect());
        e.brush_from_selection()?;
        frame(&mut e, Modifiers::CTRL, 1.);
        assert_eq!(e.brush_points(e.cell(0), (3, 3)).len(), 4);
        assert_eq!(e.zoom, zoom);
        assert!(e.fit && !e.dirty);
        frame(&mut e, Modifiers::NONE, 1.);
        assert!(e.zoom > zoom && !e.sizing_brush);
        Ok(())
    }

    #[test]
    fn painting_and_erasing_follow_the_preview_grid() -> Result<()> {
        let ctx = Context::default();
        let root = std::env::temp_dir().join(format!("ts-tips-{}", std::process::id()));
        let mut lib = Library::new(
            root.join("pack"),
            root.join("src"),
            root.join("data"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
        e.stack = Stack::new(RgbaImage::new(32, 32));
        e.saved_stack = e.stack.clone();
        e.refresh();
        e.tips[0] = Brush {
            size: 5,
            ..Brush::default()
        };
        e.tips[1] = Brush {
            size: 3,
            shape: Tip::Circle,
            ..Brush::default()
        };
        let prefs = Settings::default();
        let mut frame = |e: &mut Editor, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 720.))),
                    events,
                    ..Default::default()
                },
                |ctx| e.show(ctx, &mut lib, &prefs, None).unwrap(),
            )
        };
        for (tool, count) in [(0, 25), (1, 5)] {
            e.tool = tool;
            let out = frame(&mut e, vec![]);
            let canvas = out
                .shapes
                .iter()
                .map(|s| &s.shape)
                .filter(|s| s.texture_id() == e.texture.id())
                .map(|s| s.visual_bounding_rect())
                .max_by(|a, b| a.width().total_cmp(&b.width()))
                .unwrap();
            let pos = canvas.min + Vec2::splat(17. * e.zoom);
            let planned = e.brush_points(e.cell(0), (8, 8));
            assert_eq!(planned.len(), count);
            let before = e.flat.clone();
            frame(&mut e, vec![Event::PointerMoved(pos)]);
            assert_eq!(e.flat, before);
            for pressed in [true, false] {
                frame(
                    &mut e,
                    vec![Event::PointerButton {
                        pos,
                        pressed,
                        button: PointerButton::Primary,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
            for (x, y, pixel) in e.flat.enumerate_pixels() {
                let affected = planned.contains(&(x / 2, y / 2));
                assert_eq!(
                    affected,
                    *pixel != before[(x, y)],
                    "tool {tool} at ({x},{y})"
                );
                if affected {
                    assert_eq!(pixel.0, if tool == 0 { e.ink } else { [0; 4] });
                }
            }
        }
        assert_eq!(e.undo.len(), 2);
        e.history(false);
        assert_eq!(e.flat.pixels().filter(|p| p[3] != 0).count(), 100);
        e.history(false);
        assert!(!e.dirty);
        e.tool = 0;
        e.symmetry = [true, false];
        let c = e.cell(0);
        let clipped = e.brush_points(c, (0, 0));
        assert_eq!(clipped.len(), 18);
        assert!(clipped.contains(&(15, 0)));
        e.set_selection([(0, 0), (15, 1)].into_iter().collect());
        assert_eq!(e.brush_points(c, (0, 0)).len(), 2);
        Ok(())
    }
}
