#[path = "adjustments.rs"]
mod adjustments;
#[path = "brush.rs"]
mod brush;
#[path = "clipboard.rs"]
mod clipboard;
#[path = "commands.rs"]
mod commands;
pub use commands::{Command as EditCommand, EXTRA};
#[path = "controls.rs"]
mod controls;
#[path = "dock.rs"]
mod dock;
#[path = "layouts.rs"]
mod layouts;
pub use layouts::{LayoutAction, Layouts};
#[path = "history.rs"]
mod history;
#[path = "layers.rs"]
mod layers;
#[path = "outline.rs"]
mod outline;
#[path = "palette.rs"]
mod palette;
#[path = "palette_io.rs"]
mod palette_io;
#[path = "pencil.rs"]
mod pencil;
pub use palette_io::PaletteAction;
#[path = "resize.rs"]
mod resize;
#[path = "symmetry.rs"]
mod symmetry;
#[path = "timeline.rs"]
mod timeline;
#[path = "tools.rs"]
mod tools;
use super::*;
use model::{Layer, Stack};
pub use tools::SelectionMode;
const HAND: usize = 11;
pub use dock::PANEL_NAMES;
pub struct Editor {
    pub key: PathBuf,
    pub dirty: bool,
    resize: Option<(u32, u32, usize)>,
    edit_dialog: Option<commands::Dialog>,
    tips: [brush::Brush; 2],
    brushes: brush::Shelf,
    brush_preview: bool,
    pencil: pencil::Pencil,
    sizing_brush: bool,
    constrain_shape: bool,
    filled_shapes: [bool; 2],
    bucket: tools::ColorMatch,
    wand: tools::ColorMatch,
    stack: Stack,
    saved_stack: Stack,
    sheet: Option<frames::Sheet>,
    companion: Option<frames::CompanionView>,
    reload_companion: bool,
    connected_preview: bool,
    variant: usize,
    original_pixels: RgbaImage,
    original: TextureHandle,
    texture: TextureHandle,
    flat: RgbaImage,
    limits: settings::HistoryLimits,
    undo: Vec<history::Snapshot>,
    redo: Vec<history::Snapshot>,
    hue: f32,
    edit_secondary: bool,
    pick_started: Option<f64>,
    sample_edit: Option<palette::SampleEdit>,
    drag_sample: Option<usize>,
    layer_reorder: Option<usize>,
    last_layer_click: Option<(usize, f64)>,
    reveal_layer: bool,
    layer_thumbnails: Vec<Option<layers::LayerThumbnail>>,
    pub palette_action: Option<PaletteAction>,
    incoming: Option<palette_io::Incoming>,
    palette_prompt: Option<palette_io::Prompt>,
    symmetry: [bool; 2],
    pivot: [Option<u32>; 2],
    preview_zoom: u32,
    preview_pan: Vec2,
    ink: [u8; 4],
    secondary: [u8; 4],
    secondary_gesture: bool,
    dock: dock::LayoutState,
    tools: tools::Tools,
    tool: usize,
    step: u32,
    last: Option<(u32, u32)>,
    fit: bool,
    zoom: f32,
    pan: Vec2,
    panning: bool,
    pressed_cell: Option<(u32, u32)>,
    saved_colors: [[u8; 4]; 2],
    compare: bool,
    grid: bool,
    layout: (u32, u32, u32),
    detected: (u32, u32, u32),
    reverse: bool,
    tick: f64,
    fps: u32,
    frame: u32,
    play: bool,
    clipboard: clipboard::Clipboard,
}
pub fn checker(p: &Painter, r: Rect, anchor: Pos2, c: &settings::CanvasPrefs) {
    let tile = c.tile as f32;
    let color = |[r, g, b]: [u8; 3]| Color32::from_rgb(r, g, b);
    let paint = p.with_clip_rect(r);
    paint.rect_filled(r, 0., color(c.dark));
    let delta = (r.min - anchor) / tile;
    for y in delta.y.floor() as i32..=((r.bottom() - anchor.y) / tile) as i32 {
        for x in delta.x.floor() as i32..=((r.right() - anchor.x) / tile) as i32 {
            if (x + y) % 2 == 0 {
                paint.rect_filled(
                    Rect::from_min_size(
                        anchor + vec2(x as f32, y as f32) * tile,
                        Vec2::splat(tile),
                    ),
                    0.,
                    color(c.light),
                );
            }
        }
    }
}
pub fn selection_arrow(ctx: &Context) -> Option<usize> {
    use EditCommand::{Down, Left, Right, Up};
    ctx.input_mut(|input| {
        if !input.focused || !input.modifiers.is_none() {
            return None;
        }
        [
            (Key::ArrowLeft, Left),
            (Key::ArrowRight, Right),
            (Key::ArrowUp, Up),
            (Key::ArrowDown, Down),
        ]
        .into_iter()
        .find_map(|(key, cmd)| input.consume_key(Modifiers::NONE, key).then(|| cmd.index()))
    })
}

impl Editor {
    pub fn reset_panels(&mut self) {
        self.dock.reset();
    }
    pub fn click_colors(&self) -> [palettes::Color; 2] {
        [self.ink, self.secondary]
    }

    pub fn set_click_colors(&mut self, colors: [palettes::Color; 2]) {
        [self.ink, self.secondary] = colors;
    }

    pub fn resume(&mut self, ctx: &Context) {
        self.dock = dock::LayoutState::load();
        // Keep the current shelf on read failure and report it on explicit use.
        let _ = self.brushes.reload(&mut self.tips);
        self.reload_companion = true;
        self.tick = ctx.input(|i| i.time);
        self.panning = false;
        self.drag_sample = None;
        self.layer_reorder = None;
        self.last_layer_click = None;
        self.last = None;
        self.pencil.reset();
    }
    pub fn tab_thumbnail(&self, painter: &Painter, area: Rect) {
        let frame = self.cell(self.frame);
        let size = vec2(frame.w as f32, frame.h as f32);
        let size = (size * (area.width() / size.max_elem()))
            .round()
            .max(Vec2::splat(1.));
        painter.image(
            self.texture.id(),
            Rect::from_center_size(area.center(), size),
            self.uv(frame),
            Color32::WHITE,
        );
    }
    pub fn restore_icon(&mut self) {
        if let Some(n) = icons::key(&self.key) {
            self.record(self.stack.clone());
            self.tools.clear();
            self.stack = Stack::new(icons::original(n));
            self.refresh();
        }
    }

