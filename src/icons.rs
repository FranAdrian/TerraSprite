use super::*;
pub const ALL: &[(&str, &[u8])] = &[
    (
        "application",
        include_bytes!(concat!(env!("OUT_DIR"), "/application.png")),
    ),
    (
        "menus/close",
        include_bytes!("default-icons/menus/close.png"),
    ),
    ("menus/fit", include_bytes!("default-icons/menus/fit.png")),
    ("menus/grid", include_bytes!("default-icons/menus/grid.png")),
    ("menus/new", include_bytes!("default-icons/menus/new.png")),
    ("menus/next", include_bytes!("default-icons/menus/next.png")),
    (
        "menus/original",
        include_bytes!("default-icons/menus/original.png"),
    ),
    ("menus/play", include_bytes!("default-icons/menus/play.png")),
    (
        "menus/previous",
        include_bytes!("default-icons/menus/previous.png"),
    ),
    (
        "menus/projects",
        include_bytes!("default-icons/menus/projects.png"),
    ),
    ("menus/save", include_bytes!("default-icons/menus/save.png")),
    (
        "tools/ellipse",
        include_bytes!("default-icons/tools/ellipse.png"),
    ),
    (
        "tools/ellipse_filled",
        include_bytes!("default-icons/tools/ellipse_filled.png"),
    ),
    (
        "tools/eraser",
        include_bytes!("default-icons/tools/eraser.png"),
    ),
    ("tools/fill", include_bytes!("default-icons/tools/fill.png")),
    (
        "tools/lasso",
        include_bytes!("default-icons/tools/lasso.png"),
    ),
    ("tools/line", include_bytes!("default-icons/tools/line.png")),
    ("tools/hand", include_bytes!("default-icons/tools/hand.png")),
    (
        "tools/hand_closed",
        include_bytes!("default-icons/tools/hand_closed.png"),
    ),
    (
        "ui/selection_invert",
        include_bytes!("default-icons/ui/selection_invert.png"),
    ),
    ("tools/move", include_bytes!("default-icons/tools/move.png")),
    (
        "tools/pencil",
        include_bytes!("default-icons/tools/pencil.png"),
    ),
    (
        "tools/picker",
        include_bytes!("default-icons/tools/picker.png"),
    ),
    (
        "tools/rectangle",
        include_bytes!("default-icons/tools/rectangle.png"),
    ),
    (
        "tools/rectangle_filled",
        include_bytes!("default-icons/tools/rectangle_filled.png"),
    ),
    (
        "tools/select",
        include_bytes!("default-icons/tools/select.png"),
    ),
    ("tools/wand", include_bytes!("default-icons/tools/wand.png")),
    (
        "ui/cloud_arrow_up",
        include_bytes!("default-icons/ui/cloud_arrow_up.png"),
    ),
    ("ui/copy", include_bytes!("default-icons/ui/copy.png")),
    ("ui/eye", include_bytes!("default-icons/ui/eye.png")),
    (
        "ui/eye_slash",
        include_bytes!("default-icons/ui/eye_slash.png"),
    ),
    (
        "ui/film_strip",
        include_bytes!("default-icons/ui/film_strip.png"),
    ),
    (
        "ui/folder_open",
        include_bytes!("default-icons/ui/folder_open.png"),
    ),
    ("ui/lock", include_bytes!("default-icons/ui/lock.png")),
    (
        "ui/lock_open",
        include_bytes!("default-icons/ui/lock_open.png"),
    ),
    (
        "ui/magnifying_glass",
        include_bytes!("default-icons/ui/magnifying_glass.png"),
    ),
    ("ui/pause", include_bytes!("default-icons/ui/pause.png")),
    (
        "ui/pencil_simple",
        include_bytes!("default-icons/ui/pencil_simple.png"),
    ),
    ("ui/play", include_bytes!("default-icons/ui/play.png")),
    (
        "ui/rotate_left",
        include_bytes!("default-icons/ui/rotate_left.png"),
    ),
    (
        "ui/rotate_right",
        include_bytes!("default-icons/ui/rotate_right.png"),
    ),
    ("ui/flip_h", include_bytes!("default-icons/ui/flip_h.png")),
    ("ui/flip_v", include_bytes!("default-icons/ui/flip_v.png")),
    (
        "ui/rotate_angle",
        include_bytes!("default-icons/ui/rotate_angle.png"),
    ),
    (
        "ui/brush_add",
        include_bytes!("default-icons/ui/brush_add.png"),
    ),
    (
        "ui/deselect",
        include_bytes!("default-icons/ui/deselect.png"),
    ),
    ("ui/plus", include_bytes!("default-icons/ui/plus.png")),
    (
        "ui/selection_replace",
        include_bytes!("default-icons/ui/selection_replace.png"),
    ),
    (
        "ui/selection_add",
        include_bytes!("default-icons/ui/selection_add.png"),
    ),
    (
        "ui/selection_subtract",
        include_bytes!("default-icons/ui/selection_subtract.png"),
    ),
    (
        "ui/selection_intersect",
        include_bytes!("default-icons/ui/selection_intersect.png"),
    ),
    (
        "ui/plus_circle",
        include_bytes!("default-icons/ui/plus_circle.png"),
    ),
    (
        "ui/skip_back",
        include_bytes!("default-icons/ui/skip_back.png"),
    ),
    (
        "ui/skip_forward",
        include_bytes!("default-icons/ui/skip_forward.png"),
    ),
    (
        "ui/symmetry_x",
        include_bytes!("default-icons/ui/symmetry_x.png"),
    ),
    (
        "ui/symmetry_y",
        include_bytes!("default-icons/ui/symmetry_y.png"),
    ),
    (
        "ui/symmetry_more",
        include_bytes!("default-icons/ui/symmetry_more.png"),
    ),
    ("ui/trash", include_bytes!("default-icons/ui/trash.png")),
    (
        "ui/view_grid",
        include_bytes!("default-icons/ui/view_grid.png"),
    ),
    (
        "ui/view_list",
        include_bytes!("default-icons/ui/view_list.png"),
    ),
];
pub const TOOLS: [&str; 12] = [
    "tools/pencil",
    "tools/eraser",
    "tools/fill",
    "tools/picker",
    "tools/select",
    "tools/lasso",
    "tools/wand",
    "tools/move",
    "tools/line",
    "tools/rectangle",
    "tools/ellipse",
    "tools/hand",
];
pub fn root() -> PathBuf {
    // Honor existing local edits, including installations from before the
    // standalone build. New installations can run from a read-only directory.
    let legacy = std::env::current_exe()
        .unwrap()
        .with_file_name("assets")
        .join("icons");
    if legacy.is_dir() {
        legacy
    } else {
        dirs::data_local_dir().unwrap().join("TerraSprite/icons")
    }
}
fn export_missing_icons() -> Result<()> {
    let folder = root();
    for &(name, bytes) in ALL {
        let path = folder.join(name).with_extension("png");
        if !path.try_exists()? {
            model::atomic(&path, bytes)?;
        }
    }
    projects::open_folder(&folder)
}
pub fn original(name: &str) -> RgbaImage {
    let bytes = ALL.iter().find(|(k, _)| *k == name).unwrap().1;
    image::load_from_memory(bytes).unwrap().into_rgba8()
}
pub fn load(name: &str) -> RgbaImage {
    from_png(&root().join(name).with_extension("png"), name)
}
pub fn from_png(path: &Path, name: &str) -> RgbaImage {
    library::art(path)
        .ok()
        .filter(|i| i.dimensions() == (16, 16))
        .unwrap_or_else(|| original(name))
}
pub fn window_icon() -> std::sync::Arc<IconData> {
    std::sync::Arc::new(window_icon_data(load("application")))
}
fn window_icon_data(icon: RgbaImage) -> IconData {
    let img = if icon == original("application") {
        image::load_from_memory(include_bytes!(concat!(env!("OUT_DIR"), "/window.png")))
            .expect("generated window icon")
            .into_rgba8()
    } else {
        icon
    };
    IconData {
        width: img.width(),
        height: img.height(),
        rgba: img.into_raw(),
    }
}
#[derive(Clone)]
struct Cached(TextureHandle, Option<Color32>);
impl Cached {
    fn tint(&self, theme: Color32) -> Color32 {
        match self.1 {
            Some(c) if c == Color32::WHITE => theme,
            Some(c) => c,
            None => Color32::WHITE,
        }
    }
}

