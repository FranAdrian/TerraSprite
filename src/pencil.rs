use super::*;
use crate::model::Cell;
use std::collections::HashSet;

type Point = (u32, u32);
type Color = [u8; 4];

#[derive(Default)]
pub(super) struct Pencil {
    pub(super) perfect: bool,
    anchor: Option<(Point, Color)>,
    pub(super) joining: bool,
    // Only the last stamp can turn into an unwanted right-angle corner.
    previous: Option<Point>,
    patch: Vec<(usize, Color)>,
}

impl Pencil {
    pub(super) fn reset(&mut self) {
        self.anchor = None;
        self.joining = false;
        self.previous = None;
        self.patch.clear();
    }
}

impl Editor {
    pub(super) fn pencil_segment(&self, cell: Cell, end: Point) -> Option<(HashSet<Point>, Color)> {
        let (start, color) = self.pencil.anchor?;
        let points = tools::line_points(
            (start.0 as i32, start.1 as i32),
            (end.0 as i32, end.1 as i32),
        )
        .flat_map(|(x, y)| self.brush_points(cell, (x as u32, y as u32)))
        .collect();
        Some((points, color))
    }

    pub(super) fn commit_segment(
        &mut self,
        cell: Cell,
        end: Point,
        points: &HashSet<Point>,
        color: Color,
    ) {
        if points.is_empty() || !self.editable() {
            return;
        }
        let mask = points.iter().map(|&(x, y)| (x as i32, y as i32)).collect();
        self.paint_mask(cell, &mask, color);
        self.pencil.anchor = Some((end, color));
        // Consume the complete confirming click, including its release event.
        self.pencil.joining = true;
    }

    fn correct_corner(&mut self, from: Point, to: Point) {
        let p = &mut self.pencil;
        if let Some(a) = p.previous {
            let diagonal = a.0.abs_diff(to.0) == 1 && a.1.abs_diff(to.1) == 1;
            if diagonal && from.0.abs_diff(to.0) + from.1.abs_diff(to.1) == 1 {
                // Restore underlying paint, including partial cells and overlapping
                // mirrored stamps. Never erase the user's previous artwork.
                let data =
                    std::sync::Arc::make_mut(&mut self.stack.layers[self.stack.active].bytes);
                for (k, old) in p.patch.drain(..).rev() {
                    data[k..k + 4].copy_from_slice(&old);
                }
                p.previous = None;
                return;
            }
        }
        p.patch.clear();
        p.previous = (from.0.abs_diff(to.0) + from.1.abs_diff(to.1) == 1).then_some(from);
    }

