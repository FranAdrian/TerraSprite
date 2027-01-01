#[path = "region_preview.rs"]
mod region_preview;
#[path = "transform.rs"]
pub(super) mod transform;
use super::*;
use crate::model::Cell;
use std::collections::HashSet;
type Pt = (i32, i32);
pub(super) type Mask = HashSet<Pt>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct ColorMatch {
    pub(super) contiguous: bool,
    pub(super) tolerance: u8,
}

impl Default for ColorMatch {
    fn default() -> Self {
        Self {
            contiguous: true,
            tolerance: 0,
        }
    }
}

impl ColorMatch {
    // Read from a fixed snapshot. Tolerance is relative to the seed, never
    // to the last neighbor (which would flood across gradual gradients).
    fn visit(
        self,
        source: &Stack,
        c: Cell,
        step: u32,
        seed: Pt,
        selection: Option<&Mask>,
        mut visit: impl FnMut(Pt),
    ) {
        let (w, h) = (c.w.div_ceil(step) as i32, c.h.div_ceil(step) as i32);
        let inside = |(x, y): Pt| x >= 0 && y >= 0 && x < w && y < h;
        if !inside(seed) || selection.is_some_and(|mask| !mask.contains(&seed)) {
            return;
        }
        let data = &source.layers[source.active].bytes;
        let sample = |(x, y): Pt| {
            let i = ((c.y + y as u32 * step) * source.w + c.x + x as u32 * step) as usize * 4;
            &data[i..i + 4]
        };
        let target = sample(seed);
        let matches = |p| {
            selection.is_none_or(|mask| mask.contains(&p))
                && sample(p)
                    .iter()
                    .zip(target)
                    .all(|(&a, &b)| a.abs_diff(b) <= self.tolerance)
        };
        if !self.contiguous {
            for y in 0..h {
                for x in 0..w {
                    if matches((x, y)) {
                        visit((x, y));
                    }
                }
            }
            return;
        }
        let index = |(x, y): Pt| y as usize * w as usize + x as usize;
        let mut seen = vec![false; w as usize * h as usize];
        seen[index(seed)] = true;
        let mut pending = vec![seed];
        while let Some((x, y)) = pending.pop() {
            visit((x, y));
            for p in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if inside(p) && !seen[index(p)] {
                    seen[index(p)] = true;
                    if matches(p) {
                        pending.push(p);
                    }
                }
            }
        }
    }
}

fn snap_line((x, y): Pt, (u, v): Pt, (w, h): Pt) -> Pt {
    let (dx, dy) = (u - x, v - y);
    let (a, b) = (dx.abs(), dy.abs());
    // Boundaries halfway between the axes and the diagonals (tan 22.5°).
    let slope = std::f64::consts::SQRT_2 - 1.;
    if b as f64 <= a as f64 * slope {
        return (u, y);
    }
    if a as f64 <= b as f64 * slope {
        return (x, v);
    }
    // Project to the nearest diagonal and clip both coordinates together.
    let room_x = if dx > 0 { w - 1 - x } else { x };
    let room_y = if dy > 0 { h - 1 - y } else { y };
    let d = ((a + b + 1) / 2).min(room_x).min(room_y);
    (x + dx.signum() * d, y + dy.signum() * d)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectionMode {
    #[default]
    Replace,
    Add,
    Subtract,
    Intersect,
}
impl SelectionMode {
    pub const ALL: [Self; 4] = [Self::Replace, Self::Add, Self::Subtract, Self::Intersect];

    pub fn icon(self) -> &'static str {
        match self {
            Self::Replace => "ui/selection_replace",
            Self::Add => "ui/selection_add",
            Self::Subtract => "ui/selection_subtract",
            Self::Intersect => "ui/selection_intersect",
        }
    }

    fn combine(self, original: &Mask, next: &mut Mask) {
        match self {
            Self::Replace => {}
            Self::Add => next.extend(original.iter().copied()),
            Self::Subtract => *next = original.difference(next).copied().collect(),
            Self::Intersect => next.retain(|point| original.contains(point)),
        }
    }
}

