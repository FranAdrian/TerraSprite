use super::*;
use serde::{Deserialize, Serialize};
// Keep the menu command's slot so saved shortcuts after it retain their indices.
pub const PLAYBACK: usize = 10;
const NEW_PROJECT: usize = 16;
const KEYMAP_VERSION: u8 = 5;
pub const LABELS: [&str; 29] = [
    "Lápiz",
    "Borrador",
    "Relleno",
    "Gotero",
    "Deshacer",
    "Rehacer",
    "Ajustar al lienzo",
    "Guardar",
    "Anterior",
    "Siguiente",
    "Reproducir / Pausar",
    "Rejilla",
    "Ver original",
    "Cambiar pincel 1×1 / 2×2",
    "Copiar",
    "Pegar",
    "Nuevo proyecto",
    "Mis proyectos",
    "Cerrar textura",
    "Preferencias",
    "Selección rectangular",
    "Lazo",
    "Varita mágica",
    "Transformar",
    "Línea",
    "Rectángulo",
    "Círculo / elipse",
    "Quitar selección",
    "Borrar selección",
];
pub fn label(index: usize) -> &'static str {
    if index < LABELS.len() {
        tr(LABELS[index])
    } else {
        tr(editor::EXTRA[index - LABELS.len()].1)
    }
}
type Colors = [[u8; 3]; 6];
const LIGHT: Colors = [
    [220, 230, 241],
    [241, 246, 252],
    [255, 255, 255],
    [190, 218, 250],
    [16, 92, 183],
    [25, 43, 70],
];
const BLUE_GAME: Colors = [
    [0, 49, 132],
    [51, 76, 191],
    [32, 60, 168],
    [28, 28, 114],
    [23, 23, 124],
    [238, 244, 255],
];
const BLUE: Colors = [
    [19, 24, 38],
    [32, 40, 60],
    [52, 64, 90],
    [72, 92, 129],
    [95, 175, 255],
    [238, 244, 255],
];
const VIOLET: Colors = [
    [34, 30, 46],
    [53, 48, 70],
    [77, 72, 98],
    [101, 94, 126],
    [213, 160, 255],
    [248, 237, 223],
];
const FOREST: Colors = [
    [16, 30, 31],
    [26, 48, 47],
    [42, 71, 66],
    [55, 99, 88],
    [97, 231, 172],
    [225, 250, 237],
];
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct CanvasPrefs {
    pub grid: bool,
    pub step: u32,
    pub preview: bool,
    pub tile: u32,
    pub light: [u8; 3],
    pub dark: [u8; 3],
    pub line: [u8; 3],
    pub strength: u8,
}
impl Default for CanvasPrefs {
    fn default() -> Self {
        Self {
            grid: true,
            step: 2,
            preview: true,
            tile: 12,
            light: [81; 3],
            dark: [70; 3],
            line: [0; 3],
            strength: 48,
        }
    }
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
pub enum Startup {
    Window,
    Maximized,
    Fullscreen,
}

// Use the live viewport, independent of the mode saved for future launches.
pub fn fullscreen(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
}

pub fn toggle_fullscreen(ctx: &Context) {
    // On Windows winit restores the previous placement (including maximized)
    // when it leaves borderless fullscreen.
    ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!fullscreen(ctx)));
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(default)]
pub struct HistoryLimits {
    pub steps: u32,
    pub mib: u32,
}
impl Default for HistoryLimits {
    fn default() -> Self {
        Self {
            steps: 200,
            mib: 256,
        }
    }
}
impl HistoryLimits {
    const MAX_STEPS: u32 = 999;
    const MAX_MIB: u32 = 4096;
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub language: i18n::Language,
    pub startup: Startup,
    // Physical screen pixels per logical pixel. None follows monitor DPI.
    ui_scale: Option<u8>,
    auto_contrast: bool,
    pub canvas: CanvasPrefs,
    pub history: HistoryLimits,
    colors: Colors,
    #[serde(default)]
    keymap_version: u8,
    pub keys: Vec<String>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            startup: Startup::Maximized,
            language: i18n::Language::English,
            ui_scale: None,
            auto_contrast: true,
            colors: LIGHT,
            canvas: CanvasPrefs::default(),
            history: HistoryLimits::default(),
            keymap_version: KEYMAP_VERSION,
            keys: [
                "B",
                "E",
                "G",
                "I",
                "Ctrl+Z",
                "Ctrl+Y",
                "F",
                "Ctrl+S",
                "Left",
                "Right",
                "",
                "Ctrl+G",
                "O",
                "X",
                "Ctrl+C",
                "Ctrl+V",
                "Ctrl+Shift+N",
                "Ctrl+O",
                "Ctrl+W",
                "F10",
                "M",
                "L",
                "W",
                "D",
                "U",
                "R",
                "A",
                "Ctrl+D",
                "Backspace",
            ]
            .into_iter()
            .chain(editor::EXTRA.iter().map(|t| t.2))
            .map(String::from)
            .collect(),
        }
    }
}
// Buttons can own keyboard focus without accepting text. Leave clipboard
// events to text inputs (including DragValue in edit mode) only.
pub fn typing(ctx: &Context) -> bool {
    ctx.memory(|m| m.focused())
        .is_some_and(|id| TextEdit::load_state(ctx, id).is_some())
}
fn chord(k: Key, m: Modifiers) -> String {
    format!(
        "{}{}{}{}",
        if m.ctrl { "Ctrl+" } else { "" },
        if m.alt { "Alt+" } else { "" },
        if m.shift { "Shift+" } else { "" },
        k.name()
    )
}
fn event(ctx: &Context, repeatable: &[&str]) -> Option<String> {
    ctx.input(|i| {
        if !i.focused {
            return None;
        }
        i.events.iter().find_map(|e| {
            if matches!(e, Event::Cut) {
                return Some("Ctrl+X".into());
            }
            if matches!(e, Event::Copy) {
                return Some(
                    if i.modifiers.shift {
                        "Ctrl+Shift+C"
                    } else {
                        "Ctrl+C"
                    }
                    .into(),
                );
            }
            if matches!(e, Event::Paste(_)) {
                return Some(
                    if i.modifiers.shift {
                        "Ctrl+Shift+V"
                    } else {
                        "Ctrl+V"
                    }
                    .into(),
                );
            }
            if let Event::Key {
                key,
                modifiers,
                pressed: true,
                repeat,
                ..
            } = e
            {
                let binding = chord(*key, *modifiers);
                (!repeat || repeatable.contains(&binding.as_str())).then_some(binding)
            } else {
                None
            }
        })
    })
}
impl Settings {
    pub fn load(path: &Path) -> Self {
        let mut prefs: Self = fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        prefs.keys.truncate(LABELS.len() + editor::EXTRA.len());
        // Migrate only the old defaults. A later manual swap must survive reload.
        if prefs.keymap_version == 0 {
            let layer = editor::EditCommand::NewLayer.index();
            let project_default = prefs.keys.get(NEW_PROJECT).is_some_and(|k| k == "Ctrl+N");
            let layer_default = prefs.keys.get(layer).is_some_and(|k| k == "Ctrl+Shift+N");
            if project_default && layer_default {
                prefs.keys.swap(NEW_PROJECT, layer);
            } else if project_default
                && prefs.keys.len() <= layer
                && !prefs.keys.iter().any(|k| k == "Ctrl+Shift+N")
            {
                prefs.keys[NEW_PROJECT] = "Ctrl+Shift+N".into();
            } else if layer_default && !prefs.keys.iter().any(|k| k == "Ctrl+N") {
                prefs.keys[layer] = "Ctrl+N".into();
            }
        }
        if prefs.keymap_version < 2 {
            // Outline reuses the old Silhouette slot. Keep custom bindings intact.
            let index = editor::EditCommand::Outline.index();
            if prefs.keys.get(index).is_some_and(String::is_empty)
                && !prefs.keys.iter().any(|key| key == "Shift+O")
            {
                prefs.keys[index] = "Shift+O".into();
            }
        }
        if prefs.keymap_version < 3 {
            if prefs.keys.get(28).is_some_and(|k| k == "Delete")
                && !prefs.keys.iter().any(|k| k == "Backspace")
            {
                prefs.keys[28] = "Backspace".into();
            }
        }
        if prefs.keymap_version < 4 {
            if prefs.keys.get(15).is_some_and(|k| k == "V")
                && !prefs.keys.iter().any(|k| k == "Ctrl+V")
            {
                prefs.keys[15] = "Ctrl+V".into();
            }
        }
        if prefs.keymap_version < 5 {
            if prefs.keys.get(14).is_some_and(|k| k == "C")
                && !prefs.keys.iter().any(|k| k == "Ctrl+C")
            {
                prefs.keys[14] = "Ctrl+C".into();
            }
            prefs.keymap_version = KEYMAP_VERSION;
        }
        if let Some(binding) = prefs.keys.get_mut(PLAYBACK) {
            binding.clear();
        }
        for k in Self::default().keys.into_iter().skip(prefs.keys.len()) {
            if prefs.keys.contains(&k) {
                prefs.keys.push(String::new())
            } else {
                prefs.keys.push(k)
            }
        }
        prefs.history.steps = prefs.history.steps.clamp(1, HistoryLimits::MAX_STEPS);
        prefs.history.mib = prefs.history.mib.clamp(1, HistoryLimits::MAX_MIB);
        prefs.canvas.step = prefs.canvas.step.clamp(1, 2);
        prefs.ui_scale = prefs.ui_scale.filter(|s| (1..=6).contains(s));
        prefs.canvas.tile = prefs.canvas.tile.clamp(4, 48);
        prefs
    }
    // Ctrl+N follows the visible page even if other documents are open.
    // Explicitly rebound keys take precedence over the contextual default.
    fn contextual_new(&self) -> bool {
        self.keys[NEW_PROJECT] == "Ctrl+Shift+N"
            && self.keys[editor::EditCommand::NewLayer.index()] == "Ctrl+N"
    }