// Extract a tintable alpha mask only when every visible pixel has one RGB color.
fn mask(img: &mut RgbaImage) -> Option<Color32> {
    let [r, g, b, _] = img.pixels().find(|p| p[3] != 0)?.0;
    if img.pixels().any(|p| p[3] != 0 && p.0[..3] != [r, g, b]) {
        return None;
    }
    for pixel in img.pixels_mut() {
        pixel.0[..3].fill(255);
    }
    Some(Color32::from_rgb(r, g, b))
}

pub struct IconInfo {
    pub size: Vec2,
    pub tintable: bool,
}
pub type IconTextures = std::collections::HashMap<TextureId, IconInfo>;

pub fn textures(ctx: &Context) -> IconTextures {
    ctx.data(|d| {
        ALL.iter()
            .filter_map(|(name, _)| {
                let item = d.get_temp::<Cached>(id(name))?;
                Some((
                    item.0.id(),
                    IconInfo {
                        size: item.0.size_vec2(),
                        // White Home artwork uses its own contrasting outline.
                        tintable: item.1.is_some()
                            && !(*name == "application" && item.1 == Some(Color32::WHITE)),
                    },
                ))
            })
            .collect()
    })
}
fn id(name: &str) -> Id {
    Id::new(("ui-png", name))
}
pub fn reload(ctx: &Context) {
    ctx.data_mut(|d| {
        for (name, _) in ALL {
            d.remove::<Cached>(id(name));
            d.remove::<ToolCursor>(id(name));
        }
    });
    ctx.send_viewport_cmd(ViewportCommand::Icon(Some(window_icon())));
    ctx.request_repaint();
}
// The bundled menu PNGs are 8x8 glyphs stored as doubled 16x16 pixels.
// Use their native grid only while every block is intact. Edited PNGs keep
// every detail, and the files on disk always remain 16x16.
fn display_pixels(name: &str, img: &RgbaImage) -> RgbaImage {
    if name.starts_with("menus/")
        && img
            .enumerate_pixels()
            .all(|(x, y, c)| *c == img[(x & !1, y & !1)])
    {
        return RgbaImage::from_fn(8, 8, |x, y| img[(x * 2, y * 2)]);
    }
    let mut min = [16, 16];
    let mut max = [0, 0];
    for (x, y, _) in img.enumerate_pixels().filter(|(_, _, p)| p[3] > 0) {
        min = [min[0].min(x), min[1].min(y)];
        max = [max[0].max(x + 1), max[1].max(y + 1)];
    }
    if max[0] == 0 {
        return img.clone();
    }
    image::imageops::crop_imm(img, min[0], min[1], max[0] - min[0], max[1] - min[1]).to_image()
}

