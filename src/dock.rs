use super::*;
use serde::{Deserialize, Serialize};
pub const PANEL_NAMES: [&str; 6] = [
    "Herramientas",
    "Paleta",
    "Color",
    "Capas",
    "Vista previa",
    "Línea de tiempo",
];
const TITLES: [&str; 6] = ["", "", "", "CAPAS", "VISTA PREVIA", "LÍNEA DE TIEMPO"];
const OUTER_RIGHT: usize = 4;
const FLOAT: usize = 5; // Keep saved layouts compatible.
const OUTER_LEFT: usize = 6;
fn default_rail() -> f32 {
    86.
}
const CORNER: f32 = 14.;
const EDGE: f32 = 6.;
const TOP_EDGE: f32 = 4.;
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct LayoutState {
    side: [usize; 6],
    #[serde(default)]
    hidden: [bool; 6],
    #[serde(skip)]
    content: [Vec2; 6],
    sizes: [f32; 5],
    #[serde(default = "default_rail")]
    left_rail: f32,
    #[serde(default)]
    swatch_zoom: i32,
    weights: [f32; 6],
    windows: [[f32; 4]; 6],
    #[serde(default)]
    pub(super) hide_layer_thumbnails: bool,
    #[serde(skip)]
    dirty: bool,
    #[serde(skip)]
    grab: Option<(usize, Vec2)>,
}
impl Default for LayoutState {
    fn default() -> Self {
        Self {
            side: [4, 0, 0, 1, 1, 3],
            hidden: [false; 6],
            content: [Vec2::ZERO; 6],
            sizes: [218., 304., 110., 148., default_rail()],
            left_rail: default_rail(),
            swatch_zoom: 0,
            weights: [1., 1., 1., 2., 1., 1.],
            windows: [[280., 140., 280., 300.]; 6],
            hide_layer_thumbnails: false,
            dirty: false,
            grab: None,
        }
    }
}
fn file() -> PathBuf {
    dirs::data_local_dir()
        .unwrap()
        .join("TerraSprite/panels.json")
}
fn child(ui: &mut Ui, id: impl std::hash::Hash, r: Rect) -> Ui {
    let mut sub = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(r)
            .layout(Layout::top_down(Align::Min)),
    );
    sub.set_clip_rect(r.intersect(ui.clip_rect()));
    sub
}
fn resize_feedback(res: &Response, axis: (i32, i32)) {
    if res.hovered() || res.dragged() || res.is_pointer_button_down_on() {
        if let Some(pos) = res.ctx.pointer_interact_pos() {
            icons::resize_cursor(&res.ctx, pos, axis);
        }
    }
}

fn grip(ui: &mut Ui, r: Rect, id: usize, x: bool) -> f32 {
    let res = ui.interact(r, ui.id().with(("split", id)), Sense::drag());
    resize_feedback(&res, if x { (1, 0) } else { (0, 1) });
    let c = if res.hovered() || res.dragged() {
        ui.visuals().hyperlink_color
    } else {
        ui.visuals().extreme_bg_color
    };
    ui.painter().rect_filled(r, 0., c);
    if x {
        res.drag_delta().x
    } else {
        res.drag_delta().y
    }
}
impl Editor {
    pub fn panel_visible(&self, id: usize) -> bool {
        !self.dock.hidden[id]
    }
    pub fn toggle_panel(&mut self, id: usize) {
        self.dock.hidden[id] ^= true;
        self.dock.dirty = true;
    }
}

fn header_height(id: usize, floating: bool) -> f32 {
    let title = if !floating && TITLES[id].is_empty() {
        14.
    } else {
        20.
    };
    title + if floating { TOP_EDGE } else { 0. }
}

fn minimum_height(id: usize, floating: bool) -> f32 {
    if id == 0 {
        header_height(id, floating) + 4. + 30. + EDGE
    } else {
        100.
    }
}

