use super::*;

type Point = [u8; 2];
type Table = [u8; 256];
const DIAGONAL: [Point; 2] = [[0, 0], [255, 255]];

#[derive(Clone, PartialEq)]
enum Filter {
    Levels {
        brightness: i32,
        contrast: i32,
    },
    Hsl {
        hue: i32,
        saturation: i32,
        lightness: i32,
    },
    Curves([Vec<Point>; 4]),
}

pub(super) struct Adjustment {
    filter: Filter,
    channel: usize,
    point: usize,
    preview: bool,
}

fn byte(value: f32) -> u8 {
    (value.clamp(0., 1.) * 255.).round() as u8
}

// Move a normalized component towards black/zero or white/full intensity.
fn shift(value: f32, percent: i32) -> f32 {
    let amount = percent as f32 / 100.;
    value + amount * if percent < 0 { value } else { 1. - value }
}

fn hsl(rgb: [u8; 3], hue: i32, saturation: i32, lightness: i32) -> [u8; 3] {
    let [r, g, b] = rgb.map(|v| v as f32 / 255.);
    let hi = r.max(g).max(b);
    let lo = r.min(g).min(b);
    let delta = hi - lo;
    let l = (hi + lo) * 0.5;
    let adjusted = shift(l, lightness);
    if delta == 0. {
        return [byte(adjusted); 3];
    }
    let h = if hi == r {
        (g - b) / delta
    } else if hi == g {
        (b - r) / delta + 2.
    } else {
        (r - g) / delta + 4.
    };
    let s = shift(delta / (1. - (2. * l - 1.).abs()), saturation);
    let amplitude = s * adjusted.min(1. - adjusted);
    [0., 8., 4.].map(|offset| {
        let k = (offset + h * 2. + hue as f32 / 30.).rem_euclid(12.);
        byte(adjusted - amplitude * (k - 3.).min(9. - k).clamp(-1., 1.))
    })
}

// Shape-preserving cubic interpolation. Flatten the tangent at local extrema.
fn curve_table(points: &[Point]) -> Table {
    let slope = |i: usize| {
        let [x, y] = points[i];
        let [u, v] = points[i + 1];
        (v as f32 - y as f32) / (u - x) as f32
    };
    let tangent = |i: usize| {
        if i == 0 {
            return slope(0);
        }
        if i == points.len() - 1 {
            return slope(i - 1);
        }
        let (a, b) = (slope(i - 1), slope(i));
        if a * b <= 0. {
            0.
        } else {
            2. * a * b / (a + b)
        }
    };
    let mut table = [0; 256];
    for (i, pair) in points.windows(2).enumerate() {
        let [x, y] = pair[0];
        let [u, v] = pair[1];
        let span = (u - x) as f32;
        let (m0, m1) = (span * tangent(i), span * tangent(i + 1));
        for j in x..=u {
            let t = (j - x) as f32 / span;
            let s = 1. - t;
            let value = s * s * ((1. + 2. * t) * y as f32 + t * m0)
                + t * t * ((1. + 2. * s) * v as f32 - s * m1);
            table[j as usize] = value.round() as u8;
        }
    }
    table
}

impl Filter {
    fn command(&self) -> EditCommand {
        match self {
            Self::Levels { .. } => EditCommand::BrightnessContrast,
            Self::Hsl { .. } => EditCommand::HueSaturation,
            Self::Curves(_) => EditCommand::ColorCurve,
        }
    }

    // Build lookup tables once per edit, using the same mapping for preview and apply.
    fn mapper(&self) -> impl Fn([u8; 4]) -> [u8; 4] + '_ {
        let tables = match self {
            Self::Levels {
                brightness,
                contrast,
            } => {
                let c = *contrast as f32 / 100.;
                let gain = if c > 0. {
                    1. / (1. - c).max(0.001)
                } else {
                    1. + c
                };
                let table: Table = std::array::from_fn(|i| {
                    let value = ((i as f32 / 255. - 0.5) * gain + 0.5).clamp(0., 1.);
                    byte(shift(value, *brightness))
                });
                [table; 3]
            }
            Self::Curves(curves) => {
                let rgb = curve_table(&curves[0]);
                std::array::from_fn(|i| {
                    let channel = curve_table(&curves[i + 1]);
                    rgb.map(|v| channel[v as usize])
                })
            }
            Self::Hsl { .. } => [[0; 256]; 3],
        };
        move |px @ [r, g, b, a]| {
            if a == 0 {
                return px;
            }
            let [r, g, b] = match *self {
                Self::Hsl {
                    hue,
                    saturation,
                    lightness,
                } => hsl([r, g, b], hue, saturation, lightness),
                _ => [
                    tables[0][r as usize],
                    tables[1][g as usize],
                    tables[2][b as usize],
                ],
            };
            [r, g, b, a]
        }
    }
}

