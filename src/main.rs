#![windows_subsystem = "windows"]
mod editor;
mod frames;
mod pixel;
mod projects;
mod resources;
mod tabs;
mod trash;
mod updates;
use pixel::ICON;
use tabs::{Close, Page, Tab};
mod library;
mod model;
mod palettes;
mod xnb;
use anyhow::Result;
use editor::Editor;
use eframe::egui::{self, *};
mod i18n;
mod icons;
use crate::i18n::tr;
use image::RgbaImage;
use library::Library;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
const SOURCE: &str = r"C:\Program Files (x86)\Steam\steamapps\common\Terraria\Content\Images";
mod menu;
mod settings;
mod source;
use menu::MenuAction;
use settings::{Dialog, Settings};
fn icon(ui: &mut Ui, s: &str, hint: &str) -> bool {
    let hit = ui.add(Button::new("").min_size(vec2(30., 28.)));
    icons::draw(
        ui.painter(),
        s,
        hit.rect.center(),
        ui.visuals().text_color(),
    );
    hit.on_hover_text(hint).clicked()
}
fn action(ui: &mut Ui, s: String) -> bool {
    ui.add(
        Button::new(
            RichText::new(s)
                .color(ui.visuals().extreme_bg_color)
                .strong(),
        )
        .fill(ui.visuals().hyperlink_color)
        .min_size(vec2(110., 34.)),
    )
    .clicked()
}
fn name(p: &Path) -> String {
    p.file_name()
        .unwrap()
        .to_string_lossy()
        .trim_start_matches("TerraSprite-")
        .into()
}
struct App {
    updates: updates::Updates,
    maximize_attempts: u8,
    paste_received: bool,
    gallery: bool,
    prefs: Settings,
    layouts: editor::Layouts,
    dialog: Option<Dialog>,
    root: PathBuf,
    state: PathBuf,
    source: PathBuf,
    covers: std::collections::HashMap<PathBuf, projects::Cover>,
    projects: Vec<(PathBuf, usize)>,
    project_zoom: i32,
    trash_zoom: i32,
    libraries: std::collections::HashMap<PathBuf, Library>,
    page: Page,
    tabs: Vec<Tab>,
    tab_bar: tabs::TabBar,
    new: bool,
    new_initial: Option<(String, String)>,
    project_prompt: Option<projects::Prompt>,
    delete_texture: Option<(PathBuf, PathBuf)>,
    trash: Option<trash::Trash>,
    title: String,
    author: String,
    msg: String,
    exit: Option<Close>,
    workshop: bool,
}
impl App {
    #[cfg(test)]
    fn new(ctx: &Context) -> Self {
        let mut prefs = Settings::default();
        prefs.language = i18n::Language::Spanish;
        Self::with_settings(ctx, prefs)
    }
    fn with_settings(ctx: &Context, prefs: Settings) -> Self {
        ctx.options_mut(|options| options.zoom_with_keyboard = false);
        let mut fonts = FontDefinitions::default();
        fonts.font_data.insert(
            "scripts".into(),
            FontData::from_static(include_bytes!("../fonts/TerraSpriteScripts.ttf")).into(),
        );
        fonts.font_data.insert(
            "terrasprite".into(),
            FontData::from_static(pixel::FONT).into(),
        );
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let face = fonts.families.get_mut(&family).unwrap();
            face.insert(0, "terrasprite".into());
            face.insert(1, "scripts".into());
        }
        ctx.set_fonts(fonts);
        pixel::install(ctx);
        ctx.style_mut(|s| {
            s.visuals = Visuals::dark();
            s.spacing.scroll.bar_width = 12.;
            s.spacing.scroll.floating_width = 8.;
            s.spacing.scroll.bar_inner_margin = 4.;
            s.spacing.item_spacing = vec2(6., 6.);
            s.spacing.interact_size.y = 24.;
            s.spacing.button_padding = vec2(8., 4.);
            for style in [
                TextStyle::Small,
                TextStyle::Body,
                TextStyle::Button,
                TextStyle::Monospace,
                TextStyle::Heading,
            ] {
                s.text_styles
                    .insert(style, FontId::proportional(pixel::TYPE));
            }
        });
        let state = dirs::data_local_dir().unwrap().join("TerraSprite");
        let source = source::initial(&state);
        let root = dirs::document_dir()
            .unwrap()
            .join("My Games/Terraria/ResourcePacks");