impl LayoutState {
    // Measure once at pointer-down, before the panel moves to its floating layer.
    // Scroll areas otherwise report the entire dock extent as their required size.
    pub(super) fn prepare(&mut self, ctx: &Context, editor: &Editor, lib: &Library) {
        let screen = ctx.available_rect().size();
        let side = (0..icons::TOOLS.len())
            .map(|i| pixel::tool_side(ctx, editor.tool_icon(i)))
            .fold(30., f32::max);
        let grid = vec2(3., icons::TOOLS.len().div_ceil(3) as f32);
        self.content[0] = grid * (side + 4.) - Vec2::splat(4.);

        let n = lib.palettes.current().colors.len();
        let zoom = self.swatch_zoom.clamp(-4, 10);
        let desired = (n as f32).sqrt().ceil() * (26. + zoom as f32 * 4.);
        let mut width = desired
            .max(if n == 0 { 252. } else { 8. * 26. - pixel::UNIT })
            .min((screen.x - EDGE * 2.).max(120.));
        let (columns, pitch) = palette::swatch_grid(width, zoom);
        let mut height = n.div_ceil(columns) as f32 * pitch;
        // Wide screens can fit a large palette without a scrollbar.
        let limit = (screen.y - 68.).max(66.);
        while height > limit && width + 26. <= screen.x - EDGE * 2. {
            width += 26.;
            let (columns, pitch) = palette::swatch_grid(width, zoom);
            height = n.div_ceil(columns) as f32 * pitch;
        }
        self.content[1] = vec2(width, 36. + if n == 0 { 94. } else { height });
        self.content[2] = vec2(208., 396.);

        let names = ctx.fonts(|fonts| {
            editor
                .stack
                .layers
                .iter()
                .map(|l| {
                    fonts
                        .layout_no_wrap(
                            l.name.clone(),
                            FontId::proportional(pixel::TYPE),
                            Color32::WHITE,
                        )
                        .size()
                        .x
                })
                .fold(0., f32::max)
        });
        let row = layers::CELL + pixel::UNIT;
        let lead = if self.hide_layer_thumbnails { 2. } else { 3. };
        self.content[3] = vec2(
            (lead * row + names + 14.).max(142.),
            editor.stack.layers.len() as f32 * row + layers::FOOTER + 4.,
        );
        let cell = editor.cell(editor.frame);
        let sheet = editor.packed_sheet();
        let extra = usize::from(editor.companion.is_some())
            + usize::from(sheet.is_some_and(|s| s.connections.is_some() || s.slopes.is_some()));
        self.content[4] = vec2(
            196.,
            32. + 30. * extra as f32 + (196. * cell.h as f32 / cell.w as f32).clamp(84., 196.),
        );
        let frames = editor.layout.2 as f32 * 58. - 3.;
        let controls = if sheet.is_some_and(|s| s.variants() > 1) {
            660.
        } else {
            470.
        };
        let width = if frames + 2. * EDGE <= screen.x {
            frames.max(controls)
        } else {
            controls
        };
        self.content[5] = vec2(
            width,
            if screen.x < controls + 2. * EDGE {
                160.
            } else {
                122.
            },
        );
    }
    fn detached_size(&self, id: usize, screen: Rect) -> Vec2 {
        let margins = vec2(EDGE * 2., header_height(id, true) + 4. + EDGE);
        let min = vec2(if id == 0 { 60. } else { 132. }, minimum_height(id, true));
        (self.content[id] + margins)
            .ceil()
            .max(min)
            .min(screen.size())
    }
    fn shown(&self, id: usize, animated: bool) -> bool {
        !self.hidden[id] && (id != 5 || animated)
    }

    pub(super) fn valid(&self) -> bool {
        self.side.iter().all(|&s| s <= OUTER_LEFT) && self.weights.iter().all(|&w| w > 0.)
    }
    pub(super) fn apply(&mut self, preset: &Self) {
        *self = preset.clone();
        self.dirty = true;
        self.grab = None;
    }
    pub fn load() -> Self {
        fs::read(file())
            .ok()
            .and_then(|b| serde_json::from_slice::<Self>(&b).ok())
            .filter(Self::valid)
            .unwrap_or_default()
    }
    pub fn reset(&mut self) {
        *self = Self::default();
        self.dirty = true;
    }
    pub(super) fn palette_zoom(&mut self, ui: &Ui) -> i32 {
        let steps = pixel::zoom_steps(ui, ui.max_rect());
        let next = self.swatch_zoom.saturating_add(steps).clamp(-4, 10);
        self.dirty |= self.swatch_zoom != next;
        self.swatch_zoom = next;
        next
    }
    fn size(&self, side: usize) -> f32 {
        if side == OUTER_LEFT {
            self.left_rail
        } else {
            self.sizes[side]
        }
    }