    pub fn defaults(&mut self, c: &settings::CanvasPrefs) {
        self.grid = c.grid;
        self.brush_preview = c.preview;
        self.step = if icons::key(&self.key).is_some() {
            1
        } else {
            c.step
        };
    }
    pub fn available(&self, i: usize) -> bool {
        match i {
            4 => !self.undo.is_empty(),
            5 => !self.redo.is_empty(),
            8..=10 => self.layout.2 > 1,
            14 => !self.play,
            27 => (!self.tools.mask.is_empty() || self.tools.paste.is_some()) && !self.play,
            28 => self.editable() && !self.tools.mask.is_empty(),
            12 => self.original.size() == self.texture.size(),
            i if i >= settings::LABELS.len() => EXTRA
                .get(i - settings::LABELS.len())
                .is_some_and(|(cmd, _, _)| self.can_run(*cmd)),
            15 => self.editable() && self.clipboard.available(),
            _ => true,
        }
    }

    pub fn open(lib: &Library, key: PathBuf, ctx: &Context) -> Result<Self> {
        let ui_icon = icons::key(&key);
        let mut base = if let Some(n) = ui_icon {
            icons::original(n)
        } else if key == Path::new(ICON) {
            let path = lib.png(&key);
            if path.exists() {
                library::art(&path)?
            } else {
                pixel::emblem()
            }
        } else {
            xnb::read(&lib.source.join(&key))?
        };
        let sheet = frames::Sheet::detect(&key, &base);
        let detected = if ui_icon.is_some() || key == Path::new(ICON) {
            (base.width(), base.height(), 1)
        } else {
            frames::resolve(&key, &base, sheet.as_ref())
        };

        let mut variant = 0;
        let png = lib.png(&key);
        let mut stack = if let Some(n) = ui_icon {
            let img = icons::from_png(&png, n);
            Stack::restore(&lib.layers(&key), img.clone()).unwrap_or_else(|_| Stack::new(img))
        } else if png.exists() {
            let image = library::art(&png)?;
            anyhow::ensure!(
                image.dimensions() == base.dimensions(),
                tr("Las dimensiones del PNG no coinciden")
            );
            Stack::restore(&lib.layers(&key), image)?
        } else {
            Stack::new(base.clone())
        };
        let mut layout = detected;
        let mut fps = timeline::DEFAULT_FPS;
        if let Ok(b) = fs::read(lib.layers(&key).with_extension("view.json")) {
            if let (Some(s), Ok((v, full, rate))) =
                (&sheet, serde_json::from_slice::<(usize, bool, u32)>(&b))
            {
                variant = v.min(s.variants() - 1);
                layout = if full {
                    (stack.w, stack.h, 1)
                } else {
                    s.layout(variant)
                };
                fps = rate.clamp(1, 60);
            } else if let Ok(((w, h, n), rate)) =
                serde_json::from_slice::<((u32, u32, u32), u32)>(&b)
            {
                if (w, h, n) == detected
                    || (w > 0
                        && h > 0
                        && stack.w % w == 0
                        && stack.h % h == 0
                        && n == stack.w / w * (stack.h / h)
                        && n <= 512)
                {
                    if sheet.is_none() || (w, h, n) == (stack.w, stack.h, 1) {
                        layout = (w, h, n);
                    }
                    fps = rate.clamp(1, 60);
                }
            }
        }
        if let Some(s) = &sheet {
            if layout != (stack.w, stack.h, 1) {
                s.stack(&mut stack, true);
                s.image(&mut base, true);
            }
        }
        let original = ctx.load_texture(
            "original",
            library::image_data(&base),
            TextureOptions::NEAREST,
        );
        let flat = stack.composite();
        let texture = ctx.load_texture("art", library::image_data(&flat), TextureOptions::NEAREST);
        let saved_colors = fs::read(lib.state.join("brush-colors.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or([[0, 0, 0, 255], [0; 4]]);
        let companion = frames::Companion::load(&key, &lib.source, &lib.dir, base.dimensions())
            .map(|other| other.texture(ctx, sheet.as_ref()));
        Ok(Self {
            companion,
            reload_companion: false,
            connected_preview: true,
            key,
            dirty: false,
            resize: None,
            edit_dialog: None,
            tips: Default::default(),
            brushes: brush::Shelf::new(lib),
            brush_preview: true,
            pencil: Default::default(),
            sizing_brush: false,
            constrain_shape: false,
            filled_shapes: [false; 2],
            bucket: Default::default(),
            wand: Default::default(),
            saved_stack: stack.clone(),
            stack,
            sheet,
            variant,
            original_pixels: base,
            original,
            texture,
            flat,
            limits: settings::HistoryLimits::default(),
            undo: vec![],
            redo: vec![],
            hue: 0.45,
            edit_secondary: false,
            pick_started: None,
            sample_edit: None,
            drag_sample: None,
            layer_reorder: None,
            last_layer_click: None,
            reveal_layer: true,
            layer_thumbnails: Vec::new(),
            palette_action: None,
            incoming: None,
            palette_prompt: None,
            symmetry: [false; 2],
            pivot: [None; 2],
            preview_zoom: 100,
            preview_pan: Vec2::ZERO,
            secondary: saved_colors[1],
            secondary_gesture: false,
            dock: dock::LayoutState::load(),
            ink: saved_colors[0],
            saved_colors,
            panning: false,
            pressed_cell: None,
            tools: Default::default(),
            tool: 0,
            step: if ui_icon.is_some() { 1 } else { 2 },
            last: None,
            fit: true,
            zoom: 0.,
            pan: Vec2::ZERO,
            compare: false,
            grid: true,
            layout,
            detected,
            reverse: false,
            tick: 0.,
            fps,
            frame: 0,
            play: false,
            clipboard: clipboard::Clipboard::new(ctx),
        })
    }
    pub fn save(&mut self, l: &mut Library) -> Result<()> {
        let mut disk = self.stack.clone();
        if let Some(s) = self.packed_sheet() {
            s.stack(&mut disk, false);
        }
        disk.save(&l.layers(&self.key), &l.png(&self.key))?;
        l.saved(&self.key);
        self.saved_stack = self.stack.clone();
        self.dirty = false;
        Ok(())
    }
    fn refresh(&mut self) {
        if self.key == Path::new(ICON)
            && (self.layout.0, self.layout.1) != (self.stack.w, self.stack.h)
        {
            self.tools.clear();
            self.layout = (self.stack.w, self.stack.h, 1);
            self.pivot = [None; 2];
            self.fit = true;
            self.pan = Vec2::ZERO;
            self.last = None;
            self.compare = false;
        }
        self.tools.under = None;
        self.tools.paste = None;
        // Restoring a selection can change the active layer without editing it.
        self.dirty = self.stack.w != self.saved_stack.w
            || self.stack.h != self.saved_stack.h
            || self.stack.layers != self.saved_stack.layers;
        self.flat = self.stack.composite();
        self.texture
            .set(library::image_data(&self.flat), TextureOptions::NEAREST)
    }
    pub fn tool_icon(&self, tool: usize) -> &'static str {
        match tool {
            9 if self.filled_shapes[0] => "tools/rectangle_filled",
            10 if self.filled_shapes[1] => "tools/ellipse_filled",
            _ => icons::TOOLS[tool],
        }
    }

    fn choose_tool(&mut self, tool: usize) {
        if self.tool == tool && matches!(tool, 9 | 10) {
            self.filled_shapes[tool - 9] ^= true;
        }
        self.tool = tool;
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        lib: &mut Library,
        keys: &Settings,
        shortcut: Option<usize>,
    ) -> Result<()> {
        if std::mem::take(&mut self.reload_companion) {
            if let Some(existing) = &self.companion {
                let enabled = existing.enabled;
                self.companion = frames::Companion::load(
                    &self.key,
                    &lib.source,
                    &lib.dir,
                    self.original_pixels.dimensions(),
                )
                .map(|other| {
                    let mut view = other.texture(ctx, self.sheet.as_ref());
                    view.enabled = enabled;
                    view
                });
            }
        }
        let mut palette = false;
        let old_view = (self.layout, self.fps, self.variant);
        let shortcut = if self.tools.path.is_empty()
            && self.tools.transform_drag.is_none()
            && self.tools.layer_start.is_none()
            && self.layer_reorder.is_none()
        {
            shortcut
        } else {
            None
        };
        let space = ctx.input(|i| i.key_down(Key::Space)) && !ctx.wants_keyboard_input();
        TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(
                    ui.visuals().hyperlink_color,
                    format!(
                        "{} × {} px   |   {}%",
                        self.cell(self.frame).w,
                        self.cell(self.frame).h,
                        self.zoom * 100.
                    ),
                );
                ui.label(tr("Espacio: desplazar   ·   Ctrl: mover capa   ·   Alt: tomar color   ·   Ctrl + rueda: tamaño")).on_hover_text(tr("Izquierdo: principal · Derecho: secundario · Rueda: zoom · Central: desplazar lienzo"));
            });
        });

        let shortcut = shortcut.filter(|i| {
            !self.compare
                || matches!(*i, 0..=3 | 6 | 8 | 9 | 11 | 12 | 14 | 20..=27)
                || *i == EditCommand::Hand.index()
                || *i == EditCommand::Merged.index()
        });
        match shortcut {
            Some(27) if self.drag_sample.is_some() => self.drag_sample = None,
            Some(i @ 0..=3) => self.choose_tool(i),
            Some(i @ 20..=26) => self.choose_tool(i - 16),
            Some(4) => self.history(false),
            Some(5) => self.history(true),
            Some(6) => {
                self.fit = true;
                self.pan = Vec2::ZERO;
            }
            Some(14) if self.available(14) => self.copy_cells()?,
            Some(15) if self.available(15) => self.paste_cells()?,
            Some(27)
                if self.pick_started.is_some() && ctx.input(|i| i.key_pressed(Key::Escape)) =>
            {
                self.pick_started = None
            }
            Some(27) => self.clear_selection(),
            Some(28) if self.available(28) => {
                let mask = self.tools.mask.clone();
                self.paint_mask(self.cell(self.frame), &mask, [0; 4]);
                // paint_mask already recorded the original pixels and mask together.
                self.tools.clear();
            }
            Some(11) => self.grid = !self.grid,
            Some(12) if self.available(12) => self.compare = !self.compare,
            Some(13) => self.step = 3 - self.step,
            Some(i) if i >= settings::LABELS.len() && self.available(i) => {
                self.run_command(EXTRA[i - settings::LABELS.len()].0)?
            }

            _ => {}
        }
        let mut layout = std::mem::take(&mut self.dock);
        let animated = self.layout.2 > 1;
        let previous = self.frame;
        if animated {
            self.update_timeline(ctx, shortcut);
        }
        if ctx.input(|i| i.pointer.any_pressed()) {
            layout.prepare(ctx, self, lib);
        }
        let mut timeline_result = Ok(());
        let mut preview_target = None;
        let show_timeline =
            animated || (self.key != Path::new(ICON) && icons::key(&self.key).is_none());
        layout.show(ctx, show_timeline, |id, ui, panels| match id {
            0 => {
                ui.spacing_mut().item_spacing.y = 4.;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4., 4.);
                    for i in 0..icons::TOOLS.len() {
                        let id = match i {
                            HAND => EditCommand::Hand.index(),
                            0..=3 => i,
                            _ => i + 16,
                        };
                        let mut hint = keys.hint(id);
                        if i == 0 {
                            hint.push('\n');
                            hint.push_str(tr("Shift + clic: unir con el último punto del lápiz."));
                        }
                        if i == HAND {
                            hint.push_str(
                                tr("\nTambién puedes arrastrar con Espacio o el botón central."),
                            );
                        }
                        if i == 7 {
                            hint.push_str(tr("\nArrastra el contorno para mover, usa los tiradores para redimensionar o gira desde fuera."));
                        }
                        if i == 8 {
                            hint.push_str(tr("\nMantén Shift para trazar en pasos de 45°."));
                        }
                        if matches!(i, 9 | 10) {
                            hint.push_str(if self.filled_shapes[i - 9] {
                                tr(" · Con relleno")
                            } else {
                                tr(" · Contorno")
                            });
                            hint.push_str(tr("\nRepite el atajo o el clic para alternar."));
                        }
                        if pixel::tool(ui, self.tool_icon(i), self.tool == i, &hint) {
                            self.choose_tool(i);
                            ctx.request_repaint();
                        }
                    }
                });
            }
            1 => palette |= self.palette_panel(ui, lib, panels),
            2 => palette |= self.colors(ui, lib),
            3 => self.layers(ui, panels, keys),
            4 => preview_target = Some(self.preview_panel(ui, &keys.canvas)),
            _ => timeline_result = self.timeline(ui, keys, previous),
        });
        self.dock = layout;
        timeline_result?;
        self.dock.persist(ctx)?;
        palette |= self.sample_dialog(ctx, lib);
        palette |= self.palette_dialog(ctx, lib)?;
        if palette {
            lib.palettes.save(&lib.state)?;
        }
        CentralPanel::default()
            .show(ctx, |ui| -> Result<()> {
                self.tool_options(ui, keys)?;
                if self.tool != 0 || self.tools.active != self.stack.active || !self.editable() {
                    self.pencil.reset();
                }
                if self.tools.active != self.stack.active {
                    self.tools.under = None;
                    self.tools.paste = None;
                    self.tools.active = self.stack.active;
                }
                let (area, response) =
                    ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                let painter = ui.painter_at(area);
                painter.rect_filled(area, 0., ui.visuals().extreme_bg_color);
                let cell = self.cell(self.frame);
                let size = vec2(cell.w as f32, cell.h as f32);
                if self.fit {
                    self.zoom = ((area.width() - 40.) / size.x)
                        .min((area.height() - 40.) / size.y)
                        .floor()
                        .clamp(1., 32.)
                }
                let can_pan = self.tools.transform_drag.is_none()
                    && self.tools.path.is_empty()
                    && self.tools.layer_start.is_none()
                    && self.last.is_none();
                let hand = (space || (!self.compare && self.tool == HAND)) && can_pan;
                if hand
                    && (response.clicked()
                        || response.is_pointer_button_down_on()
                            && ctx.input(|i| i.pointer.primary_down()))
                {
                    self.panning = true;
                }
                let middle = can_pan
                    && response.is_pointer_button_down_on()
                    && ctx.input(|i| i.pointer.middle_down());
                let pan_gesture = self.panning || middle;
                if !ctx.input(|i| i.pointer.primary_down()) {
                    self.panning = false;
                }
                if (middle && response.dragged_by(PointerButton::Middle))
                    || (pan_gesture && response.dragged_by(PointerButton::Primary))
                {
                    self.fit = false;
                    self.pan += response.drag_delta()
                }
                let pointer = ctx
                    .pointer_hover_pos()
                    .filter(|p| area.contains(*p) && response.hovered());
                if !ctx.input(|i| i.modifiers.ctrl) || self.tool >= 2 {
                    self.sizing_brush = false;
                }
                if let Some(p) = pointer {
                    let d = ctx.input(|i| i.raw_scroll_delta.y);
                    if d != 0. && !self.brush_wheel(ctx) {
                        self.fit = false;
                        let old = self.zoom;
                        self.zoom = (old + d.signum() * (old * 0.16).ceil()).clamp(1., 96.);
                        self.pan += (p - area.center() - self.pan) * (1. - self.zoom / old);
                    }
                }
                let rect = Rect::from_center_size(area.center() + self.pan, size * self.zoom);
                let visible = rect.intersect(area);
                if visible.is_positive() {
                    let paint = painter.with_clip_rect(visible);
                    checker(&paint, visible, visible.min, &keys.canvas);
                    paint.image(
                        if self.compare {
                            self.original.id()
                        } else {
                            self.texture.id()
                        },
                        rect,
                        self.uv(cell),
                        Color32::WHITE,
                    );
                    let pitch = self.zoom * self.step as f32;
                    if self.grid && pitch >= 8. {
                        let [r, g, b] = keys.canvas.line;
                        let stroke = Stroke::new(
                            1f32,
                            Color32::from_rgba_unmultiplied(r, g, b, keys.canvas.strength),
                        );
                        let mut x =
                            visible.left() + (rect.left() - visible.left()).rem_euclid(pitch);
                        while x < visible.right() {
                            paint.vline(x, visible.y_range(), stroke);
                            x += pitch
                        }
                        let mut y = visible.top() + (rect.top() - visible.top()).rem_euclid(pitch);
                        while y < visible.bottom() {
                            paint.hline(visible.x_range(), y, stroke);
                            y += pitch
                        }
                    }
                }
                let guide_active =
                    self.symmetry_guides(ui, &painter, rect, visible, hand || pan_gesture);
                let (mods, left_down, right_down) = ctx.input(|i| {
                    (
                        i.modifiers,
                        i.pointer.primary_down(),
                        i.pointer.secondary_down(),
                    )
                });
                let idle = self.tools.transform_drag.is_none()
                    && self.tools.path.is_empty()
                    && self.last.is_none();
                let sampling = idle
                    && self.tools.layer_start.is_none()
                    && ((self.compare && self.tool == 3) || mods.alt || self.tools.sampling);
                let moving = self.tools.layer_start.is_some()
                    || (idle
                        && !sampling
                        && mods.ctrl
                        && (!self.sizing_brush || left_down)
                        && !right_down
                        && !response.secondary_clicked());
                // Capture only drags that started in the workspace. Extend paint
                // gestures to the nearest canvas edge, including the release frame.
                let painting = matches!(self.tool,0..=2 | 8..=10);
                let extend_paint = painting
                    && !sampling
                    && !moving
                    && ((response.is_pointer_button_down_on() && (left_down || right_down))
                        || response.clicked()
                        || response.secondary_clicked()
                        || (response.drag_stopped() && self.last.is_some()));
                let extend_selection = self.selecting()
                    && (!self.tools.path.is_empty()
                        || (self.tool == 4 && response.is_pointer_button_down_on() && left_down));
                let over = if !self.play && !self.compare && (extend_paint || extend_selection) {
                    ctx.pointer_interact_pos().map(|p| rect.clamp(p))
                } else {
                    pointer.filter(|p| rect.contains(*p) && !self.play)
                };
                let handle = if self.tools.cancel_drag {
                    self.tools.cancel_drag = left_down;
                    true
                } else if guide_active || hand || pan_gesture {
                    true
                } else if sampling {
                    if let Some(pos) = over {
                        let v = (pos - rect.min) / self.zoom;
                        let source = if self.compare {
                            &self.original_pixels
                        } else {
                            &self.flat
                        };
                        let color = source[(
                            cell.x + (v.x as u32).min(cell.w - 1),
                            cell.y + (v.y as u32).min(cell.h - 1),
                        )]
                            .0;
                        let pressed = response.is_pointer_button_down_on();
                        if response.clicked() || (pressed && left_down) {
                            self.ink = color;
                        }
                        if response.secondary_clicked() || (pressed && right_down) {
                            self.secondary = color;
                        }
                        self.tools.sampling = pressed && (left_down || right_down);
                    }
                    if !left_down && !right_down {
                        self.tools.sampling = false;
                    }
                    true
                } else if self.compare {
                    // Keep the selected cursor without routing clicks to editing tools.
                    true
                } else if moving {
                    if self.tools.layer_start.is_some()
                        || (over.is_some() && response.is_pointer_button_down_on() && left_down)
                    {
                        if let Some(pos) = ctx.pointer_interact_pos().or(self.tools.layer_start) {
                            self.drag_layer(cell, pos, left_down);
                            ctx.request_repaint();
                        }
                    }
                    true
                } else if !(self.selecting() || self.tool == 7)
                    && self.tools.transform_drag.is_none()
                {
                    // The selection clips paint, but its edges must not capture strokes.
                    false
                } else {
                    self.handles(ctx, &painter, rect, &response)
                };
                let mut next = None;
                let mut previewing = false;
                let mut outline = None;
                let pressed_cell = self.pressed_cell.take();
                if let Some(p) = over.filter(|_| !handle) {
                    let v = (p - rect.min) / self.zoom;
                    let x = (v.x as u32).min(cell.w - 1);
                    let y = (v.y as u32).min(cell.h - 1);
                    let right = response.secondary_clicked()
                        || (response.is_pointer_button_down_on()
                            && ctx.input(|i| i.pointer.secondary_down()));
                    let primary = response.clicked()
                        || (response.is_pointer_button_down_on()
                            && ctx.input(|i| i.pointer.primary_down()));
                    let ink = if right { self.secondary } else { self.ink };
                    let hovering = idle
                        && !primary
                        && !right
                        && !ctx.input(|i| i.pointer.any_down() || i.pointer.any_released());
                    if self.selecting() {
                        let at = (x / self.step, y / self.step);
                        if primary || right || pressed_cell == Some(at) {
                            self.pressed_cell = Some(at);
                        } else if hovering {
                            let pitch = self.zoom * self.step as f32;
                            let min = rect.min + vec2(at.0 as f32, at.1 as f32) * pitch;
                            outline =
                                Some(Rect::from_min_size(min, Vec2::splat(pitch)).intersect(rect));
                        }
                    }
                    if matches!(self.tool, 2 | 6) && hovering && (self.tool == 6 || self.editable())
                    {
                        self.preview_region(&painter, rect, cell, (x / self.step, y / self.step));
                        if self.tool == 2 {
                            if let Some((panel, area)) = &preview_target {
                                self.paint_region(panel, *area, cell, true);
                            }
                        }
                        previewing = true;
                    } else if self.tool < 2 && !self.pencil.joining {
                        let at = (x / self.step, y / self.step);
                        let segment = if self.tool == 0 && mods.shift && idle && self.editable() {
                            self.pencil_segment(cell, at)
                        } else {
                            None
                        };
                        let joining = segment.is_some();
                        let (points, color) = segment.unwrap_or_else(|| {
                            (self.brush_points(cell, at).into_iter().collect(), ink)
                        });
                        self.preview_brush(
                            &painter,
                            rect,
                            cell,
                            &points,
                            color,
                            !joining && hovering,
                            &keys.canvas,
                        );
                        if joining && (primary || right) {
                            self.commit_segment(cell, at, &points, color);
                            ctx.request_repaint();
                        }
                    }
                    if self.tool == 3 && (response.clicked() || response.secondary_clicked()) {
                        let sampled = self.flat[(x + cell.x, y + cell.y)].0;
                        if right {
                            self.secondary = sampled;
                        } else {
                            self.ink = sampled;
                        }
                        self.tool = 0;
                    } else if matches!(self.tool, 4..=10) {
                        let subtract = self.selecting()
                            && right
                            && (mods.shift
                                || (self.secondary_gesture && !self.tools.path.is_empty()));
                        if primary || (self.tool >= 8 && right) || subtract {
                            if self.tools.path.is_empty() {
                                self.secondary_gesture = right && !primary;
                            }
                            self.gesture(
                                cell,
                                ((x / self.step) as i32, (y / self.step) as i32),
                                mods.shift,
                            );
                        }
                    } else if self.tool == 2 && (primary || right) && self.editable() {
                        let at = (x / self.step, y / self.step);
                        if self.last.is_none() {
                            self.fill_at(cell, at, ink);
                            ctx.request_repaint();
                        }
                        next = Some(at);
                    } else if self.tool < 2 && !self.pencil.joining && self.editable() {
                        let ending = self.last.is_some() && response.drag_stopped();
                        if primary || right || ending {
                            let at = (x / self.step, y / self.step);
                            let relative =
                                v / self.step as f32 - vec2(at.0 as f32 + 0.5, at.1 as f32 + 0.5);
                            // A passing corner is provisional. Explicit clicks and the
                            // final point of a drag always count, even at the cell edge.
                            let near_center = !rect
                                .contains(ctx.pointer_interact_pos().unwrap_or(p))
                                || relative.length_sq() <= 0.45_f32.powi(2)
                                || (!left_down && !right_down);
                            let color = if self.tool == 1 {
                                [0; 4]
                            } else if response.drag_stopped_by(PointerButton::Secondary) {
                                self.secondary
                            } else {
                                ink
                            };
                            next = self.freehand(cell, at, color, near_center);
                            if self.last != next {
                                ctx.request_repaint();
                            }
                        }
                    }
                }
                if !left_down && !right_down {
                    self.pencil.joining = false;
                }
                if !previewing {
                    self.clear_hover();
                }
                if !self.tools.path.is_empty()
                    && !ctx.input(|i| {
                        if self.secondary_gesture {
                            i.pointer.secondary_down()
                        } else {
                            i.pointer.primary_down()
                        }
                    })
                {
                    if let Some(p) = ctx.pointer_interact_pos() {
                        let pt = (p - rect.min) / (self.step as f32 * self.zoom);
                        self.gesture(
                            cell,
                            (
                                (pt.x.floor() as i32)
                                    .clamp(0, cell.w.div_ceil(self.step) as i32 - 1),
                                (pt.y.floor() as i32)
                                    .clamp(0, cell.h.div_ceil(self.step) as i32 - 1),
                            ),
                            ctx.input(|i| i.modifiers.shift),
                        );
                    }
                    self.finish_gesture(cell);
                    ctx.request_repaint();
                }
                self.overlay(&painter, rect);
                if let Some(r) = outline {
                    let paint = painter.with_clip_rect(rect);
                    let line = if r.size().min_elem() >= 10. {
                        pixel::UNIT
                    } else {
                        1.
                    };
                    paint.rect_stroke(
                        r,
                        0.,
                        Stroke::new(line, Color32::BLACK),
                        StrokeKind::Outside,
                    );
                    paint.rect_stroke(r, 0., Stroke::new(line, Color32::WHITE), StrokeKind::Inside);
                }
                let notice_hover = if self.compare
                    || (over.is_some()
                        && !hand
                        && !pan_gesture
                        && !guide_active
                        && !sampling
                        && !ctx.input(|i| i.pointer.middle_down()))
                {
                    self.canvas_notice(ui, area)
                } else {
                    false
                };
                if pan_gesture {
                    if let Some(pos) = ctx.pointer_interact_pos() {
                        icons::icon_cursor(ctx, pos, "tools/hand_closed");
                    }
                } else if hand {
                    if let Some(pos) = pointer {
                        icons::icon_cursor(ctx, pos, "tools/hand");
                    }
                } else if !notice_hover
                    && !guide_active
                    && (self.compare || !handle || sampling || moving)
                {
                    if let Some(pos) = pointer.filter(|_| !self.play) {
                        let tool = if sampling {
                            3
                        } else if moving && !self.compare {
                            7
                        } else {
                            self.tool
                        };
                        icons::icon_cursor(
                            ctx,
                            pos,
                            self.tool_icon(if matches!(tool, 8..=10) { 0 } else { tool }),
                        );
                    }
                }
                self.last = next.filter(|_| {
                    ctx.input(|i| i.pointer.primary_down() || i.pointer.secondary_down())
                });
                Ok(())
            })
            .inner?;
        self.command_dialog(ctx, &keys.canvas);
        self.confirm_brush_delete(ctx)?;
        let colors = self.click_colors();
        if colors != self.saved_colors && !ctx.input(|i| i.pointer.any_down()) {
            model::atomic(
                &lib.state.join("brush-colors.json"),
                &serde_json::to_vec(&colors)?,
            )?;
            self.saved_colors = colors;
        }
        if self.key != Path::new(ICON) && old_view != (self.layout, self.fps, self.variant) {
            model::atomic(
                &lib.layers(&self.key).with_extension("view.json"),
                &if self.sheet.is_some() {
                    serde_json::to_vec(&(self.variant, self.packed_sheet().is_none(), self.fps))?
                } else {
                    serde_json::to_vec(&(self.layout, self.fps))?
                },
            )?;
        }
        Ok(())
    }
}
#[test]
#[ignore]
fn edit_second_cell() {
    let ctx = Context::default();
    let _app = App::new(&ctx);
    let temp = std::env::temp_dir().join(format!("ts-frame-{}", std::process::id()));
    let mut lib = Library::new(
        temp.join("pack"),
        SOURCE.into(),
        temp.join("data"),
        ctx.clone(),
    );
    let keys = Settings::default();
    let mut e = Editor::open(&lib, "Armor/Armor_1.xnb".into(), &ctx).unwrap();
    assert_eq!(e.layout, (40, 56, 36));
    assert_eq!(e.ink, [0, 0, 0, 255]);
    let frame = |e: &mut Editor, lib: &mut Library, events: Vec<Event>| {
        let modifiers = events
            .iter()
            .find_map(|ev| match ev {
                Event::PointerButton { modifiers, .. } => Some(*modifiers),
                _ => None,
            })
            .unwrap_or_default();
        let input = RawInput {
            modifiers,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1240., 720.))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            let shortcut = keys.shortcut(ctx, false, true);
            e.show(ctx, lib, &keys, shortcut).unwrap();
        });
    };
    let key = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    frame(&mut e, &mut lib, vec![]);
    frame(&mut e, &mut lib, vec![key(Key::ArrowRight)]);
    assert_eq!(e.frame, 1);
    let orig = e.flat.clone();
    let pos = pos2(490., 310.);
    frame(&mut e, &mut lib, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            &mut e,
            &mut lib,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    let mut changed = 0;
    for (x, y, p) in e.flat.enumerate_pixels() {
        if *p != orig[(x, y)] {
            assert!((40..80).contains(&x) && y < 56);
            changed += 1;
        }
    }
    assert_eq!(changed, 4);
    let painted = e.flat.clone();
    let ink = e.ink;
    assert_eq!(e.secondary, [0; 4]);
    for color in [[0; 4], [12, 34, 56, 255]] {
        e.secondary = color;
        for pressed in [true, false] {
            frame(
                &mut e,
                &mut lib,
                vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Secondary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
        assert_eq!(e.ink, ink);
        for (x, y, p) in painted.enumerate_pixels() {
            assert_eq!(
                e.flat[(x, y)].0,
                if *p != orig[(x, y)] { color } else { p.0 }
            );
        }
    }
    let before = e.flat.clone();
    let click = |pos, button, pressed, modifiers| Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers,
    };
    e.tool = 9;
    e.secondary = [0; 4];
    for button in [PointerButton::Primary, PointerButton::Secondary] {
        for pressed in [true, false] {
            frame(
                &mut e,
                &mut lib,
                vec![click(pos, button, pressed, Modifiers::ALT)],
            );
        }
        assert_eq!(e.tool, 9);
        assert_eq!(e.flat, before);
        assert_eq!(e.ink, [12, 34, 56, 255]);
        if button == PointerButton::Primary {
            assert_eq!(e.secondary, [0; 4]);
        }
    }
    assert_eq!(e.secondary, e.ink);
    std::sync::Arc::make_mut(&mut e.tools.mask).insert((0, 0));
    let dest = pos + vec2(e.zoom * 2., 0.);
    frame(
        &mut e,
        &mut lib,
        vec![click(pos, PointerButton::Primary, true, Modifiers::CTRL)],
    );
    frame(&mut e, &mut lib, vec![Event::PointerMoved(dest)]);
    frame(
        &mut e,
        &mut lib,
        vec![click(dest, PointerButton::Primary, false, Modifiers::NONE)],
    );
    assert_eq!(e.tool, 9);
    assert_ne!(before, e.flat);
    for (x, y, p) in e.flat.enumerate_pixels() {
        let expected = if (40..80).contains(&x) && y < 56 {
            if x < 42 {
                [0; 4]
            } else {
                before[(x - 2, y)].0
            }
        } else {
            before[(x, y)].0
        };
        assert_eq!(p.0, expected);
    }
    e.history(false);
    assert_eq!(e.flat, before);
    let mut release = key(Key::Space);
    if let Event::Key { pressed, .. } = &mut release {
        *pressed = false;
    }
    let original_pan = e.pan;
    let drag = vec2(34., -16.);
    frame(&mut e, &mut lib, vec![key(Key::Space)]);
    assert!(!e.play);
    frame(
        &mut e,
        &mut lib,
        vec![click(dest, PointerButton::Primary, true, Modifiers::NONE)],
    );
    frame(&mut e, &mut lib, vec![Event::PointerMoved(dest + drag)]);
    frame(&mut e, &mut lib, vec![release.clone()]);
    frame(
        &mut e,
        &mut lib,
        vec![click(
            dest + drag,
            PointerButton::Primary,
            false,
            Modifiers::NONE,
        )],
    );
    assert_eq!(e.pan, original_pan + drag);
    assert_eq!(e.flat, before);
    assert!(!e.play);
    for playing in [false, true] {
        e.play = playing;
        frame(&mut e, &mut lib, vec![key(Key::Space)]);
        assert_eq!(e.play, playing);
        frame(&mut e, &mut lib, vec![release.clone()]);
        assert_eq!(e.play, playing);
    }
    e.save(&mut lib).unwrap();
    let reopened = Editor::open(&lib, e.key.clone(), &ctx).unwrap();
    assert_eq!(reopened.ink, [12, 34, 56, 255]);
    assert_eq!(reopened.secondary, e.secondary);
    assert_eq!(reopened.flat, e.flat);
    assert_eq!(reopened.flat.dimensions(), (360, 224));
    assert!(temp.starts_with(std::env::temp_dir()));
    fs::remove_dir_all(temp).unwrap();
}

#[test]
fn selection_mouse_gestures_and_tool_shortcuts() -> Result<()> {
    let ctx = Context::default();
    let root = std::env::temp_dir().join(format!("ts-tool-events-{}", std::process::id()));
    let mut lib = Library::new(
        root.join("pack"),
        root.join("src"),
        root.join("data"),
        ctx.clone(),
    );
    let prefs = Settings::default();
    let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
    e.dock = Default::default();
    let mut frame = |e: &mut Editor, events, modifiers| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1240., 720.))),
            events,
            modifiers,
            ..Default::default()
        };
        ctx.run(input, |ctx| {
            e.show(ctx, &mut lib, &prefs, prefs.shortcut(ctx, false, true))
                .unwrap();
        })
    };
    let key = |key| {
        [true, false]
            .map(|pressed| Event::Key {
                key,
                pressed,
                physical_key: None,
                repeat: false,
                modifiers: Modifiers::NONE,
            })
            .to_vec()
    };
    frame(&mut e, vec![], Modifiers::NONE);
    for (k, tool, filled) in [
        (Key::R, 9, false),
        (Key::R, 9, true),
        (Key::A, 10, false),
        (Key::A, 10, true),
        (Key::R, 9, true),
        (Key::R, 9, false),
    ] {
        frame(&mut e, key(k), Modifiers::NONE);
        assert_eq!(e.tool, tool);
        assert_eq!(e.tool_icon(tool).ends_with("_filled"), filled);
    }
    let icon = |out: &FullOutput, name: &str| {
        out.shapes
            .iter()
            .find(|s| {
                ctx.tex_manager()
                    .read()
                    .meta(s.shape.texture_id())
                    .is_some_and(|m| m.name == name)
            })
            .unwrap()
            .shape
            .visual_bounding_rect()
    };
    let select = frame(&mut e, key(Key::M), Modifiers::NONE);
    let mover = frame(&mut e, key(Key::D), Modifiers::NONE);
    assert_eq!(e.tool, 7);
    for name in ["ui/selection_add", "ui/flip_v"] {
        assert_eq!(icon(&select, name), icon(&mover, name));
    }
    let select = frame(&mut e, key(Key::M), Modifiers::NONE);
    let art = select
        .shapes
        .iter()
        .filter(|s| s.shape.texture_id() == e.texture.id())
        .map(|s| s.shape.visual_bounding_rect())
        .max_by(|a, b| a.width().total_cmp(&b.width()))
        .unwrap();
    let pitch = e.zoom * e.step as f32;
    let pos = art.min + Vec2::splat(4.5 * pitch);
    let press = |pos, pressed, modifiers| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Secondary,
        modifiers,
    };
    let primary_click = |pos, pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
    };
    frame(&mut e, vec![Event::PointerMoved(pos)], Modifiers::NONE);
    frame(&mut e, vec![primary_click(pos, true)], Modifiers::NONE);
    let outside = art.max + Vec2::splat(20.);
    frame(&mut e, vec![Event::PointerMoved(outside)], Modifiers::NONE);
    let dims = e.dims(e.cell(e.frame));
    assert_eq!(e.tools.path.last(), Some(&(dims.0 - 1, dims.1 - 1)));
    frame(&mut e, vec![primary_click(outside, false)], Modifiers::NONE);
    e.clear_selection();
    e.choose_tool(0);
    e.ink = [71, 33, 212, 255];
    let edge = pos2(art.left() - 10., pos.y);
    frame(&mut e, vec![Event::PointerMoved(edge)], Modifiers::NONE);
    frame(&mut e, vec![primary_click(edge, true)], Modifiers::NONE);
    frame(&mut e, vec![Event::PointerMoved(pos)], Modifiers::NONE);
    frame(&mut e, vec![primary_click(pos, false)], Modifiers::NONE);
    for x in 0..5 {
        assert_eq!(e.flat[(x * e.step, 4 * e.step)].0, e.ink);
    }
    e.history(false);
    e.set_selection([(4, 4), (5, 4)].into_iter().collect());
    let corner = art.min + Vec2::splat(4. * pitch + 1.);
    frame(&mut e, vec![Event::PointerMoved(corner)], Modifiers::NONE);
    frame(&mut e, vec![primary_click(corner, true)], Modifiers::NONE);
    assert!(e.tools.transform_drag.is_none());
    frame(&mut e, vec![primary_click(corner, false)], Modifiers::NONE);
    assert_eq!(e.flat[(4 * e.step, 4 * e.step)].0, e.ink);
    e.history(false);
    e.clear_selection();
    e.choose_tool(4);
    e.tools.mode = SelectionMode::Add;
    e.set_selection([(4, 4), (5, 4), (6, 4), (7, 4)].into_iter().collect());
    frame(&mut e, vec![Event::PointerMoved(pos)], Modifiers::NONE);
    for pressed in [true, false] {
        frame(
            &mut e,
            vec![press(pos, pressed, Modifiers::NONE)],
            Modifiers::NONE,
        );
    }
    assert_eq!(e.tools.mask.len(), 4);
    frame(
        &mut e,
        vec![press(pos, true, Modifiers::SHIFT)],
        Modifiers::SHIFT,
    );
    let end = pos + vec2(2. * pitch, 0.);
    frame(&mut e, vec![Event::PointerMoved(end)], Modifiers::NONE);
    frame(
        &mut e,
        vec![press(end, false, Modifiers::NONE)],
        Modifiers::NONE,
    );
    assert_eq!(*e.tools.mask, tools::Mask::from([(7, 4)]));
    assert_eq!(e.tools.mode, SelectionMode::Add);
    e.history(false);
    assert_eq!(e.tools.mask.len(), 4);
    let primary = |pos, pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
    };
    let toolbar = frame(&mut e, vec![], Modifiers::NONE);
    let invert = icon(&toolbar, "ui/selection_invert");
    let deselect = icon(&toolbar, "ui/deselect");
    assert!(
        invert.center().x > deselect.center().x
            && (invert.center().y - deselect.center().y).abs() < 2.
    );
    frame(
        &mut e,
        vec![Event::PointerMoved(invert.center())],
        Modifiers::NONE,
    );
    for down in [true, false] {
        frame(
            &mut e,
            vec![primary(invert.center(), down)],
            Modifiers::NONE,
        );
    }
    assert_eq!(e.tools.mask.len(), e.full_mask().len() - 4);
    assert!(!e.tools.mask.contains(&(4, 4)));
    e.clear_selection();
    for tool in [4, 5, 6] {
        e.choose_tool(tool);
        let out = frame(&mut e, vec![Event::PointerMoved(pos)], Modifiers::NONE);
        let outlined = |out: &FullOutput| {
            out.shapes.iter().any(|s| {
                matches!(&s.shape,Shape::Rect(r)
            if r.rect.contains(pos) && r.rect.width()==pitch && r.stroke.color==Color32::WHITE)
            })
        };
        assert!(outlined(&out), "tool {tool}");
        let down = frame(&mut e, vec![primary(pos, true)], Modifiers::NONE);
        assert!(!outlined(&down));
        frame(&mut e, vec![primary(pos, false)], Modifiers::NONE);
        assert!(!outlined(&frame(&mut e, vec![], Modifiers::NONE)));
        e.clear_selection();
        frame(&mut e, vec![Event::PointerMoved(end)], Modifiers::NONE);
    }
    for tool in [0, 1] {
        e.choose_tool(tool);
        let has_edge = |out: &FullOutput| {
            out.shapes.iter().any(|s| {
                matches!(&s.shape, Shape::LineSegment { points, stroke }
                if stroke.width == 3. && stroke.color == Color32::BLACK
                && points[0].distance(points[1]) == pitch)
            })
        };
        let out = frame(&mut e, vec![Event::PointerMoved(pos)], Modifiers::NONE);
        assert!(has_edge(&out), "tool {tool}");
        let down = frame(&mut e, vec![primary(pos, true)], Modifiers::NONE);
        assert!(!has_edge(&down));
        assert!(!has_edge(&frame(
            &mut e,
            vec![Event::PointerMoved(end)],
            Modifiers::NONE
        )));
        frame(&mut e, vec![primary(end, false)], Modifiers::NONE);
    }
    for mode in [0, 1, 2] {
        e.choose_tool(0);
        let space = |pressed| Event::Key {
            key: Key::Space,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let mut events = vec![Event::PointerMoved(pos)];
        if mode == 0 {
            events.extend(key(Key::H));
        }
        if mode == 1 {
            events.push(space(true));
        }
        let out = frame(&mut e, events, Modifiers::NONE);
        if mode != 2 {
            assert!(icon(&out, "cursor-tools/hand").contains(pos));
        }
        let button = |pos, pressed| Event::PointerButton {
            pos,
            pressed,
            button: if mode == 2 {
                PointerButton::Middle
            } else {
                PointerButton::Primary
            },
            modifiers: Modifiers::NONE,
        };
        let start = e.pan;
        frame(&mut e, vec![button(pos, true)], Modifiers::NONE);
        let moved = frame(&mut e, vec![Event::PointerMoved(end)], Modifiers::NONE);
        assert!(icon(&moved, "cursor-tools/hand_closed").contains(end));
        assert_eq!(e.pan - start, end - pos);
        frame(&mut e, vec![button(end, false)], Modifiers::NONE);
        if mode == 1 {
            frame(&mut e, vec![space(false)], Modifiers::NONE);
        }
    }
    assert!(!e.dirty);
    Ok(())
}