        prefs.apply(ctx);
        let mut app = Self {
            updates: updates::Updates::new(ctx),
            paste_received: false,
            maximize_attempts: if prefs.startup == settings::Startup::Maximized {
                3
            } else {
                0
            },
            gallery: false,
            layouts: editor::Layouts::load(&state),
            prefs,
            dialog: None,
            root,
            state,
            source,
            projects: vec![],
            project_zoom: 0,
            trash_zoom: 0,
            covers: Default::default(),
            libraries: Default::default(),
            page: Page::Home,
            tabs: vec![],
            tab_bar: tabs::TabBar::default(),
            new: false,
            new_initial: None,
            project_prompt: None,
            delete_texture: None,
            trash: None,
            title: String::new(),
            author: String::new(),
            msg: String::new(),
            exit: None,
            workshop: false,
        };
        app.scan();
        app
    }
    fn scan(&mut self) {
        self.covers.clear();
        self.projects = fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("TerraSprite-")
                    && p.join("pack.json").is_file()
            })
            .map(|p| {
                let n = library::edited(&p).len();
                (p, n)
            })
            .collect();
        self.projects.sort();
    }
    fn create(&mut self) -> Result<PathBuf> {
        let n = self.title.trim();
        anyhow::ensure!(
            projects::valid(n) && !self.author.trim().is_empty(),
            tr("Indica un nombre válido y un autor.")
        );
        let dir = self.root.join(format!("TerraSprite-{n}"));
        fs::create_dir_all(&self.root)?;
        anyhow::ensure!(!dir.exists(), tr("Ya hay un proyecto con ese nombre."));
        fs::create_dir(&dir)?;
        model::atomic(
            &dir.join("pack.json"),
            &serde_json::to_vec_pretty(
                &serde_json::json!({"Name":n,"Author":self.author.trim(),"Description":i18n::native("Retexturas de {}").replacen("{}",n,1),"Version":{"major":1,"minor":0}}),
            )?,
        )?;
        pixel::emblem().save(dir.join(ICON))?;
        self.title.clear();
        self.new = false;
        Ok(dir)
    }
    fn set_source(&mut self, ctx: &Context, folder: PathBuf) -> Result<()> {
        model::atomic(
            &self.state.join("source.txt"),
            folder.to_string_lossy().as_bytes(),
        )?;
        self.source = folder;
        let icons = icons::root();
        let mut catalog = None;
        for (dir, lib) in &mut self.libraries {
            if dir != &icons {
                let entries = catalog.get_or_insert_with(|| Library::catalog(&self.source));
                lib.reload_source(&self.source, entries.clone(), ctx);
            }
        }
        if let Page::Explorer(dir) = &self.page {
            if let Some(lib) = self.libraries.get_mut(dir) {
                lib.query.clear();
                lib.only = false;
            }
        }
        ctx.request_repaint();
        Ok(())
    }
    fn view(&mut self, ctx: &Context) -> Result<()> {
        self.dialog
            .as_ref()
            .map_or(self.prefs.language, |d| d.draft.language)
            .activate();
        self.dialog
            .as_ref()
            .map_or(&self.prefs, |d| &d.draft)
            .apply_scale(ctx);
        let mut shortcut = if self.dialog.as_ref().is_some_and(Dialog::capturing_key) {
            None
        } else {
            self.prefs.shortcut(
                ctx,
                self.tab_bar.dragging()
                    || self.updates.busy()
                    || self.layouts.editing()
                    || self.gallery
                    || self.dialog.is_some()
                    || self
                        .editor()
                        .is_some_and(|e| e.resizing() || e.has_command_dialog())
                    || self.exit.is_some()
                    || self.trash.is_some()
                    || self.project_prompt.is_some()
                    || self.delete_texture.is_some()
                    || self.new
                    || self.workshop
                    || !self.msg.is_empty(),
                self.active().is_some(),
            )
        };
        let mut project_action = None;
        let popup_open = ctx.memory(|m| m.any_popup_open());
        let mut source_action = None;
        let mut open = None;
        if ctx.input(|i| i.viewport().close_requested()) && self.any_dirty() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.exit = Some(Close::All);
        }
        match self.menu(ctx) {
            Some(MenuAction::Update) => self.begin_update(ctx)?,
            Some(MenuAction::Command(i)) => shortcut = Some(i),
            Some(MenuAction::Icons) => self.gallery = true,
            Some(MenuAction::Workshop) => self.workshop = true,
            Some(MenuAction::Palette(action)) => {
                if let Some(i) = self.active() {
                    self.tabs[i].editor.palette_action = Some(action);
                }
            }
            Some(MenuAction::Resize) => {
                if let Some(i) = self.active() {
                    self.tabs[i].editor.request_size();
                }
            }
            Some(MenuAction::TogglePanel(id)) => {
                if let Some(i) = self.active() {
                    self.tabs[i].editor.toggle_panel(id);
                    ctx.request_repaint();
                }
            }
            Some(MenuAction::Layout(action)) => {
                if let Some(i) = self.active() {
                    self.layouts.action(action, &mut self.tabs[i].editor)?;
                    ctx.request_repaint();
                }
            }
            Some(MenuAction::ResetPanels) => {
                if let Some(i) = self.active() {
                    self.tabs[i].editor.reset_panels();
                }
            }
            Some(MenuAction::Source) => source_action = Some(source::Action::Browse),
            Some(MenuAction::Quit) => self.request_close(ctx, Close::All),
            None => {}
        }
        match shortcut {
            Some(i) if i == editor::EditCommand::Fullscreen.index() => {
                self.maximize_attempts = 0;
                settings::toggle_fullscreen(ctx);
                shortcut = None;
            }
            Some(7) => {
                if let Some(i) = self.active() {
                    self.save_tab(ctx, i)?;
                }
            }
            Some(16) => self.new = true,
            Some(17) => self.navigate(ctx, Page::Home),
            Some(18) => {
                if let Some(i) = self.active() {
                    self.request_close(ctx, Close::Tab(i));
                }
            }
            Some(19) => self.dialog = Some(Dialog::new(&self.prefs, 0)),
            Some(i) if i == editor::EditCommand::Shortcuts.index() => {
                self.dialog = Some(Dialog::new(&self.prefs, 2))
            }
            _ => {}
        }
        self.header(ctx)?;
        if let Some(dir) = self.directory().map(Path::to_owned) {
            let mut pick = None;
            let active = self.active();
            let lib = self.libraries.get_mut(&dir).unwrap();
            if let Some(i) = active {
                let editor = &mut self.tabs[i].editor;
                editor.show(ctx, lib, &self.prefs, shortcut)?;
                editor.size_dialog(ctx);
                self.layouts.dialog(ctx, editor)?;
                if self.tab_bar.dragging() {
                    ctx.set_cursor_icon(CursorIcon::Default);
                }
            } else {
                CentralPanel::default().show(ctx, |ui| {
                    ui.add_space(12.);
                    pick = lib.explorer(ui, &mut source_action);
                });
            }
            if self.workshop {
                if Modal::new("workshop".into()).show(ctx,|ui|{
ui.set_width(400.);if pixel::dialog_title(ui,"Steam Workshop"){self.workshop=false;}
ui.label(tr("Prueba el paquete en Terraria. Para compartirlo abre Workshop → Publicar paquetes de recursos, selecciona tu proyecto y revisa la visibilidad."));
if ui.button(tr("Abrir carpeta del paquete")).clicked(){if let Err(e)=projects::open_folder(&lib.dir){self.msg=e.to_string()}}
if ui.add_enabled(!lib.edited.is_empty(),Button::new(tr("Abrir Terraria en Steam"))).clicked(){if let Err(e)=Command::new("explorer.exe").arg("steam://rungameid/105600").spawn(){self.msg=e.to_string()}self.workshop=false}

}).should_close(){self.workshop=false;}
            }
            if let Some((key, action)) = pick {
                self.texture_action(ctx, dir, key, action)?;
            }
        } else {
            CentralPanel::default()
                .frame(
                    Frame::NONE
                        .fill(ctx.style().visuals.extreme_bg_color)
                        .inner_margin(32),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let accent = ui.visuals().hyperlink_color;
                        let title = |ui: &mut Ui, s: &str| {
                            let text = ui.painter().layout_no_wrap(
                                s.to_owned(),
                                FontId::proportional(pixel::TYPE),
                                accent,
                            );
                            let (rect, hit) = ui.allocate_exact_size(text.size(), Sense::click());
                            if hit.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            let down = hit.is_pointer_button_down_on();
                            let fg = ui.visuals().text_color();
                            let color = if down {
                                accent.lerp_to_gamma(fg, 0.5)
                            } else if hit.hovered() || hit.has_focus() {
                                fg
                            } else {
                                accent
                            };
                            let pos = rect.min + vec2(0., if down { pixel::UNIT } else { 0. });
                            ui.painter()
                                .galley_with_override_text_color(pos, text, color);
                            if hit.hovered() || hit.has_focus() {
                                ui.painter().hline(
                                    rect.x_range(),
                                    rect.bottom() + pixel::UNIT,
                                    Stroke::new(pixel::UNIT, color),
                                );
                            }
                            hit.widget_info(|| {
                                WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), s)
                            });
                            hit.clicked()
                        };
                        if title(ui, tr("MIS PROYECTOS")) {
                            self.scan();
                        }
                        ui.add_space(6.);
                        let (divider, _) =
                            ui.allocate_exact_size(vec2(pixel::UNIT, pixel::TYPE), Sense::hover());
                        ui.painter().rect_filled(divider, 0., accent);
                        ui.add_space(6.);
                        if title(ui, tr("PAPELERA")) {
                            match trash::Trash::read(self, ctx) {
                                Ok(trash) => self.trash = Some(trash),
                                Err(e) => self.msg = e.to_string(),
                            }
                        }
                    });
                    ui.add_space(16.);
                    if self.trash.is_none() {
                        let steps = pixel::zoom_steps(ui, ui.available_rect_before_wrap());
                        self.project_zoom = (self.project_zoom + steps).clamp(-3, 5);
                    }
                    ScrollArea::vertical().id_salt("projects").show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(16., 16.);
                        let desired = 256. * 1.18_f32.powi(self.project_zoom);
                        let cols = ((ui.available_width() + 16.) / (desired + 16.))
                            .floor()
                            .max(1.);
                        let width = ((ui.available_width() + 16.) / cols - 16.)
                            .min(desired * 1.15)
                            .floor();
                        let size = vec2(width, width + 66.);
                        ui.horizontal_wrapped(|ui| {
                            let (rect, hit) = ui.allocate_exact_size(size, Sense::click());
                            if hit.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            let painter = ui.painter_at(rect);
                            pixel::card(&painter, rect, hit.hovered());
                            let accent = ui.visuals().hyperlink_color;
                            icons::draw(
                                &painter,
                                "ui/plus_circle",
                                rect.center() - vec2(0., 18.),
                                accent,
                            );
                            painter.text(
                                rect.center() + vec2(0., 20.),
                                Align2::CENTER_CENTER,
                                tr("Nuevo"),
                                FontId::proportional(pixel::TYPE),
                                accent,
                            );
                            if !popup_open && hit.clicked() {
                                self.new = true;
                            }
                            for (path, count) in &self.projects {
                                let (r, res) = ui.allocate_exact_size(size, Sense::click());
                                if res.hovered() {
                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                }
                                let p = ui.painter_at(r);
                                let image = Rect::from_min_size(
                                    r.min + Vec2::splat(4.),
                                    Vec2::splat(width - 8.),
                                );
                                let more = Rect::from_min_size(
                                    image.left_top() + vec2(8., 8.),
                                    Vec2::splat(36.),
                                );
                                let hovered = !popup_open && ui.rect_contains_pointer(r);
                                pixel::card(&p, r, hovered);
                                let cover = self
                                    .covers
                                    .entry(path.clone())
                                    .or_insert_with(|| projects::Cover::load(ctx, path));
                                let tex = &cover.texture;
                                let fit =
                                    tex.size_vec2() * (image.width() / tex.size_vec2().max_elem());
                                p.rect_filled(image, 0., cover.background(ui.visuals()));
                                p.image(
                                    tex.id(),
                                    Rect::from_center_size(image.center(), fit),
                                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                    Color32::WHITE,
                                );
                                if let Some(op) = projects::menu(ui, path, more, hovered, cover) {
                                    project_action = Some((path.clone(), op));
                                }
                                let title = name(path);
                                let label = p.layout(
                                    title.clone(),
                                    FontId::proportional(pixel::TYPE),
                                    ui.visuals().text_color(),
                                    f32::INFINITY,
                                );
                                let line = Rect::from_min_size(
                                    image.left_bottom() + vec2(12., 8.),
                                    vec2(width - 32., 26.),
                                );
                                p.with_clip_rect(line.intersect(p.clip_rect())).galley(
                                    line.min,
                                    label,
                                    ui.visuals().text_color(),
                                );
                                let mut count_label = if *count == 1 {
                                    tr("1 textura modificada").to_owned()
                                } else {
                                    i18n::insert("{} texturas modificadas", count)
                                };
                                if p.layout_no_wrap(
                                    count_label.clone(),
                                    FontId::proportional(pixel::TYPE),
                                    accent,
                                )
                                .size()
                                .x > width - 24.
                                {
                                    count_label = format!("{} · {}", tr("Modificadas"), count);
                                }
                                p.with_clip_rect(r.shrink(4.).intersect(p.clip_rect()))
                                    .text(
                                        image.left_bottom() + vec2(12., 37.),
                                        Align2::LEFT_TOP,
                                        count_label,
                                        FontId::proportional(pixel::TYPE),
                                        ui.visuals().text_color(),
                                    );
                                if popup_open {
                                    continue;
                                }
                                if !ui.rect_contains_pointer(more)
                                    && res.on_hover_text(title).clicked()
                                {
                                    open = Some(path.clone());
                                }
                            }
                        });
                    });
                });
        }
        if let Some((path, op)) = project_action {
            self.project_action(ctx, path, op)?;
        }
        self.project_dialog(ctx)?;
        self.texture_dialog(ctx)?;
        self.show_trash(ctx)?;
        if self.new {
            let mut create = false;
            let initial = self
                .new_initial
                .get_or_insert_with(|| (self.title.clone(), self.author.clone()));
            let modal = Modal::new("create".into()).show(ctx, |ui| {
                ui.set_width(350.);
                ui.heading(tr("Nuevo proyecto"));
                ui.label(tr("Nombre del paquete"));
                ui.text_edit_singleline(&mut self.title);
                ui.label(tr("Autor público"));
                ui.text_edit_singleline(&mut self.author);
                ui.horizontal(|ui| {
                    create = action(ui, tr("Crear y abrir").into());
                    if ui.button(tr("Cancelar")).clicked() {
                        self.new = false
                    }
                });
            });
            if modal.should_close() && self.title == initial.0 && self.author == initial.1 {
                self.new = false;
            }
            if !self.new {
                (self.title, self.author) = self.new_initial.take().unwrap();
            }
            if create {
                open = Some(self.create()?);
                self.new_initial = None;
            }
        }
        if let Some(action) = source_action {
            if let Some(folder) = action.choose(&self.source)? {
                self.set_source(ctx, folder)?;
            }
        }
        if let Some(path) = open {
            self.open_project(ctx, path);
        }
        if self.gallery {
            if let Some(pick) = icons::gallery(ctx) {
                if let Some(name) = pick {
                    self.open_canvas(
                        ctx,
                        icons::root(),
                        PathBuf::from(name).with_extension("png"),
                    )?;
                }
                self.gallery = false;
            }
        }
        if let Some(d) = &mut self.dialog {
            let old = d.draft.clone();
            let result = d.show(ctx, &self.prefs);
            if let Some(save) = result {
                if save {
                    model::atomic(
                        &self.state.join("settings.json"),
                        &serde_json::to_vec_pretty(&d.draft)?,
                    )?;
                    if self.prefs.canvas != d.draft.canvas {
                        for tab in &mut self.tabs {
                            tab.editor.defaults(&d.draft.canvas);
                        }
                    }
                    self.prefs = d.draft.clone();
                }
                self.prefs.apply(ctx);
                self.dialog = None;
            } else if d.draft != old {
                d.draft.apply(ctx);
            }
        }
        self.close_dialog(ctx)?;
        self.update_status(ctx)?;
        Ok(())
    }
}
impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        if input
            .events
            .iter()
            .any(|e| matches!(e, Event::WindowFocused(false)))
        {
            // The key or mouse button may be released in another application.
            // Clear the local interaction without generating a click on return.
            ctx.input_mut(|i| {
                i.keys_down.clear();
                i.pointer = Default::default();
            });
            ctx.stop_dragging();
            self.paste_received = false;
        }
        if !input.focused {
            self.paste_received = false;
            input.modifiers = Modifiers::NONE;
            // A late key-down must not turn the next real press into a repeat.
            input.events.retain(|event| {
                !matches!(
                    event,
                    Event::Key { pressed: true, .. } | Event::PointerButton { pressed: true, .. }
                )
            });
            return;
        }
        if input
            .events
            .iter()
            .any(|e| matches!(e, Event::WindowFocused(true)))
        {
            ctx.request_repaint();
        }
        menu::dismiss_outside(ctx, input);
        // egui-winit consumes Ctrl+V on key-down but only emits Paste for non-empty
        // text. An image-only Windows clipboard still delivers the V key release.
        let mut paste = None;
        for (index, event) in input.events.iter().enumerate() {
            match event {
                Event::Paste(_)
                | Event::Key {
                    key: Key::V,
                    pressed: true,
                    ..
                } => self.paste_received = true,
                Event::Key {
                    key: Key::V,
                    pressed: false,
                    modifiers,
                    ..
                } => {
                    if !self.paste_received
                        && modifiers.ctrl
                        && !ctx.wants_keyboard_input()
                        && self.active().is_some()
                    {
                        paste = Some((index, *modifiers));
                    }
                    self.paste_received = false;
                }
                _ => {}
            }
        }
        if let Some((index, modifiers)) = paste {
            input.events.insert(
                index,
                Event::Key {
                    key: Key::V,
                    pressed: true,
                    physical_key: None,
                    repeat: false,
                    modifiers,
                },
            );
        }
    }

    fn clear_color(&self, visuals: &Visuals) -> [f32; 4] {
        // The missing corner pixels of the outer panels expose the native viewport.
        visuals.extreme_bg_color.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        // Windows can restore the initial size when the hidden viewport becomes visible.
        // Retry only during startup, leaving later user-initiated restores alone.
        if self.maximize_attempts > 0 {
            if ctx.input(|i| {
                i.viewport().maximized == Some(true)
                    || i.viewport().fullscreen == Some(true)
                    || i.pointer.any_pressed()
            }) {
                self.maximize_attempts = 0;
            } else if ctx.input(|i| i.focused && i.viewport().minimized != Some(true)) {
                self.maximize_attempts -= 1;
                ctx.send_viewport_cmd(ViewportCommand::Maximized(true));
                ctx.request_repaint_after(std::time::Duration::from_millis(80));
            }
        }
        if let Err(e) = self.view(ctx) {
            self.msg = e.to_string()
        }
        if !self.msg.is_empty() {
            if Modal::new("message".into())
                .show(ctx, |ui| {
                    ui.set_width(380.);
                    ui.heading("TerraSprite");
                    ui.label(&self.msg);
                    if ui.button(tr("Aceptar")).clicked() {
                        self.msg.clear()
                    }
                })
                .should_close()
            {
                self.msg.clear();
            }
        }
    }
}
fn main() -> eframe::Result {
    // Sync before window_icon or any tool textures can cache the old PNGs.
    let resource_error = resources::sync_installation().err();
    let prefs = Settings::load(
        &dirs::data_local_dir()
            .unwrap()
            .join("TerraSprite/settings.json"),
    );
    let viewport = ViewportBuilder::default()
        .with_icon(icons::window_icon())
        .with_min_inner_size([960., 640.]);
    let viewport = match prefs.startup {
        settings::Startup::Maximized => viewport.with_maximized(true),
        settings::Startup::Fullscreen => viewport
            .with_inner_size([1240., 720.])
            .with_fullscreen(true),
        settings::Startup::Window => viewport.with_inner_size([1240., 720.]),
    };
    eframe::run_native(
        "TerraSprite",
        eframe::NativeOptions {
            viewport,
            // Keep the UI event loop out of the driver's vblank wait when
            // Windows switches the foreground window. egui repaints on demand.
            vsync: !cfg!(windows),
            ..Default::default()
        },
        Box::new(move |cc| {
            prefs.language.activate();
            let mut app = App::with_settings(&cc.egui_ctx, prefs);
            if let Some(error) = resource_error {
                app.msg = format!(
                    "{}\n{error:#}",
                    tr("No se pudieron actualizar los recursos. Se reintentará al iniciar.")
                );
            }
            Ok(Box::new(app))
        }),
    )
}