fn cached(ctx: &Context, name: &str) -> Cached {
    if let Some(t) = ctx.data(|d| d.get_temp::<Cached>(id(name))) {
        return t;
    }
    let mut img = load(name);
    let mono = mask(&mut img);
    let img = display_pixels(name, &img);
    let t = Cached(
        ctx.load_texture(name, library::image_data(&img), TextureOptions::NEAREST),
        mono,
    );
    ctx.data_mut(|d| d.insert_temp(id(name), t.clone()));
    t
}

#[derive(Clone)]
struct ToolCursor {
    texture: TextureHandle,
    hotspot: Vec2,
}

fn cursor_image(name: &str, mut img: RgbaImage) -> (RgbaImage, Vec2) {
    if name == "tools/pencil" {
        img = RgbaImage::new(16, 16);
        for i in 3..=11 {
            img[(i, 7)] = image::Rgba([255; 4]);
            img[(7, i)] = image::Rgba([255; 4]);
        }
    } else if img.pixels().all(|p| p[3] == 0) {
        // A blank custom PNG must not leave the canvas without a pointer.
        img = original(name);
    }

    if name == "tools/fill" {
        // The bottom-left drop points at the cell, leaving the toolbar icon intact.
        image::imageops::flip_horizontal_in_place(&mut img);
    }
    // Coordinates in the 16x16 PNG, before padding for the outline.
    let tip = match name {
        "tools/pencil" => (7, 7),
        "tools/eraser" => (2, 10),
        "tools/fill" => (4, 11),
        "tools/picker" => (2, 13),
        "tools/select" => (3, 3),
        "tools/lasso" => (4, 12),
        "tools/wand" => (12, 4),
        "tools/line" => (3, 12),
        "tools/rectangle" | "tools/rectangle_filled" => (3, 4),
        _ => (7, 7),
    };
    let hotspot = if matches!(
        name,
        "tools/hand"
            | "tools/hand_closed"
            | "tools/move"
            | "tools/ellipse"
            | "tools/ellipse_filled"
            | "ui/rotate_right"
    ) {
        Vec2::splat(9.)
    } else {
        // Keep the tip on the nearest visible pixel of an edited icon.
        let (x, y, _) = img
            .enumerate_pixels()
            .filter(|(_, _, p)| p[3] != 0)
            .min_by_key(|(x, y, _)| x.abs_diff(tip.0).pow(2) + y.abs_diff(tip.1).pow(2))
            .unwrap();
        vec2(x as f32 + 1.5, y as f32 + 1.5)
    };

    let mut cursor = RgbaImage::new(18, 18);
    for (x, y, p) in img.enumerate_pixels().filter(|(_, _, p)| p[3] != 0) {
        let [r, g, b, a] = p.0;
        let edge = pixel::legible(Color32::BLACK, Color32::from_rgb(r, g, b));
        for at in [(x, y + 1), (x + 2, y + 1), (x + 1, y), (x + 1, y + 2)] {
            if cursor[at][3] < a {
                cursor[at] = image::Rgba([edge.r(), edge.g(), edge.b(), a]);
            }
        }
    }
    for (x, y, p) in img.enumerate_pixels().filter(|(_, _, p)| p[3] != 0) {
        cursor[(x + 1, y + 1)] = *p;
    }
    if name == "tools/pencil" {
        cursor[(8, 8)] = image::Rgba([0; 4]);
    }
    (cursor, hotspot)
}