    pub fn menu_key(&self, id: usize, editing: bool) -> &str {
        if !editing {
            if id == editor::EditCommand::NewLayer.index() {
                return "";
            }
            if id == NEW_PROJECT && self.contextual_new() {
                return "Ctrl+N";
            }
        }
        &self.keys[id]
    }

    pub fn shortcut(&self, ctx: &Context, blocked: bool, editing: bool) -> Option<usize> {
        // Follow the keyboard's repeat delay and rate only for Undo and Redo.
        let alt_redo = editor::EditCommand::RedoAlternate.index();
        let k = event(ctx, &[&self.keys[4], &self.keys[5], &self.keys[alt_redo]])?;
        let command = self.keys.iter().position(|v| *v == k);
        let clipboard = editing
            && matches!(
                k.as_str(),
                "Ctrl+C" | "Ctrl+V" | "Ctrl+Shift+C" | "Ctrl+Shift+V"
            );
        if blocked || (ctx.wants_keyboard_input() && (!clipboard || typing(ctx))) {
            // Function keys can toggle the window even over a modal or text field.
            let function_key = k.strip_prefix('F').is_some_and(|s| s.parse::<u8>().is_ok());
            return command
                .filter(|&id| function_key && id == editor::EditCommand::Fullscreen.index());
        }
        if !editing && command == Some(editor::EditCommand::NewLayer.index()) {
            return self.contextual_new().then_some(NEW_PROJECT);
        }
        command.or(match k.as_str() {
            "Ctrl+C" => Some(14),
            "Ctrl+V" => Some(15),
            "Ctrl+K" if self.keys[19] == "F10" => Some(19),
            "Escape" => Some(27),
            "Delete" if self.keys[28] == "Backspace" => Some(28),
            _ => None,
        })
    }
    pub fn hint(&self, i: usize) -> String {
        if self.keys[i].is_empty() {
            label(i).into()
        } else {
            format!("{} · {}", label(i), self.keys[i])
        }
    }
    fn scale(&self, ctx: &Context) -> (u8, u8) {
        let native = ctx.native_pixels_per_point().unwrap_or(1.);
        let requested = self.ui_scale.unwrap_or_else(|| {
            // Round ties down so 125% and 175% keep the existing icon size.
            (native * pixel::UNIT - 0.5).ceil().clamp(1., 6.) as u8
        });
        // Keep the menu, editor and Preferences accessible on smaller displays.
        let physical = ctx.screen_rect().size() * ctx.pixels_per_point();
        let limit = ((physical * pixel::UNIT / vec2(900., 500.)).min_elem() + 0.001)
            .floor()
            .clamp(1., 6.) as u8;
        (requested.min(limit), limit)
    }

