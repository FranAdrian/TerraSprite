use super::*;
use egui::emath::GuiRounding;
// Style individual destructive actions without changing menu layout or widget IDs.
pub fn command_button(
    ui: &mut Ui,
    enabled: bool,
    destructive: bool,
    button: Button<'_>,
) -> Response {
    if !enabled || !destructive {
        return ui.add_enabled(enabled, button);
    }
    let saved = ui.style().clone();
    let v = ui.visuals_mut();
    v.override_text_color = None;
    for state in [&mut v.widgets.hovered, &mut v.widgets.active] {
        state.bg_fill = projects::DELETE_HOVER;
        state.weak_bg_fill = projects::DELETE_HOVER;
        state.bg_stroke.color = projects::DELETE_HOVER;
        state.fg_stroke.color = Color32::WHITE;
    }
    let hit = ui.add(button);
    ui.set_style(saved);
    hit
}

pub fn destructive(ui: &mut Ui, label: &str) -> Response {
    command_button(ui, true, true, Button::new(label))
}

#[test]
fn destructive_hover_is_scoped_to_enabled_actions() {
    let ctx = Context::default();
    for theme in [Visuals::light(), Visuals::dark()] {
        ctx.set_visuals(theme);
        let mut center = Pos2::ZERO;
        let mut frame = |pos, enabled, danger| {
            let out = ctx.run(
                RawInput {
                    events: vec![Event::PointerMoved(pos)],
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        let original = ui.visuals().widgets.hovered.weak_bg_fill;
                        center = command_button(ui, enabled, danger, Button::new("Eliminar"))
                            .rect
                            .center();
                        assert_eq!(original, ui.visuals().widgets.hovered.weak_bg_fill);
                    });
                },
            );
            let red = out
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, Shape::Rect(r) if r.fill == projects::DELETE_HOVER));
            (center, red)
        };
        let (p, idle) = frame(Pos2::ZERO, true, true);
        assert!(!idle);
        assert!(frame(p, true, true).1);
        assert!(!frame(p, true, false).1);
        assert!(!frame(p, false, true).1);
    }
}

pub fn dialog_title(ui: &mut Ui, title: impl Into<RichText>) -> bool {
    ui.horizontal(|ui| {
        ui.heading(title);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.button("×")
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(tr("Cerrar"))
                .clicked()
        })
        .inner
    })
    .inner
}

pub const FONT: &[u8] = include_bytes!("../fonts/TerraSpriteUI.ttf");
pub const UNIT: f32 = 2.;
// The UI font has ten rows per em, one logical pixel per row.
pub const TYPE: f32 = UNIT * 10.;
pub const ICON: &str = "icon.png";

// Windows sends a repaint on focus gain. Decorative animation timers should
// not keep waking the renderer while another application owns the desktop.
pub fn animate_after(ctx: &Context, seconds: f64) {
    if ctx.input(|i| i.focused && i.viewport().minimized != Some(true)) {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(seconds));
    }
}

pub fn emblem() -> RgbaImage {
    image::load_from_memory(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/TerraSpriteLogo.png"
    )))
    .expect("Logo de TerraSprite")
    .into_rgba8()
}
// A single outline lets stylize cut the four corners without exposing the
// intermediate highlight and shadow pixels of a button bevel.
pub fn card(p: &Painter, r: Rect, hover: bool) {
    let style = p.ctx().style();
    let v = &style.visuals;
    let fill = if hover {
        v.widgets.hovered.bg_fill
    } else {
        v.window_fill
    };
    let border = if v.dark_mode {
        v.extreme_bg_color
    } else {
        v.text_color()
    };
    p.rect(r, 0., fill, Stroke::new(UNIT, border), StrokeKind::Inside);
}

pub fn bevel(p: &Painter, r: Rect, selected: bool, hover: bool) -> Color32 {
    let style = p.ctx().style();
    let v = &style.visuals;
    let accent = v.hyperlink_color;
    let light = if selected { accent } else { v.window_fill }.lerp_to_gamma(Color32::WHITE, 0.26);
    let dark = if v.dark_mode {
        v.extreme_bg_color
    } else {
        v.text_color()
    };
    p.rect_filled(r, 0., dark);
    p.rect_filled(r.shrink(2.), 0., light);
    p.rect_filled(
        Rect::from_min_max(r.min + vec2(4., 4.), r.max - vec2(2., 2.)),
        0.,
        if selected {
            accent.gamma_multiply(0.65)
        } else {
            v.panel_fill
        },
    );
    let fill = if selected {
        accent
    } else if hover {
        v.widgets.hovered.bg_fill
    } else {
        v.window_fill
    };
    p.rect_filled(r.shrink(4.), 0., fill);
    fill
}
fn draw_key(ui: &Ui, face: Rect, icon: &str, caption: &str, on: bool, hover: bool, pressed: bool) {
    let v = ui.visuals();
    let fill = if on {
        v.hyperlink_color
    } else if hover {
        v.widgets.hovered.bg_fill
    } else {
        v.window_fill.lerp_to_gamma(v.text_color(), 0.20)
    };
    let light = fill.lerp_to_gamma(Color32::WHITE, 0.8);
    let shade = fill.lerp_to_gamma(Color32::BLACK, 0.38);
    let down = on || pressed;
    let p = ui.painter();
    p.rect_filled(face, 0., if down { shade } else { light });
    p.rect_filled(
        Rect::from_min_max(face.min + vec2(2., 2.), face.max),
        0.,
        if down { light } else { shade },
    );
    p.rect_filled(face.shrink(2.), 0., fill);
    let mut center = face.center() + vec2(1., if down { UNIT } else { 0. });
    let fg = if on {
        v.extreme_bg_color
    } else {
        v.text_color()
    };
    if !caption.is_empty() {
        let icon_slot = icons::point_size(ui.ctx(), icon).x.max(24.) + 8.;
        center.x = face.left() + icon_slot * 0.5;
        p.with_clip_rect(face).text(
            center + vec2(icon_slot * 0.5, 0.),
            Align2::LEFT_CENTER,
            caption,
            FontId::proportional(TYPE),
            fg,
        );
    }
    if !icon.is_empty() {
        let mut painter = p.with_clip_rect(face);
        if !ui.is_enabled() && painter.is_visible() {
            // Match the faded key face once, without a second fade from egui.
            painter.set_fade_to_color(None);
            icons::draw_disabled(&painter, icon, center, face, v.gray_out(fill), fg);
        } else {
            icons::draw_in(&painter, icon, center, face, fg);
        }
    }
}