#[derive(Default)]
pub(super) struct Tools {
    hover: Option<region_preview::Hover>,
    pub(super) layer_start: Option<Pos2>,
    pub(super) sampling: bool,
    layer_delta: Pt,
    pub(super) transform_drag: Option<transform::Drag>,
    pub(super) cancel_drag: bool,
    grips: Option<[Pos2; 8]>,
    pending: Option<transform::Op>,
    angle: i32,
    preview_mode: Option<SelectionMode>,
    pub(super) mode: SelectionMode,
    pub(super) mask: std::sync::Arc<Mask>,
    pub(super) path: Vec<Pt>,
    preview: Mask,
    outline: (std::sync::Weak<Mask>, Vec<Edge>),
    pub(super) under: Option<Stack>,
    pub(super) paste: Option<transform::Floating>,
    moved: Option<Stack>,
    origin: Option<Stack>,
    pub(super) grid: u32,
    pub(super) active: usize,
}
pub(super) fn line_points((x, y): Pt, (u, v): Pt) -> impl Iterator<Item = Pt> {
    let n = (x - u).abs().max((y - v).abs()).max(1);
    (0..=n).map(move |i| {
        (
            (x * (n - i) + u * i + n / 2) / n,
            (y * (n - i) + v * i + n / 2) / n,
        )
    })
}
fn line(a: Pt, b: Pt, out: &mut Mask) {
    out.extend(line_points(a, b));
}
fn geometry(tool: usize, path: &[Pt]) -> Mask {
    let mut out = Mask::new();
    let a = path[0];
    let b = *path.last().unwrap();
    let (l, r, t, d) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
    match tool {
        4 => {
            for y in t..=d {
                for x in l..=r {
                    out.insert((x, y));
                }
            }
        }
        5 => {
            for (&p, &q) in path.iter().zip(path.iter().cycle().skip(1)) {
                line(p, q, &mut out);
            }
            let top = path.iter().map(|p| p.1).min().unwrap();
            let bottom = path.iter().map(|p| p.1).max().unwrap();
            for y in top..bottom {
                let mut xs = vec![];
                for (&(x1, y1), &(x2, y2)) in path.iter().zip(path.iter().cycle().skip(1)) {
                    if (y1 > y) != (y2 > y) {
                        xs.push(x1 as f64 + (y - y1) as f64 * (x2 - x1) as f64 / (y2 - y1) as f64);
                    }
                }
                xs.sort_by(f64::total_cmp);
                for pair in xs.chunks_exact(2) {
                    for x in pair[0].ceil() as i32..=pair[1].floor() as i32 {
                        out.insert((x, y));
                    }
                }
            }
        }
        8 => line(a, b, &mut out),
        9 => {
            for y in [t, d] {
                line((l, y), (r, y), &mut out)
            }
            for x in [l, r] {
                line((x, t), (x, d), &mut out)
            }
        }
        10 => {
            let n = (r - l).max(d - t).max(1) * 8;
            for i in 0..n {
                let angle = std::f64::consts::TAU * i as f64 / n as f64;
                out.insert((
                    (((l + r) as f64 + angle.cos() * (r - l) as f64) / 2.).round() as i32,
                    (((t + d) as f64 + angle.sin() * (d - t) as f64) / 2.).round() as i32,
                ));
            }
        }
        _ => {}
    }
    out
}
impl Tools {
    fn selection_mode(&self, shift: bool, subtract: bool) -> SelectionMode {
        if subtract {
            SelectionMode::Subtract
        } else if shift {
            SelectionMode::Add
        } else {
            self.mode
        }
    }

    pub(super) fn clear(&mut self) {
        self.hover = None;
        self.layer_start = None;
        self.sampling = false;
        self.transform_drag = None;
        self.grips = None;
        self.pending = None;
        self.outline = Default::default();
        self.preview_mode = None;
        self.mask = Default::default();
        self.path.clear();
        self.preview.clear();
        self.under = None;
        self.paste = None;
        self.origin = None;
        self.moved = None;
    }
    pub(super) fn allows(&self, x: u32, y: u32) -> bool {
        (self.mask.is_empty() && self.paste.is_none()) || self.mask.contains(&(x as i32, y as i32))
    }
}
impl Editor {
    pub(super) fn selecting(&self) -> bool {
        matches!(self.tool, 4..=6)
    }

    pub(super) fn selection_buttons(&mut self, ui: &mut Ui, keys: &Settings, key_width: f32) {
        let (shift, right) = ui.input(|i| (i.modifiers.shift, i.pointer.secondary_down()));
        let active = if self.selecting() {
            let subtract = if self.tools.path.is_empty() {
                shift && right
            } else {
                self.secondary_gesture
            };
            self.tools.selection_mode(shift, subtract)
        } else {
            self.tools.mode
        };
        let buttons = SelectionMode::ALL.map(|mode| {
            let cmd = EditCommand::SetSelectionMode(mode);
            let mut hint = keys.hint(cmd.index());
            if mode == SelectionMode::Add {
                hint.push_str(tr(" · Shift + clic izquierdo"));
            } else if mode == SelectionMode::Subtract {
                hint.push_str(tr(" · Shift + clic derecho"));
            }
            (mode.icon(), hint, key_width, mode == active)
        });
        for (mode, hit) in SelectionMode::ALL
            .into_iter()
            .zip(pixel::icon_strip(ui, buttons))
        {
            if hit.clicked() {
                if self.tool == 7 {
                    self.tool = 4;
                }
                self.tools.mode = mode;
            }
        }
    }