    pub fn apply_scale(&self, ctx: &Context) {
        // Do not rebuild the font atlas for a transient minimized viewport.
        if ctx.input(|i| i.viewport().minimized == Some(true)) {
            return;
        }
        let (scale, _) = self.scale(ctx);
        let target = scale as f32 / pixel::UNIT;
        if (ctx.pixels_per_point() - target).abs() > 0.0001 {
            ctx.set_pixels_per_point(target);
            ctx.request_discard(tr("Ajustar la escala de la interfaz"));
        }
    }

    fn scale_picker(&mut self, ui: &mut Ui) {
        let (scale, limit) = self.scale(ui.ctx());
        ui.horizontal(|ui| {
            ui.label(tr("Escala de la interfaz"));
            let percent = |s: u8| format!("{} %", s as u16 * 50);
            let caption = match self.ui_scale {
                None => format!("{} ({})", tr("Automática"), percent(scale)),
                Some(s) => percent(s),
            };
            ComboBox::from_id_salt("ui-scale")
                .selected_text(caption)
                .width(192.)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.ui_scale, None, tr("Automática"));
                    for s in 1..=6 {
                        ui.add_enabled_ui(s <= limit, |ui| {
                            ui.selectable_value(&mut self.ui_scale, Some(s), percent(s))
                                .on_disabled_hover_text(tr(
                                    "Amplía la ventana para usar esta escala",
                                ));
                        });
                    }
                });
        });
        if self.ui_scale.is_some_and(|s| s > limit) {
            ui.label(i18n::insert(
                "Escala temporal de {} % para que quepa en la ventana.",
                scale as u16 * 50,
            ));
        }
    }

    pub fn apply(&self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Id::new("auto-contrast"), self.auto_contrast));
        let [bg, panel, card, hover, accent, fg] =
            self.colors.map(|[r, g, b]| Color32::from_rgb(r, g, b));
        ctx.style_mut(|s| {
            let v = &mut s.visuals;
            if v.dark_mode != (bg.r() < 128) {
                *v = if bg.r() < 128 {
                    Visuals::dark()
                } else {
                    Visuals::light()
                };
            }
            v.panel_fill = panel;
            v.window_fill = card;
            v.popup_shadow = egui::epaint::Shadow {
                offset: [4, 4],
                blur: 0,
                spread: 0,
                color: bg,
            };
            v.window_shadow = v.popup_shadow;
            v.extreme_bg_color = bg;
            v.faint_bg_color = panel;
            v.hyperlink_color = accent;
            v.override_text_color = Some(fg);
            v.window_corner_radius = CornerRadius::ZERO;
            v.menu_corner_radius = CornerRadius::ZERO;
            v.window_stroke = Stroke::new(2f32, bg);
            v.selection.bg_fill = accent.lerp_to_gamma(bg, 0.55);
            v.selection.stroke = Stroke::new(2f32, accent);
            let w = &mut v.widgets;
            for style in [
                &mut w.inactive,
                &mut w.hovered,
                &mut w.open,
                &mut w.active,
                &mut w.noninteractive,
            ] {
                style.corner_radius = CornerRadius::ZERO;
                // Keep hover and pressed borders inside the button's allocated rect.
                style.expansion = 0.;
                style.fg_stroke.color = fg;
                style.bg_stroke = Stroke::new(2f32, bg);
            }
            w.inactive.bg_fill = card;
            w.inactive.weak_bg_fill = card;
            for style in [&mut w.hovered, &mut w.open, &mut w.active] {
                style.weak_bg_fill = hover;
                style.bg_fill = hover;
                style.bg_stroke = Stroke::new(2f32, accent);
            }
            w.noninteractive.bg_fill = panel;
            v.slider_trailing_fill = true;
        });
    }
}
// Theme colors are opaque. Use the same pixel grid, hue strip and markers as
// the paint panel without introducing an alpha value that cannot be saved.
fn theme_color(ui: &mut Ui, rgb: &mut [u8; 3]) {
    let hex = |[r, g, b]: [u8; 3]| format!("#{r:02X}{g:02X}{b:02X}");
    let (rect, hit) = ui.allocate_exact_size(vec2(116., 30.), Sense::click());
    let id = hit.id.with("theme-color");
    if hit.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
        ui.data_mut(|d| d.insert_temp(id, (0_f32, hex(*rgb))));
    }
    let side = if ui.ctx().screen_rect().bottom() - rect.bottom() < 254. {
        AboveOrBelow::Above
    } else {
        AboveOrBelow::Below
    };
    egui::popup::popup_above_or_below_widget(
        ui,
        id,
        &hit,
        side,
        egui::popup::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_width(248.);
            ui.spacing_mut().item_spacing = Vec2::splat(4.);
            let (mut hue, mut code) = ui
                .data(|d| d.get_temp::<(f32, String)>(id))
                .unwrap_or_else(|| (0., hex(*rgb)));
            let before = *rgb;
            pixel::rgb_picker(ui, rgb, &mut hue);
            pixel::channels(ui, rgb, &mut hue);
            if before != *rgb {
                code = hex(*rgb);
            }
            ui.horizontal(|ui| {
                ui.label("Hex");
                if pixel::primary_field(
                    ui,
                    TextEdit::singleline(&mut code)
                        .desired_width(108.)
                        .char_limit(7),
                )
                .changed()
                {
                    let digits = code.trim_start_matches('#');
                    if digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()) {
                        if let Ok(value) = u32::from_str_radix(digits, 16) {
                            let [_, r, g, b] = value.to_be_bytes();
                            *rgb = [r, g, b];
                        }
                    }
                }
                if ui.button(tr("Aceptar")).clicked() {
                    ui.memory_mut(|m| m.close_popup());
                }
            });
            ui.data_mut(|d| d.insert_temp(id, (hue, code)));
        },
    );
    let fill = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
    let edge = if hit.hovered() || ui.memory(|m| m.is_popup_open(id)) {
        ui.visuals().hyperlink_color
    } else {
        ui.visuals().extreme_bg_color
    };
    ui.painter().rect_filled(rect, 0., edge);
    ui.painter().rect_filled(rect.shrink(pixel::UNIT), 0., fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        hex(*rgb),
        FontId::proportional(pixel::TYPE),
        pixel::legible(Color32::BLACK, fill),
    );
}