    fn drop_target(
        &self,
        screen: Rect,
        id: usize,
        p: Pos2,
        animated: bool,
    ) -> Option<(usize, Rect)> {
        // Both outer rails span the whole height. The top and bottom docks
        // occupy the space between them, followed by the two inner columns.
        let occupied = |side| {
            self.side
                .iter()
                .enumerate()
                .any(|(i, &s)| i != id && self.shown(i, animated) && s == side)
        };
        let extent = |side| {
            if !occupied(side) {
                return 0.;
            }
            if matches!(side, OUTER_LEFT | OUTER_RIGHT) {
                let tools_only = self
                    .side
                    .iter()
                    .enumerate()
                    .all(|(i, &s)| i == 0 || i == id || !self.shown(i, animated) || s != side);
                return self.size(side).max(if tools_only { 52. } else { 132. });
            }
            self.size(side)
        };
        let left = p.x - screen.left();
        let right = screen.right() - p.x;
        let top = p.y - screen.top();
        let bottom = screen.bottom() - p.y;
        let (near, inner, outer) = if left < right {
            (left, 0, OUTER_LEFT)
        } else {
            (right, 1, OUTER_RIGHT)
        };
        let mut hint = screen;
        let outer_zone = if id == 0 { 40. } else { 22. };
        if near < outer_zone && near <= top.min(bottom) {
            let width = self.size(outer).max(if id == 0 && !occupied(outer) {
                52.
            } else {
                132.
            });
            if inner == 0 {
                hint.max.x = screen.left() + width;
            } else {
                hint.min.x = screen.right() - width;
            }
            return Some((outer, hint));
        }
        hint.min.x += extent(OUTER_LEFT);
        hint.max.x -= extent(OUTER_RIGHT);
        if top.min(bottom) < 56. && top.min(bottom) < near {
            if top < bottom {
                hint.max.y = hint.min.y + self.size(2);
                return Some((2, hint));
            }
            hint.min.y = hint.max.y - self.size(3);
            return Some((3, hint));
        }
        if near < extent(outer) + 56. {
            hint.min.y += extent(2);
            hint.max.y -= extent(3);
            if inner == 0 {
                hint.max.x = hint.min.x + self.size(0);
            } else {
                hint.min.x = hint.max.x - self.size(1);
            }
            return Some((inner, hint));
        }
        None
    }
    pub fn persist(&mut self, ctx: &Context) -> Result<()> {
        if self.dirty && !ctx.input(|i| i.pointer.any_down()) {
            model::atomic(&file(), &serde_json::to_vec(self)?)?;
            self.dirty = false;
            ctx.request_repaint();
        }
        Ok(())
    }
    pub(super) fn layer_thumbnail_option(&mut self, ui: &mut Ui) {
        let label = if self.hide_layer_thumbnails {
            tr("Mostrar miniaturas de capas")
        } else {
            tr("Ocultar miniaturas de capas")
        };
        if ui.button(label).clicked() {
            self.hide_layer_thumbnails = !self.hide_layer_thumbnails;
            self.dirty = true;
            ui.close_menu();
        }
    }
    pub fn show(
        &mut self,
        ctx: &Context,
        animated: bool,
        mut body: impl FnMut(usize, &mut Ui, &mut Self),
    ) {
        let screen = ctx.available_rect();
        let sides = self.side;
        for side in [OUTER_RIGHT, OUTER_LEFT, 2, 3, 0, 1, FLOAT] {
            let ids: Vec<_> = (0..6)
                .filter(|&i| sides[i] == side && self.shown(i, animated))
                .collect();
            if ids.is_empty() {
                continue;
            }
            if side == FLOAT {
                for id in ids {
                    let [x, y, w, h] = self.windows[id];
                    let min_height = minimum_height(id, true);
                    let min_width = if id == 0 { 48. } else { 132. };
                    let size = vec2(
                        w.clamp(min_width, screen.width().max(min_width)),
                        h.clamp(min_height, screen.height().max(min_height)),
                    );
                    let pos = pos2(
                        x.clamp(screen.left(), (screen.right() - size.x).max(screen.left())),
                        y.clamp(screen.top(), (screen.bottom() - size.y).max(screen.top())),
                    );
                    Area::new(Id::new(("float", id)))
                        .fixed_pos(pos)
                        .movable(false)
                        .constrain_to(screen)
                        .order(Order::Middle)
                        .default_size(size)
                        .show(ctx, |ui| {
                            ui.set_min_size(size);
                            let r = Rect::from_min_size(ui.min_rect().min, size);
                            self.panel(ui, r, id, screen, animated, &mut body);
                            if self.grab.is_some_and(|(i, _)| i == id) {
                                return;
                            }
                            self.resize_handles(ui, id, r, screen, vec2(min_width, min_height));
                        });
                }
                continue;
            }
            let vertical = side != 2 && side != 3;
            let avail = ctx.available_rect().size();
            let max = if vertical {
                (avail.x - 300.).min(screen.width() * 0.4)
            } else {
                (avail.y - 220.).min(screen.height() * 0.4)
            };
            let min = match side {
                _ if vertical && ids.as_slice() == [0] => 52.,
                _ if !vertical && ids.as_slice() == [0] => minimum_height(0, false) + 5.,
                OUTER_LEFT | OUTER_RIGHT => 132.,
                0 | 1 => 175.,
                _ if ids.contains(&3) => 96.,
                _ => 80.,
            };
            let width = self.size(side).clamp(min, max.max(min));
            let render = |ui: &mut Ui| {
                let mut r = ui.max_rect();
                let mut border = r;
                match side {
                    0 | OUTER_LEFT => {
                        border.min.x = r.max.x - 5.;
                        r.max.x -= 5.;
                    }
                    1 | OUTER_RIGHT => {
                        border.max.x = r.min.x + 5.;
                        r.min.x += 5.;
                    }
                    2 => {
                        border.min.y = r.max.y - 5.;
                        r.max.y -= 5.;
                    }
                    _ => {
                        border.max.y = r.min.y + 5.;
                        r.min.y += 5.;
                    }
                }
                let mut d = grip(ui, border, 10 + side, vertical);
                let total = ids.iter().map(|&i| self.weights[i]).sum::<f32>();
                let axis = if vertical { 1 } else { 0 };
                let free = (r.size()[axis] - 5. * (ids.len() - 1) as f32).max(1.);
                let unit = free / total;
                for (j, &id) in ids.iter().enumerate() {
                    let mut block = r;
                    let length = unit * self.weights[id];
                    block.max[axis] = r.min[axis] + length;
                    self.panel(ui, block, id, screen, animated, &mut body);
                    if let Some(&next) = ids.get(j + 1) {
                        let mut bar = r;
                        bar.min[axis] = block.max[axis];
                        bar.max[axis] = bar.min[axis] + 5.;
                        let mut delta = grip(ui, bar, id, !vertical);
                        // At a T-junction resize the rail and its two neighbours together.
                        let mut center = border.center();
                        center[axis] = bar.center()[axis];
                        let joint = Rect::from_center_size(center, Vec2::splat(CORNER))
                            .intersect(ui.max_rect());
                        let hit = ui.interact(joint, ui.id().with(("junction", id)), Sense::drag());
                        let sign = if matches!(side, 0 | 2 | OUTER_LEFT) {
                            1
                        } else {
                            -1
                        };
                        resize_feedback(&hit, (1, sign));
                        delta += hit.drag_delta()[axis];
                        d += hit.drag_delta()[1 - axis];
                        if delta != 0. {
                            // Leave room for at least one row and the fixed layer buttons.
                            let min = |pane| {
                                let size = if pane == 3 { 96. } else { 60. };
                                (size / unit).min((self.weights[id] + self.weights[next]) * 0.45)
                            };
                            let dw = (delta / unit)
                                .clamp(min(id) - self.weights[id], self.weights[next] - min(next));
                            self.weights[id] += dw;
                            self.weights[next] -= dw;
                            self.dirty = true;
                        }
                        r.min[axis] = bar.max[axis];
                    }
                }
                if d != 0. {
                    let delta = if matches!(side, 0 | 2 | OUTER_LEFT) {
                        d
                    } else {
                        -d
                    };
                    let width = (width + delta).clamp(min, max.max(min));
                    if side == OUTER_LEFT {
                        self.left_rail = width;
                    } else {
                        self.sizes[side] = width;
                    }
                    self.dirty = true;
                }
            };
            let key = Id::new(("dock", side));
            if vertical {
                let panel = if matches!(side, 0 | OUTER_LEFT) {
                    SidePanel::left(key)
                } else {
                    SidePanel::right(key)
                };
                panel
                    .frame(Frame::NONE)
                    .exact_width(width)
                    .resizable(false)
                    .show(ctx, render);
            } else {
                let panel = if side == 2 {
                    TopBottomPanel::top(key)
                } else {
                    TopBottomPanel::bottom(key)
                };
                panel
                    .frame(Frame::NONE)
                    .exact_height(width)
                    .resizable(false)
                    .show(ctx, render);
            }
        }
    }
    fn resize_handles(&mut self, ui: &mut Ui, id: usize, r: Rect, screen: Rect, min: Vec2) {
        let accent = ui.visuals().hyperlink_color;
        let grip = if pixel::auto_contrast(ui.ctx()) {
            pixel::legible(accent, ui.visuals().extreme_bg_color)
        } else {
            accent
        };
        // Keep side handles in the panel margins and reserve the ends for corners.
        for handle in [
            Align2::LEFT_CENTER,
            Align2::RIGHT_CENTER,
            Align2::CENTER_TOP,
            Align2::CENTER_BOTTOM,
            Align2::LEFT_TOP,
            Align2::RIGHT_TOP,
            Align2::LEFT_BOTTOM,
            Align2::RIGHT_BOTTOM,
        ] {
            let left = handle.x() == Align::Min;
            let top = handle.y() == Align::Min;
            let size = match (handle.x(), handle.y()) {
                (Align::Center, _) => {
                    vec2(r.width() - 2. * CORNER, if top { TOP_EDGE } else { EDGE })
                }
                (_, Align::Center) => vec2(EDGE, r.height() - 2. * CORNER),
                _ => Vec2::splat(CORNER),
            };
            let zone = handle.anchor_size(handle.pos_in_rect(&r), size);
            let key = ui.id().with(("resize", handle));
            let response = ui.interact(zone, key, Sense::drag());
            let direction = |align| match align {
                Align::Min => -1,
                Align::Center => 0,
                Align::Max => 1,
            };
            resize_feedback(&response, (direction(handle.x()), direction(handle.y())));
            if handle == Align2::RIGHT_BOTTOM
                || (handle == Align2::LEFT_BOTTOM && (response.hovered() || response.dragged()))
            {
                for row in 0..3 {
                    for col in 0..(3 - row) {
                        let dx = (2 + 4 * col) as f32;
                        let dy = (2 + 4 * row) as f32;
                        let point = pos2(
                            if left {
                                r.left() + dx
                            } else {
                                r.right() - dx - pixel::UNIT
                            },
                            r.bottom() - dy - pixel::UNIT,
                        );
                        ui.painter().rect_filled(
                            Rect::from_min_size(point, Vec2::splat(pixel::UNIT)),
                            0.,
                            grip,
                        );
                    }
                }
            }
            if response.drag_started() {
                let origin = ui
                    .input(|i| i.pointer.press_origin())
                    .unwrap_or(zone.center());
                ui.data_mut(|d| d.insert_temp(key, (r, origin)));
            }
            if response.dragged() || response.drag_stopped() {
                let drag = ui.data(|d| d.get_temp::<(Rect, Pos2)>(key));
                if let (Some((start, origin)), Some(pos)) = (drag, ui.ctx().pointer_interact_pos())
                {
                    let delta = pos - origin;
                    let mut next = start;
                    for (axis, edge) in handle.0.into_iter().enumerate() {
                        match edge {
                            Align::Min => {
                                next.min[axis] = (start.min[axis] + delta[axis])
                                    .max(screen.min[axis])
                                    .min(start.max[axis] - min[axis])
                            }
                            Align::Max => {
                                next.max[axis] = (start.max[axis] + delta[axis])
                                    .min(screen.max[axis])
                                    .max(start.min[axis] + min[axis])
                            }
                            Align::Center => {}
                        }
                    }
                    self.windows[id] = [next.left(), next.top(), next.width(), next.height()];
                    self.dirty = true;
                    ui.ctx().request_repaint();
                }
            }
        }
    }