impl Adjustment {
    pub(super) fn new(command: EditCommand) -> Self {
        let filter = match command {
            EditCommand::BrightnessContrast => Filter::Levels {
                brightness: 0,
                contrast: 0,
            },
            EditCommand::HueSaturation => Filter::Hsl {
                hue: 0,
                saturation: 0,
                lightness: 0,
            },
            EditCommand::ColorCurve => Filter::Curves(std::array::from_fn(|_| DIAGONAL.to_vec())),
            _ => unreachable!(),
        };
        Self {
            filter,
            channel: 0,
            point: 0,
            preview: true,
        }
    }

    pub(super) fn changed(&self) -> bool {
        match &self.filter {
            Filter::Levels {
                brightness,
                contrast,
            } => *brightness != 0 || *contrast != 0,
            Filter::Hsl {
                hue,
                saturation,
                lightness,
            } => *hue != 0 || *saturation != 0 || *lightness != 0,
            Filter::Curves(curves) => curves.iter().any(|c| *c != DIAGONAL),
        }
    }

    fn controls(&mut self, ui: &mut Ui) {
        ui.spacing_mut().slider_width = 152.;
        if !matches!(self.filter, Filter::Curves(_)) {
            ui.spacing_mut().interact_size.x = 72.;
        }
        match &mut self.filter {
            Filter::Levels {
                brightness,
                contrast,
            } => {
                pixel::slider(ui, brightness, -100., 100., tr("Brillo"), "%");
                pixel::slider(ui, contrast, -100., 100., tr("Contraste"), "%");
            }
            Filter::Hsl {
                hue,
                saturation,
                lightness,
            } => {
                pixel::slider(ui, hue, -180., 180., tr("Tono"), "°");
                pixel::slider(ui, saturation, -100., 100., tr("Saturación"), "%");
                pixel::slider(ui, lightness, -100., 100., tr("Luminosidad"), "%");
            }
            Filter::Curves(curves) => {
                ui.horizontal(|ui| {
                    for (i, label) in ["RGB", tr("Rojo"), tr("Verde"), tr("Azul")]
                        .iter()
                        .enumerate()
                    {
                        if ui.selectable_value(&mut self.channel, i, *label).changed() {
                            self.point = 0;
                        }
                    }
                });
                curve_editor(ui, &mut curves[self.channel], &mut self.point);
            }
        }
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        editor: &mut Editor,
        canvas: &settings::CanvasPrefs,
    ) -> bool {
        let command = self.filter.command();
        let previous = self.filter.clone();
        let was_visible = self.preview && self.changed();
        let curves = matches!(self.filter, Filter::Curves(_));
        let side = if curves { 230. } else { 168. };
        ui.set_width(side + 384.);
        ui.heading(settings::label(command.index()).trim_end_matches('…'));
        ui.separator();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(side);
                let (area, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
                let frame = editor.cell(editor.frame);
                let size = vec2(frame.w as f32, frame.h as f32);
                let scale = (side - 8.) / size.max_elem();
                let rect = Rect::from_center_size(area.center(), size * scale);
                pixel::bevel(ui.painter(), area, false, false);
                checker(ui.painter(), area.shrink(4.), area.min, canvas);
                ui.painter()
                    .image(editor.texture.id(), rect, editor.uv(frame), Color32::WHITE);
                ui.checkbox(&mut self.preview, tr("Vista previa"));
                if curves {
                    ui.add_space(6.);
                    ui.label(
                        RichText::new(tr(
                            "Clic para añadir.\nArrastra para mover.\nClic derecho para quitar.",
                        ))
                        .size(pixel::TYPE),
                    );
                }
            });
            ui.add_space(8.);
            ui.vertical(|ui| {
                ui.set_width(360.);
                let scope = if editor.tools.mask.is_empty() {
                    tr("Capa activa")
                } else {
                    tr("Selección activa")
                };
                ui.label(format!(
                    "{scope}  ·  {} {}",
                    tr("Fotograma"),
                    editor.frame + 1
                ));
                if !curves {
                    ui.add_space(12.);
                }
                self.controls(ui);
            });
        });
        ui.separator();
        let mut apply = false;
        let mut cancel = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.changed(), Button::new(tr("Restablecer")))
                .clicked()
            {
                let preview = self.preview;
                *self = Self::new(command);
                self.preview = preview;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_enabled_ui(self.changed(), |ui| {
                    apply = action(ui, tr("Aplicar").into())
                });
                cancel |= ui.button(tr("Cancelar")).clicked();
            });
        });
        if apply && !cancel {
            editor.filter_pixels(self.filter.mapper());
            return true;
        }
        let visible = self.preview && self.changed() && !cancel;
        if was_visible != visible || (visible && previous != self.filter) {
            editor.preview_adjustment(visible.then_some(&self.filter));
        }
        cancel
    }
}