// The arrow is centered on the active edge even for a one-cell selection.
pub fn resize_cursor(ctx: &Context, pos: Pos2, (dx, dy): (i32, i32)) {
    let paint = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("tool-cursor")));
    ctx.set_cursor_icon(CursorIcon::None);
    let ppp = ctx.pixels_per_point();
    let px = pixel_scale(ppp) / ppp;
    let half = Vec2::splat(0.5 * px);
    let at = ((pos.to_vec2() - half) * ppp).round() / ppp + half;
    let mut points = Vec::with_capacity(26);
    let axis = vec2(dx as f32, dy as f32);
    let length = if dx * dy == 0 { 6 } else { 5 };
    for i in -length..=length {
        points.push(axis * i as f32);
    }
    for sign in [-1., 1.] {
        for n in 1..=3 {
            for side in [-1., 1.] {
                let tip = axis * length as f32;
                let back = if dx * dy == 0 {
                    -axis + axis.rot90() * side
                } else if side < 0. {
                    vec2(-axis.x, 0.)
                } else {
                    vec2(0., -axis.y)
                };
                points.push((tip + back * n as f32) * sign);
            }
        }
    }
    let mut mesh = Mesh::default();
    for (size, color) in [(3., Color32::BLACK), (1., Color32::WHITE)] {
        for &p in &points {
            mesh.add_colored_rect(
                Rect::from_center_size((at + p * px).to_pos2(), Vec2::splat(size * px)),
                color,
            );
        }
    }
    paint.add(Shape::mesh(mesh));
}

pub fn icon_cursor(ctx: &Context, pos: Pos2, name: &'static str) {
    if ctx
        .layer_id_at(pos)
        .is_some_and(|layer| layer.order == Order::Foreground)
    {
        return;
    }
    let cached = ctx.data(|d| d.get_temp::<ToolCursor>(id(name)));
    let cursor = cached.unwrap_or_else(|| {
        let (img, hotspot) = cursor_image(name, load(name));
        let texture = ctx.load_texture(
            format!("cursor-{name}"),
            library::image_data(&img),
            TextureOptions::NEAREST,
        );
        let cursor = ToolCursor { texture, hotspot };
        ctx.data_mut(|d| d.insert_temp(id(name), cursor.clone()));
        cursor
    });
    let ppp = ctx.pixels_per_point();
    let scale = pixel_scale(ppp) / ppp;
    let origin = ((pos - cursor.hotspot * scale).to_vec2() * ppp).round() / ppp;
    ctx.set_cursor_icon(CursorIcon::None);
    ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("tool-cursor")))
        .image(
            cursor.texture.id(),
            Rect::from_min_size(origin.to_pos2(), cursor.texture.size_vec2() * scale),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
}

fn pixel_scale(ppp: f32) -> f32 {
    (pixel::UNIT * ppp + 0.0001).floor().max(1.)
}

// Snapping the center in points leaves half-pixel edges for odd-sized icons
// at 150% DPI. Snap the origin and use the same integer scale on both axes.
pub fn icon_rect(center: Pos2, size: Vec2, ppp: f32, bounds: Rect) -> Rect {
    let min = (bounds.min * ppp).round();
    let max = (bounds.max * ppp).round();
    let fit = ((max - min) / size).min_elem().floor();
    let extent = size * pixel_scale(ppp).min(fit).max(1.);
    let origin = (center * ppp - extent * 0.5)
        .round()
        .clamp(min, (max - extent).max(min));
    Rect::from_min_max(origin / ppp, (origin + extent) / ppp)
}

pub fn draw(p: &Painter, name: &str, center: Pos2, color: Color32) {
    draw_in(p, name, center, Rect::EVERYTHING, color);
}

pub fn home_logo(ui: &Ui, center: Pos2, feedback: Option<Color32>) {
    let logo = cached(ui.ctx(), "application");
    let v = ui.visuals();
    if feedback.is_none()
        && logo.1 == Some(Color32::WHITE)
        && pixel::legible(Color32::WHITE, v.panel_fill) != Color32::WHITE
    {
        let edge = pixel::legible(v.hyperlink_color, Color32::WHITE);
        let ppp = ui.ctx().pixels_per_point();
        let step = pixel_scale(ppp) / ppp;
        for offset in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            paint_icon(
                ui.painter(),
                &logo,
                center + offset * step,
                Rect::EVERYTHING,
                edge,
            );
        }
    }
    paint_icon(
        ui.painter(),
        &logo,
        center,
        Rect::EVERYTHING,
        feedback.unwrap_or_else(|| logo.tint(Color32::WHITE)),
    );
}