    fn panel(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        id: usize,
        screen: Rect,
        animated: bool,
        body: &mut impl FnMut(usize, &mut Ui, &mut Self),
    ) {
        if r.width() < 20. || r.height() < 22. {
            return;
        }
        let mut ui = child(ui, ("pane", id), r);
        let accent = ui.visuals().hyperlink_color;
        let floating = self.side[id] == FLOAT;
        let mut height = header_height(id, floating);
        let header = Rect::from_min_size(r.min, vec2(r.width(), height));
        // Keep the visible move grip entirely outside the resize zones.
        let move_zone = |header: Rect, floating: bool| {
            if floating {
                Rect::from_min_max(
                    header.min + vec2(CORNER, TOP_EDGE),
                    header.max - vec2(CORNER, 0.),
                )
            } else {
                header
            }
        };
        let handle = ui
            .interact(
                move_zone(header, floating),
                ui.id().with("header"),
                Sense::click_and_drag(),
            )
            .on_hover_text(tr(
                "Arrastra para mover o anclar. Clic derecho para cambiar la posición o cerrar el panel.",
            ));
        let mut r = r;
        if handle.dragged() || handle.drag_stopped() {
            if let Some(p) = ui.ctx().pointer_interact_pos() {
                let size = if floating {
                    r.size().min(screen.size())
                } else {
                    self.detached_size(id, screen)
                };
                height = header_height(id, true);
                let grab = self
                    .grab
                    .filter(|(i, _)| *i == id)
                    .map(|(_, offset)| offset)
                    .unwrap_or_else(|| {
                        let mut offset = ui
                            .input(|i| i.pointer.press_origin())
                            .unwrap_or(header.center())
                            - r.min;
                        if !floating {
                            offset.x = (offset.x * size.x / r.width())
                                .max(CORNER + 1.)
                                .min(size.x - CORNER - 1.);
                            offset.y = (offset.y + TOP_EDGE).clamp(TOP_EDGE + 1., height - 1.);
                        }
                        offset
                    });
                self.grab = Some((id, grab));
                let target = self.drop_target(screen, id, p, animated);
                let pos = (p - grab).max(screen.min).min(screen.max - size);
                r = Rect::from_min_size(pos, size);
                if let Some((_, hint)) = target {
                    let paint = ui
                        .ctx()
                        .layer_painter(LayerId::new(Order::Tooltip, Id::new("drop")));
                    paint.rect_filled(hint, 0., accent.gamma_multiply(0.18));
                    paint.rect_stroke(hint, 0., Stroke::new(2f32, accent), StrokeKind::Inside);
                }
                if handle.drag_stopped() {
                    self.side[id] = target.map_or(FLOAT, |(side, _)| side);
                    self.windows[id] = [pos.x, pos.y, size.x, size.y];
                    self.grab = None;
                    self.dirty = true;
                }
                // Render the actual panel once on a layer above the canvas during a drag.
                ui = ui.new_child(
                    UiBuilder::new()
                        .id_salt("moving")
                        .layer_id(LayerId::new(
                            Order::Foreground,
                            Id::new(("moving-panel", id)),
                        ))
                        .max_rect(r),
                );
                ui.set_clip_rect(screen);
                ui.painter()
                    .rect_stroke(r, 0., Stroke::new(2f32, accent), StrokeKind::Outside);
            }
        }
        let header = Rect::from_min_size(r.min, vec2(r.width(), height));
        ui.painter().rect_filled(r, 0., ui.visuals().window_fill);
        let bg = if handle.hovered() || handle.dragged() {
            ui.visuals().selection.bg_fill
        } else {
            ui.visuals().extreme_bg_color
        };
        ui.painter().rect_filled(header, 0., bg);
        let title = move_zone(
            header,
            floating || handle.dragged() || handle.drag_stopped(),
        );
        let horizontal = TITLES[id].is_empty();
        let grip = if horizontal {
            title.center().round()
        } else {
            title.left_center() + vec2(8., 0.)
        };
        for y in [-4., 0., 4.] {
            for x in [-2., 2.] {
                let offset = if horizontal { vec2(y, x) } else { vec2(x, y) };
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        grip + offset - Vec2::splat(pixel::UNIT * 0.5),
                        Vec2::splat(pixel::UNIT),
                    ),
                    0.,
                    accent,
                );
            }
        }
        if !TITLES[id].is_empty() {
            ui.painter().with_clip_rect(title).text(
                title.left_center() + vec2(17., 0.),
                Align2::LEFT_CENTER,
                tr(TITLES[id]),
                FontId::proportional(pixel::TYPE),
                ui.visuals().text_color(),
            );
        }
        handle.context_menu(|ui| {
            ui.visuals_mut().interact_cursor = Some(CursorIcon::PointingHand);
            if id == 3 {
                self.layer_thumbnail_option(ui);
                ui.separator();
            }
            for (i, label) in [
                (0, tr("Izquierda")),
                (1, tr("Derecha")),
                (OUTER_LEFT, tr("Exterior izquierda")),
                (OUTER_RIGHT, tr("Exterior derecha")),
                (2, tr("Arriba")),
                (3, tr("Abajo")),
                (FLOAT, tr("Flotante")),
            ] {
                if ui.selectable_label(self.side[id] == i, label).clicked() {
                    if i == FLOAT && !floating {
                        let size = self.detached_size(id, screen);
                        let pos = r.min.min(screen.max - size).max(screen.min);
                        self.windows[id] = [pos.x, pos.y, size.x, size.y];
                    }
                    self.side[id] = i;
                    self.dirty = true;
                    ui.close_menu();
                }
            }
            ui.separator();
            if ui.button(tr("Cerrar panel")).clicked() {
                self.hidden[id] = true;
                self.dirty = true;
                ui.close_menu();
                ui.ctx().request_repaint();
            }
        });
        if r.height() > 44. {
            let content =
                Rect::from_min_max(r.min + vec2(EDGE, height + 4.), r.max - Vec2::splat(EDGE));
            let mut sub = child(&mut ui, "content", content);
            if matches!(id, 1 | 3 | 4) {
                body(id, &mut sub, self);
                return;
            }
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(&mut sub, |ui| body(id, ui, self));
        }
    }
}