// Allocate a single row so wrapping never splits a related group of controls.
pub fn icon_strip<const N: usize>(
    ui: &mut Ui,
    buttons: [(&str, impl AsRef<str>, f32, bool); N],
) -> [Response; N] {
    strip(ui, buttons, [""; N], 34.)
}

pub fn compact_icon_strip<const N: usize>(
    ui: &mut Ui,
    buttons: [(&str, impl AsRef<str>, f32, bool); N],
) -> [Response; N] {
    strip(ui, buttons, [""; N], 30.)
}

pub fn labeled_strip<const N: usize>(
    ui: &mut Ui,
    buttons: [(&str, &str, bool); N],
) -> [Response; N] {
    let captions = buttons.map(|(_, caption, _)| caption);
    let buttons = buttons.map(|(icon, caption, on)| {
        let text = ui.painter().layout_no_wrap(
            caption.to_owned(),
            FontId::proportional(TYPE),
            ui.visuals().text_color(),
        );
        let width = icons::point_size(ui.ctx(), icon).x.max(24.) + text.size().x + 16.;
        (icon, caption, width, on)
    });
    strip(ui, buttons, captions, 34.)
}

fn strip<const N: usize>(
    ui: &mut Ui,
    buttons: [(&str, impl AsRef<str>, f32, bool); N],
    captions: [&str; N],
    mut height: f32,
) -> [Response; N] {
    // A custom 16×16 PNG can use all its rows. Grow the key before drawing
    // instead of reducing just that icon's pixel size.
    let mut buttons = buttons;
    for (name, _, width, _) in &mut buttons {
        // Dynamic brush tips paint their own pixel mask in the allocated key.
        if name.is_empty() {
            continue;
        }
        let size = icons::point_size(ui.ctx(), name);
        *width = width.max(size.x + 6.);
        height = height.max(size.y + 8.);
    }
    let width = buttons.iter().map(|b| b.2).sum();
    let (id, strip) = ui.allocate_space(vec2(width, height));
    let mut x = strip.left();
    let border = if ui.visuals().dark_mode {
        ui.visuals().extreme_bg_color
    } else {
        ui.visuals().text_color()
    };
    ui.painter().rect_filled(strip, 0., border);
    std::array::from_fn(|index| {
        let (icon, label, width, on) = &buttons[index];
        let bounds = Rect::from_min_size(pos2(x, strip.top()), vec2(*width, strip.height()));
        x += *width;
        let hit = ui
            .interact(bounds, id.with(index), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        hit.widget_info(|| {
            WidgetInfo::selected(WidgetType::Button, ui.is_enabled(), *on, label.as_ref())
        });
        let face = Rect::from_min_max(
            bounds.min + vec2(2., 2.),
            bounds.max - vec2(if index + 1 == N { 2. } else { 0. }, 4.),
        );
        draw_key(
            ui,
            face,
            icon,
            captions[index],
            *on,
            hit.hovered() || hit.has_focus(),
            hit.is_pointer_button_down_on(),
        );
        if hit.clicked() {
            ui.ctx().request_repaint();
        }
        if captions[index].is_empty() {
            hit.on_hover_text(label.as_ref())
        } else {
            hit
        }
    })
}

pub fn ctrl_wheel_steps(ctx: &Context) -> i32 {
    ctx.input(|input| {
        input
            .events
            .iter()
            .filter_map(|event| {
                let Event::MouseWheel {
                    unit,
                    delta,
                    modifiers,
                } = event
                else {
                    return None;
                };
                if !(modifiers.ctrl || input.modifiers.ctrl) || delta.y == 0. {
                    return None;
                }
                let count = match unit {
                    MouseWheelUnit::Line => delta.y.abs().round().max(1.),
                    _ => 1.,
                };
                Some((delta.y.signum() * count) as i32)
            })
            .sum::<i32>()
    })
}

pub fn zoom_steps(ui: &Ui, rect: Rect) -> i32 {
    if !ui.rect_contains_pointer(rect) || !ui.is_enabled() || ui.input(|i| i.pointer.any_down()) {
        return 0;
    }
    let steps = ctrl_wheel_steps(ui.ctx());
    if steps != 0 {
        ui.input_mut(|i| {
            i.raw_scroll_delta.y = 0.;
            i.smooth_scroll_delta.y = 0.;
        });
        ui.ctx().request_repaint();
    }
    steps
}

pub fn tool_side(ctx: &Context, icon: &str) -> f32 {
    (icons::point_size(ctx, icon).max_elem() + 4.).max(30.)
}
pub fn tool(ui: &mut Ui, icon: &str, active: bool, label: &str) -> bool {
    let side = tool_side(ui.ctx(), icon);
    let (r, res) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    bevel(ui.painter(), r, active, res.hovered());
    icons::draw_in(
        ui.painter(),
        icon,
        r.center() + vec2(0., if icon == "tools/wand" { UNIT } else { 0. }),
        r,
        if active {
            ui.visuals().extreme_bg_color
        } else {
            ui.visuals().text_color()
        },
    );
    res.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label)
        .clicked()
}
pub fn color_button(ui: &mut Ui, color: &mut [u8; 4]) {
    let [r, g, b, a] = *color;
    let hit = ui.add(
        Button::new("")
            .min_size(vec2(48., 24.))
            .fill(Color32::from_rgba_unmultiplied(r, g, b, a)),
    );
    let id = hit.id.with("color-options");
    if hit.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    egui::popup::popup_above_or_below_widget(
        ui,
        id,
        &hit,
        AboveOrBelow::Below,
        egui::popup::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_width(260.);
            let mut hue = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or_default();
            picker(ui, color, &mut hue);
            let mut rgb = [color[0], color[1], color[2]];
            channels(ui, &mut rgb, &mut hue);
            color[..3].copy_from_slice(&rgb);
            ui.data_mut(|d| d.insert_temp(id, hue));
        },
    );
}