    pub(super) fn editable(&self) -> bool {
        self.stack
            .layers
            .get(self.stack.active)
            .is_some_and(|l| !l.locked && l.visible)
            && !self.play
            && !self.compare
    }
    pub(super) fn dims(&self, c: Cell) -> Pt {
        (
            c.w.div_ceil(self.step) as i32,
            c.h.div_ceil(self.step) as i32,
        )
    }
    // The bucket samples each reflected seed. The wand reflects the region
    // found at the original seed before combining it with the selection.
    fn visit_bucket(&self, c: Cell, at: (u32, u32), mut hit: impl FnMut(Pt)) {
        let mask = (!self.tools.mask.is_empty()).then_some(self.tools.mask.as_ref());
        for (x, y) in self.reflections(c, at) {
            self.bucket.visit(
                &self.stack,
                c,
                self.step,
                (x as i32, y as i32),
                mask,
                &mut hit,
            );
        }
    }
    fn visit_wand(&self, c: Cell, seed: Pt, mut hit: impl FnMut(Pt)) {
        self.wand
            .visit(&self.stack, c, self.step, seed, None, |(x, y)| {
                for (u, v) in self.reflections(c, (x as u32, y as u32)) {
                    hit((u as i32, v as i32));
                }
            });
    }
    pub(super) fn fill_at(&mut self, c: Cell, at: (u32, u32), ink: [u8; 4]) {
        if !self.editable() {
            return;
        }
        let mut painted = self.stack.clone();
        let step = self.step;
        self.visit_bucket(c, at, |(x, y)| {
            painted.paint_cell(c, x as u32 * step, y as u32 * step, step, ink, false);
        });
        if painted != self.stack {
            self.record(self.stack.clone());
            self.stack = painted;
            self.refresh();
        }
    }
    pub(super) fn paint_mask(&mut self, c: Cell, mask: &Mask, color: [u8; 4]) {
        if !self.editable() || mask.is_empty() {
            return;
        }
        let before = self.stack.clone();
        for &(x, y) in mask {
            if self.tools.allows(x as u32, y as u32) {
                self.stack.paint_cell(
                    c,
                    x as u32 * self.step,
                    y as u32 * self.step,
                    self.step,
                    color,
                    false,
                );
            }
        }
        self.record(before);
        self.refresh();
    }
    pub(super) fn drag_layer(&mut self, c: Cell, pos: Pos2, down: bool) {
        if !self.editable() {
            return;
        }
        let start = *self.tools.layer_start.get_or_insert_with(|| {
            self.tools.origin = Some(self.stack.clone());
            self.tools.layer_delta = (0, 0);
            pos
        });
        let offset = (pos - start) / (self.zoom * self.step as f32);
        let delta = (offset.x.round() as i32, offset.y.round() as i32);
        if self.tools.layer_delta != delta {
            self.tools.layer_delta = delta;
            self.translate(c, delta);
        }
        if !down {
            self.tools.layer_start = None;
            self.tools.origin = None;
            if let Some(result) = self.tools.moved.take() {
                if result != self.stack {
                    self.record(self.stack.clone());
                    self.stack = result;
                    self.tools.clear();
                    self.refresh();
                }
            }
        }
    }
    pub(super) fn nudge(&mut self, delta: Pt) {
        if !self.tools.mask.is_empty() || self.tools.paste.is_some() {
            self.nudge_selection(delta);
            return;
        }
        let c = self.cell(self.frame);
        self.tools.origin = Some(self.stack.clone());
        self.translate(c, delta);
        let active = self.tool;
        self.tool = 7;
        self.finish_gesture(c);
        self.tool = active;
    }
    fn translate(&mut self, c: Cell, delta: Pt) {
        let whole = self.tools.layer_start.is_some();
        let src = self.tools.origin.as_ref().unwrap();
        let (w, h) = self.dims(c);
        let from = &src.layers[src.active].bytes;
        let mut result = if whole {
            src
        } else {
            self.tools.under.as_ref().unwrap_or(src)
        }
        .clone();
        let dst = std::sync::Arc::make_mut(&mut result.layers[src.active].bytes);
        let stride = self.stack.w;
        let idx = |x: u32, y: u32| (((c.y + y) * stride + c.x + x) * 4) as usize;
        if whole || self.tools.under.is_none() {
            for y in 0..c.h {
                for x in 0..c.w {
                    if whole || self.tools.allows(x / self.step, y / self.step) {
                        let k = idx(x, y);
                        dst[k..k + 4].fill(0);
                    }
                }
            }
        }
        self.tools.preview.clear();
        for y in 0..h {
            for x in 0..w {
                if !whole && !self.tools.allows(x as u32, y as u32) {
                    continue;
                }
                let (u, v) = (x + delta.0, y + delta.1);
                if u < 0 || v < 0 || u >= w || v >= h {
                    continue;
                }
                if !whole && !self.tools.mask.is_empty() {
                    self.tools.preview.insert((u, v));
                }
                for j in 0..self.step {
                    for i in 0..self.step {
                        let (sx, sy, tx, ty) = (
                            x as u32 * self.step + i,
                            y as u32 * self.step + j,
                            u as u32 * self.step + i,
                            v as u32 * self.step + j,
                        );
                        if sx < c.w && tx < c.w && sy < c.h && ty < c.h {
                            let a = idx(sx, sy);
                            let b = idx(tx, ty);
                            dst[b..b + 4].copy_from_slice(&from[a..a + 4]);
                        }
                    }
                }
            }
        }
        self.texture.set(
            library::image_data(&result.composite()),
            TextureOptions::NEAREST,
        );
        self.tools.moved = Some(result);
    }
    pub(super) fn gesture(&mut self, c: Cell, mut p: Pt, shift: bool) {
        if self.tool == 8 && shift {
            if let Some(&start) = self.tools.path.first() {
                p = snap_line(start, p, self.dims(c));
            }
        }
        if (shift || self.constrain_shape) && matches!(self.tool, 9 | 10) {
            if let Some(&(x, y)) = self.tools.path.first() {
                let d = (p.0 - x).abs().min((p.1 - y).abs());
                p = (x + (p.0 - x).signum() * d, y + (p.1 - y).signum() * d);
            }
        }
        if self.tool >= 7 && !self.editable() {
            return;
        }
        // Only Shift + secondary can start a secondary selection. Keep subtracting
        // until the mouse is released, even if Shift is released first.
        let mode = self
            .selecting()
            .then(|| self.tools.selection_mode(shift, self.secondary_gesture));
        let same = self.tools.path.last() == Some(&p);
        if same && mode == self.tools.preview_mode {
            return;
        }
        self.tools.preview_mode = mode;
        if self.tools.path.is_empty() {
            if self.tool == 7 {
                self.tools.origin = Some(self.stack.clone());
            } else if !self.selecting() {
                self.tools.under = None;
            }
        }
        if !same {
            if self.tool != 5 {
                self.tools.path.truncate(1)
            }
            self.tools.path.push(p);
        }
        if self.tool == 7 {
            let a = self.tools.path[0];
            self.translate(c, (p.0 - a.0, p.1 - a.1));
            return;
        }
        let mut mask = if self.tool == 6 {
            let mut mask = Mask::new();
            self.visit_wand(c, p, |point| {
                mask.insert(point);
            });
            mask
        } else {
            geometry(self.tool, &self.tools.path)
        };
        if matches!(self.tool, 9 | 10) && self.filled_shapes[self.tool - 9] {
            // Fill between the actual outline pixels, including narrow ellipses.
            let top = self.tools.path[0].1.min(p.1);
            let height = self.tools.path[0].1.abs_diff(p.1) as usize + 1;
            let mut spans = vec![(i32::MAX, i32::MIN); height];
            for &(x, y) in &mask {
                let (left, right) = &mut spans[(y - top) as usize];
                *left = (*left).min(x);
                *right = (*right).max(x);
            }
            for (row, (left, right)) in spans.into_iter().enumerate() {
                mask.extend((left..=right).map(|x| (x, top + row as i32)));
            }
        }
        // Reflect the new footprint before combining it with the old selection.
        if self.tool != 6 && self.symmetry != [false, false] {
            let (w, h) = self.dims(c);
            mask = mask
                .into_iter()
                .filter(|&(x, y)| x >= 0 && y >= 0 && x < w && y < h)
                .flat_map(|(x, y)| self.reflections(c, (x as u32, y as u32)))
                .map(|(x, y)| (x as i32, y as i32))
                .collect();
        }
        if let Some(mode) = mode {
            mode.combine(&self.tools.mask, &mut mask);
        }
        self.tools.preview = mask;
    }
    pub(super) fn finish_gesture(&mut self, c: Cell) {
        let mask = std::mem::take(&mut self.tools.preview);
        self.tools.path.clear();
        self.tools.preview_mode = None;
        match self.tool {
            4..=6 => self.set_selection(mask),
            7 => {
                if let Some(moved) = self.tools.moved.take() {
                    let changed = moved != self.stack;
                    if changed || mask != *self.tools.mask {
                        self.record(self.stack.clone());
                    }
                    if changed {
                        self.stack = moved;
                        let under = self.tools.under.take();
                        self.refresh();
                        self.tools.under = under;
                    }
                    self.tools.mask = mask.into();
                }
                self.tools.origin = None;
            }
            8..=10 => self.paint_mask(
                c,
                &mask,
                if self.secondary_gesture {
                    self.secondary
                } else {
                    self.ink
                },
            ),
            _ => {}
        }
        self.secondary_gesture = false;
    }