#[test]
fn resize_floating_panels_from_all_sides_and_corners() {
    for id in 0..6 {
        for (x, y) in [
            (-1., -1.),
            (1., -1.),
            (-1., 1.),
            (1., 1.),
            (-1., 0.),
            (1., 0.),
            (0., -1.),
            (0., 1.),
        ] {
            let ctx = Context::default();
            let mut dock = LayoutState::default();
            dock.side[id] = FLOAT;
            dock.windows[id] = [400., 250., 240., 220.];
            let mut frame = |pos, pressed: Option<bool>| {
                let mut events = vec![Event::PointerMoved(pos)];
                if let Some(pressed) = pressed {
                    events.push(Event::PointerButton {
                        pos,
                        pressed,
                        button: PointerButton::Primary,
                        modifiers: Modifiers::NONE,
                    });
                }
                let input = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 800.))),
                    events,
                    ..Default::default()
                };
                let output = ctx.run(input, |ctx| {
                    dock.show(ctx, true, |_, ui, _| {
                        ui.allocate_response(ui.available_size(), Sense::click_and_drag());
                    })
                });
                if pressed == Some(true) || ctx.input(|i| i.pointer.primary_down()) {
                    assert_eq!(output.platform_output.cursor_icon, CursorIcon::None);
                    assert!(output
                        .shapes
                        .iter()
                        .any(|s| matches!(&s.shape,Shape::Mesh(m) if m.vertices.len() >= 160)));
                }
                dock.windows[id]
            };
            let p = pos2(520. + x * 117., 360. + y * 108.);
            // A diagonal drag on a single edge must not move the other axis.
            let delta = vec2(
                if x < 0. { -40. } else { 40. },
                if y < 0. { -20. } else { 20. },
            );
            frame(p, None);
            frame(p, None);
            frame(p, Some(true));
            let live = frame(p + delta, None);
            let expected = [
                if x < 0. { 360. } else { 400. },
                if y < 0. { 230. } else { 250. },
                if x == 0. { 240. } else { 280. },
                if y == 0. { 220. } else { 240. },
            ];
            assert_eq!(live, expected, "panel {id}, x={x}, y={y}");
            assert_eq!(frame(p + delta, Some(false)), expected);
            assert_eq!(dock.side[id], FLOAT);
            assert!(dock.dirty);
        }
    }
}