pub fn channels(ui: &mut Ui, rgb: &mut [u8; 3], hue: &mut f32) {
    use egui::ecolor::Hsva;
    let id = ui.make_persistent_id("hsv-tab");
    let mut hsv = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    ui.horizontal(|ui| {
        ui.selectable_value(&mut hsv, false, "RGB");
        ui.selectable_value(&mut hsv, true, "HSV");
    });
    ui.data_mut(|d| d.insert_temp(id, hsv));
    let h = Hsva::from_srgb(*rgb);
    let saturation_id = id.with("saturation");
    let sat = if h.v == 0. {
        ui.data(|d| d.get_temp::<f32>(saturation_id)).unwrap_or(0.)
    } else {
        h.s
    };
    let mut values = if hsv {
        [*hue * 360., sat * 100., h.v * 100.]
    } else {
        rgb.map(f32::from)
    };
    for index in 0..3 {
        let max = if !hsv {
            255.
        } else if index == 0 {
            360.
        } else {
            100.
        };
        let convert = |v: [f32; 3]| {
            if hsv {
                Hsva::new(v[0] / 360., v[1] / 100., v[2] / 100., 1.).to_srgb()
            } else {
                v.map(|x| x as u8)
            }
        };
        let old = values[index];
        ui.horizontal(|ui| {
            ui.label(if hsv {
                ["H", "S", "V"][index]
            } else {
                ["R", "G", "B"][index]
            });
            let (r, hit) =
                ui.allocate_exact_size(vec2(track_width(ui, ""), 22.), Sense::click_and_drag());
            if let Some(p) = hit.interact_pointer_pos() {
                values[index] = (((p.x - r.left()) / r.width()).clamp(0., 1.) * max).round();
            }
            slider_number(ui, &mut values[index], 0., max as f64, "");
            let p = ui.painter();
            let track = r.shrink2(vec2(0., 4.));
            let n = (track.width() / UNIT).ceil() as usize;
            for i in 0..n {
                let mut v = values;
                v[index] = max * i as f32 / (n - 1) as f32;
                if hsv && index == 0 {
                    v[1] = 100.;
                    v[2] = 100.;
                }
                let [red, g, b] = convert(v);
                p.rect_filled(
                    Rect::from_min_size(
                        track.min + vec2(i as f32 * UNIT, 0.),
                        vec2(UNIT, track.height()),
                    ),
                    0.,
                    Color32::from_rgb(red, g, b),
                );
            }
            let x = r.left() + (r.width() * values[index] / max).round();
            color_handle(p, pos2(x, r.center().y));
        });
        if old != values[index] {
            *rgb = convert(values);
            if hsv {
                *hue = values[0] / 360.;
                ui.data_mut(|d| d.insert_temp(saturation_id, values[1] / 100.));
            } else {
                let h = Hsva::from_srgb(*rgb);
                if h.s > 0. {
                    *hue = h.h;
                }
            }
            ui.ctx().request_repaint();
        }
    }
}