pub struct Dialog {
    pub draft: Settings,
    listen: Option<usize>,
    tab: usize,
    warning: String,
    confirm_reset: bool,
}
impl Dialog {
    pub fn capturing_key(&self) -> bool {
        self.listen.is_some()
    }

    pub fn new(current: &Settings, tab: usize) -> Self {
        Self {
            draft: current.clone(),
            listen: None,
            tab,
            warning: String::new(),
            confirm_reset: false,
        }
    }
    fn contents(&mut self, ui: &mut Ui) {
        if self.tab == 3 {
            self.listen = None;
            i18n::picker(ui, &mut self.draft.language);
        } else if self.tab == 1 {
            self.listen = None;
            let c = &mut self.draft.canvas;
            ui.horizontal(|ui| {
                ui.label(tr("Tamaño del pincel"));
                ui.selectable_value(&mut c.step, 2, "2×2");
                ui.selectable_value(&mut c.step, 1, "1×1");
            });
            ui.checkbox(&mut c.preview, tr("Previsualizar el color del lápiz"));
            ui.checkbox(&mut c.grid, tr("Mostrar rejilla al abrir una textura"));
            ui.horizontal(|ui| {
                ui.label(tr("Rejilla"));
                theme_color(ui, &mut c.line);
                pixel::slider(ui, &mut c.strength, 0., 255., tr("Opacidad"), "");
            });
            ui.separator();
            ui.label(tr("Fondo de transparencia"));
            ui.horizontal(|ui| {
                theme_color(ui, &mut c.light);
                theme_color(ui, &mut c.dark);
                pixel::slider(ui, &mut c.tile, 4., 48., tr("Cuadrícula"), " px");
            });
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 88.), Sense::hover());
            editor::checker(ui.painter(), r, r.min, c);
            if ui.button(tr("Restablecer lienzo")).clicked() {
                *c = CanvasPrefs::default();
                self.draft.history = HistoryLimits::default();
            }
            ui.separator();
            ui.label(tr("Historial de deshacer"));
            let limits = &mut self.draft.history;
            pixel::slider(
                ui,
                &mut limits.steps,
                1.,
                HistoryLimits::MAX_STEPS as f64,
                tr("Pasos por documento"),
                "",
            );
            pixel::slider(
                ui,
                &mut limits.mib,
                1.,
                HistoryLimits::MAX_MIB as f64,
                tr("Memoria por documento"),
                " MiB",
            );
        } else if self.tab == 2 {
            ui.label(tr(
                "Elige una acción y pulsa las teclas. Esc cancela la captura.",
            ));
            if self.draft.contextual_new() {
                ui.label(tr(
                    "Ctrl+N crea una capa en el editor y un proyecto en Mis proyectos o en el explorador.",
                ));
            }
            ScrollArea::vertical().max_height(320.).show(ui, |ui| {
                Grid::new("bindings")
                    .num_columns(2)
                    .min_col_width(190.)
                    .show(ui, |ui| {
                        for i in 0..self.draft.keys.len() {
                            if i == PLAYBACK {
                                continue;
                            }
                            ui.label(label(i));
                            let text = if self.listen == Some(i) {
                                tr("Pulsa una tecla…")
                            } else {
                                &self.draft.keys[i]
                            };
                            if ui.add_sized([168., 26.], Button::new(text)).clicked() {
                                self.listen = Some(i);
                                self.warning.clear();
                            }
                            ui.end_row();
                        }
                    });
            });
            if !self.warning.is_empty() {
                ui.label(&self.warning);
            }
            if ui.button(tr("Restablecer atajos")).clicked() {
                self.confirm_reset = true;
                self.listen = None;
                self.warning.clear()
            }
        } else {
            self.listen = None;
            self.draft.scale_picker(ui);
            ui.separator();
            let mut full = fullscreen(ui.ctx());
            let mut label = String::from(tr("Pantalla completa ahora"));
            let key = &self.draft.keys[editor::EditCommand::Fullscreen.index()];
            if !key.is_empty() {
                label.push_str("  ·  ");
                label.push_str(key);
            }
            if pixel::checkbox(ui, &mut full, &label).changed() {
                toggle_fullscreen(ui.ctx());
            }
            ui.label(tr("Ventana al iniciar TerraSprite"));
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.draft.startup, Startup::Window, tr("Normal"));
                ui.selectable_value(
                    &mut self.draft.startup,
                    Startup::Maximized,
                    tr("Maximizada"),
                );
                ui.selectable_value(
                    &mut self.draft.startup,
                    Startup::Fullscreen,
                    tr("Pantalla completa"),
                );
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                for (label, colors) in [
                    (tr("Claro"), LIGHT),
                    (tr("Azul noche"), BLUE),
                    ("Blue game", BLUE_GAME),
                    (tr("Violeta"), VIOLET),
                    (tr("Bosque"), FOREST),
                ] {
                    if ui
                        .selectable_label(self.draft.colors == colors, label)
                        .clicked()
                    {
                        self.draft.colors = colors
                    }
                }
            });
            ui.checkbox(&mut self.draft.auto_contrast,tr("Contraste automático de texto e iconos"))
                .on_hover_text(tr("Si el contraste baja de 4,5:1 se usa blanco o negro según el fondo. Los iconos multicolor se conservan."));
            let auto = self.draft.auto_contrast;
            Grid::new("colors")
                .num_columns(3)
                .min_col_width(115.)
                .show(ui, |ui| {
                    for (i, label) in [
                        tr("Fondo"),
                        tr("Paneles"),
                        tr("Contenedores"),
                        tr("Al pasar el ratón"),
                        tr("Contraste"),
                        tr("Texto"),
                    ]
                    .iter()
                    .enumerate()
                    {
                        ui.label(*label);
                        let [r, g, b] = self.draft.colors[5];
                        let text = Color32::from_rgb(r, g, b);
                        let rgb = &mut self.draft.colors[i];
                        theme_color(ui, rgb);
                        let bg = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                        let (bg, fg) = if i == 5 {
                            (ui.visuals().window_fill, bg)
                        } else {
                            (bg, text)
                        };
                        let effective = if auto { pixel::legible(fg, bg) } else { fg };
                        let (rect, hit) = ui.allocate_exact_size(vec2(116., 24.), Sense::hover());
                        ui.painter().rect_filled(rect, 0., bg);
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            tr("Texto visible"),
                            FontId::proportional(pixel::TYPE),
                            effective,
                        );
                        hit.on_hover_text(format!(
                            "{} · #{:02X}{:02X}{:02X}",
                            tr("Texto visible"),
                            effective.r(),
                            effective.g(),
                            effective.b()
                        ));
                        ui.end_row();
                    }
                });
        }
    }

    pub fn show(&mut self, ctx: &Context, current: &Settings) -> Option<bool> {
        let mut result = None;
        if let (Some(i), Some(k)) = (self.listen, event(ctx, &[])) {
            self.warning.clear();
            if k != "Escape" {
                if let Some(j) = self
                    .draft
                    .keys
                    .iter()
                    .position(|s| *s == k && *s != self.draft.keys[i])
                {
                    self.warning = format!("{}  ·  {}", label(j), k);
                } else {
                    self.draft.keys[i] = k;
                }
            }
            self.listen = None;
        }
        let modal = Modal::new("settings".into()).show(ctx, |ui| {
            ui.set_width(620.);
            ui.horizontal(|ui| {
                ui.heading(tr("Preferencias"));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(concat!("TerraSprite v", env!("CARGO_PKG_VERSION")));
                });
            });
            tabs::preferences(
                ui,
                &mut self.tab,
                &[
                    tr("Programa"),
                    tr("Lienzo"),
                    tr("Atajos de teclado"),
                    tr("Idioma"),
                ],
            );
            ScrollArea::vertical()
                .id_salt(("prefs-body", self.tab))
                .max_height((ctx.screen_rect().height() - 156.).max(160.))
                .auto_shrink([false, true])
                .show(ui, |ui| self.contents(ui));
            ui.separator();
            ui.horizontal(|ui| {
                if action(ui, tr("Guardar").into()) {
                    result = Some(true)
                }
                if ui.button(tr("Cancelar")).clicked() {
                    result = Some(false)
                }
            });
        });
        if !self.confirm_reset
            && !modal.any_popup_open
            && modal.backdrop_response.clicked()
            && self.draft == *current
        {
            result = Some(false);
        }
        if self.confirm_reset {
            result = None;
            if Modal::new("confirm_reset".into()).show(ctx,|ui|{
ui.set_width(360.);ui.heading(tr("¿Restablecer los atajos?"));
ui.label(tr("Se sustituirán todas las asignaciones por las predeterminadas. Guarda las preferencias para conservar el cambio."));
ui.horizontal(|ui|{
if ui.button(tr("Cancelar")).clicked()||ctx.input(|i|i.key_pressed(Key::Escape)){self.confirm_reset=false;}
if action(ui,tr("Restablecer").into()){self.draft.keys=Settings::default().keys;self.confirm_reset=false;}
});
}).should_close(){self.confirm_reset=false;}
        }
        result
    }
}
#[test]
fn shortcuts() {
    let s = Settings::default();
    for (i, k) in [Key::ArrowLeft, Key::ArrowRight].iter().enumerate() {
        assert_eq!(s.keys[i + 8], k.name());
    }
    assert!(s.keys[PLAYBACK].is_empty());
    assert_eq!(s.keys[11], chord(Key::G, Modifiers::CTRL));
    let ctx = Context::default();
    for (key, command) in [
        (Key::N, editor::EditCommand::NewLayer),
        (Key::U, editor::EditCommand::HueSaturation),
        (Key::M, editor::EditCommand::ColorCurve),
    ] {
        let input = RawInput {
            modifiers: Modifiers::CTRL,
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            assert_eq!(s.shortcut(ctx, false, true), Some(command.index()));
            assert_eq!(s.shortcut(ctx, true, true), None);
            if key == Key::N {
                assert_eq!(s.shortcut(ctx, false, false), Some(NEW_PROJECT));
                assert_eq!(s.shortcut(ctx, true, false), None);
                let mut custom = s.clone();
                custom.keys[NEW_PROJECT] = "Ctrl+F8".into();
                assert_eq!(custom.menu_key(NEW_PROJECT, false), "Ctrl+F8");
                assert_eq!(custom.shortcut(ctx, false, false), None);
            }
        });
    }
    assert!(serde_json::from_slice::<Settings>(&serde_json::to_vec(&s).unwrap()).unwrap() == s);
}
#[test]
fn erase_shortcuts() {
    let ctx = Context::default();
    let prefs = Settings::default();
    assert_eq!(prefs.keys[28], "Backspace");
    for key in [Key::Delete, Key::Backspace] {
        let _ = ctx.run(
            RawInput {
                events: vec![Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                ..Default::default()
            },
            |ctx| {
                assert_eq!(prefs.shortcut(ctx, false, true), Some(28));
                assert_eq!(prefs.shortcut(ctx, true, true), None);
            },
        );
    }
}
#[test]
fn outline_migration_keeps_custom_keys() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("settings.json");
    let index = editor::EditCommand::Outline.index();
    let mut profile = Settings::default();
    profile.keymap_version = 1;
    profile.keys[index].clear();
    model::atomic(&path, &serde_json::to_vec(&profile)?)?;
    let upgraded = Settings::load(&path);
    assert_eq!(upgraded.keys[index], "Shift+O");
    let ctx = Context::default();
    let _ = ctx.run(
        RawInput {
            modifiers: Modifiers::SHIFT,
            events: vec![Event::Key {
                key: Key::O,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::SHIFT,
            }],
            ..Default::default()
        },
        |ctx| {
            assert_eq!(upgraded.shortcut(ctx, false, true), Some(index));
            assert_eq!(upgraded.shortcut(ctx, true, true), None);
        },
    );
    profile.keys[0] = "Shift+O".into();
    model::atomic(&path, &serde_json::to_vec(&profile)?)?;
    assert!(Settings::load(&path).keys[index].is_empty());
    profile.keys[index] = "Ctrl+F9".into();
    model::atomic(&path, &serde_json::to_vec(&profile)?)?;
    assert_eq!(Settings::load(&path).keys[index], "Ctrl+F9");
    Ok(())
}

