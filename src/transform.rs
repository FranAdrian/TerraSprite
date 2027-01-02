use super::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Bounds {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
fn bounds(m: &Mask) -> Bounds {
    let (mut x, mut y, mut r, mut b) = (i32::MAX, i32::MAX, 0, 0);
    for &(u, v) in m {
        x = x.min(u);
        y = y.min(v);
        r = r.max(u);
        b = b.max(v);
    }
    Bounds {
        x,
        y,
        w: r - x + 1,
        h: b - y + 1,
    }
}
#[derive(Clone, Copy)]
pub(in crate::editor) enum Drag {
    Move { start: Pos2 },
    Scale { axis: (i32, i32), start: Pos2 },
    Rotate { center: Pos2, start: Vec2 },
}

const AXES: [(i32, i32); 8] = [
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
];

fn resize_hit(handles: &[Pos2; 8], pos: Pos2) -> Option<(i32, i32)> {
    handles
        .iter()
        .enumerate()
        .filter(|(i, point)| grip_rect(*i, **point).contains(pos))
        .min_by(|(_, a), (_, b)| a.distance_sq(pos).total_cmp(&b.distance_sq(pos)))
        .map(|(i, _)| AXES[i])
}

fn on_perimeter(edges: &[Edge], canvas: Rect, pitch: f32, pos: Pos2) -> bool {
    edges.iter().any(|&((x, y), axis)| {
        let start = (canvas.min + vec2(x as f32, y as f32) * pitch).min(canvas.max);
        let mut end = start;
        end[axis] = (start[axis] + pitch).min(canvas.max[axis]);
        Rect::from_min_max(start, end)
            .expand(2. * pixel::UNIT)
            .contains(pos)
    })
}

fn rotation_angle(start: Vec2, end: Vec2, snap: bool) -> i32 {
    let delta = (end.angle() - start.angle()).to_degrees();
    let step = if snap { 15. } else { 1. };
    ((delta / step).round() as i32 * step as i32 + 180).rem_euclid(360) - 180
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Op {
    // An unchanged width and height translates the selection cell for cell.
    Place(Bounds),
    Rotate(i32),
    Flip(bool),
}
// The canvas only holds the visible projection. Keep the original samples and
// the mapping from destination to source shared across previews and undo.
#[derive(Clone)]
pub(in crate::editor) struct Floating {
    pub(in crate::editor) image: std::sync::Arc<RgbaImage>,
    pub(in crate::editor) selection: Option<std::sync::Arc<Mask>>,
    area: Bounds,
    center: Vec2,
    u: Vec2,
    v: Vec2,
}

impl Floating {
    pub(in crate::editor) fn new(
        image: std::sync::Arc<RgbaImage>,
        c: Cell,
        step: u32,
        origin: Option<(u32, u32)>,
    ) -> Self {
        let w = image.width().div_ceil(step) as i32;
        let h = image.height().div_ceil(step) as i32;
        let (x, y) = origin
            .map(|(x, y)| ((x / step) as i32, (y / step) as i32))
            .unwrap_or_else(|| {
                (
                    (c.w.div_ceil(step) as i32 - w).div_euclid(2),
                    (c.h.div_ceil(step) as i32 - h).div_euclid(2),
                )
            });
        let size = vec2((w * step as i32) as f32, (h * step as i32) as f32);
        Self {
            image,
            selection: None,
            area: Bounds { x, y, w, h },
            center: size * 0.5,
            u: vec2(size.x, 0.),
            v: vec2(0., size.y),
        }
    }
    fn changed(&self, op: Op) -> Self {
        let mut next = self.clone();
        match op {
            Op::Place(b) => next.area = b,
            Op::Flip(true) => next.u = -self.u,
            Op::Flip(false) => next.v = -self.v,
            Op::Rotate(angle) => {
                let (sin, cos) = (angle as f32).to_radians().sin_cos();
                let a = self.area;
                let (w, h) = (a.w as f32, a.h as f32);
                let nw = (w * cos.abs() + h * sin.abs()).round().max(1.);
                let nh = (w * sin.abs() + h * cos.abs()).round().max(1.);
                next.area = Bounds {
                    x: a.x + (a.w - nw as i32) / 2,
                    y: a.y + (a.h - nh as i32) / 2,
                    w: nw as i32,
                    h: nh as i32,
                };
                next.u = (self.u * (cos / w) - self.v * (sin / h)) * nw;
                next.v = (self.u * (sin / w) + self.v * (cos / h)) * nh;
            }
        }
        next
    }
    pub(in crate::editor) fn draw(&self, stack: &mut Stack, c: Cell, step: u32) -> Mask {
        let a = self.area;
        let s = step as i32;
        let mut mask = Mask::new();
        let dst = std::sync::Arc::make_mut(&mut stack.layers[stack.active].bytes);
        let (ux, vy) = (self.u.normalized(), self.v.normalized());
        // Nearest-neighbor sampling in logical cells keeps a 2x2 tip intact.
        for y in (a.y * s).max(0)..((a.y + a.h) * s).min(c.h as i32) {
            let row =
                self.center + self.v * ((y / s - a.y) as f32 + 0.5) / a.h as f32 - self.v * 0.5;
            for x in (a.x * s).max(0)..((a.x + a.w) * s).min(c.w as i32) {
                let center = row + self.u * (((x / s - a.x) as f32 + 0.5) / a.w as f32 - 0.5);
                if center.x < 0. || center.y < 0. {
                    continue;
                }
                let mut sub =
                    vec2((x % s) as f32 + 0.5, (y % s) as f32 + 0.5) - Vec2::splat(s as f32 * 0.5);
                sub = ux * sub.x + vy * sub.y;
                let offset = (sub + Vec2::splat(s as f32 * 0.5))
                    .clamp(Vec2::ZERO, Vec2::splat((s - 1) as f32 + 0.99));
                let sx = center.x as u32 / step * step + offset.x as u32;
                let sy = center.y as u32 / step * step + offset.y as u32;
                let Some(px) = self.image.get_pixel_checked(sx, sy) else {
                    continue;
                };
                if let Some(selected) = &self.selection {
                    if !selected.contains(&((sx / step) as i32, (sy / step) as i32)) {
                        continue;
                    }
                } else if px[3] == 0 {
                    continue;
                }
                let i = (((c.y + y as u32) * stack.w + c.x + x as u32) * 4) as usize;
                dst[i..i + 4].copy_from_slice(&px.0);
                mask.insert((x / s, y / s));
            }
        }
        mask
    }
}

impl Editor {
    fn transformed(&self, c: Cell, op: Op) -> Option<(Stack, Mask)> {
        if !self.editable() || (self.tools.mask.is_empty() && self.tools.paste.is_none()) {
            return None;
        }
        if let (Some(paste), Some(base)) = (&self.tools.paste, &self.tools.under) {
            let mut result = base.clone();
            let next = paste.changed(op);
            let a = next.area;
            let (w, h) = self.dims(c);
            if a.x >= w || a.y >= h || a.x + a.w <= 0 || a.y + a.h <= 0 {
                return None;
            }
            let mask = next.draw(&mut result, c, self.step);
            return Some((result, mask));
        }
        let a = bounds(&self.tools.mask);
        let (width, height) = self.dims(c);
        let angle = match op {
            Op::Rotate(d) => d,
            _ => 0,
        };
        let (sin, cos) = (angle as f64).to_radians().sin_cos();
        let dst = match op {
            Op::Place(b) => b,
            Op::Flip(_) => a,
            Op::Rotate(_) => {
                let w = (a.w as f64 * cos.abs() + a.h as f64 * sin.abs())
                    .round()
                    .max(1.) as i32;
                let h = (a.h as f64 * cos.abs() + a.w as f64 * sin.abs())
                    .round()
                    .max(1.) as i32;
                Bounds {
                    x: (a.x + (a.w - w) / 2).clamp(0, (width - w).max(0)),
                    y: (a.y + (a.h - h) / 2).clamp(0, (height - h).max(0)),
                    w,
                    h,
                }
            }
        };
        let mut result = self.tools.under.as_ref().unwrap_or(&self.stack).clone();
        let source = &self.stack.layers[self.stack.active].bytes;
        let target = std::sync::Arc::make_mut(&mut result.layers[self.stack.active].bytes);
        let mut mask = Mask::new();
        let s = self.step as i32;
        let index =
            |x: i32, y: i32| (((c.y + y as u32) * self.stack.w + c.x + x as u32) * 4) as usize;
        if self.tools.under.is_none() {
            for &(u, v) in self.tools.mask.iter() {
                for y in v * s..((v + 1) * s).min(c.h as i32) {
                    for x in u * s..((u + 1) * s).min(c.w as i32) {
                        let i = index(x, y);
                        target[i..i + 4].fill(0);
                    }
                }
            }
        }
        // A move can take the top or left of the selection outside the frame.
        for v in (-dst.y).max(0)..dst.h.min(height - dst.y) {
            for u in (-dst.x).max(0)..dst.w.min(width - dst.x) {
                let (sx, sy) = match op {
                    Op::Place(_) => (
                        (2 * u + 1) * a.w / (2 * dst.w),
                        (2 * v + 1) * a.h / (2 * dst.h),
                    ),
                    Op::Flip(true) => (a.w - 1 - u, v),
                    Op::Flip(false) => (u, a.h - 1 - v),
                    Op::Rotate(_) => {
                        let dx = u as f64 + 0.5 - dst.w as f64 / 2.;
                        let dy = v as f64 + 0.5 - dst.h as f64 / 2.;
                        (
                            (dx * cos + dy * sin + a.w as f64 / 2.).floor() as i32,
                            (-dx * sin + dy * cos + a.h as f64 / 2.).floor() as i32,
                        )
                    }
                };
                let (x, y) = (a.x + sx, a.y + sy);
                if !self.tools.mask.contains(&(x, y)) {
                    continue;
                }
                let (tx, ty) = (dst.x + u, dst.y + v);
                mask.insert((tx, ty));
                for j in 0..s {
                    for i in 0..s {
                        let (ix, iy) = match op {
                            Op::Flip(true) => (s - 1 - i, j),
                            Op::Flip(false) => (i, s - 1 - j),
                            Op::Rotate(d) => match d.rem_euclid(360) {
                                90 => (j, s - 1 - i),
                                180 => (s - 1 - i, s - 1 - j),
                                270 => (s - 1 - j, i),
                                _ => (i, j),
                            },
                            _ => (i, j),
                        };
                        let (px, py) = (tx * s + i, ty * s + j);
                        if px >= c.w as i32 || py >= c.h as i32 {
                            continue;
                        }
                        let to = index(px, py);
                        let from = index(
                            (x * s + ix).min(c.w as i32 - 1),
                            (y * s + iy).min(c.h as i32 - 1),
                        );
                        target[to..to + 4].copy_from_slice(&source[from..from + 4]);
                    }
                }
            }
        }
        if mask.is_empty() {
            None
        } else {
            Some((result, mask))
        }
    }
    pub(in crate::editor) fn transform_command(&mut self, cmd: EditCommand) {
        use EditCommand::*;
        let op = match cmd {
            FlipH => Op::Flip(true),
            FlipV => Op::Flip(false),
            Clockwise => Op::Rotate(90),
            Counterclockwise => Op::Rotate(-90),
            HalfTurn => Op::Rotate(180),
            _ => return,
        };
        self.apply_transform(op);
    }
    pub(super) fn nudge_selection(&mut self, (dx, dy): Pt) {
        let mut area = self
            .tools
            .paste
            .as_ref()
            .map_or_else(|| bounds(&self.tools.mask), |p| p.area);
        area.x += dx;
        area.y += dy;
        let c = self.cell(self.frame);
        let (w, h) = self.dims(c);
        if area.x > w || area.y > h || area.x + area.w < 0 || area.y + area.h < 0 {
            return;
        }
        // Keep the uncut source when the selection crosses the frame boundary.
        // Both the visible part and its background can then be restored on return.
        if self.tools.paste.is_some()
            || area.x < 0
            || area.y < 0
            || area.x + area.w > w
            || area.y + area.h > h
        {
            let mut paste = if let Some(paste) = &self.tools.paste {
                paste.clone()
            } else {
                let (image, origin) = self.selection_image(false);
                let mut floating = Floating::new(image.into(), c, self.step, Some(origin));
                let a = floating.area;
                floating.selection = Some(
                    self.tools
                        .mask
                        .iter()
                        .map(|&(x, y)| (x - a.x, y - a.y))
                        .collect::<Mask>()
                        .into(),
                );
                floating
            };
            paste.area = area;
            let base = self.tools.under.clone().unwrap_or_else(|| {
                let mut base = self.stack.clone();
                for &(x, y) in self.tools.mask.iter() {
                    base.paint_cell(
                        c,
                        x as u32 * self.step,
                        y as u32 * self.step,
                        self.step,
                        [0; 4],
                        false,
                    );
                }
                base
            });
            let mut result = base.clone();
            let mask = paste.draw(&mut result, c, self.step);
            self.record(self.stack.clone());
            self.stack = result;
            self.refresh();
            self.tools.under = Some(base);
            self.tools.paste = Some(paste);
            self.tools.mask = mask.into();
            self.tools.grid = self.step;
            self.tools.active = self.stack.active;
            return;
        }
        let tool = self.tool;
        self.apply_transform(Op::Place(area));
        self.tool = tool;
    }

    fn apply_transform(&mut self, op: Op) {
        let c = self.cell(self.frame);
        // A whole-frame flip is one edit, including its implicit selection.
        let whole = self.tools.mask.is_empty() && self.tools.paste.is_none();
        if whole {
            self.tools.mask = self.full_mask().into();
        }
        let source = self.tools.mask.clone();
        let result = self.transformed(c, op);
        if whole {
            self.tools.mask = Default::default();
        }
        if let Some((result, mask)) = result {
            let paste = self.tools.paste.as_ref().map(|paste| paste.changed(op));
            let changed = result != self.stack;
            if changed || mask != *self.tools.mask || paste.is_some() {
                self.record(self.stack.clone());
            }
            if changed {
                if self.tools.under.is_none() {
                    let mut under = self.stack.clone();
                    for &(x, y) in source.iter() {
                        under.paint_cell(
                            c,
                            x as u32 * self.step,
                            y as u32 * self.step,
                            self.step,
                            [0; 4],
                            false,
                        );
                    }
                    self.tools.under = Some(under);
                }
                self.stack = result;
                let under = self.tools.under.take();
                self.refresh();
                self.tools.under = under;
            }
            self.tools.paste = paste;
            self.tools.mask = mask.into();
            self.tools.grid = self.step;
            self.tools.active = self.stack.active;
            self.tool = 7;
        }
        self.texture
            .set(library::image_data(&self.flat), TextureOptions::NEAREST);
    }
    pub(in crate::editor) fn transform_bar(
        &mut self,
        ui: &mut Ui,
        keys: &Settings,
        key_width: f32,
    ) {
        use EditCommand::*;
        let id = ui.make_persistent_id("rotation-angle");
        let [ccw, cw, h, v, angle] = pixel::icon_strip(
            ui,
            [
                (
                    "ui/rotate_left",
                    keys.hint(Counterclockwise.index()),
                    key_width,
                    false,
                ),
                (
                    "ui/rotate_right",
                    keys.hint(Clockwise.index()),
                    key_width,
                    false,
                ),
                ("ui/flip_h", keys.hint(FlipH.index()), key_width, false),
                ("ui/flip_v", keys.hint(FlipV.index()), key_width, false),
                (
                    "ui/rotate_angle",
                    tr("Girar por ángulo · Arrastra fuera de una esquina").into(),
                    key_width,
                    ui.memory(|m| m.is_popup_open(id)),
                ),
            ],
        );
        for (hit, cmd) in [
            (ccw, Counterclockwise),
            (cw, Clockwise),
            (h, FlipH),
            (v, FlipV),
        ] {
            if hit.clicked() {
                self.transform_command(cmd);
            }
        }
        if angle.clicked() {
            ui.memory_mut(|m| m.toggle_popup(id));
        }
        egui::popup::popup_below_widget(
            ui,
            id,
            &angle,
            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        DragValue::new(&mut self.tools.angle)
                            .range(-360..=360)
                            .suffix("°"),
                    );
                    if ui.button(tr("Girar")).clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                        self.apply_transform(Op::Rotate(self.tools.angle));
                        ui.memory_mut(|m| m.close_popup());
                    }
                });
            },
        );
    }

    pub(in crate::editor) fn handles(
        &mut self,
        ctx: &Context,
        p: &Painter,
        rect: Rect,
        response: &Response,
    ) -> bool {
        let drag = self.tools.transform_drag;
        if (self.tools.mask.is_empty() && self.tools.paste.is_none())
            || !self.editable()
            || !self.tools.path.is_empty()
            || self.last.is_some()
            || (drag.is_none()
                && self.selecting()
                && ctx.input(|i| i.modifiers.shift || i.pointer.secondary_down()))
        {
            return false;
        }
        let c = self.cell(self.frame);
        let pitch = self.zoom * self.step as f32;
        let a = self
            .tools
            .paste
            .as_ref()
            .map_or_else(|| bounds(&self.tools.mask), |p| p.area);
        let screen_rect = |b: Bounds| {
            let full = Rect::from_min_size(
                rect.min + vec2(b.x as f32, b.y as f32) * pitch,
                vec2(b.w as f32, b.h as f32) * pitch,
            );
            if self.tools.paste.is_some() {
                full.intersect(p.clip_rect().shrink(8.))
            } else {
                full.intersect(rect)
            }
        };
        let pointer = ctx.pointer_interact_pos();
        if let Some(drag) = drag {
            if let Some(pos) = pointer {
                let op = match drag {
                    Drag::Move { start } => {
                        icons::icon_cursor(ctx, pos, "tools/move");
                        let delta = (pos - start) / pitch;
                        Op::Place(Bounds {
                            x: a.x + delta.x.round() as i32,
                            y: a.y + delta.y.round() as i32,
                            ..a
                        })
                    }
                    Drag::Scale { axis, start } => {
                        icons::resize_cursor(ctx, pos, axis);
                        let delta = (pos - start) / pitch;
                        let (dx, dy) = (delta.x.round() as i32, delta.y.round() as i32);
                        let (w, h) = self.dims(c);
                        let mut b = a;
                        let (dx, dy) = if self.tools.paste.is_some() {
                            let shown = screen_rect(a).size() / pitch;
                            (
                                (delta.x * a.w as f32 / shown.x.max(1.)).round() as i32,
                                (delta.y * a.h as f32 / shown.y.max(1.)).round() as i32,
                            )
                        } else {
                            (dx, dy)
                        };
                        if axis.0 < 0 {
                            b.x = (a.x + dx).clamp(a.x.min(0), a.x + a.w - 1);
                            b.w = a.x + a.w - b.x;
                        } else if axis.0 > 0 {
                            b.w = (a.w + dx).clamp(1, (w - a.x).max(a.w));
                        }
                        if axis.1 < 0 {
                            b.y = (a.y + dy).clamp(a.y.min(0), a.y + a.h - 1);
                            b.h = a.y + a.h - b.y;
                        } else if axis.1 > 0 {
                            b.h = (a.h + dy).clamp(1, (h - a.y).max(a.h));
                        }
                        // A clipped opposite corner cannot serve as a fixed anchor.
                        // Shrink about the canvas center until both edges fit.
                        if self.tools.paste.is_some() {
                            if axis.0 != 0 && a.w > w {
                                b.x = (w - b.w).div_euclid(2);
                            }
                            if axis.1 != 0 && a.h > h {
                                b.y = (h - b.h).div_euclid(2);
                            }
                        }
                        Op::Place(b)
                    }
                    Drag::Rotate { center, start } => {
                        let angle =
                            rotation_angle(start, pos - center, ctx.input(|i| i.modifiers.shift));
                        icons::icon_cursor(ctx, pos, "ui/rotate_right");
                        let label = format!("{angle}°");
                        let at = pos + vec2(18., 16.);
                        let text = p.layout_no_wrap(
                            label,
                            FontId::proportional(pixel::TYPE),
                            Color32::WHITE,
                        );
                        p.rect_filled(
                            Rect::from_min_size(at, text.size()).expand(4.),
                            0.,
                            Color32::BLACK,
                        );
                        p.galley(at, text, Color32::WHITE);
                        Op::Rotate(angle)
                    }
                };
                if self.tools.pending != Some(op) {
                    self.tools.pending = Some(op);
                    // Always resample the committed selection, never the previous preview.
                    if let Some((s, mask)) = self.transformed(c, op) {
                        self.texture
                            .set(library::image_data(&s.composite()), TextureOptions::NEAREST);
                        self.tools.preview = mask;
                    } else {
                        self.tools.preview.clear();
                        self.texture
                            .set(library::image_data(&self.flat), TextureOptions::NEAREST);
                    }
                }
            }
            let cancel = ctx.input(|i| i.key_pressed(Key::Escape) || !i.focused);
            if cancel || !ctx.input(|i| i.pointer.primary_down()) {
                self.tools.cancel_drag = cancel && ctx.input(|i| i.pointer.primary_down());
                if let Some(op) = self.tools.pending.take() {
                    if !cancel && op != Op::Place(a) && op != Op::Rotate(0) {
                        let tool = self.tool;
                        self.apply_transform(op);
                        if matches!(tool, 4..=6) || matches!(drag, Drag::Move { .. }) {
                            self.tool = tool;
                        }
                    }
                }
                self.tools.transform_drag = None;
                self.tools.preview.clear();
                self.texture
                    .set(library::image_data(&self.flat), TextureOptions::NEAREST);
                ctx.request_repaint();
                return true;
            }
        }
        let b = match self.tools.pending {
            Some(Op::Place(b)) if !self.tools.preview.is_empty() => b,
            Some(Op::Rotate(_)) if !self.tools.preview.is_empty() => bounds(&self.tools.preview),
            _ => a,
        };
        // Leave enough space to drag a very small selection by its center.
        let actual = screen_rect(b);
        let box_rect = Rect::from_center_size(actual.center(), actual.size().max(Vec2::splat(28.)));
        let handles = [
            box_rect.left_top(),
            box_rect.right_top(),
            box_rect.left_bottom(),
            box_rect.right_bottom(),
            box_rect.left_center(),
            box_rect.right_center(),
            box_rect.center_top(),
            box_rect.center_bottom(),
        ];
        self.tools.grips = Some(handles);
        if drag.is_some() {
            return true;
        }
        let Some(pos) = pointer.filter(|_| response.hovered()) else {
            return false;
        };
        let next = if let Some(axis) = resize_hit(&handles, pos) {
            icons::resize_cursor(ctx, pos, axis);
            Drag::Scale { axis, start: pos }
        } else if actual.expand(2. * pixel::UNIT).contains(pos)
            && ((self.tools.paste.is_some() && self.tool == 7)
                || on_perimeter(self.tools.perimeter(), rect, pitch, pos))
        {
            icons::icon_cursor(ctx, pos, "tools/move");
            Drag::Move { start: pos }
        } else if !box_rect.contains(pos) && box_rect.expand(17.).contains(pos) {
            icons::icon_cursor(ctx, pos, "ui/rotate_right");
            let center = box_rect.center();
            Drag::Rotate {
                center,
                start: pos - center,
            }
        } else {
            return false;
        };
        if ctx.input(|i| i.pointer.primary_pressed()) {
            self.tools.transform_drag = Some(next);
        }
        true
    }
}