#[test]
fn outer_columns_are_mirrored_and_keep_old_layouts() {
    let ctx = Context::default();
    let mut old = serde_json::to_value(LayoutState::default()).unwrap();
    old.as_object_mut().unwrap().remove("left_rail");
    old.as_object_mut().unwrap().remove("hidden");
    old.as_object_mut().unwrap().remove("swatch_zoom");
    let mut dock: LayoutState = serde_json::from_value(old).unwrap();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(1280., 800.));
    let frame = |dock: &mut LayoutState, pos, pressed: Option<bool>| {
        let mut events = vec![Event::PointerMoved(pos)];
        if let Some(pressed) = pressed {
            events.push(Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            });
        }
        let mut tools = Rect::NOTHING;
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ctx| {
                dock.show(ctx, true, |id, ui, _| {
                    if id == 0 {
                        tools = ui.max_rect();
                    }
                })
            },
        );
        tools
    };
    for (side, x) in [(OUTER_LEFT, 4.), (OUTER_RIGHT, 1276.)] {
        let old = frame(&mut dock, Pos2::ZERO, None);
        let start = pos2(old.center().x, 7.);
        frame(&mut dock, start, None);
        frame(&mut dock, start, Some(true));
        let end = pos2(x, 320.);
        frame(&mut dock, end, None);
        frame(&mut dock, end, Some(false));
        assert_eq!(dock.side[0], side);
        let new = frame(&mut dock, end, None);
        assert_eq!(new.size(), old.size());
        assert_eq!(new.center().x + old.center().x, screen.width());
        assert!(new.bottom() > 790.);
        let saved: LayoutState =
            serde_json::from_slice(&serde_json::to_vec(&dock).unwrap()).unwrap();
        assert_eq!(saved.side, dock.side);
    }
    for (x, side) in [(3., OUTER_LEFT), (1277., OUTER_RIGHT), (44., 0), (1236., 1)] {
        let (actual, hint) = dock.drop_target(screen, 1, pos2(x, 310.), false).unwrap();
        assert_eq!(actual, side);
        assert_eq!(hint.height(), screen.height());
    }
}

