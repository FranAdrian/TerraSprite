use super::*;
use crate::model::Cell;

// The axis can pass through a cell center or between two cells. Store its
// position in half-pixels so a brush size change does not move the drawing.
fn axis_units(position: Option<u32>, pixels: u32, step: u32) -> u32 {
    let cells = pixels.div_ceil(step);
    position.map_or(cells, |p| ((p + step / 2) / step).clamp(1, cells * 2 - 1))
}
fn mirror(coord: u32, pixels: u32, step: u32, position: Option<u32>) -> Option<u32> {
    let target = axis_units(position, pixels, step).checked_sub(coord + 1)?;
    (target != coord && target < pixels.div_ceil(step)).then_some(target)
}

impl Editor {
    pub(super) fn reflections(
        &self,
        c: Cell,
        (x, y): (u32, u32),
    ) -> impl Iterator<Item = (u32, u32)> {
        let rx = if self.symmetry[0] {
            mirror(x, c.w, self.step, self.pivot[0])
        } else {
            None
        };
        let ry = if self.symmetry[1] {
            mirror(y, c.h, self.step, self.pivot[1])
        } else {
            None
        };
        [
            Some((x, y)),
            rx.map(|u| (u, y)),
            ry.map(|v| (x, v)),
            rx.zip(ry),
        ]
        .into_iter()
        .flatten()
    }
    pub(super) fn symmetry_buttons(&mut self, ui: &mut Ui) {
        let popup = ui.make_persistent_id("symmetry-options");
        let buttons = [
            (
                "ui/symmetry_x",
                tr("Simetría izquierda y derecha"),
                36.,
                self.symmetry[0],
            ),
            (
                "ui/symmetry_y",
                tr("Simetría arriba y abajo"),
                36.,
                self.symmetry[1],
            ),
            (
                "ui/symmetry_more",
                tr("Opciones de simetría"),
                32.,
                ui.memory(|m| m.is_popup_open(popup)),
            ),
        ];
        let [x, y, more] = pixel::icon_strip(ui, buttons);
        self.symmetry[0] ^= x.clicked();
        self.symmetry[1] ^= y.clicked();
        if more.clicked() {
            ui.memory_mut(|m| m.toggle_popup(popup));
        }
        egui::popup::popup_below_widget(
            ui,
            popup,
            &more,
            egui::popup::PopupCloseBehavior::CloseOnClick,
            |ui| {
                ui.set_min_width(200.);
                if ui.button(tr("Centrar ambos ejes")).clicked() {
                    self.pivot = [None; 2];
                }
                ui.separator();
                if ui.button(tr("Centrar eje vertical")).clicked() {
                    self.pivot[0] = None;
                }
                if ui.button(tr("Centrar eje horizontal")).clicked() {
                    self.pivot[1] = None;
                }
            },
        );
    }
    pub(super) fn symmetry_guides(
        &mut self,
        ui: &mut Ui,
        p: &Painter,
        rect: Rect,
        visible: Rect,
        pan: bool,
    ) -> bool {
        if self.compare || self.play || !visible.is_positive() {
            return false;
        }
        let c = self.cell(self.frame);
        let mut active = false;
        let allow_drag = !pan
            && self.tools.path.is_empty()
            && self.tools.transform_drag.is_none()
            && self.tools.layer_start.is_none()
            && self.last.is_none()
            && !ui.input(|i| i.modifiers.alt || i.modifiers.ctrl);
        for (axis, pixels) in [c.w, c.h].into_iter().enumerate() {
            if !self.symmetry[axis] {
                continue;
            }
            let other = 1 - axis;
            let coordinate = |pivot: Option<u32>| {
                let units = axis_units(pivot, pixels, self.step);
                if units == pixels.div_ceil(self.step) {
                    rect.center()[axis]
                } else {
                    rect.min[axis] + units as f32 * self.step as f32 * self.zoom * 0.5
                }
            };
            let handle_pos = |pos: f32, end: usize| {
                let mut at = visible.center();
                at[axis] = pos.clamp(visible.min[axis], visible.max[axis]);
                let edge = if end == 0 {
                    visible.min[other] - 9.
                } else {
                    visible.max[other] + 9.
                };
                at[other] = edge.clamp(
                    p.clip_rect().min[other] + 7.,
                    (p.clip_rect().max[other] - 7.).max(p.clip_rect().min[other] + 7.),
                );
                at
            };
            let mut highlighted = false;
            if allow_drag {
                for end in 0..2 {
                    let at = handle_pos(coordinate(self.pivot[axis]), end);
                    let hit = ui
                        .interact(
                            Rect::from_center_size(at, Vec2::splat(18.)),
                            ui.id().with(("axis", axis, end)),
                            Sense::click_and_drag(),
                        )
                        .on_hover_cursor(if axis == 0 {
                            CursorIcon::ResizeHorizontal
                        } else {
                            CursorIcon::ResizeVertical
                        })
                        .on_hover_text(tr("Arrastra para mover el eje · Doble clic para centrar"));
                    if hit.dragged_by(PointerButton::Primary)
                        || hit.drag_stopped_by(PointerButton::Primary)
                    {
                        if let Some(pos) = hit.interact_pointer_pos() {
                            let units = ((pos[axis] - rect.min[axis]) * 2.
                                / (self.zoom * self.step as f32))
                                .round()
                                .clamp(1., (2 * pixels.div_ceil(self.step) - 1) as f32)
                                as u32;
                            self.pivot[axis] =
                                (units != pixels.div_ceil(self.step)).then_some(units * self.step);
                            ui.ctx().request_repaint();
                        }
                    }
                    if hit.double_clicked() {
                        self.pivot[axis] = None;
                    }
                    highlighted |= hit.hovered()
                        || hit.dragged()
                        || hit.drag_stopped()
                        || hit.is_pointer_button_down_on();
                }
            }
            active |= highlighted;
            let value = coordinate(self.pivot[axis]);
            let mut a = visible.min;
            let mut b = visible.max;
            a[axis] = value;
            b[axis] = value;
            let tint = ui.visuals().hyperlink_color;
            if value >= visible.min[axis] && value <= visible.max[axis] {
                p.line_segment(
                    [a, b],
                    Stroke::new(
                        3f32,
                        pixel::legible(Color32::WHITE, tint).gamma_multiply(0.55),
                    ),
                );
                p.line_segment([a, b], Stroke::new(1f32, tint));
            }
            for end in 0..2 {
                let h = Rect::from_center_size(handle_pos(value, end), Vec2::splat(14.));
                p.rect_filled(h, 0., Color32::BLACK);
                p.rect_filled(
                    h.shrink(1.),
                    0.,
                    if highlighted { Color32::WHITE } else { tint },
                );
                let mut size = vec2(2., 8.);
                if axis == 1 {
                    size = vec2(8., 2.);
                }
                for offset in [-2., 2.] {
                    let mut center = h.center();
                    center[axis] += offset;
                    p.rect_filled(
                        Rect::from_center_size(center, size),
                        0.,
                        pixel::legible(
                            Color32::BLACK,
                            if highlighted { Color32::WHITE } else { tint },
                        ),
                    );
                }
            }
        }
        active
    }
}
#[test]
fn mirror_bounds() {
    assert_eq!(mirror(1, 16, 2, None), Some(6));
    assert_eq!(mirror(1, 16, 2, Some(12)), Some(4));
    assert_eq!(mirror(1, 16, 2, Some(8)), Some(2));
    assert_eq!(mirror(4, 16, 2, Some(8)), None);
    assert_eq!(mirror(0, 16, 2, Some(24)), None);
    assert_eq!(mirror(2, 10, 2, None), None);
    assert_eq!(mirror(2, 16, 1, Some(12)), Some(9));
}