pub fn rgb_picker(ui: &mut Ui, rgb: &mut [u8; 3], hue: &mut f32) {
    use egui::ecolor::Hsva;
    let mut hsv = Hsva::from_srgb(*rgb);
    if hsv.s > 0. && hsv.v > 0. {
        *hue = hsv.h
    }
    let width = (ui.available_width() / 4.).floor().max(2.) * 4.;
    let rows = ((ui.clip_rect().height() - 156.) / 4.)
        .floor()
        .clamp(12., 32.) as usize;
    let height = rows as f32 * 4.;
    let (field, sv) = ui.allocate_exact_size(vec2(width, height), Sense::click_and_drag());
    let (bar, h) = ui.allocate_exact_size(vec2(width, 20.), Sense::click_and_drag());
    let mut change = false;
    if let Some(p) = h.interact_pointer_pos() {
        *hue = ((p.x - bar.left()) / width).clamp(0., 1.);
        change = true;
    }
    hsv.h = *hue;
    if let Some(p) = sv.interact_pointer_pos() {
        hsv.s = ((p.x - field.left()) / width).clamp(0., 1.);
        hsv.v = (1. - (p.y - field.top()) / field.height())
            .clamp(0., 1.)
            .powi(2);
        change = true;
    }
    if change {
        *rgb = hsv.to_srgb();
    }
    let paint = ui.painter();
    for x in 0..(width / 4.) as usize {
        let t = x as f32 * 4. / (width - 4.);
        paint.rect_filled(
            Rect::from_min_size(bar.min + vec2(x as f32 * 4., 0.), vec2(4., 20.)),
            0.,
            Color32::from(Hsva::new(t, 1., 1., 1.)),
        );
        for y in 0..rows {
            paint.rect_filled(
                Rect::from_min_size(field.min + vec2(x as f32, y as f32) * 4., Vec2::splat(4.)),
                0.,
                Color32::from(Hsva::new(
                    *hue,
                    t,
                    (1. - y as f32 / (rows - 1) as f32).powi(2),
                    1.,
                )),
            );
        }
    }
    color_marker(
        paint,
        Rect::from_center_size(
            field.min + vec2(hsv.s * width, (1. - hsv.v.sqrt()) * height),
            Vec2::splat(10.),
        ),
    );
    color_handle(paint, bar.left_center() + vec2(*hue * width, 0.));
}
fn color_handle(p: &Painter, center: Pos2) {
    color_marker(p, Rect::from_center_size(center, vec2(6., 20.)));
}
fn color_marker(p: &Painter, r: Rect) {
    p.rect_stroke(
        r,
        0.,
        Stroke::new(UNIT, Color32::BLACK),
        StrokeKind::Outside,
    );
    p.rect_stroke(r, 0., Stroke::new(UNIT, Color32::WHITE), StrokeKind::Inside);
}

pub fn picker(ui: &mut Ui, ink: &mut [u8; 4], hue: &mut f32) {
    let [r, g, b, _] = *ink;
    let mut rgb = [r, g, b];
    rgb_picker(ui, &mut rgb, hue);
    ink[..3].copy_from_slice(&rgb);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        ui.label(tr("Alfa"));
        ui.spacing_mut().slider_width = track_width(ui, "");
        slider(ui, &mut ink[3], 0., 255., "", "");
    });
}