#[test]
fn migrate_layer_and_project_shortcuts_once() -> Result<()> {
    let layer = editor::EditCommand::NewLayer.index();
    let path = std::env::temp_dir().join(format!("ts-keys-{}.json", std::process::id()));
    let mut old = Settings::default();
    old.keys.swap(NEW_PROJECT, layer);
    let mut profile = serde_json::to_value(&old)?;
    profile.as_object_mut().unwrap().remove("keymap_version");
    model::atomic(&path, &serde_json::to_vec(&profile)?)?;
    let migrated = Settings::load(&path);
    assert_eq!(migrated.keys[layer], "Ctrl+N");
    assert_eq!(migrated.keys[NEW_PROJECT], "Ctrl+Shift+N");
    assert_eq!(migrated.keys.iter().filter(|k| *k == "Ctrl+N").count(), 1);

    profile["keys"][layer] = "Ctrl+F6".into();
    model::atomic(&path, &serde_json::to_vec(&profile)?)?;
    let custom = Settings::load(&path);
    assert_eq!(custom.keys[layer], "Ctrl+F6");
    assert_eq!(custom.keys[NEW_PROJECT], "Ctrl+N");
    model::atomic(&path, &serde_json::to_vec(&old)?)?;
    assert_eq!(Settings::load(&path).keys, old.keys);
    fs::remove_file(path)?;
    Ok(())
}