pub fn point_size(ctx: &Context, name: &str) -> Vec2 {
    cached(ctx, name).0.size_vec2() * pixel::UNIT
}

pub fn draw_in(p: &Painter, name: &str, center: Pos2, bounds: Rect, color: Color32) {
    let t = cached(p.ctx(), name);
    paint_icon(p, &t, center, bounds, t.tint(color));
}

pub fn draw_disabled(
    p: &Painter,
    name: &str,
    center: Pos2,
    bounds: Rect,
    bg: Color32,
    fg: Color32,
) {
    let t = cached(p.ctx(), name);
    let tint = if t.1.is_some() {
        pixel::muted_icon(t.tint(fg), bg)
    } else {
        Color32::from_white_alpha(155)
    };
    paint_icon(p, &t, center, bounds, tint);
}

fn paint_icon(p: &Painter, t: &Cached, center: Pos2, bounds: Rect, tint: Color32) {
    p.image(
        t.0.id(),
        icon_rect(center, t.0.size_vec2(), p.ctx().pixels_per_point(), bounds),
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        tint,
    );
}
pub fn image(ui: &Ui, name: &str, color: Color32) -> egui::Image<'static> {
    let t = cached(ui.ctx(), name);
    let size = t.0.size_vec2() * pixel::UNIT;
    egui::Image::new((t.0.id(), size))
        .fit_to_exact_size(size)
        .tint(t.tint(color))
}
pub fn button(ui: &Ui, name: &str, text: &str) -> Button<'static> {
    Button::image_and_text(image(ui, name, ui.visuals().text_color()), text.to_owned())
}
pub fn primary(ui: &mut Ui, name: &str, text: &str) -> bool {
    let fg = ui.visuals().extreme_bg_color;
    ui.add(
        Button::image_and_text(image(ui, name, fg), RichText::new(text).color(fg))
            .fill(ui.visuals().hyperlink_color)
            .min_size(vec2(110., 32.)),
    )
    .clicked()
}
pub fn gallery(ctx: &Context) -> Option<Option<String>> {
    let mut result = None;
    if Modal::new("icon-gallery".into())
        .show(ctx, |ui| {
            ui.set_width(692.);
            if pixel::dialog_title(
                ui,
                format!("{}  /  16 × 16 px", tr("Iconos de la interfaz")),
            ) {
                result = Some(None);
            }
            ui.label(tr(
                "El blanco adopta el tema. El contraste automático solo ajusta iconos de un color.",
            ));
            ui.horizontal(|ui| {
                if ui.button(tr("Abrir carpeta")).clicked() {
                    if let Err(err) = export_missing_icons() {
                        ui.label(err.to_string());
                    }
                }
                if ui.button(tr("Recargar PNG")).clicked() {
                    reload(ctx)
                }
                if ctx.input(|i| i.key_pressed(Key::Escape)) {
                    result = Some(None)
                }
            });
            ScrollArea::vertical()
                .max_height((ctx.screen_rect().height() - 220.).max(160.))
                .show(ui, |ui| {
                    for (prefix, label) in [
                        ("tools/", tr("Herramientas")),
                        ("menus/", tr("Menús")),
                        ("ui/", tr("Controles")),
                        ("application", tr("Logo de TerraSprite y ventana")),
                    ] {
                        ui.colored_label(ui.visuals().hyperlink_color, label);
                        ui.horizontal_wrapped(|ui| {
                            for &(name, _) in ALL.iter().filter(|(n, _)| n.starts_with(prefix)) {
                                let (r, res) =
                                    ui.allocate_exact_size(vec2(162., 58.), Sense::click());
                                pixel::bevel(ui.painter(), r, false, res.hovered());
                                draw(
                                    ui.painter(),
                                    name,
                                    r.left_center() + vec2(24., 0.),
                                    ui.visuals().text_color(),
                                );
                                let title = match name {
                                    "tools/pencil" | "ui/pencil_simple" => tr("Lápiz").into(),
                                    "tools/eraser" => tr("Borrador").into(),
                                    "tools/fill" => tr("Relleno").into(),
                                    "tools/picker" => tr("Gotero").into(),
                                    "tools/select" => tr("Selección").into(),
                                    "tools/lasso" => tr("Lazo").into(),
                                    "tools/wand" => tr("Varita mágica").into(),
                                    "tools/line" => tr("Línea").into(),
                                    "tools/rectangle" => tr("Rectángulo").into(),
                                    "tools/ellipse" => tr("Círculo / elipse").into(),
                                    "menus/close" => tr("Cerrar").into(),
                                    "menus/fit" => tr("Ajustar al lienzo").into(),
                                    "menus/grid" => tr("Rejilla").into(),
                                    "menus/new" | "ui/plus_circle" => tr("Nuevo").into(),
                                    "menus/next" | "ui/skip_forward" => tr("Siguiente").into(),
                                    "menus/original" => tr("Ver original").into(),
                                    "menus/play" | "ui/play" => tr("Reproducir").into(),
                                    "menus/previous" | "ui/skip_back" => tr("Anterior").into(),
                                    "menus/projects" => tr("Mis proyectos").into(),
                                    "menus/save" => tr("Guardar").into(),
                                    "ui/plus" => tr("Añadir").into(),
                                    "ui/cloud_arrow_up" => "Steam Workshop".into(),
                                    "ui/copy" => tr("Copiar").into(),
                                    "ui/eye" => tr("Mostrar capa").into(),
                                    "ui/eye_slash" => tr("Ocultar capa").into(),
                                    "ui/film_strip" => tr("Fotogramas").into(),
                                    "ui/folder_open" => tr("Abrir carpeta").into(),
                                    "ui/lock" => tr("Bloquear capa").into(),
                                    "ui/lock_open" => tr("Desbloquear capa").into(),
                                    "ui/magnifying_glass" => tr("Explorador de texturas").into(),
                                    "ui/pause" => tr("Pausar").into(),
                                    "ui/trash" => tr("Eliminar").into(),
                                    "tools/rectangle_filled" => tr("Rectángulo relleno").into(),
                                    "tools/ellipse_filled" => tr("Elipse rellena").into(),
                                    "ui/rotate_left" => tr("Girar izq.").into(),
                                    "ui/rotate_right" => tr("Girar der.").into(),
                                    "ui/flip_h" => tr("Voltear H").into(),
                                    "ui/flip_v" => tr("Voltear V").into(),
                                    "ui/rotate_angle" => tr("Girar").into(),
                                    "ui/brush_add" => tr("Crear pincel").into(),
                                    "tools/move" => tr("Transformar").into(),
                                    "tools/hand" => tr("Mano").into(),
                                    "tools/hand_closed" => tr("Arrastrar").into(),
                                    "ui/selection_invert" => tr("Invertir selección").into(),
                                    "ui/deselect" => tr("Deseleccionar").into(),
                                    "application" => "TerraSprite".into(),
                                    "ui/selection_replace" => tr("Reemplazar").into(),
                                    "ui/selection_add" => tr("Añadir").into(),
                                    "ui/selection_subtract" => tr("Sustraer").into(),
                                    "ui/selection_intersect" => tr("Intersecar").into(),
                                    "ui/symmetry_x" => tr("Simetría X").into(),
                                    "ui/symmetry_y" => tr("Simetría Y").into(),
                                    "ui/symmetry_more" => tr("Opciones de simetría").into(),
                                    "ui/view_grid" => tr("Cuadrícula").into(),
                                    "ui/view_list" => tr("Lista").into(),
                                    _ => name.split('/').next_back().unwrap().replace('_', " "),
                                };
                                let text = ui.painter().layout(
                                    title,
                                    FontId::proportional(pixel::TYPE),
                                    ui.visuals().text_color(),
                                    108.,
                                );
                                ui.painter().galley(
                                    r.left_center() + vec2(44., -text.size().y / 2.),
                                    text,
                                    ui.visuals().text_color(),
                                );
                                if res.on_hover_text(format!("{name}.png")).clicked() {
                                    result = Some(Some(name.into()));
                                }
                            }
                        });
                    }
                });
        })
        .should_close()
    {
        result = Some(None);
    }
    result
}
#[test]
fn tool_cursor_pixels() {
    let (plus, tip) = cursor_image("tools/pencil", original("tools/pencil"));
    assert_eq!(tip, vec2(8.5, 8.5));
    assert_eq!(plus[(8, 8)][3], 0);
    for i in 4..=12 {
        if i != 8 {
            assert_eq!(plus[(i, 8)].0, [255; 4]);
            assert_eq!(plus[(8, i)].0, [255; 4]);
        }
    }
    assert_eq!(plus[(4, 4)][3], 0);
    assert_eq!(plus[(4, 7)].0, [0, 0, 0, 255]);
    let picker = cursor_image("tools/picker", original("tools/picker"));
    let bucket = cursor_image("tools/fill", original("tools/fill"));
    assert_eq!(bucket.1, vec2(5.5, 12.5));
    assert_eq!(bucket.0[(5, 12)], original("tools/fill")[(11, 11)]);
    assert_eq!(picker.1, vec2(3.5, 14.5));
    assert_eq!(cursor_image("tools/picker", RgbaImage::new(16, 16)), picker);
    let mut custom = RgbaImage::new(16, 16);
    custom[(0, 15)] = image::Rgba([31, 50, 70, 255]);
    custom[(15, 0)] = image::Rgba([100, 60, 90, 200]);
    let (cursor, tip) = cursor_image("tools/picker", custom.clone());
    assert_eq!(tip, vec2(1.5, 16.5));
    assert_eq!(cursor[(1, 16)], custom[(0, 15)]);
    assert_eq!(cursor[(16, 1)], custom[(15, 0)]);
    assert_eq!(cursor[(0, 16)].0, [255; 4]);
}