// One logical pixel in the interface is two points.
fn cut(mesh: &mut Mesh, r: Rect, color: Color32) {
    if color == Color32::TRANSPARENT {
        return;
    }
    let unit = UNIT;
    mesh.add_colored_rect(
        Rect::from_min_max(r.min + vec2(unit, 0.), r.max - vec2(unit, 0.)),
        color,
    );
    for x in [r.left(), r.right() - unit] {
        mesh.add_colored_rect(
            Rect::from_min_size(pos2(x, r.top() + unit), vec2(unit, r.height() - 2. * unit)),
            color,
        );
    }
}
fn stylize(shape: &mut Shape, v: &Visuals, icons: &icons::IconTextures, ppp: f32, screen: Rect) {
    if let Shape::Vec(items) = shape {
        for item in items {
            stylize(item, v, icons, ppp, screen)
        }
        return;
    }
    let Shape::Rect(s) = shape else { return };
    if let Some(brush) = &s.brush {
        // egui image buttons use textured rectangles. Use the same unfeathered
        // quad as manually painted icons, leaving canvas and preview images alone.
        if let Some(info) = icons.get(&brush.fill_texture_id) {
            let rect = icons::icon_rect(s.rect.center(), info.size, ppp, s.rect);
            *shape = Shape::image(brush.fill_texture_id, rect, brush.uv, s.fill);
        }
        return;
    }
    if s.fill == Color32::TRANSPARENT {
        return;
    }
    let r = s.rect;
    // Full-width backgrounds must reach both edges of the native window.
    if s.stroke.is_empty() && r.left() <= screen.left() && r.right() >= screen.right() {
        return;
    }
    if r.width() < 8. || r.height() < 8. {
        return;
    }
    let bar = (r.width() <= 12. && r.height() > 24.) || (r.height() <= 12. && r.width() > 24.);
    if s.stroke.is_empty()
        && r.width() == r.height()
        && (s.fill == Color32::WHITE || s.fill == Color32::BLACK)
    {
        return;
    }
    if s.stroke.is_empty()
        && !bar
        && ![
            v.panel_fill,
            v.window_fill,
            v.extreme_bg_color,
            v.text_color(),
            v.hyperlink_color,
            v.selection.bg_fill,
            v.widgets.hovered.bg_fill,
        ]
        .contains(&s.fill)
    {
        return;
    }
    let mut mesh = Mesh::default();
    let r = r.round_to_pixels(ppp);
    let width = if s.stroke.width > 0. { UNIT } else { 0. };
    if width > 0. && r.width() >= 12. && r.height() >= 12. {
        let outer = match s.stroke_kind {
            StrokeKind::Outside => r.expand(width),
            StrokeKind::Middle => r.expand(width / 2.),
            StrokeKind::Inside => r,
        };
        let outer = outer.round_to_pixels(ppp);
        cut(&mut mesh, outer, s.stroke.color);
        cut(&mut mesh, outer.shrink(width), s.fill);
    } else {
        cut(&mut mesh, r, s.fill);
    }
    *shape = Shape::mesh(mesh);
}
fn luminance(color: Color32) -> f32 {
    let linear = |byte: u8| {
        let c = byte as f32 / 255.;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
}

pub fn legible(text: Color32, bg: Color32) -> Color32 {
    let a = luminance(text) + 0.05;
    let b = luminance(bg) + 0.05;
    if a.max(b) >= 4.5 * a.min(b) {
        text
    } else if b / 0.05 >= 1.05 / b {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

// Use the lowest opacity that keeps an inactive glyph distinguishable.
pub fn muted_icon(fg: Color32, bg: Color32) -> Color32 {
    let fg = legible(fg, bg);
    let base = luminance(bg) + 0.05;
    let (mut low, mut high) = (0_u8, 255_u8);
    while low < high {
        let mid = low + (high - low) / 2;
        let shown = luminance(bg.blend(fg.gamma_multiply_u8(mid))) + 0.05;
        if base.max(shown) >= 3.15 * base.min(shown) {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    fg.gamma_multiply_u8(high)
}

// Resolve the actual background after hover/selection has been painted.
// Only registered monochrome UI textures may be tinted.
fn contrast(
    shape: &mut Shape,
    clip: Rect,
    surfaces: &mut Vec<(Rect, Color32)>,
    icons: &icons::IconTextures,
) {
    if matches!(shape, Shape::Mesh(_)) || matches!(shape,Shape::Rect(r) if r.brush.is_some()) {
        if !icons
            .get(&shape.texture_id())
            .is_some_and(|info| info.tintable)
        {
            return;
        }
        let bounds = shape.visual_bounding_rect().intersect(clip);
        if !bounds.is_positive() {
            return;
        }
        if let Some((_, bg)) = surfaces
            .iter()
            .rev()
            .find(|(r, _)| r.contains(bounds.center()))
        {
            match shape {
                Shape::Rect(r) => r.fill = legible(r.fill, *bg),
                Shape::Mesh(mesh) => {
                    if let Some(v) = mesh.vertices.first() {
                        // Translucent controls already account for their background.
                        if v.color.a() < 255 {
                            return;
                        }
                        let tint = legible(v.color, *bg);
                        if tint != v.color {
                            for v in &mut std::sync::Arc::make_mut(mesh).vertices {
                                v.color = tint;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        return;
    }
    match shape {
        Shape::Vec(items) => {
            for item in items {
                contrast(item, clip, surfaces, icons)
            }
        }
        Shape::Rect(rect)
            if rect.fill.a() == 255
                && rect.brush.is_none()
                && rect.rect.height() >= 12.
                && rect.rect.width() >= 10. =>
        {
            let r = rect.rect.intersect(clip);
            if r.is_positive() {
                surfaces.push((r, rect.fill));
            }
        }
        Shape::Text(t) => {
            let r = t.visual_bounding_rect().intersect(clip);
            if !r.is_positive() {
                return;
            }
            let Some((_, bg)) = surfaces
                .iter()
                .rev()
                .find(|(rect, _)| rect.contains(r.center()))
            else {
                return;
            };
            let color = t
                .override_text_color
                .or_else(|| t.galley.job.sections.first().map(|s| s.format.color))
                .unwrap_or(t.fallback_color);
            let color = if color == Color32::PLACEHOLDER {
                t.fallback_color
            } else {
                color
            };
            let target = legible(color, *bg);
            if target != color {
                t.override_text_color = Some(target);
            }
        }
        _ => {}
    }
}
pub fn auto_contrast(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::new("auto-contrast")))
        .unwrap_or(true)
}

/// Focus the main field once, when its dialog appears. Subsequent frames must
/// leave the caret and keyboard focus where the user placed them.
pub fn primary_field(ui: &mut Ui, edit: TextEdit<'_>) -> Response {
    let id = ui.make_persistent_id("primary-field");
    let opening = ui.ctx().read_response(id).is_none();
    let field = edit.id(id).show(ui);
    if opening {
        focus_field(&field.response, field.galley.job.text.chars().count());
    }
    text_cursor(field.response)
}

pub fn focus_field(field: &Response, length: usize) {
    field.request_focus();
    let mut state = TextEdit::load_state(&field.ctx, field.id).unwrap_or_default();
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(length),
        )));
    state.store(&field.ctx, field.id);
}

pub fn text_field(ui: &mut Ui, edit: TextEdit<'_>) -> Response {
    text_cursor(ui.add(edit))
}

// DragValue also uses TextEdit while typing. Only actual text fields (names,
// descriptions, search and hex codes) should change the system cursor.
fn text_cursor(response: Response) -> Response {
    if response.hovered() {
        response
            .ctx
            .data_mut(|data| data.insert_temp(Id::new("text-cursor"), true));
    }
    response
}

pub fn install(ctx: &Context) {
    ctx.on_end_pass(
        "pixel controls",
        std::sync::Arc::new(|ctx| {
            let text = ctx
                .data_mut(|d| d.remove_temp::<bool>(Id::new("text-cursor")))
                .unwrap_or(false);
            ctx.output_mut(|out| {
                out.cursor_icon = match out.cursor_icon {
                    CursorIcon::None | CursorIcon::PointingHand => out.cursor_icon,
                    CursorIcon::Text if text => CursorIcon::Text,
                    _ => CursorIcon::Default,
                };
            });
            let mut layers = ctx.memory(|m| m.layer_ids().collect::<Vec<_>>());
            if !layers.contains(&LayerId::background()) {
                layers.push(LayerId::background());
            }
            let style = ctx.style();
            let icons = icons::textures(ctx);
            let auto = auto_contrast(ctx);
            let ppp = ctx.pixels_per_point();
            let screen = ctx.screen_rect();
            ctx.graphics_mut(|g| {
                for id in layers {
                    if let Some(list) = g.get_mut(id) {
                        let mut surfaces = Vec::new();
                        for i in 0..list.next_idx().0 {
                            list.mutate_shape(egui::layers::ShapeIdx(i), |s| {
                                if auto {
                                    contrast(&mut s.shape, s.clip_rect, &mut surfaces, &icons);
                                }
                                stylize(&mut s.shape, &style.visuals, &icons, ppp, screen)
                            });
                        }
                    }
                }
            });
        }),
    );
}
pub fn checkbox(ui: &mut Ui, checked: &mut bool, label: &str) -> Response {
    let v = ui.visuals();
    let text =
        ui.painter()
            .layout_no_wrap(label.to_owned(), FontId::proportional(TYPE), v.text_color());
    let (rect, mut hit) = ui.allocate_exact_size(vec2(26. + text.size().x, 26.), Sense::click());
    hit = hit.on_hover_cursor(CursorIcon::PointingHand);
    if hit.clicked() {
        *checked = !*checked;
        hit.mark_changed();
    }
    hit.widget_info(|| {
        WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *checked, label)
    });
    let v = ui.visuals();
    let field = Rect::from_center_size(rect.left_center() + vec2(10., 0.), Vec2::splat(20.))
        .round_to_pixels(ui.ctx().pixels_per_point());
    let border = if hit.hovered() || hit.has_focus() {
        v.hyperlink_color
    } else {
        v.window_fill.lerp_to_gamma(v.text_color(), 0.58)
    };
    let mut mesh = Mesh::default();
    cut(&mut mesh, field, border);
    cut(&mut mesh, field.shrink(UNIT), v.window_fill);
    if *checked {
        let color = legible(v.hyperlink_color, v.window_fill);
        for (x, y) in [2., 3., 4., 3., 2., 1., 0.].into_iter().enumerate() {
            let origin = field.min + vec2(3., 4.) + vec2(x as f32, y) * UNIT;
            mesh.add_colored_rect(Rect::from_min_size(origin, vec2(UNIT, 2. * UNIT)), color);
        }
    }
    ui.painter().add(Shape::mesh(mesh));
    let pos = rect.left_center() + vec2(26., -text.size().y / 2.);
    ui.painter().galley(pos, text, v.text_color());
    hit
}

fn number_width(ui: &Ui, lo: f64, suffix: &str) -> f32 {
    let example = format!("{}888{suffix}", if lo < 0. { "−" } else { "" });
    let width = ui
        .painter()
        .layout_no_wrap(
            example,
            TextStyle::Monospace.resolve(ui.style()),
            Color32::WHITE,
        )
        .size()
        .x;
    (width + 2. * ui.spacing().button_padding.x + UNIT)
        .ceil()
        .max(42.)
}
pub fn track_width(ui: &Ui, suffix: &str) -> f32 {
    (ui.available_width() - ui.spacing().item_spacing.x - number_width(ui, 0., suffix)).max(28.)
}

fn slider_number<T: egui::emath::Numeric>(
    ui: &mut Ui,
    value: &mut T,
    lo: f64,
    hi: f64,
    suffix: &str,
) -> Response {
    // Keep DragValue's text entry and keyboard handling. During a drag use
    // physical motion so returning the cursor to its anchor never undoes a change.
    let mut field = *value;
    let old_width = ui.spacing().interact_size.x;
    ui.spacing_mut().interact_size.x = number_width(ui, lo, suffix);
    let mut hit = ui.add(
        DragValue::new(&mut field)
            .range(lo..=hi)
            .fixed_decimals(0)
            .suffix(suffix),
    );
    ui.spacing_mut().interact_size.x = old_width;
    let id = hit.id.with("slider-anchor");
    let focused = ui.input(|i| i.focused);
    if hit.dragged_by(PointerButton::Primary) && focused {
        let (anchor, mut precise) = ui
            .data(|d| d.get_temp::<(Pos2, f64)>(id))
            .filter(|_| !hit.drag_started())
            .unwrap_or_else(|| {
                (
                    ui.input(|i| i.pointer.press_origin())
                        .unwrap_or(hit.rect.center()),
                    value.to_f64(),
                )
            });
        let (delta, shift, pos) = ui.input(|i| {
            let pos = i.pointer.interact_pos().unwrap_or(anchor);
            (
                i.pointer
                    .motion()
                    .map_or(pos - anchor, |v| v / i.pixels_per_point()),
                i.modifiers.shift,
                pos,
            )
        });
        let speed = if T::INTEGRAL { 0.25 } else { 1. };
        precise = (precise + (delta.x - delta.y) as f64 * speed * if shift { 0.1 } else { 1. })
            .clamp(lo, hi);
        ui.data_mut(|d| d.insert_temp(id, (anchor, precise)));
        field = T::from_f64(precise.round());
        if pos.distance(anchor) > 0.5 {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::CursorPosition(anchor));
        }
        if value.to_f64() != field.to_f64() {
            hit.mark_changed();
            ui.ctx().request_repaint();
        }
    } else if let Some((anchor, _)) = ui.data_mut(|d| d.remove_temp::<(Pos2, f64)>(id)) {
        if focused && hit.drag_stopped() {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::CursorPosition(anchor));
        }
    }
    if focused && hit.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down()) {
        ui.ctx().set_cursor_icon(CursorIcon::None);
    }
    *value = field;
    hit
}

pub fn slider<T: egui::emath::Numeric>(
    ui: &mut Ui,
    value: &mut T,
    lo: f64,
    hi: f64,
    label: &str,
    suffix: &str,
) -> bool {
    let before = value.to_f64();
    ui.horizontal(|ui| {
        let (r, res) = ui.allocate_exact_size(
            vec2(ui.spacing().slider_width, 24.),
            Sense::click_and_drag(),
        );
        let left = r.left() + 6.;
        let width = r.width() - 12.;
        if let Some(pos) = res.interact_pointer_pos() {
            let f = ((pos.x - left) / width).clamp(0., 1.);
            *value = T::from_f64((lo + f as f64 * (hi - lo)).round());
        }
        let x = left + (width * ((value.to_f64() - lo) / (hi - lo)) as f32).round();
        let track = r.shrink2(vec2(0., 6.));
        let p = ui.painter();
        let accent = ui.visuals().hyperlink_color;
        p.rect_filled(track, 0., ui.visuals().extreme_bg_color);
        p.rect_filled(
            Rect::from_min_max(track.min, pos2(x, track.bottom())),
            0.,
            accent,
        );
        for i in 1..10 {
            let t = left + (width * i as f32 / 10.).round();
            p.rect_filled(
                Rect::from_min_size(pos2(t, track.center().y - 2.), vec2(2., 4.)),
                0.,
                ui.visuals().text_color().gamma_multiply(0.48),
            );
        }
        let handle = Rect::from_center_size(pos2(x, r.center().y), vec2(14., 24.));
        bevel(p, handle, res.dragged(), res.hovered());
        p.rect_filled(
            Rect::from_center_size(handle.center(), vec2(2., 10.)),
            0.,
            ui.visuals().text_color(),
        );
        slider_number(ui, value, lo, hi, suffix);
        if !label.is_empty() {
            ui.label(label);
        }
    });
    value.to_f64() != before
}

#[test]
fn ui_font_matches_pixel_grid() {
    use ab_glyph::{Font, FontRef, ScaleFont};
    let font = FontRef::try_from_slice(FONT).unwrap();
    for step in 1..=6 {
        let scale = step as f32;
        let scaled = font.as_scaled(TYPE * scale / UNIT);
        for c in "¡ÁÉÍÓÚñéü¿Cerrar Ver original × 1px!…".chars() {
            let glyph = scaled.scaled_glyph(c);
            assert_ne!(glyph.id.0, 0, "Missing {c}");
            let advance = scaled.h_advance(glyph.id) / scale;
            assert!((advance - advance.round()).abs() < 0.001);
            if let Some(outline) = font.outline_glyph(glyph) {
                outline.draw(|_, _, alpha| {
                    assert!(
                        alpha < 0.001 || alpha > 0.999,
                        "Partially covered pixel in {c} at {step}x: {alpha}"
                    )
                });
            }
        }
    }
}

#[test]
fn disabled_icons_keep_moderate_contrast_on_light_and_dark_faces() {
    for g in 0..=255 {
        let bg = Color32::from_gray(g);
        for fg in [
            Color32::WHITE,
            Color32::BLACK,
            Color32::from_rgb(25, 43, 70),
        ] {
            let tint = muted_icon(fg, bg);
            assert!(tint.a() < 255);
            let displayed = bg.blend(tint);
            let (a, b) = (luminance(bg) + 0.05, luminance(displayed) + 0.05);
            assert!((3.0..3.5).contains(&(a.max(b) / a.min(b))));
            assert_ne!(displayed, Color32::BLACK);
            assert_ne!(displayed, Color32::WHITE);
        }
    }
    let ctx = Context::default();
    install(&ctx);
    for visuals in [Visuals::light(), Visuals::dark()] {
        ctx.set_visuals(visuals);
        let out = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                for active in [true, false] {
                    ui.add_enabled_ui(active, |ui| {
                        icon_strip(ui, [("ui/flip_h", "Voltear", 34., false)]);
                    });
                }
            });
        });
        let icons = icons::textures(&ctx);
        let alpha: Vec<_> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Mesh(mesh) if icons.contains_key(&mesh.texture_id) => {
                    Some(mesh.vertices[0].color.a())
                }
                _ => None,
            })
            .collect();
        assert_eq!(alpha.len(), 2);
        assert_eq!(alpha[0], 255);
        assert!(alpha[1] < 255);
    }
}