    pub(super) fn freehand(
        &mut self,
        cell: Cell,
        to: Point,
        color: Color,
        near_center: bool,
    ) -> Option<Point> {
        let perfect = self.tool == 0 && self.pencil.perfect;
        let from = self.last.unwrap_or(to);
        let n = from.0.abs_diff(to.0).max(from.1.abs_diff(to.1));
        if self.last.is_some() && (n == 0 || (perfect && !near_center && n == 1)) {
            return self.last;
        }
        let mut painted = false;
        let mut previous = from;
        // Preserve freehand interpolation, including the first click.
        let n = n.max(1);
        for j in 1..=n {
            let at = (
                (from.0 * (n - j) + to.0 * j) / n,
                (from.1 * (n - j) + to.1 * j) / n,
            );
            let points = self.brush_points(cell, at);
            if points.is_empty() {
                continue;
            }
            if !painted && self.last.is_none() {
                self.record(self.stack.clone());
            }
            if perfect {
                self.correct_corner(previous, at);
            }
            for (u, v) in points {
                let (x, y) = (u * self.step, v * self.step);
                if perfect && self.pencil.previous.is_some() {
                    let bytes = &self.stack.layers[self.stack.active].bytes;
                    for py in y..(y + self.step).min(cell.h) {
                        for px in x..(x + self.step).min(cell.w) {
                            let k = (((cell.y + py) * self.stack.w + cell.x + px) * 4) as usize;
                            self.pencil
                                .patch
                                .push((k, bytes[k..k + 4].try_into().unwrap()));
                        }
                    }
                }
                self.stack.paint_cell(cell, x, y, self.step, color, false);
            }
            painted = true;
            previous = at;
        }
        if painted {
            self.refresh();
            if self.tool == 0 {
                self.pencil.anchor = Some((previous, color));
            }
            Some(previous)
        } else {
            self.last
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfect_corners_restore_previous_colors_at_both_scales() -> Result<()> {
        let ctx = Context::default();
        let root = tempfile::tempdir()?;
        let path = root.path();
        let lib = Library::new(
            path.join("pack"),
            path.join("source"),
            path.join("state"),
            ctx.clone(),
        );
        for step in [1, 2] {
            let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
            let old = [36, 121, 234, 173];
            e.stack = Stack::new(RgbaImage::from_pixel(16, 16, image::Rgba(old)));
            e.refresh();
            e.step = step;
            e.symmetry = [true, false];
            e.pencil.perfect = true;
            let cell = e.cell(0);
            let ink = [241, 54, 22, 255];
            let stroke = |e: &mut Editor, p, center| e.last = e.freehand(cell, p, ink, center);
            stroke(&mut e, (1, 1), true);
            stroke(&mut e, (2, 1), false);
            assert_eq!(e.last, Some((1, 1)));
            stroke(&mut e, (2, 2), true);
            stroke(&mut e, (3, 2), true);
            stroke(&mut e, (3, 3), true);
            for (x, y, pixel) in e.flat.enumerate_pixels() {
                let u = x.min(15 - x) / step;
                let v = y / step;
                assert_eq!(
                    pixel.0,
                    if (1..=3).contains(&u) && u == v {
                        ink
                    } else {
                        old
                    }
                );
            }
            assert_eq!(e.undo.len(), 1);
            e.history(false);
            assert!(e.flat.pixels().all(|pixel| pixel.0 == old));
            e.pencil.perfect = false;
            stroke(&mut e, (1, 1), true);
            stroke(&mut e, (2, 1), false);
            stroke(&mut e, (2, 2), true);
            assert_eq!(e.flat[(step * 2, step)].0, ink);
        }
        Ok(())
    }

    #[test]
    fn shift_preview_and_click_share_the_first_color_and_delete_undo() -> Result<()> {
        let ctx = Context::default();
        let tmp = tempfile::tempdir()?;
        let d = tmp.path();
        let mut lib = Library::new(
            d.join("pack"),
            d.join("source"),
            d.join("state"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
        e.dock = Default::default();
        e.stack = Stack::new(RgbaImage::new(32, 32));
        e.refresh();
        e.step = 2;
        e.secondary = [8, 99, 214, 255];
        let prefs = Settings::default();
        let mut frame = |e: &mut Editor, events, modifiers| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1340., 820.))),
                    events,
                    modifiers,
                    ..Default::default()
                },
                |ctx| {
                    e.show(ctx, &mut lib, &prefs, prefs.shortcut(ctx, false, true))
                        .unwrap()
                },
            )
        };
        frame(&mut e, vec![], Modifiers::NONE);
        let out = frame(&mut e, vec![], Modifiers::NONE);
        let art = out
            .shapes
            .iter()
            .filter(|s| s.shape.texture_id() == e.texture.id())
            .map(|s| s.shape.visual_bounding_rect())
            .max_by(|a, b| a.width().total_cmp(&b.width()))
            .unwrap();
        let pitch = e.zoom * 2.;
        let start = art.min + vec2(2.5, 3.5) * pitch;
        let end = art.min + vec2(8.5, 5.5) * pitch;
        let button = |pos, pressed, button, modifiers| Event::PointerButton {
            pos,
            pressed,
            button,
            modifiers,
        };
        frame(&mut e, vec![Event::PointerMoved(start)], Modifiers::NONE);
        for down in [true, false] {
            frame(
                &mut e,
                vec![button(
                    start,
                    down,
                    PointerButton::Secondary,
                    Modifiers::NONE,
                )],
                Modifiers::NONE,
            );
        }
        let first = e.flat.clone();
        assert_eq!(first[(4, 6)].0, e.secondary);
        let preview = frame(&mut e, vec![Event::PointerMoved(end)], Modifiers::SHIFT);
        assert_eq!(e.flat, first);
        assert_eq!(e.undo.len(), 1);
        assert!(preview
            .shapes
            .iter()
            .any(|s| matches!(&s.shape,Shape::Mesh(m)
            if m.vertices.len()==7*4*4 && m.vertices[0].color.to_array()==e.secondary)));
        frame(&mut e, vec![], Modifiers::NONE);
        assert_eq!(e.flat, first);
        for down in [true, false] {
            frame(
                &mut e,
                vec![button(end, down, PointerButton::Primary, Modifiers::SHIFT)],
                Modifiers::SHIFT,
            );
        }
        let complete = e.flat.clone();
        assert_eq!(complete.pixels().filter(|p| p.0 == e.secondary).count(), 28);
        assert_eq!(e.undo.len(), 2);
        e.history(false);
        assert_eq!(e.flat, first);
        e.history(true);
        e.set_selection([(2, 3), (8, 5)].into_iter().collect());
        let before = e.undo.len();
        frame(
            &mut e,
            vec![Event::Key {
                key: Key::Backspace,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
                physical_key: None,
            }],
            Modifiers::NONE,
        );
        assert_eq!(e.undo.len(), before + 1);
        assert!(e.tools.mask.is_empty());
        assert_eq!(e.flat.pixels().filter(|p| p[3] != 0).count(), 20);
        e.history(false);
        assert_eq!(e.flat, complete);
        assert_eq!(e.tools.mask.len(), 2);
        e.clear_selection();
        e.choose_tool(8);
        let out = frame(&mut e, vec![Event::PointerMoved(start)], Modifiers::NONE);
        assert!(out.shapes.iter().any(|s| ctx
            .tex_manager()
            .read()
            .meta(s.shape.texture_id())
            .is_some_and(|m| m.name == "cursor-tools/pencil")));
        Ok(())
    }
}