    pub(super) fn overlay(&mut self, painter: &Painter, rect: Rect) {
        let grips = self.tools.grips.take();
        if self.play || self.compare {
            return;
        }
        let p = painter.with_clip_rect(rect);
        let pitch = self.step as f32 * self.zoom;
        let shape = matches!(self.tool, 8..=10) && self.tools.transform_drag.is_none();
        if shape {
            let [r, g, b, a] = if self.secondary_gesture {
                self.secondary
            } else {
                self.ink
            };
            for &(x, y) in &self.tools.preview {
                if self.tools.allows(x as u32, y as u32) {
                    let cell = Rect::from_min_size(
                        rect.min + vec2(x as f32, y as f32) * pitch,
                        Vec2::splat(pitch),
                    );
                    p.rect_filled(
                        cell.intersect(rect),
                        0.,
                        Color32::from_rgba_unmultiplied(r, g, b, a),
                    );
                }
            }
        }
        let preview = !shape && (!self.tools.path.is_empty() || self.tools.pending.is_some());
        let temporary;
        let edges = if preview {
            temporary = outline(&self.tools.preview);
            &temporary
        } else {
            if self.tools.mask.is_empty() && self.tools.paste.is_none() {
                return;
            }
            self.tools.perimeter()
        };
        if edges.is_empty() && grips.is_none() {
            return;
        }
        let period = 0.1;
        let time = p.ctx().input(|i| i.time);
        let frame = (time / period).floor().rem_euclid(4.) as f32;
        pixel::animate_after(p.ctx(), period - time.rem_euclid(period));
        marching_ants(&p, rect, pitch, edges, frame);
        // Keep the handles above the moving outline and inside the canvas panel.
        if let Some(handles) = grips {
            let accent = painter.ctx().style().visuals.hyperlink_color;
            for (index, pt) in handles.into_iter().enumerate() {
                let r = grip_rect(index, pt);
                painter.rect_filled(r, 0., Color32::BLACK);
                painter.rect_filled(r.shrink(2.), 0., Color32::WHITE);
                painter.rect_filled(r.shrink(4.), 0., accent);
            }
        }
    }
}

fn grip_rect(index: usize, center: Pos2) -> Rect {
    Rect::from_center_size(center, Vec2::splat(if index < 4 { 14. } else { 12. }))
}

impl Tools {
    // Hit testing and the marching ants share the exact same mask boundary.
    fn perimeter(&mut self) -> &[Edge] {
        let mask = std::sync::Arc::downgrade(&self.mask);
        if !self.outline.0.ptr_eq(&mask) {
            self.outline = (mask, outline(&self.mask));
        }
        &self.outline.1
    }
}

// Each edge starts at a grid intersection. Axis 0 is horizontal, 1 is vertical.
type Edge = (Pt, usize);
fn outline(mask: &Mask) -> Vec<Edge> {
    let mut edges = Vec::new();
    for &(x, y) in mask {
        for (adjacent, start, axis) in [
            ((x - 1, y), (x, y), 1),
            ((x + 1, y), (x + 1, y), 1),
            ((x, y - 1), (x, y), 0),
            ((x, y + 1), (x, y + 1), 0),
        ] {
            if !mask.contains(&adjacent) {
                edges.push((start, axis));
            }
        }
    }
    edges
}