#[test]
fn tool_cursor_render_and_reload() {
    let ctx = Context::default();
    pixel::install(&ctx);
    let pos = pos2(100., 90.);
    for name in TOOLS
        .iter()
        .chain(["tools/rectangle_filled", "tools/ellipse_filled"].iter())
    {
        let output = ctx.run(RawInput::default(), |ctx| icon_cursor(ctx, pos, name));
        assert_eq!(output.platform_output.cursor_icon, CursorIcon::None);
        let cached = ctx.data(|d| d.get_temp::<ToolCursor>(id(name))).unwrap();
        let shape = output
            .shapes
            .iter()
            .find(|s| s.shape.texture_id() == cached.texture.id())
            .unwrap();
        assert_eq!(
            shape.shape.visual_bounding_rect().min + cached.hotspot * 2.,
            pos
        );
    }
    reload(&ctx);
    assert!(TOOLS
        .iter()
        .all(|name| ctx.data(|d| d.get_temp::<ToolCursor>(id(name))).is_none()));
    let output = ctx.run(RawInput::default(), |_| {});
    assert_eq!(output.platform_output.cursor_icon, CursorIcon::Default);
}

#[test]
fn window_logo_respects_custom_application_png() {
    let mut icon = original("application");
    let built_in = window_icon_data(icon.clone());
    let ctx = Context::default();
    Settings::default().apply(&ctx);
    let edge_color = ctx.style().visuals.hyperlink_color;
    assert_eq!((built_in.width, built_in.height), (64, 64));
    for (index, pixel) in built_in.rgba.chunks_exact(4).enumerate() {
        let x = (index % 64 / 4) as u32;
        let y = (index / 64 / 4) as u32;
        if icon[(x, y)][3] != 0 {
            assert_eq!(pixel, icon[(x, y)].0);
        } else {
            let edge = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .into_iter()
                .any(|(dx, dy)| {
                    icon.get_pixel_checked(x.wrapping_add_signed(dx), y.wrapping_add_signed(dy))
                        .is_some_and(|p| p[3] != 0)
                });
            if edge {
                assert_eq!(&pixel[..3], &edge_color.to_array()[..3]);
            } else {
                assert_eq!(pixel[3], 0);
            }
        }
    }

    icon[(0, 0)] = image::Rgba([23, 18, 20, 255]);
    let edited = window_icon_data(icon.clone());
    assert_eq!((edited.width, edited.height), (16, 16));
    assert_eq!(edited.rgba, icon.into_raw());
}