impl Editor {
    // Recompose just the active frame from the original layer values. Only the
    // display texture changes, so previews never alter the saved image or undo stack.
    fn adjusted_frame(&self, filter: Option<&Filter>) -> RgbaImage {
        let c = self.cell(self.frame);
        let layer = &self.stack.layers[self.stack.active];
        let map = filter.map(Filter::mapper);
        RgbaImage::from_fn(c.w, c.h, |x, y| {
            let (sx, sy) = (c.x + x, c.y + y);
            if let Some(map) = &map {
                if self.tools.allows(x / self.step, y / self.step) {
                    let k = ((sy * self.stack.w + sx) * 4) as usize;
                    let px = layer.bytes[k..k + 4].try_into().unwrap();
                    let edited = map(px);
                    if edited != px {
                        return image::Rgba(self.stack.preview(sx, sy, edited));
                    }
                }
            }
            self.flat[(sx, sy)]
        })
    }

    fn preview_adjustment(&mut self, filter: Option<&Filter>) {
        let c = self.cell(self.frame);
        let frame = self.adjusted_frame(filter);
        self.texture.set_partial(
            [c.x as usize, c.y as usize],
            library::image_data(&frame),
            TextureOptions::NEAREST,
        );
    }
}

fn point_range(points: &[Point], i: usize) -> std::ops::RangeInclusive<u8> {
    if i == 0 {
        0..=0
    } else if i == points.len() - 1 {
        255..=255
    } else {
        points[i - 1][0] + 1..=points[i + 1][0] - 1
    }
}