#[test]
fn outside_drag_rotates_once_and_escape_cancels() {
    let ctx = Context::default();
    let root = std::env::temp_dir().join(format!("ts-rotate-{}", std::process::id()));
    let lib = Library::new(
        root.join("pack"),
        root.join("src"),
        root.join("data"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
    e.tool = 4;
    e.step = 2;
    e.zoom = 5.;
    e.tools.grid = 2;
    let c = e.cell(0);
    for (x, y) in [(6, 6), (6, 7), (6, 8), (7, 8)] {
        e.stack
            .paint_cell(c, x * 2, y * 2, 2, [20, 30, 40, 255], false);
        std::sync::Arc::make_mut(&mut e.tools.mask).insert((x as i32, y as i32));
    }
    e.refresh();
    let original = e.stack.clone();
    let mask = e.tools.mask.clone();
    let expected = e.transformed(c, Op::Rotate(90)).unwrap();
    let frame = |e: &mut Editor, events| {
        let _ = ctx.run(
            RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(500., 500.))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    let (area, response) =
                        ui.allocate_exact_size(vec2(450., 450.), Sense::click_and_drag());
                    e.handles(
                        ctx,
                        ui.painter(),
                        Rect::from_min_size(pos2(50., 50.), Vec2::splat(320.)),
                        &response,
                    );
                    e.overlay(ui.painter(), area);
                });
            },
        );
    };
    let start = pos2(142., 125.);
    let end = pos2(120., 147.);
    let press = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(&mut e, vec![]);
    frame(&mut e, vec![Event::PointerMoved(start)]);
    frame(&mut e, vec![press(start, true)]);
    assert!(matches!(e.tools.transform_drag, Some(Drag::Rotate { .. })));
    frame(&mut e, vec![Event::PointerMoved(pos2(144., 136.))]);
    frame(&mut e, vec![Event::PointerMoved(end)]);
    assert!(e.tools.pending == Some(Op::Rotate(90)));
    assert_eq!(e.tools.preview, expected.1);
    assert!(e.stack == original && e.undo.is_empty());
    frame(&mut e, vec![press(end, false)]);
    assert_eq!(e.undo.len(), 1);
    assert!(e.stack == expected.0);
    e.history(false);
    assert!(e.stack == original && e.tools.mask == mask);
    frame(&mut e, vec![Event::PointerMoved(start), press(start, true)]);
    frame(&mut e, vec![Event::PointerMoved(end)]);
    frame(
        &mut e,
        vec![Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert!(e.tools.transform_drag.is_none() && e.tools.pending.is_none());
    assert!(e.stack == original && e.tools.mask == mask);
    assert_eq!(
        rotation_angle(vec2(1., 0.), Vec2::angled(29_f32.to_radians()), true),
        30
    );
}

#[test]
fn oversized_paste_resizes_from_original_until_deselected() -> Result<()> {
    let ctx = Context::default();
    let tmp = tempfile::tempdir()?;
    let dir = tmp.path();
    let lib = Library::new(
        dir.join("pack"),
        dir.join("src"),
        dir.join("data"),
        ctx.clone(),
    );
    let mut src = Editor::open(&lib, ICON.into(), &ctx)?;
    src.key = "source.xnb".into();
    src.step = 2;
    src.stack = Stack::new(RgbaImage::from_fn(16, 8, |x, _| {
        image::Rgba([1 + (x / 2) as u8, 0, 0, 255])
    }));
    src.layout = (16, 8, 1);
    src.refresh();
    src.copy_cells()?;
    let mut dst = Editor::open(&lib, ICON.into(), &ctx)?;
    dst.key = "destination.xnb".into();
    dst.step = 2;
    dst.stack = Stack::new(RgbaImage::new(8, 8));
    dst.layout = (8, 8, 1);
    dst.refresh();
    dst.paste_cells()?;
    assert_eq!(dst.flat[(0, 0)][0], 3);
    assert_eq!(dst.flat[(7, 0)][0], 6);
    dst.apply_transform(Op::Place(Bounds {
        x: 0,
        y: 0,
        w: 4,
        h: 4,
    }));
    assert_eq!(dst.flat[(7, 0)][0], 8);
    assert_eq!(dst.flat[(6, 0)], dst.flat[(7, 0)]);
    dst.apply_transform(Op::Place(Bounds {
        x: 0,
        y: 0,
        w: 8,
        h: 4,
    }));
    assert_eq!(dst.flat[(0, 0)][0], 1);
    dst.clear_selection();
    assert!(dst.tools.paste.is_none());
    dst.history(false);
    dst.apply_transform(Op::Place(Bounds {
        x: -4,
        y: 0,
        w: 8,
        h: 4,
    }));
    assert_eq!(dst.flat[(7, 0)][0], 8);
    Ok(())
}

#[test]
fn grid_transforms() {
    let ctx = Context::default();
    let dir = std::env::temp_dir().join(format!("ts-transform-{}", std::process::id()));
    let lib = Library::new(
        dir.join("pack"),
        dir.join("source"),
        dir.join("data"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
    e.stack = Stack::new(RgbaImage::new(16, 32));
    e.key = "test.xnb".into();
    e.layout = (16, 16, 2);
    e.frame = 1;
    let c = e.cell(1);
    for (x, y, k) in [(2, 2, 1), (3, 2, 2), (4, 2, 3), (2, 3, 4)] {
        e.stack
            .paint_cell(c, x * 2, y * 2, 2, [k, 0, 0, 255], false);
        std::sync::Arc::make_mut(&mut e.tools.mask).insert((x as i32, y as i32));
    }
    e.refresh();
    let before = e.flat.clone();
    e.apply_transform(Op::Flip(true));
    assert_eq!(e.flat[(8, 20)][0], 1);
    assert_eq!(e.flat[(8, 22)][0], 4);
    e.apply_transform(Op::Flip(true));
    assert_eq!(e.flat, before);
    e.apply_transform(Op::Flip(false));
    assert_eq!(e.flat[(4, 20)][0], 4);
    e.apply_transform(Op::Flip(false));
    assert_eq!(e.flat, before);
    e.apply_transform(Op::Rotate(90));
    assert_eq!(bounds(&e.tools.mask).w, 2);
    e.apply_transform(Op::Rotate(-90));
    assert_eq!(e.flat, before);
    e.apply_transform(Op::Place(Bounds {
        x: 1,
        y: 1,
        w: 6,
        h: 4,
    }));
    assert_eq!(e.tools.mask.len(), 16);
    for (x, y, p) in e.flat.enumerate_pixels() {
        assert_eq!(*p, e.flat[(x / 2 * 2, y / 2 * 2)]);
        if y < 16 {
            assert_eq!(p[3], 0);
        }
    }
    e.history(false);
    assert_eq!(e.flat, before);
}

#[test]
fn selection_tools_resize_at_grips_and_move_along_the_outline() {
    let ctx = Context::default();
    let root = std::env::temp_dir().join("ts-transform-edges");
    let lib = Library::new(
        root.join("pack"),
        root.join("src"),
        root.join("data"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
    e.step = 2;
    e.zoom = 5.;
    e.tools.grid = 2;
    e.tools.mode = SelectionMode::Add;
    let selection: Mask = (6..12).flat_map(|x| (6..12).map(move |y| (x, y))).collect();
    let frame = |e: &mut Editor, events: Vec<Event>| {
        ctx.run(
            RawInput {
                focused: !events.contains(&Event::WindowFocused(false)),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    let (area, res) =
                        ui.allocate_exact_size(Vec2::splat(500.), Sense::click_and_drag());
                    e.handles(
                        ctx,
                        ui.painter(),
                        Rect::from_min_size(pos2(50., 50.), Vec2::splat(320.)),
                        &res,
                    );
                    e.overlay(ui.painter(), area);
                });
            },
        )
    };
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    for tool in 4..=7 {
        for axis in AXES {
            e.tool = tool;
            e.set_selection(selection.clone());
            let dir = vec2(axis.0 as f32, axis.1 as f32);
            let start = pos2(140., 140.) + dir * 30.;
            let end = start + dir * 18.;
            frame(&mut e, vec![Event::PointerMoved(start)]);
            let out = frame(&mut e, vec![button(start, true)]);
            assert_eq!(out.platform_output.cursor_icon, CursorIcon::None);
            assert!(matches!(e.tools.transform_drag,Some(Drag::Scale{axis:a,..}) if a==axis));
            frame(&mut e, vec![Event::PointerMoved(end)]);
            frame(&mut e, vec![button(end, false)]);
            let result = bounds(&e.tools.mask);
            assert_eq!(result.w, 6 + axis.0.abs() * 2);
            assert_eq!(result.h, 6 + axis.1.abs() * 2);
            assert_eq!(result.x, 6 + axis.0.min(0) * 2);
            assert_eq!(result.y, 6 + axis.1.min(0) * 2);
            assert_eq!(e.tool, tool);
            e.history(false);
            assert_eq!(*e.tools.mask, selection);
        }
        // The grip-free part of the same edge translates, without scaling.
        let mut mask = selection.clone();
        mask.retain(|&(x, y)| x < 9 || y < 9);
        e.set_selection(mask.clone());
        let c = e.cell(0);
        let ink = [12, 34, 56, 255];
        e.stack.paint_cell(c, 12, 12, 2, ink, false);
        e.refresh();
        let original = e.stack.clone();
        let depth = e.undo.len();
        // Also test the inner corner of a nonrectangular mask.
        let start = if tool == 5 {
            pos2(140., 155.)
        } else {
            pos2(125., 110.)
        };
        let end = start + vec2(19., -12.);
        frame(&mut e, vec![Event::PointerMoved(start)]);
        frame(&mut e, vec![button(start, true)]);
        assert!(matches!(e.tools.transform_drag, Some(Drag::Move { .. })));
        frame(&mut e, vec![Event::PointerMoved(end)]);
        let moved: Mask = mask.iter().map(|&(x, y)| (x + 2, y - 1)).collect();
        assert_eq!(e.tools.preview, moved);
        assert!(e.stack == original);
        frame(&mut e, vec![button(end, false)]);
        assert_eq!(e.tool, tool);
        assert_eq!(e.undo.len(), depth + 1);
        assert_eq!(*e.tools.mask, moved);
        for y in 10..12 {
            for x in 16..18 {
                assert_eq!(e.flat[(x, y)].0, ink);
            }
        }
        assert_eq!(e.flat[(12, 12)].0, [0; 4]);
        e.history(false);
        assert!(e.stack == original);
        assert_eq!(*e.tools.mask, mask);
        e.run_command(EditCommand::RedoAlternate).unwrap();
        assert_eq!(*e.tools.mask, moved);
        e.history(false);
        frame(
            &mut e,
            vec![Event::PointerMoved(start), button(start, true)],
        );
        frame(&mut e, vec![Event::PointerMoved(start - vec2(70., 70.))]);
        assert!(!e.tools.preview.is_empty());
        assert!(e.tools.preview.iter().all(|&(x, y)| x >= 0 && y >= 0));
        frame(&mut e, vec![Event::WindowFocused(false)]);
        assert!(e.tools.transform_drag.is_none() && e.tools.pending.is_none());
        assert_eq!(e.undo.len(), depth);
        assert!(e.stack == original && *e.tools.mask == mask);
        frame(
            &mut e,
            vec![Event::WindowFocused(true), button(start, false)],
        );
    }
}