#[test]
fn adaptive_text() {
    for g in 0..=255 {
        let bg = Color32::from_gray(g);
        let fg = legible(bg, bg);
        let a = luminance(bg) + 0.05;
        let b = luminance(fg) + 0.05;
        assert!(a.max(b) / a.min(b) >= 4.5);
    }
    assert_eq!(
        legible(Color32::DARK_BLUE, Color32::WHITE),
        Color32::DARK_BLUE
    );
    let ctx = Context::default();
    install(&ctx);
    let mut colors = Vec::new();
    for _ in 0..2 {
        colors.clear();
        let output = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                for c in [Color32::WHITE, Color32::BLACK] {
                    let (r, _) = ui.allocate_exact_size(vec2(120., 30.), Sense::hover());
                    ui.painter().rect_filled(r, 0., c);
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        "Texto",
                        FontId::proportional(TYPE),
                        c,
                    );
                }
            });
        });
        for shape in output.shapes {
            if let Shape::Text(t) = shape.shape {
                colors.push(t.override_text_color);
            }
        }
    }
    assert_eq!(colors, vec![Some(Color32::BLACK), Some(Color32::WHITE)]);
}

#[test]
fn slider_digits_do_not_change_layout() {
    let ctx = Context::default();
    let _app = App::new(&ctx);
    let _ = ctx.run(RawInput::default(), |ctx| {
        CentralPanel::default().show(ctx, |ui| {
            for suffix in ["", "%", "°", " px"] {
                for mut value in [1u32, 10, 255] {
                    ui.horizontal(|ui| {
                        let right = ui.max_rect().right();
                        ui.allocate_space(vec2(track_width(ui, suffix), 22.));
                        let r = slider_number(ui, &mut value, 0., 255., suffix).rect;
                        assert!(
                            (right - r.right()).abs() < 1.,
                            "{value} {suffix}: {right} {r:?}"
                        );
                    });
                }
            }
        });
    });
}