#[test]
fn interface_icon_roundtrip() {
    let ctx = Context::default();
    let temp = std::env::temp_dir().join(format!(
        "ts-icons-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut lib = Library::new(
        temp.join("icons"),
        temp.join("source"),
        temp.join("state"),
        ctx.clone(),
    );
    let open = |l: &Library| Editor::open(l, "tools/pencil.png".into(), &ctx).unwrap();
    let mut e = open(&lib);
    assert_eq!(e.step, 1);
    let main_zoom = e.zoom;
    for wheel in [false, true] {
        let mut events = vec![Event::PointerMoved(pos2(100., 100.))];
        if wheel {
            events.push(Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0., 60.),
                modifiers: Modifiers::NONE,
            });
        }
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(360., 260.))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                e.preview_panel(ui, &settings::CanvasPrefs::default())
            });
        });
    }
    assert_eq!(e.preview_zoom, 120);
    assert_eq!(e.zoom, main_zoom);
    let mut img = icons::original("tools/pencil");
    img.get_pixel_mut(0, 0).0 = [1, 2, 3, 255];
    e.stack = Stack::new(img.clone());
    e.save(&mut lib).unwrap();
    assert_eq!(
        library::art(&temp.join("icons/tools/pencil.png")).unwrap(),
        img
    );
    let mut e = open(&lib);
    assert_eq!(e.flat, img);
    e.restore_icon();
    e.save(&mut lib).unwrap();
    assert_eq!(open(&lib).flat, icons::original("tools/pencil"));
    std::fs::remove_dir_all(temp).unwrap();
}
#[test]
#[ignore]
fn campfire_seam_roundtrip() -> Result<()> {
    let ctx = Context::default();
    let _app = App::new(&ctx);
    let tmp = tempfile::tempdir()?;
    let mut lib = Library::new(
        tmp.path().join("pack"),
        SOURCE.into(),
        tmp.path().join("data"),
        ctx.clone(),
    );
    let key = PathBuf::from("Tiles_215.xnb");
    let mut e = Editor::open(&lib, key.clone(), &ctx)?;
    assert_eq!(e.layout, (48, 32, 8));
    let raw = xnb::read(&lib.source.join(&key))?;
    e.variant = 1;
    e.switch(2);
    let c = e.cell(2);
    let ink = [123, 45, 67, 255];
    e.record(e.stack.clone());
    for x in [14, 16] {
        for y in [14, 16] {
            e.stack.paint_cell(c, x, y, 2, ink, false);
        }
    }
    e.refresh();
    let mut expected = raw.clone();
    for x in [14, 15, 18, 19] {
        for y in [14, 15, 18, 19] {
            expected[(54 + x, 72 + y)] = image::Rgba(ink);
        }
    }
    e.change_layout((raw.width(), raw.height(), 1));
    assert!(
        e.stack.layers[0].bytes.as_slice() == expected.as_raw(),
        "{:?}",
        e.stack.layers[0]
            .bytes
            .iter()
            .zip(expected.as_raw())
            .enumerate()
            .find(|(_, (a, b))| a != b)
    );
    let expected = Stack::new(expected).composite();
    assert!(e.flat == expected);
    e.history(false);
    assert_eq!(e.variant, 1);
    assert!(!e.dirty);
    e.history(true);
    assert!(e.flat == expected);
    e.change_layout(e.detected);
    e.save(&mut lib)?;
    assert!(library::art(&lib.png(&key))? == expected);
    let mut reopened = Editor::open(&lib, key, &ctx)?;
    reopened.change_layout((raw.width(), raw.height(), 1));
    assert!(reopened.flat == expected && !reopened.dirty);
    Ok(())
}
#[test]
#[ignore]
fn connected_patch_crosses_seam_and_roundtrips() -> Result<()> {
    let ctx = Context::default();
    let _app = App::new(&ctx);
    let tmp = tempfile::tempdir()?;
    let mut lib = Library::new(
        tmp.path().join("pack"),
        SOURCE.into(),
        tmp.path().join("data"),
        ctx.clone(),
    );
    let key = PathBuf::from("Tiles_326.xnb");
    let mut e = Editor::open(&lib, key.clone(), &ctx)?;
    let mut raw = e.original_pixels.clone();
    e.sheet.as_ref().unwrap().image(&mut raw, false);
    assert_eq!(e.layout, (48, 48, 8));
    e.switch(3);
    let cell = e.cell(3);
    e.record(e.stack.clone());
    for (x, y, rx, ry) in [
        (14, 14, 14, 68),
        (16, 14, 18, 14),
        (14, 16, 14, 0),
        (16, 16, 18, 18),
    ] {
        e.stack.paint_cell(cell, x, y, 2, [5, 21, 89, 255], false);
        for dx in 0..2 {
            for dy in 0..2 {
                raw[(rx + dx, 270 + ry + dy)] = image::Rgba([5, 21, 89, 255]);
            }
        }
    }
    e.refresh();
    e.change_layout((234, 720, 1));
    assert!(e.stack.layers[0].bytes.as_slice() == raw.as_raw());
    e.history(false);
    assert_eq!(e.frame, 3);
    assert!(!e.dirty);
    e.history(true);
    e.change_layout(e.detected);
    e.save(&mut lib)?;
    let mut reopened = Editor::open(&lib, key, &ctx)?;
    reopened.change_layout((234, 720, 1));
    assert!(reopened.stack.layers[0].bytes.as_slice() == raw.as_raw());
    Ok(())
}