#[test]
fn theme_swatch_opens_the_paint_picker_and_changes_only_the_draft() {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    app.projects.clear();
    app.dialog = Some(Dialog::new(&app.prefs, 0));
    let original = app.prefs.colors;
    let [r, g, b] = original[0];
    let color_text = format!("#{r:02X}{g:02X}{b:02X}");
    let frame = |app: &mut App, events| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 820.))),
                events,
                ..Default::default()
            },
            |ctx| app.view(ctx).unwrap(),
        )
    };
    let button = |pos, pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
    };
    let click = |app: &mut App, pos| {
        frame(app, vec![Event::PointerMoved(pos)]);
        frame(app, vec![button(pos, true)]);
        frame(app, vec![button(pos, false)]);
    };
    for _ in 0..3 {
        frame(&mut app, vec![]);
    }
    let pos = frame(&mut app, vec![])
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.job.text == color_text => {
                Some(t.visual_bounding_rect().center())
            }
            _ => None,
        })
        .unwrap();
    click(&mut app, pos);
    frame(&mut app, vec![]);
    let picker = frame(&mut app, vec![]);
    let grid: Vec<_> = picker
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Rect(r) if r.rect.size() == Vec2::splat(4.) => Some(r.rect),
            _ => None,
        })
        .collect();
    assert!(grid.len() > 600);
    click(&mut app, grid[grid.len() / 2].center());
    assert_ne!(app.dialog.as_ref().unwrap().draft.colors[0], original[0]);
    assert_eq!(app.prefs.colors, original);
}