#[test]
fn originals() {
    let names: std::collections::HashSet<_> = ALL.iter().map(|(name, _)| *name).collect();
    assert_eq!(names.len(), ALL.len());
    assert!(TOOLS.iter().all(|tool| names.contains(tool)));
    for (name, _) in ALL {
        let img = original(name);
        assert_eq!(img.dimensions(), (16, 16));
        assert!(img.pixels().any(|p| p[3] != 0), "{name}");
    }
}

pub fn key(path: &Path) -> Option<&'static str> {
    if path.extension()?.to_str()? != "png" || path == Path::new(ICON) {
        return None;
    }
    let name = path
        .with_extension("")
        .to_string_lossy()
        .replace(char::from(92), "/");
    ALL.iter().find(|(k, _)| *k == name).map(|v| v.0)
}

#[test]
fn contrast_icons() {
    let mut img = RgbaImage::from_pixel(16, 16, image::Rgba([13, 24, 35, 255]));
    img[(0, 0)].0 = [13, 24, 35, 100];
    img[(1, 1)].0 = [0, 0, 0, 0];
    let mut multi = img.clone();
    multi[(2, 2)].0 = [13, 24, 36, 190];
    let original = multi.clone();
    assert_eq!(mask(&mut multi), None);
    assert_eq!(multi, original);
    assert_eq!(mask(&mut img), Some(Color32::from_rgb(13, 24, 35)));
    assert_eq!(img[(0, 0)].0, [255, 255, 255, 100]);

    let ctx = Context::default();
    pixel::install(&ctx);
    let mono = ctx.load_texture("mono", library::image_data(&img), TextureOptions::NEAREST);
    let colored = ctx.load_texture(
        "colored",
        library::image_data(&multi),
        TextureOptions::NEAREST,
    );
    ctx.data_mut(|d| {
        d.insert_temp(
            id("tools/pencil"),
            Cached(mono.clone(), Some(Color32::WHITE)),
        );
        d.insert_temp(id("ui/trash"), Cached(colored.clone(), None));
    });
    ctx.style_mut(|style| {
        let v = &mut style.visuals;
        v.window_fill = Color32::BLACK;
        v.widgets.hovered.bg_fill = Color32::WHITE;
        v.hyperlink_color = Color32::BLACK;
    });
    for auto in [true, false] {
        ctx.data_mut(|d| d.insert_temp(Id::new("auto-contrast"), auto));
        let output = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                for (selected, hover, c) in
                    [(false, true, Color32::WHITE), (true, false, Color32::BLACK)]
                {
                    let (r, _) = ui.allocate_exact_size(vec2(120., 36.), Sense::hover());
                    pixel::bevel(ui.painter(), r, selected, hover);
                    draw(ui.painter(), "tools/pencil", r.center(), c);
                    image(ui, "tools/pencil", c).paint_at(
                        ui,
                        Rect::from_center_size(r.center() + vec2(25., 0.), Vec2::splat(16.)),
                    );
                    draw(ui.painter(), "ui/trash", r.center() - vec2(25., 0.), c);
                }
            });
        });
        let mut actual = vec![];
        for s in output.shapes {
            let texture = s.shape.texture_id();
            if texture != mono.id() && texture != colored.id() {
                continue;
            }
            let tint = match s.shape {
                Shape::Mesh(m) => m.vertices[0].color,
                Shape::Rect(r) => r.fill,
                _ => unreachable!(),
            };
            if texture == mono.id() {
                actual.push(tint);
            } else {
                assert_eq!(tint, Color32::WHITE);
            }
        }
        let (a, b) = if auto {
            (Color32::BLACK, Color32::WHITE)
        } else {
            (Color32::WHITE, Color32::BLACK)
        };
        assert_eq!(actual, vec![a, a, b, b]);
    }
}