#[test]
fn dock_drag() {
    let ctx = Context::default();
    let mut layout = LayoutState::default();
    let step = |layout: &mut LayoutState, pos: Pos2, pressed: Option<bool>| {
        let mut events = vec![Event::PointerMoved(pos)];
        if let Some(pressed) = pressed {
            events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 800.))),
            events,
            ..Default::default()
        };
        let mut palette = Rect::NOTHING;
        let output = ctx.run(input, |ctx| {
            layout.show(ctx, true, |id, ui, _| {
                if id == 1 {
                    palette = ui.max_rect();
                }
                ui.label("Panel");
            })
        });
        if pos.y == 210. && ctx.input(|i| i.pointer.primary_down()) {
            assert_eq!(output.platform_output.cursor_icon, CursorIcon::None);
        } else if pos.y != 210. {
            assert_eq!(output.platform_output.cursor_icon, CursorIcon::Default);
        }
        palette
    };
    layout.content[1] = vec2(194., 128.);
    let border = pos2(215., 210.);
    let wider = border + vec2(36., 0.);
    step(&mut layout, border, None);
    step(&mut layout, border, Some(true));
    step(&mut layout, wider, None);
    step(&mut layout, wider, Some(false));
    assert!(layout.sizes[0] > 240.);
    let start = pos2(50., 12.);
    let center = pos2(580., 360.);
    step(&mut layout, start, None);
    step(&mut layout, start, Some(true));
    let live = step(&mut layout, center, None);
    assert!(live.left() > 500. && live.top() > 340., "panel at {live:?}");
    assert_eq!(live.size(), layout.content[1]);
    step(&mut layout, center, Some(false));
    assert_eq!(layout.side[1], FLOAT);
    step(&mut layout, center, None);
    let released = step(&mut layout, center, None);
    assert_eq!(released.size(), live.size());
    assert!((released.min - live.min).length() < 1.);
    step(&mut layout, center, Some(true));
    let right = pos2(1160., 300.);
    step(&mut layout, right, None);
    step(&mut layout, right, Some(false));
    assert_eq!(layout.side[1], 1);
    let mut saved: LayoutState =
        serde_json::from_slice(&serde_json::to_vec(&layout).unwrap()).unwrap();
    assert_eq!(saved.side, layout.side);
    saved.reset();
    assert_eq!(saved.side[1], 0);
}

#[test]
fn compact_windows_fit_controls_and_hide_independently() -> Result<()> {
    let ctx = Context::default();
    let _app = App::new(&ctx);
    let root = std::env::temp_dir().join("ts-compact-panels");
    let mut lib = Library::new(
        root.join("pack"),
        root.join("source"),
        root.join("state"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
    e.dock = Default::default();
    e.layout = (8, 64, 8);
    e.ink = [128, 233, 43, 141];
    let keys = Settings::default();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(1040., 740.));
    let frame = |e: &mut Editor, lib: &mut Library, shortcut| {
        ctx.run(
            RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| e.show(ctx, lib, &keys, shortcut).unwrap(),
        )
    };
    frame(&mut e, &mut lib, None);
    let mut layout = LayoutState::default();
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| layout.prepare(ctx, &e, &lib),
    );
    e.dock = layout;
    e.dock.hidden = [true; 6];
    frame(&mut e, &mut lib, Some(9));
    assert_eq!(e.frame, 1);
    frame(&mut e, &mut lib, Some(EditCommand::Hand.index()));
    assert_eq!(e.tool, HAND);
    frame(&mut e, &mut lib, Some(2));
    assert_eq!(e.tool, 2);
    for id in 0..6 {
        e.dock.hidden = [true; 6];
        e.dock.hidden[id] = false;
        let size = e.dock.detached_size(id, screen);
        let window = Rect::from_min_size(pos2(100., 160.), size);
        e.dock.side[id] = FLOAT;
        e.dock.windows[id] = [window.left(), window.top(), size.x, size.y];
        frame(&mut e, &mut lib, None);
        let out = frame(&mut e, &mut lib, None);
        let mut labels = vec![];
        let mut icons = vec![];
        for item in &out.shapes {
            let bounds = item.shape.visual_bounding_rect();
            if !window.contains(item.clip_rect.center())
                || !window.expand(2.).contains_rect(item.clip_rect)
            {
                continue;
            }
            if let Shape::Text(t) = &item.shape {
                if t.galley.job.text.is_empty() {
                    continue;
                }
                labels.push(t.galley.job.text.as_str());
                assert!(
                    item.clip_rect.expand(2.).contains_rect(bounds),
                    "panel {id} {:?} {bounds:?} outside {:?}",
                    t.galley.job.text,
                    item.clip_rect
                );
            } else if let Shape::Mesh(mesh) = &item.shape {
                if let Some(meta) = ctx.tex_manager().read().meta(mesh.texture_id) {
                    if meta.name.starts_with("tools/") || meta.name.starts_with("ui/") {
                        icons.push(meta.name.clone());
                        assert!(
                            item.clip_rect.expand(1.).contains_rect(bounds),
                            "panel {id} {:?} {bounds:?} outside {:?}",
                            meta.name,
                            item.clip_rect
                        );
                    }
                }
            }
        }
        match id {
            0 => assert_eq!(icons.len(), icons::TOOLS.len(), "{icons:?}"),
            1 => assert!(labels.contains(&"..."), "{labels:?}"),
            2 => assert!(
                !labels.contains(&"Intercambiar") && labels.contains(&"Alfa"),
                "{labels:?}"
            ),
            3 => assert!(icons.iter().any(|s| s == "ui/trash"), "{icons:?}"),
            4 => assert!(labels.contains(&TITLES[id]), "{labels:?}"),
            5 => assert!(
                !labels.contains(&"Pegar")
                    && !labels.contains(&"Copiar cuadro")
                    && labels.contains(&"8 fps")
                    && labels.contains(&"8"),
                "{labels:?}"
            ),
            _ => unreachable!(),
        }
    }
    e.toggle_panel(0);
    let mut saved: LayoutState = serde_json::from_slice(&serde_json::to_vec(&e.dock)?)?;
    assert_eq!(saved.hidden, [false, true, true, true, true, false]);
    saved.reset();
    assert_eq!(saved.hidden, [false; 6]);
    Ok(())
}