#[test]
fn focus_switch_releases_gestures_and_ignores_background_shortcuts() {
    use eframe::App as _;
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    app.projects.clear();
    let mut run = |focused, events| {
        let mut input = RawInput {
            focused,
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1240., 720.))),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .fullscreen = Some(true);
        app.raw_input_hook(&ctx, &mut input);
        ctx.run(input, |ctx| app.view(ctx).unwrap())
    };
    let key = |key| Event::Key {
        key,
        pressed: true,
        repeat: false,
        physical_key: None,
        modifiers: Modifiers::NONE,
    };
    run(
        true,
        vec![
            key(Key::Space),
            Event::PointerButton {
                pos: pos2(100., 140.),
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    assert!(ctx.input(|i| i.key_down(Key::Space) && i.pointer.primary_down()));
    let lost = run(false, vec![Event::WindowFocused(false), key(Key::F11)]);
    let returned = run(true, vec![Event::WindowFocused(true)]);
    for out in [lost, returned] {
        assert!(!out.viewport_output[&ViewportId::ROOT]
            .commands
            .iter()
            .any(|c| matches!(
                c,
                ViewportCommand::Fullscreen(_)
                    | ViewportCommand::Maximized(_)
                    | ViewportCommand::CursorPosition(_)
            )));
    }
    assert!(ctx.input(|i| i.keys_down.is_empty() && !i.pointer.any_down()));
    let first_press = run(true, vec![key(Key::F11)]);
    assert!(first_press.viewport_output[&ViewportId::ROOT]
        .commands
        .contains(&ViewportCommand::Fullscreen(false)));
    assert!(!app.new);
}

#[test]
#[ignore]
fn project_flow() {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    let temp = std::env::temp_dir().join(format!("ts-ui-{}", std::process::id()));
    app.root = temp.join("ResourcePacks");
    app.state = temp.join("data");
    app.scan();
    let frame = |app: &mut App, events: Vec<Event>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 820.))),
            events,
            ..Default::default()
        };
        ctx.run(input, |ctx| app.view(ctx).unwrap())
    };
    frame(&mut app, vec![]);
    assert!(app.page == Page::Home);
    app.title = "Prueba".into();
    app.author = "Local".into();
    let dir = app.create().unwrap();
    app.source = SOURCE.into();
    app.open_project(&ctx, dir.clone());
    frame(&mut app, vec![]);
    assert!(app.libraries[&dir].only && !app.libraries[&dir].has_thumbs());
    app.libraries.get_mut(&dir).unwrap().only = false;
    frame(&mut app, vec![]);
    std::thread::sleep(std::time::Duration::from_millis(200));
    frame(&mut app, vec![]);
    assert!(app.libraries[&dir].has_thumbs());
    let key = PathBuf::from("Item_1.xnb");
    app.open_canvas(&ctx, dir.clone(), key.clone()).unwrap();
    frame(&mut app, vec![]);
    let pos = pos2(500., 420.);
    frame(&mut app, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            &mut app,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    assert!(app.editor().unwrap().dirty);
    app.open_canvas(&ctx, dir.clone(), "Item_2.xnb".into())
        .unwrap();
    assert_eq!(app.tabs.len(), 2);
    assert!(app.tabs[0].editor.dirty && !app.tabs[1].editor.dirty);
    app.navigate(&ctx, Page::Home);
    app.open_project(&ctx, dir.clone());
    app.open_canvas(&ctx, dir.clone(), key.clone()).unwrap();
    assert_eq!(app.tabs.len(), 2);
    assert_eq!(app.active(), Some(0));
    assert!(app.editor().unwrap().dirty);
    app.save_tab(&ctx, app.active().unwrap()).unwrap();
    assert!(library::edited(&dir).contains(&key));
    let reopened = Library::new(dir.clone(), SOURCE.into(), app.state.clone(), ctx.clone());
    assert!(reopened.only && reopened.edited.contains_key(&key));
    let lib = &app.libraries[&dir];
    let before = xnb::read(&lib.source.join(&key)).unwrap();
    let after = library::art(&lib.png(&key)).unwrap();
    assert_eq!(
        before
            .pixels()
            .zip(after.pixels())
            .filter(|(a, b)| a != b)
            .count(),
        4
    );
    let icon = PathBuf::from(ICON);
    let click = |app: &mut App, pos: Pos2| {
        frame(app, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
    };
    click(&mut app, pos2(34., 54.));
    assert!(app.page == Page::Home);
    let home = frame(&mut app, vec![]);
    let old_cover = app.covers[&dir].texture.id();
    let cover = home
        .shapes
        .iter()
        .find(|s| s.shape.texture_id() == old_cover)
        .unwrap()
        .shape
        .visual_bounding_rect();
    assert!(
        cover.left() > 300.,
        "Nuevo debe preceder al primer proyecto"
    );
    let more = cover.left_top() + Vec2::splat(26.);
    let dots = |out: &FullOutput| {
        out.shapes
            .iter()
            .filter(|shape| {
                matches!(&shape.shape, Shape::Rect(s) if s.rect.size() == Vec2::splat(4.)
            && s.rect.center().distance(more) <= 8.)
            })
            .count()
    };
    assert_eq!(dots(&home), 0);
    let hover = frame(&mut app, vec![Event::PointerMoved(cover.center())]);
    assert_eq!(dots(&hover), 3);
    click(&mut app, more);
    frame(&mut app, vec![]);
    assert!(ctx.memory(|m| m.any_popup_open()));
    click(&mut app, cover.right_bottom() - vec2(12., 12.));
    assert!(!ctx.memory(|m| m.any_popup_open()) && app.page == Page::Home);
    click(&mut app, pos2(160., 310.));
    assert!(app.new);
    frame(&mut app, vec![]);
    click(&mut app, pos2(90., 300.));
    assert!(!app.new);
    frame(&mut app, vec![]);
    click(&mut app, pos2(160., 310.));
    assert!(app.new);
    app.title = "Cambio pendiente".into();
    frame(&mut app, vec![]);
    click(&mut app, pos2(90., 300.));
    assert!(app.new);
    app.title.clear();
    click(&mut app, pos2(90., 300.));
    assert!(!app.new);
    frame(&mut app, vec![]);
    click(&mut app, more);
    frame(&mut app, vec![]);
    let menu = frame(&mut app, vec![]);
    let edit = menu
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.job.text == "Editar imagen" => {
                Some(t.visual_bounding_rect().center())
            }
            _ => None,
        })
        .expect("Editar imagen");
    click(&mut app, edit);
    assert_eq!(app.editor().map(|e| &e.key), Some(&icon));
    frame(&mut app, vec![]);
    for pressed in [true, false] {
        frame(
            &mut app,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    app.save_tab(&ctx, app.active().unwrap()).unwrap();
    let lib = &app.libraries[&dir];
    assert_ne!(library::art(&dir.join(ICON)).unwrap(), pixel::emblem());
    assert!(lib.layers(&icon).is_file());
    assert_eq!(lib.edited.len(), 1);
    Editor::open(lib, icon, &ctx).unwrap();
    Editor::open(lib, key, &ctx).unwrap();
    click(&mut app, pos2(34., 54.));
    frame(&mut app, vec![]);
    assert_ne!(app.covers[&dir].texture.id(), old_cover);
    assert!(app.page == Page::Home);
    assert_eq!(app.projects[0].1, 1);
    assert!(temp.starts_with(std::env::temp_dir()));
    std::fs::remove_dir_all(temp).unwrap();
}