#[test]
fn toolbar_icons_have_whole_screen_pixels() {
    let ctx = Context::default();
    pixel::install(&ctx);
    // Test the bundled glyphs independently of local PNG overrides.
    for name in [
        "ui/symmetry_x",
        "ui/symmetry_y",
        "tools/ellipse",
        "ui/film_strip",
    ] {
        let img = display_pixels(name, &original(name));
        let tex = ctx.load_texture(name, library::image_data(&img), TextureOptions::NEAREST);
        ctx.data_mut(|d| d.insert_temp(id(name), Cached(tex, None)));
    }
    let icons = textures(&ctx);
    for (ppp, scale) in [(1., 2.), (1.25, 2.), (1.5, 3.), (1.75, 3.), (2., 4.)] {
        for pressed in [false, true] {
            let mut input = RawInput::default();
            input
                .viewports
                .get_mut(&ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(ppp);
            let out = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    pixel::icon_strip(
                        ui,
                        [
                            ("ui/symmetry_x", "X", 36., pressed),
                            ("ui/symmetry_y", "Y", 36., pressed),
                            ("tools/ellipse", "Círculo", 34., pressed),
                        ],
                    );
                    ui.menu_image_button(image(ui, "ui/film_strip", Color32::WHITE), |_| {});
                    draw(
                        ui.painter(),
                        "ui/symmetry_x",
                        pos2(120., 81.),
                        Color32::WHITE,
                    );
                });
            });
            assert_eq!(out.pixels_per_point, ppp);
            let mut count = 0;
            for primitive in ctx.tessellate(out.shapes, ppp) {
                let egui::epaint::Primitive::Mesh(mesh) = primitive.primitive else {
                    continue;
                };
                let Some(icon) = icons.get(&mesh.texture_id) else {
                    continue;
                };
                let bounds = mesh.calc_bounds();
                let origin = bounds.min * ppp;
                assert!(origin.distance(origin.round()) < 0.001, "{ppp}: {origin:?}");
                assert!(
                    (bounds.size() * ppp - icon.size * scale).length() < 0.001,
                    "{ppp}: {bounds:?}, icon size {:?}",
                    icon.size
                );
                assert!(primitive.clip_rect.expand(0.5 / ppp).contains_rect(bounds));
                assert_eq!(mesh.vertices.len(), 4);
                count += 1;
            }
            assert_eq!(count, 5);
        }
    }
}

#[test]
fn icon_display_density() {
    for &(name, _) in ALL {
        let mut img = original(name);
        mask(&mut img);
        let icon = display_pixels(name, &img);
        if name.starts_with("menus/") {
            assert_eq!(icon.dimensions(), (8, 8), "{name}");
        } else {
            assert_eq!(
                icon.pixels().filter(|p| p[3] != 0).count(),
                img.pixels().filter(|p| p[3] != 0).count()
            );
        }
    }
    let mut custom = original("menus/close");
    custom[(0, 0)] = image::Rgba([10, 20, 30, 255]);
    assert_eq!(
        display_pixels("menus/close", &custom)[(0, 0)].0,
        [10, 20, 30, 255]
    );
}