fn curve_editor(ui: &mut Ui, points: &mut Vec<Point>, selected: &mut usize) {
    let (area, hit) =
        ui.allocate_exact_size(vec2(ui.available_width(), 216.), Sense::click_and_drag());
    let graph = area.shrink(10.);
    let screen = |[x, y]: Point| {
        graph.left_bottom()
            + vec2(
                graph.width() * x as f32 / 255.,
                -graph.height() * y as f32 / 255.,
            )
    };
    let near = |pos: Pos2| {
        points
            .iter()
            .enumerate()
            .map(|(i, p)| (i, screen(*p).distance(pos)))
            .filter(|(_, d)| *d <= 10.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    };
    if let Some(pos) = hit.interact_pointer_pos() {
        let x = byte((pos.x - graph.left()) / graph.width());
        let y = byte((graph.bottom() - pos.y) / graph.height());
        if hit.secondary_clicked() {
            if let Some(i) = near(pos).filter(|&i| i > 0 && i + 1 < points.len()) {
                points.remove(i);
                *selected = i - 1;
            }
        } else if hit.clicked()
            || (hit.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()))
        {
            *selected =
                near(pos).unwrap_or_else(|| match points.binary_search_by_key(&x, |p| p[0]) {
                    Ok(i) => {
                        points[i][1] = y;
                        i
                    }
                    Err(i) => {
                        points.insert(i, [x, y]);
                        i
                    }
                });
        } else if hit.dragged_by(PointerButton::Primary)
            || hit.drag_stopped_by(PointerButton::Primary)
        {
            let range = point_range(points, *selected);
            points[*selected] = [x.clamp(*range.start(), *range.end()), y];
        }
    }
    hit.on_hover_cursor(CursorIcon::Crosshair);
    let range = point_range(points, *selected);
    ui.horizontal(|ui| {
        ui.label(tr("Entrada"));
        ui.add_enabled(
            range.start() != range.end(),
            DragValue::new(&mut points[*selected][0]).range(range),
        );
        ui.label(tr("Salida"));
        ui.add(DragValue::new(&mut points[*selected][1]).range(0..=255));
        if ui
            .add_enabled(
                *selected > 0 && *selected + 1 < points.len(),
                Button::new(tr("Quitar")),
            )
            .clicked()
        {
            points.remove(*selected);
            *selected -= 1;
        }
    });
    let paint = ui.painter();
    let v = ui.visuals();
    let grid = v.text_color().gamma_multiply(0.22);
    let accent = pixel::legible(v.hyperlink_color, v.extreme_bg_color);
    paint.rect_filled(area, 0., v.extreme_bg_color);
    for n in 0..=4 {
        let p = graph.min + graph.size() * (n as f32 / 4.);
        paint.vline(p.x, graph.y_range(), Stroke::new(1f32, grid));
        paint.hline(graph.x_range(), p.y, Stroke::new(1f32, grid));
    }
    paint.line_segment(
        [graph.left_bottom(), graph.right_top()],
        Stroke::new(1f32, grid),
    );
    let line = curve_table(points)
        .into_iter()
        .enumerate()
        .map(|(x, y)| screen([x as u8, y]))
        .collect();
    paint.add(Shape::line(line, Stroke::new(2f32, accent)));
    for (i, &point) in points.iter().enumerate() {
        let r = Rect::from_center_size(
            screen(point).round(),
            Vec2::splat(if i == *selected { 14. } else { 10. }),
        );
        paint.rect_filled(r, 0., v.text_color());
        paint.rect_filled(
            r.shrink(2.),
            0.,
            if i == *selected {
                v.hyperlink_color
            } else {
                v.window_fill
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use EditCommand::{BrightnessContrast, ColorCurve, HueSaturation};

    #[test]
    fn color_mappings() {
        for cmd in [BrightnessContrast, HueSaturation, ColorCurve] {
            let adjustment = Adjustment::new(cmd);
            assert!(!adjustment.changed());
            let map = adjustment.filter.mapper();
            for i in 0..=255 {
                let px = [i, 255 - i, 50, 141];
                assert_eq!(map(px), px);
            }
        }
        let levels = |brightness, contrast| {
            Filter::Levels {
                brightness,
                contrast,
            }
            .mapper()([0, 65, 201, 135])
        };
        assert_eq!(levels(100, 0), [255, 255, 255, 135]);
        assert_eq!(levels(-100, 0), [0, 0, 0, 135]);
        assert_eq!(levels(0, 100), [0, 0, 255, 135]);
        assert_eq!(levels(0, -100), [128, 128, 128, 135]);
        assert_eq!(hsl([255, 0, 0], 120, 0, 0), [0, 255, 0]);
        assert_eq!(hsl([255, 0, 0], -120, 0, 0), [0, 0, 255]);
        assert_eq!(hsl([255, 0, 0], 0, -100, 0), [128; 3]);
        assert_eq!(hsl([43; 3], 100, 75, 0), [43; 3]);
        assert_eq!(hsl([50, 90, 200], 20, -50, 100), [255; 3]);
        let table = curve_table(&[[0, 30], [75, 240], [162, 45], [255, 215]]);
        assert_eq!(
            [table[0], table[75], table[162], table[255]],
            [30, 240, 45, 215]
        );
        assert!(table[..=75].is_sorted());
        assert!(table[75..=162].windows(2).all(|w| w[0] >= w[1]));
        assert!(table[162..].is_sorted());
        let filter = Filter::Curves([
            vec![[0, 255], [255, 0]],
            vec![[0, 0], [155, 70], [255, 255]],
            DIAGONAL.to_vec(),
            DIAGONAL.to_vec(),
        ]);
        assert_eq!(filter.mapper()([100, 30, 120, 73]), [70, 225, 135, 73]);
        assert_eq!(filter.mapper()([100, 30, 120, 0]), [100, 30, 120, 0]);
    }

    fn fixture(ctx: &Context) -> Editor {
        let dir = std::env::temp_dir().join(format!("ts-adjustments-{}", std::process::id()));
        let lib = Library::new(
            dir.join("pack"),
            dir.join("src"),
            dir.join("data"),
            ctx.clone(),
        );
        let mut editor = Editor::open(&lib, ICON.into(), ctx).unwrap();
        editor.key = "test.xnb".into();
        editor.stack = Stack::new(RgbaImage::from_pixel(8, 4, image::Rgba([220, 80, 20, 190])));
        editor
            .stack
            .layers
            .push(Layer::new("Arriba", [35, 60, 80, 84].repeat(32)));
        editor.layout = (4, 4, 2);
        editor.frame = 1;
        editor.step = 2;
        std::sync::Arc::make_mut(&mut editor.tools.mask).insert((1, 0));
        editor.refresh();
        editor.dirty = false;
        editor
    }

    #[test]
    fn preview_respects_selection_layer_frame_and_undo() {
        let mut e = fixture(&Context::default());
        let original = e.stack.clone();
        let before = e.adjusted_frame(None);
        let filter = Filter::Hsl {
            hue: 90,
            saturation: -20,
            lightness: 15,
        };
        let preview = e.adjusted_frame(Some(&filter));
        e.preview_adjustment(Some(&filter));
        e.preview_adjustment(None);
        assert!(e.stack == original && e.undo.is_empty() && !e.dirty);
        assert_eq!(e.adjusted_frame(None), before);
        e.filter_pixels(filter.mapper());
        assert_eq!(e.adjusted_frame(None), preview);
        assert_eq!(e.undo.len(), 1);
        assert!(e.stack.layers[1] == original.layers[1]);
        for y in 0..4 {
            for x in 0..8 {
                assert_eq!(e.flat[(x, y)] != before[(x % 4, y)], x >= 6 && y < 2);
            }
        }
        e.history(false);
        assert!(e.stack == original);
        e.stack.layers[0].locked = true;
        for cmd in [BrightnessContrast, HueSaturation, ColorCurve] {
            assert!(!e.can_run(cmd));
        }
    }

    #[test]
    fn curve_dialog_interaction() {
        let ctx = Context::default();
        let _app = App::new(&ctx);
        let mut e = fixture(&ctx);
        let prefs = Settings::default();
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(960., 640.));
        let frame = |e: &mut Editor, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    e.command_dialog(ctx, &prefs.canvas);
                },
            )
        };
        let click = |pos, button, pressed| Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let locate = |output: &FullOutput, text: &str| {
            output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.job.text == text => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Falta {text}"))
        };
        let left = PointerButton::Primary;
        for command in [BrightnessContrast, HueSaturation, ColorCurve] {
            e.run_command(command).unwrap();
            frame(&mut e, vec![]);
            let out = frame(&mut e, vec![]);
            let apply = locate(&out, "Aplicar");
            let cancel = locate(&out, "Cancelar");
            assert!(screen.contains(apply) && screen.contains(cancel));
            assert!(cancel.x < apply.x);
            if command != ColorCurve {
                let slider = locate(
                    &out,
                    if command == BrightnessContrast {
                        "Brillo"
                    } else {
                        "Tono"
                    },
                ) - vec2(136., 0.);
                frame(
                    &mut e,
                    vec![Event::PointerMoved(slider), click(slider, left, true)],
                );
                frame(&mut e, vec![click(slider, left, false)]);
                assert!(
                    matches!(&e.edit_dialog, Some(commands::Dialog::Adjustment(a)) if a.changed())
                );
                assert!(!e.dirty && e.undo.is_empty());
                frame(
                    &mut e,
                    vec![Event::PointerMoved(cancel), click(cancel, left, true)],
                );
                let closed = frame(&mut e, vec![click(cancel, left, false)]);
                assert!(!e.has_command_dialog() && !e.dirty && e.undo.is_empty());
                assert!(closed
                    .textures_delta
                    .set
                    .iter()
                    .any(|(id, delta)| { *id == e.texture.id() && delta.pos == Some([4, 0]) }));
                continue;
            }
            let center = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Path(p) if p.points.len() == 256 => Some(p.points[128]),
                    _ => None,
                })
                .unwrap();
            let dest = center - vec2(20., 40.);
            frame(
                &mut e,
                vec![Event::PointerMoved(center), click(center, left, true)],
            );
            frame(&mut e, vec![Event::PointerMoved(dest)]);
            frame(&mut e, vec![click(dest, left, false)]);
            assert!(!e.dirty && e.undo.is_empty());
            let Some(commands::Dialog::Adjustment(Adjustment {
                filter: Filter::Curves(c),
                ..
            })) = &e.edit_dialog
            else {
                panic!()
            };
            assert_eq!(c[0].len(), 3);
            assert!(c[0][1][0] < 128 && c[0][1][1] > 128);
            frame(
                &mut e,
                vec![Event::PointerMoved(apply), click(apply, left, true)],
            );
            frame(&mut e, vec![click(apply, left, false)]);
            assert!(!e.has_command_dialog() && e.dirty && e.undo.len() == 1);
        }
    }
}