fn marching_ants(p: &Painter, rect: Rect, pitch: f32, edges: &[Edge], frame: f32) {
    let clip = p.clip_rect().intersect(rect);
    if !clip.is_positive() {
        return;
    }
    let mut mesh = Mesh::default();
    let ppp = p.ctx().pixels_per_point();
    let px = (pixel::UNIT * ppp).round().max(1.) / ppp;
    let snap = |v: f32| (v * ppp).round() / ppp;
    for &((x, y), axis) in edges {
        let point = rect.min + vec2(x as f32, y as f32) * pitch;
        let cross = 1 - axis;
        let line = point[cross].min(rect.max[cross]);
        if line < clip.min[cross] - px || line > clip.max[cross] + px {
            continue;
        }
        let at = snap(
            (line - px * 0.5).clamp(rect.min[cross], (rect.max[cross] - px).max(rect.min[cross])),
        );
        let mut from = snap(point[axis].max(clip.min[axis]));
        let end = snap((point[axis] + pitch).min(clip.max[axis]));
        // Use a shared phase across cell boundaries, right on X and up on Y.
        let origin = snap(rect.min[axis]) + if axis == 0 { frame * px } else { -frame * px };
        while from < end {
            let block = ((from - origin) / (2. * px) + 0.0001).floor();
            let to = snap(origin + (block + 1.) * 2. * px).min(end);
            if to <= from {
                break;
            }
            let color = if block as i32 & 1 == 0 {
                Color32::BLACK
            } else {
                Color32::WHITE
            };
            let r = if axis == 0 {
                Rect::from_min_max(pos2(from, at), pos2(to, at + px))
            } else {
                Rect::from_min_max(pos2(at, from), pos2(at + px, to))
            };
            mesh.add_colored_rect(r, color);
            from = to;
        }
    }
    p.add(Shape::mesh(mesh));
}
#[cfg(test)]
mod tests {
    use super::*;
    use SelectionMode::*;