#[test]
fn drag_number_uses_relative_motion_and_anchors_the_cursor() {
    let ctx = Context::default();
    install(&ctx);
    let mut value = 100u8;
    let frame = |value: &mut u8, events| {
        let mut center = Pos2::ZERO;
        let out = ctx.run(
            RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    center = slider_number(ui, value, 0., 255., "").rect.center();
                });
            },
        );
        (center, out)
    };
    let p = frame(&mut value, vec![]).0;
    let button = |pressed| Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let (_, hover) = frame(&mut value, vec![Event::PointerMoved(p)]);
    assert_eq!(hover.platform_output.cursor_icon, CursorIcon::Default);
    let (_, down) = frame(&mut value, vec![button(true)]);
    assert_eq!(down.platform_output.cursor_icon, CursorIcon::None);
    let (_, out) = frame(
        &mut value,
        vec![
            Event::PointerMoved(p + vec2(20., 0.)),
            Event::MouseMoved(vec2(20., 0.)),
        ],
    );
    assert_eq!(value, 105);
    assert_eq!(out.platform_output.cursor_icon, CursorIcon::None);
    assert!(!out.shapes.iter().any(|s| {
        ctx.tex_manager()
            .read()
            .meta(s.shape.texture_id())
            .is_some_and(|texture| texture.name.starts_with("cursor-"))
    }));
    assert!(out.viewport_output[&ViewportId::ROOT]
        .commands
        .contains(&ViewportCommand::CursorPosition(p)));
    frame(&mut value, vec![Event::PointerMoved(p)]);
    assert_eq!(value, 105);
    frame(&mut value, vec![Event::MouseMoved(vec2(0., -12.))]);
    assert_eq!(value, 108);
    let (_, up) = frame(&mut value, vec![button(false)]);
    assert_eq!(up.platform_output.cursor_icon, CursorIcon::Default);
    assert!(up.viewport_output[&ViewportId::ROOT]
        .commands
        .contains(&ViewportCommand::CursorPosition(p)));
    assert_eq!(value, 108);
}