#[test]
fn fullscreen_controls_use_live_state_and_keep_startup_setting() {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    app.projects.clear();
    let frame = |app: &mut App, full: bool, events| {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 820.))),
            events,
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .fullscreen = Some(full);
        ctx.run(input, |ctx| app.view(ctx).unwrap())
    };
    let f11 = |pressed| Event::Key {
        key: Key::F11,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let check = |out: FullOutput, expected| {
        let changes: Vec<_> = out.viewport_output[&ViewportId::ROOT]
            .commands
            .iter()
            .filter_map(|cmd| match cmd {
                ViewportCommand::Fullscreen(on) => Some(*on),
                _ => None,
            })
            .collect();
        assert_eq!(changes, expected);
    };
    frame(&mut app, false, vec![]);
    check(frame(&mut app, false, vec![f11(true)]), vec![true]);
    check(frame(&mut app, true, vec![f11(true)]), Vec::<bool>::new());
    frame(&mut app, true, vec![f11(false)]);
    app.dialog = Some(Dialog::new(&app.prefs, 0));
    check(frame(&mut app, true, vec![f11(true)]), vec![false]);
    frame(&mut app, false, vec![f11(false)]);
    for _ in 0..3 {
        frame(&mut app, true, vec![]);
    }
    let pos = frame(&mut app, true, vec![])
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.job.text.starts_with("Pantalla completa ahora") => {
                Some(t.visual_bounding_rect().center())
            }
            _ => None,
        })
        .unwrap();
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(&mut app, true, vec![Event::PointerMoved(pos)]);
    frame(&mut app, true, vec![button(true)]);
    check(frame(&mut app, true, vec![button(false)]), vec![false]);
    let dialog = app.dialog.as_mut().unwrap();
    assert!(dialog.draft.startup == Startup::Maximized && app.prefs.startup == Startup::Maximized);
    dialog.tab = 2;
    dialog.listen = Some(0);
    check(frame(&mut app, false, vec![f11(true)]), Vec::new());
    assert!(app.dialog.as_ref().unwrap().warning.contains("F11"));
}

#[test]
fn both_redo_bindings_support_key_repeat_and_reassignment() {
    let ctx = Context::default();
    let alt = editor::EditCommand::RedoAlternate.index();
    let mut prefs = Settings::default();
    let press = |prefs: &Settings, key, modifiers, expected| {
        let input = RawInput {
            modifiers,
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            assert_eq!(prefs.shortcut(ctx, false, true), expected);
            assert_eq!(prefs.shortcut(ctx, true, true), None);
        });
    };
    for _ in 0..2 {
        press(
            &prefs,
            Key::Z,
            Modifiers::CTRL | Modifiers::SHIFT,
            Some(alt),
        );
        press(&prefs, Key::Y, Modifiers::CTRL, Some(5));
    }
    prefs.keys[alt] = "Ctrl+F9".into();
    press(&prefs, Key::Z, Modifiers::CTRL | Modifiers::SHIFT, None);
    press(&prefs, Key::F9, Modifiers::CTRL, Some(alt));
}