    #[test]
    fn shift_temporarily_adds_or_subtracts_for_all_selection_tools() {
        let ctx = Context::default();
        let root = std::env::temp_dir().join(format!("ts-shift-{}", std::process::id()));
        let lib = Library::new(
            root.join("pack"),
            root.join("source"),
            root.join("data"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
        let c = e.cell(0);
        e.stack.paint_cell(c, 2, 2, 2, [173, 41, 98, 255], false);
        for tool in 4..=6 {
            for mode in [Replace, Subtract, Intersect, Add] {
                e.tool = tool;
                e.tools.mode = mode;
                e.tools.mask = Mask::from([(6, 5)]).into();
                e.gesture(c, (1, 1), true);
                assert_eq!(e.tools.preview, Mask::from([(6, 5), (1, 1)]));
                e.gesture(c, (1, 1), false);
                let mut expected = Mask::from([(1, 1)]);
                mode.combine(&e.tools.mask, &mut expected);
                assert_eq!(e.tools.preview, expected);
                e.gesture(c, (1, 1), true);
                e.finish_gesture(c);
                assert_eq!(*e.tools.mask, Mask::from([(6, 5), (1, 1)]));
                e.secondary_gesture = true;
                e.gesture(c, (1, 1), true);
                assert_eq!(e.tools.preview, Mask::from([(6, 5)]));
                e.gesture(c, (1, 1), false);
                e.finish_gesture(c);
                assert_eq!(*e.tools.mask, Mask::from([(6, 5)]));
                assert_eq!(e.tools.selection_mode(false, false), mode);
            }
        }
    }

    #[test]
    fn dotted_outline_advances_right_and_up_without_interior_edges() {
        let ctx = Context::default();
        let edges = outline(&Mask::from([(0, 0), (1, 0)]));
        assert_eq!(edges.len(), 6);
        assert!(!edges.contains(&((1, 0), 1)));
        let sample = |phase: f32, point: Pos2| {
            let out = ctx.run(RawInput::default(), |ctx| {
                let rect = Rect::from_min_size(pos2(10., 10.), vec2(64., 32.));
                marching_ants(&ctx.debug_painter(), rect, 32., &edges, phase);
            });
            out.shapes
                .iter()
                .find_map(|s| {
                    let Shape::Mesh(m) = &s.shape else {
                        return None;
                    };
                    m.vertices.chunks_exact(4).find_map(|quad| {
                        let mut bounds = Rect::NOTHING;
                        for v in quad {
                            bounds.extend_with(v.pos);
                        }
                        bounds.contains(point).then_some(quad[0].color)
                    })
                })
                .unwrap()
        };
        for (p, delta) in [
            (pos2(17., 11.), vec2(2., 0.)),
            (pos2(11., 19.), vec2(0., -2.)),
        ] {
            assert_eq!(sample(0., p), sample(1., p + delta));
            assert_ne!(sample(0., p), sample(1., p - delta));
            assert_eq!(sample(0., p), sample(4., p));
        }
    }

    #[test]
    fn mirrored_selection_combines_only_the_new_region() {
        let ctx = Context::default();
        let root = std::env::temp_dir().join(format!("ts-symmetric-select-{}", std::process::id()));
        let lib = Library::new(
            root.join("pack"),
            root.join("src"),
            root.join("data"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
        let c = e.cell(0);
        e.pivot = [Some(12), Some(20)];
        e.symmetry = [true, true];
        e.stack.paint_cell(c, 2, 4, 2, [34, 40, 12, 255], false);
        let reflected = Mask::from([(1, 2), (4, 2), (1, 7), (4, 7)]);
        let old = Mask::from([(0, 0), (4, 7)]);
        for tool in 4..=6 {
            e.tool = tool;
            for (mode, result) in [
                (Replace, reflected.clone()),
                (Add, &old | &reflected),
                (Subtract, Mask::from([(0, 0)])),
                (Intersect, Mask::from([(4, 7)])),
            ] {
                e.tools.mask = old.clone().into();
                e.tools.mode = mode;
                e.gesture(c, (1, 2), false);
                assert_eq!(*e.tools.mask, old);
                assert_eq!(e.tools.preview, result);
                e.finish_gesture(c);
                assert_eq!(*e.tools.mask, result);
            }
        }
        e.tool = 4;
        e.tools.mode = Replace;
        e.symmetry = [true, false];
        e.gesture(c, (1, 2), false);
        e.gesture(c, (2, 3), false);
        e.finish_gesture(c);
        assert_eq!(*e.tools.mask, geometry(4, &[(1, 2), (4, 3)]));
        e.symmetry = [false, true];
        e.step = 1;
        e.gesture(c, (1, 2), false);
        e.finish_gesture(c);
        assert_eq!(*e.tools.mask, Mask::from([(1, 2), (1, 17)]));
        assert!(!e.dirty && !e.undo.is_empty());
    }

    #[test]
    fn selection_modes_preview_and_commit() {
        let ctx = Context::default();
        let root = std::env::temp_dir().join(format!("ts-select-{}", std::process::id()));
        let lib = Library::new(
            root.join("pack"),
            root.join("src"),
            root.join("data"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
        let c = e.cell(0);
        let old = Mask::from([(0, 0), (1, 0), (0, 1), (1, 1)]);
        let new = Mask::from([(1, 1), (2, 1), (1, 2), (2, 2)]);
        for &(x, y) in &new {
            e.stack.paint_cell(
                c,
                (x * 2) as u32,
                (y * 2) as u32,
                2,
                [25, 44, 68, 255],
                false,
            );
        }
        let before = e.stack.clone();
        for tool in 4..=6 {
            e.tool = tool;
            for (mode, expected) in [
                (Replace, new.clone()),
                (Add, &old | &new),
                (Subtract, &old - &new),
                (Intersect, Mask::from([(1, 1)])),
            ] {
                e.tools.mask = old.clone().into();
                e.run_command(EditCommand::SetSelectionMode(mode)).unwrap();
                assert_eq!(e.tool, tool);
                e.gesture(c, (1, 1), false);
                match tool {
                    4 => {
                        e.gesture(c, (6, 6), false);
                        e.gesture(c, (2, 2), false);
                    }
                    5 => {
                        for p in [(2, 1), (2, 2), (1, 2)] {
                            e.gesture(c, p, false);
                        }
                    }
                    _ => (),
                }
                assert_eq!(*e.tools.mask, old);
                assert_eq!(e.tools.preview, expected);
                e.finish_gesture(c);
                assert_eq!(*e.tools.mask, expected);
                assert!(e.tools.preview.is_empty());
            }
        }
        assert!(!e.dirty && !e.undo.is_empty() && e.stack == before);
        e.tool = 4;
        e.gesture(c, (7, 7), false);
        e.finish_gesture(c);
        assert!(e.tools.mask.is_empty());
        e.tools.mode = Subtract;
        e.tools.mask = old.into();
        e.gesture(c, (0, 0), false);
        e.gesture(c, (1, 1), false);
        e.finish_gesture(c);
        assert!(e.tools.mask.is_empty());
    }

    #[test]
    fn selection_buttons_and_shortcuts() {
        let ctx = Context::default();
        let root = std::env::temp_dir().join(format!("ts-select-ui-{}", std::process::id()));
        let lib = Library::new(
            root.join("pack"),
            root.join("src"),
            root.join("data"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
        let mut prefs = Settings::default();
        let frame = |e: &mut Editor, keys: &Settings, events| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 640.))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                if let Some(i) = keys.shortcut(ctx, false, true) {
                    e.run_command(EXTRA[i - settings::LABELS.len()].0).unwrap();
                }
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    if e.selecting() {
                        ui.horizontal_wrapped(|ui| e.selection_buttons(ui, keys, 34.));
                    }
                });
            });
        };
        let press = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        for (mode, key) in
            SelectionMode::ALL
                .into_iter()
                .zip([Key::Num1, Key::Num2, Key::Num3, Key::Num4])
        {
            frame(&mut e, &prefs, vec![press(key)]);
            assert_eq!(e.tool, 4);
            assert_eq!(e.tools.mode, mode);
            assert!(e.checked(EditCommand::SetSelectionMode(mode).index()));
        }
        for (i, mode) in SelectionMode::ALL.into_iter().enumerate() {
            let pos = pos2(17. + i as f32 * 34., 17.);
            frame(&mut e, &prefs, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(
                    &mut e,
                    &prefs,
                    vec![Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
            assert_eq!(e.tools.mode, mode);
        }
        prefs.keys[EditCommand::SetSelectionMode(Add).index()] = "F6".into();
        frame(&mut e, &prefs, vec![press(Key::F6)]);
        assert_eq!(e.tools.mode, Add);
        assert!(!e.dirty);
    }

    #[test]
    fn wand_and_bucket_match_seed_color_across_gaps() {
        let ctx = Context::default();
        let root = std::env::temp_dir().join(format!("ts-match-{}", std::process::id()));
        let lib = Library::new(
            root.join("pack"),
            root.join("src"),
            root.join("data"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
        e.key = "test.xnb".into();
        e.stack = Stack::new(RgbaImage::new(24, 4));
        e.layout = (12, 4, 2);
        e.step = 2;
        e.frame = 1;
        let c = e.cell(1);
        let base = [40, 50, 60, 230];
        for (x, color) in [
            base,
            [45, 45, 61, 225],
            [50, 45, 61, 225],
            base,
            [40, 50, 60, 224],
            [40, 49, 60, 235],
        ]
        .into_iter()
        .enumerate()
        {
            e.stack.paint_cell(c, x as u32 * 2, 0, 2, color, false);
        }
        e.stack.paint_cell(e.cell(0), 0, 0, 2, base, false);
        e.refresh();
        let before = e.stack.clone();
        for (contiguous, tolerance, expected) in [
            (true, 0, Mask::from([(0, 0)])),
            (false, 0, Mask::from([(0, 0), (3, 0)])),
            (true, 5, Mask::from([(0, 0), (1, 0)])),
            (false, 5, Mask::from([(0, 0), (1, 0), (3, 0), (5, 0)])),
            (true, 255, geometry(4, &[(0, 0), (5, 1)])),
        ] {
            e.tool = 6;
            e.wand = ColorMatch {
                contiguous,
                tolerance,
            };
            e.gesture(c, (0, 0), false);
            assert_eq!(e.tools.preview, expected);
            e.finish_gesture(c);
            assert_eq!(*e.tools.mask, expected);
            e.clear_selection();
            e.tool = 2;
            e.bucket = e.wand;
            let ink = [200, 115, 50, 255];
            e.fill_at(c, (0, 0), ink);
            for (x, y, color) in e.flat.enumerate_pixels() {
                let hit = x >= c.x && expected.contains(&(((x - c.x) / 2) as i32, (y / 2) as i32));
                assert_eq!(color.0 == ink, hit, "({x},{y}) with tolerance {tolerance}");
            }
            e.history(false);
            assert!(e.stack == before);
        }
        e.bucket = ColorMatch {
            contiguous: true,
            tolerance: 255,
        };
        e.set_selection(Mask::from([(0, 0), (2, 0)]));
        e.fill_at(c, (0, 0), [255; 4]);
        assert_eq!(e.flat[(12, 0)].0, [255; 4]);
        assert_eq!(e.flat[(16, 0)].0, [50, 45, 61, 225]);
    }

    #[test]
    fn shift_line_snaps_in_eight_directions_and_clips_diagonally() {
        let origin = (10, 10);
        for (delta, snapped) in [
            ((7, 2), (7, 0)),
            ((7, 5), (6, 6)),
            ((-1, 7), (0, 7)),
            ((-5, 7), (-6, 6)),
            ((-7, 2), (-7, 0)),
            ((-7, -5), (-6, -6)),
            ((2, -7), (0, -7)),
            ((5, -7), (6, -6)),
            ((0, 0), (0, 0)),
        ] {
            let offset = |(x, y)| (origin.0 + x, origin.1 + y);
            assert_eq!(snap_line(origin, offset(delta), (21, 21)), offset(snapped));
        }
        assert_eq!(snap_line((5, 2), (1, 0), (9, 7)), (3, 0));
        assert_eq!(snap_line((3, 2), (8, 5), (9, 6)), (6, 5));

        let ctx = Context::default();
        let root = std::env::temp_dir().join(format!("ts-lines-{}", std::process::id()));
        let lib = Library::new(
            root.join("pack"),
            root.join("src"),
            root.join("data"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
        e.tool = 8;
        e.step = 2;
        let c = e.cell(0);
        let before = e.stack.clone();
        e.ink = [15, 81, 70, 255];
        e.gesture(c, origin, false);
        let end = (3, 5);
        for held in [false, true, false, true] {
            e.gesture(c, end, held);
            let target = if held { (4, 4) } else { end };
            assert_eq!(e.tools.preview, geometry(8, &[origin, target]));
        }
        e.finish_gesture(c);
        assert_eq!(e.flat.pixels().filter(|p| p.0 == e.ink).count(), 7 * 4);
        e.history(false);
        assert!(e.stack == before);
    }

    #[test]
    fn bucket_matches_disconnected_cells_only_in_frame_and_selection() {
        let ctx = Context::default();
        let root = std::env::temp_dir().join(format!("ts-bucket-{}", std::process::id()));
        let lib = Library::new(
            root.join("pack"),
            root.join("src"),
            root.join("data"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
        e.key = "test.xnb".into();
        e.stack = Stack::new(RgbaImage::new(18, 10));
        e.layout = (9, 5, 4);
        e.frame = 3;
        e.tool = 2;
        e.step = 2;
        let c = e.cell(3);
        let ink = [13, 34, 121, 255];
        let original = [65, 44, 80, 255];
        for x in [0, 2, 6, 8] {
            e.stack.paint_cell(c, x, 4, 2, original, false);
        }
        e.stack.paint_cell(c, 4, 4, 2, [65, 44, 80, 127], false);
        e.stack.paint_cell(e.cell(0), 0, 4, 2, original, false);
        e.refresh();
        let before = e.stack.clone();
        assert!(e.bucket.contiguous);
        e.fill_at(c, (0, 2), ink);
        assert_eq!(e.flat.pixels().filter(|p| p.0 == ink).count(), 4);
        e.history(false);
        assert!(e.stack == before);
        e.bucket.contiguous = false;
        e.fill_at(c, (0, 2), ink);
        assert_eq!(e.flat.pixels().filter(|p| p.0 == ink).count(), 7);
        assert_eq!(e.flat[(17, 9)].0, ink);
        assert_eq!(e.flat[(0, 4)].0, original);
        assert_eq!(e.undo.len(), 1);
        e.history(false);
        e.set_selection(Mask::from([(0, 2), (4, 2)]));
        e.fill_at(c, (1, 2), ink);
        assert!(e.stack == before);
        e.fill_at(c, (0, 2), ink);
        assert_eq!(e.flat.pixels().filter(|p| p.0 == ink).count(), 3);
        e.history(false);
        e.bucket.contiguous = true;
        e.fill_at(c, (0, 2), ink);
        assert_eq!(e.flat.pixels().filter(|p| p.0 == ink).count(), 2);
    }

    #[test]
    fn shape_fill_follows_outline_and_commits_preview() {
        let ctx = Context::default();
        let root = std::env::temp_dir().join(format!("ts-shapes-{}", std::process::id()));
        let lib = Library::new(
            root.join("pack"),
            root.join("src"),
            root.join("data"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
        e.step = 2;
        let c = e.cell(0);
        e.secondary = [72, 30, 94, 255];
        for tool in [9, 10] {
            e.choose_tool(tool);
            let outline = geometry(tool, &[(8, 8), (2, 2)]);
            assert_eq!(e.tool_icon(tool), icons::TOOLS[tool]);
            e.choose_tool(tool);
            assert!(e.tool_icon(tool).ends_with("_filled"));
            e.secondary_gesture = true;
            e.gesture(c, (8, 8), false);
            e.gesture(c, (2, 2), false);
            let preview = e.tools.preview.clone();
            assert!(outline.is_subset(&preview));
            assert!(preview.contains(&(5, 5)));
            assert_eq!(preview.contains(&(2, 2)), tool == 9);
            e.finish_gesture(c);
            assert_eq!(
                e.flat.pixels().filter(|p| p.0 == e.secondary).count(),
                4 * preview.len()
            );
            e.history(false);
            assert!(!e.dirty);
        }
        e.choose_tool(9);
        assert!(e.filled_shapes == [true, true]);
        e.choose_tool(9);
        assert!(e.filled_shapes == [false, true]);
    }

    #[test]
    fn shapes() {
        let rect = geometry(9, &[(1, 1), (4, 4)]);
        assert_eq!(rect.len(), 12);
        assert!(!rect.contains(&(2, 2)));
        assert_eq!(geometry(8, &[(0, 0), (4, 4)]).len(), 5);
        let circle = geometry(10, &[(0, 0), (6, 6)]);
        assert!(circle.contains(&(3, 0)) && circle.contains(&(6, 3)) && !circle.contains(&(3, 3)));
        let lasso = geometry(5, &[(0, 0), (4, 0), (0, 4)]);
        assert!(lasso.contains(&(1, 1)) && !lasso.contains(&(4, 4)));
    }
    #[test]
    fn selection_roundtrip() {
        let ctx = Context::default();
        let root = std::env::temp_dir().join(format!("ts-tools-{}", std::process::id()));
        let lib = Library::new(
            root.join("pack"),
            root.join("source"),
            root.join("data"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
        e.key = "test.xnb".into();
        e.stack = Stack::new(RgbaImage::new(16, 32));
        e.layout = (16, 16, 2);
        e.refresh();
        let c = e.cell(0);
        e.symmetry = [true, false];
        assert_eq!(
            e.reflections(c, (1, 2)).collect::<Vec<_>>(),
            vec![(1, 2), (6, 2)]
        );
        e.symmetry = [false, true];
        assert_eq!(
            e.reflections(c, (1, 2)).collect::<Vec<_>>(),
            vec![(1, 2), (1, 5)]
        );
        e.symmetry = [true, true];
        e.tool = 8;
        e.gesture(c, (1, 2), false);
        e.finish_gesture(c);
        assert_eq!(e.flat.pixels().filter(|v| v[3] > 0).count(), 16);
        for point in [(2, 4), (12, 4), (2, 10), (12, 10)] {
            assert_eq!(e.flat[point].0, e.ink);
        }
        e.history(false);
        assert!(e.flat.pixels().all(|p| p[3] == 0));
        e.symmetry = [false, false];
        e.tool = 4;
        e.gesture(c, (1, 1), false);
        e.gesture(c, (2, 2), false);
        e.finish_gesture(c);
        assert_eq!(e.tools.mask.len(), 4);
        let ink = e.ink;
        e.tool = 8;
        e.gesture(c, (0, 1), false);
        e.gesture(c, (5, 1), false);
        e.finish_gesture(c);
        assert_eq!(e.flat.pixels().filter(|p| p.0 == ink).count(), 8);
        e.tool = 6;
        e.gesture(c, (1, 1), false);
        e.finish_gesture(c);
        assert_eq!(e.tools.mask.len(), 2);
        e.copy_cells().unwrap();
        e.tools.clear();
        e.frame = 1;
        let c = e.cell(1);
        e.stack.paint_cell(c, 2, 2, 2, [255; 4], false);
        e.refresh();
        let before = e.flat.clone();
        e.paste_cells().unwrap();
        assert_eq!(e.tool, 7);
        assert_eq!(e.flat[(2, 18)].0, ink);
        e.gesture(c, (1, 1), false);
        e.gesture(c, (3, 3), false);
        e.finish_gesture(c);
        assert_eq!(e.flat[(2, 18)].0, [255; 4]);
        for y in 22..24 {
            for x in 6..10 {
                assert_eq!(e.flat[(x, y)].0, ink);
            }
        }
        assert_eq!(e.flat[(2, 2)].0, ink);
        e.history(false);
        e.history(false);
        assert_eq!(e.flat, before);
    }
}