#[test]
fn dock_junction_moves_both_dividers() {
    let ctx = Context::default();
    let mut layout = LayoutState::default();
    layout.hidden = [true, false, false, true, true, true];
    let at = pos2(215., 400.);
    let mut frame = |pos, press| {
        let mut events = vec![Event::PointerMoved(pos)];
        if press {
            events.push(Event::PointerButton {
                pos,
                pressed: true,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            });
        }
        ctx.run(
            RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 800.))),
                ..Default::default()
            },
            |ctx| layout.show(ctx, false, |_, _, _| {}),
        )
    };
    frame(at, false);
    let over = frame(at, false);
    assert_eq!(over.platform_output.cursor_icon, CursorIcon::None);
    frame(at, true);
    let dragged = frame(at + vec2(20., 32.), false);
    assert_eq!(dragged.platform_output.cursor_icon, CursorIcon::None);
    assert!(layout.sizes[0] > 230.);
    assert!(layout.weights[1] > 1. && layout.weights[2] < 1.);
}

#[test]
fn floating_panels_have_no_close_button() {
    let ctx = Context::default();
    let mut layout = LayoutState::default();
    layout.windows[1] = [350., 150., 220., 260.];
    layout.side[1] = FLOAT;
    let mut has_close = |pos| {
        let out = ctx.run(
            RawInput {
                events: vec![Event::PointerMoved(pos)],
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 800.))),
                ..Default::default()
            },
            |ctx| layout.show(ctx, false, |_, _, _| {}),
        );
        out.shapes.iter().any(|s| {
            ctx.tex_manager()
                .read()
                .meta(s.shape.texture_id())
                .is_some_and(|m| m.name == "menus/close")
        })
    };
    has_close(Pos2::ZERO);
    assert!(!has_close(Pos2::ZERO));
    assert!(!has_close(pos2(400., 300.)));
    assert!(!has_close(pos2(790., 300.)));
}

#[test]
fn floating_panel_close_can_be_reversed_without_losing_position() {
    let ctx = Context::default();
    let mut layout = LayoutState::default();
    let window = [260., 170., 224., 260.];
    layout.windows[1] = window;
    layout.side[1] = FLOAT;
    let header = pos2(360., 170. + TOP_EDGE + 10.);
    let frame = |layout: &mut LayoutState, pos, button, pressed: Option<bool>| {
        let mut events = vec![Event::PointerMoved(pos)];
        if let Some(pressed) = pressed {
            events.push(Event::PointerButton {
                pos,
                pressed,
                button,
                modifiers: Modifiers::NONE,
            });
        }
        let mut shown = false;
        let out = ctx.run(
            RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 800.))),
                ..Default::default()
            },
            |ctx| {
                layout.show(ctx, false, |id, _, _| shown |= id == 1);
            },
        );
        let close = out.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.job.text == tr("Cerrar panel") => {
                Some(s.shape.visual_bounding_rect().center())
            }
            _ => None,
        });
        (shown, close)
    };
    for pressed in [None, None, Some(true), Some(false), None] {
        frame(&mut layout, header, PointerButton::Secondary, pressed);
    }
    let close = frame(&mut layout, header, PointerButton::Secondary, None)
        .1
        .unwrap();
    for pressed in [None, Some(true), Some(false)] {
        frame(&mut layout, close, PointerButton::Primary, pressed);
    }
    assert!(layout.dirty && layout.hidden[1]);
    assert!(!frame(&mut layout, header, PointerButton::Primary, None).0);
    layout.hidden[1] = false;
    assert!(frame(&mut layout, header, PointerButton::Primary, None).0);
    assert_eq!(layout.side[1], FLOAT);
    assert_eq!(layout.windows[1], window);
}