#[test]
fn held_shortcuts_only_repeat_history() {
    let mut prefs = Settings::default();
    let ctx = Context::default();
    let press = |prefs: &Settings, key, expected, repeated| {
        let input = RawInput {
            modifiers: Modifiers::CTRL,
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            }],
            ..Default::default()
        };
        // egui marks a second press without a release as a repeat.
        let _ = ctx.run(input, |ctx| {
            assert_eq!(prefs.shortcut(ctx, false, true), expected);
            assert_eq!(prefs.shortcut(ctx, true, true), None);
            if repeated {
                assert!(event(ctx, &[]).is_none());
            }
        });
    };
    for (key, id) in [(Key::Z, 4), (Key::Y, 5), (Key::S, 7)] {
        press(&prefs, key, Some(id), false);
        press(&prefs, key, (id != 7).then_some(id), true);
    }
    prefs.keys[4] = "Ctrl+F6".into();
    prefs.keys[5] = "Ctrl+F7".into();
    press(&prefs, Key::Z, None, true);
    for (key, id) in [(Key::F6, 4), (Key::F7, 5)] {
        press(&prefs, key, Some(id), false);
        press(&prefs, key, Some(id), true);
    }
}

#[test]
fn interface_scale_is_independent_of_monitor_dpi() {
    let ctx = Context::default();
    let mut settings = Settings::default();
    let render = |prefs: &Settings, native: f32, size: Vec2| {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                size / (ctx.zoom_factor() * native),
            )),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(native);
        let out = ctx.run(input, |ctx| prefs.apply_scale(ctx));
        out.pixels_per_point * pixel::UNIT
    };
    let screen = vec2(3840., 2160.);
    for native in [1., 1.25, 1.5, 1.75, 2., 2.25] {
        settings.ui_scale = None;
        assert_eq!(
            render(&settings, native, screen),
            (native * pixel::UNIT).floor()
        );
        for scale in 1..=6 {
            settings.ui_scale = Some(scale);
            assert!((render(&settings, native, screen) - scale as f32).abs() < 0.001);
        }
    }
    assert_eq!(render(&settings, 1., vec2(960., 640.)), 2.);
    assert_eq!(render(&settings, 1., screen), 6.);
}

#[test]
fn preview_cancel_and_save_interface_scale() {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    app.state = std::env::temp_dir().join(format!("ts-scale-{}", std::process::id()));
    app.projects.clear();
    let frame = |app: &mut App, events| {
        let mut input = RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                vec2(1920., 1080.) / (ctx.zoom_factor() * 1.5),
            )),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(1.5);
        ctx.run(input, |ctx| app.view(ctx).unwrap())
    };
    let click = |app: &mut App, text: &str| {
        // Allow the modal to measure its contents and recenter after a DPI change.
        for _ in 0..4 {
            frame(app, vec![]);
        }
        let out = frame(app, vec![]);
        let pos = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.job.text == text => {
                    Some(t.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Falta {text}"));
        frame(app, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                vec![Event::PointerButton {
                    pos,
                    pressed,
                    button: PointerButton::Primary,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
    };
    for save in [false, true] {
        app.dialog = Some(Dialog::new(&app.prefs, 0));
        click(&mut app, "Automática (150 %)");
        click(&mut app, "100 %");
        assert_eq!(frame(&mut app, vec![]).pixels_per_point, 1.);
        click(&mut app, if save { "Guardar" } else { "Cancelar" });
        assert!(app.dialog.is_none());
        let expected = if save { 1. } else { 1.5 };
        assert_eq!(frame(&mut app, vec![]).pixels_per_point, expected);
    }
    let file = app.state.join("settings.json");
    assert_eq!(Settings::load(&file).ui_scale, Some(2));
    fs::remove_file(file).unwrap();
}

#[test]
fn previous_bindings_and_canvas() {
    let mut s = Settings::default();
    assert_eq!(s.keys.len(), LABELS.len() + editor::EXTRA.len());
    let path = std::env::temp_dir().join(format!("ts-prefs-{}.json", std::process::id()));
    s.keys[0] = s.keys[NEW_PROJECT].clone();
    s.keys.truncate(NEW_PROJECT);
    let mut data = serde_json::to_value(&s).unwrap();
    data["keys"][PLAYBACK] = "Space".into();
    data.as_object_mut().unwrap().remove("canvas");
    data.as_object_mut().unwrap().remove("startup");
    data.as_object_mut().unwrap().remove("ui_scale");
    model::atomic(&path, &serde_json::to_vec(&data).unwrap()).unwrap();
    let mut migrated = Settings::load(&path);
    assert_eq!(&migrated.keys[..16], s.keys);
    assert_eq!(migrated.keys[16], "");
    assert_eq!(migrated.keys[19], "F10");
    assert_eq!(
        migrated.keys[editor::EditCommand::HueSaturation.index()],
        "Ctrl+U"
    );
    assert_eq!(
        migrated.keys[editor::EditCommand::ColorCurve.index()],
        "Ctrl+M"
    );
    assert!(migrated.startup == Startup::Maximized);
    assert_eq!(migrated.ui_scale, None);
    migrated.ui_scale = Some(3);
    migrated.startup = Startup::Window;
    migrated.canvas.step = 1;
    migrated.canvas.preview = false;
    migrated.canvas.light = [30, 50, 100];
    model::atomic(&path, &serde_json::to_vec(&migrated).unwrap()).unwrap();
    assert!(Settings::load(&path) == migrated);
    fs::remove_file(path).unwrap();
}