#[test]
fn symmetry_strip_clicks() {
    let ctx = Context::default();
    let root = std::env::temp_dir().join(format!("ts-mirror-{}", std::process::id()));
    let lib = Library::new(
        root.join("test"),
        root.join("source"),
        root.join("data"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
    let frame = |e: &mut Editor, events: Vec<Event>| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(640., 420.))),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    ui.horizontal_wrapped(|ui| e.symmetry_buttons(ui));
                });
            },
        )
    };
    let click = |e: &mut Editor, pos: Pos2| {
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
    frame(&mut e, vec![]);
    click(&mut e, pos2(18., 17.));
    assert_eq!(e.symmetry, [true, false]);
    click(&mut e, pos2(54., 17.));
    assert_eq!(e.symmetry, [true, true]);
    e.pivot = [Some(12), Some(40)];
    for (label, expected) in [
        ("Centrar eje vertical", [None, Some(40)]),
        ("Centrar ambos ejes", [None, None]),
    ] {
        click(&mut e, pos2(88., 17.));
        let menu = frame(&mut e, vec![]);
        let pos = menu
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Text(t) if t.galley.job.text == label => {
                    Some(t.visual_bounding_rect().center())
                }
                _ => None,
            })
            .expect("menú de simetría");
        click(&mut e, pos);
        assert_eq!(e.pivot, expected);
        assert_eq!(e.symmetry, [true, true]);
    }
    assert!(!e.dirty);
}
