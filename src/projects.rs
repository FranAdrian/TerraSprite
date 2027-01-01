use super::*;
use anyhow::{ensure, Context as _};

#[derive(Clone, Copy, PartialEq)]
pub enum Operation {
    EditImage,
    EditInfo,
    Copy,
    Delete,
    Folder,
}
use Operation::*;

pub(super) const DELETE_HOVER: Color32 = Color32::from_rgb(194, 38, 53);

pub fn open_folder(path: &Path) -> Result<()> {
    let path = std::path::absolute(path)?;
    ensure!(path.is_dir(), tr("No se encuentra la carpeta."));
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::{
            core::w,
            Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
        };
        let folder: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
        // Pass the directory as the shell target, never as explorer command-line arguments.
        let code = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                w!("open"),
                folder.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        } as isize;
        ensure!(code > 32, tr("No se pudo abrir la carpeta."));
    }
    #[cfg(not(windows))]
    Command::new("xdg-open").arg(path).spawn()?;
    Ok(())
}

pub struct Cover {
    pub texture: TextureHandle,
    white_logo: bool,
}

impl Cover {
    pub fn load(ctx: &Context, path: &Path) -> Self {
        let logo = pixel::emblem();
        let saved = library::art(&path.join(ICON)).ok();
        let img = saved.as_ref().unwrap_or(&logo);
        Self {
            texture: ctx.load_texture("cover", library::image_data(img), TextureOptions::NEAREST),
            white_logo: img == &logo && white_silhouette(&logo),
        }
    }

    // Give the white logo a contrasting surface without changing the pack's PNG.
    pub fn background(&self, v: &Visuals) -> Color32 {
        if self.white_logo && pixel::legible(Color32::WHITE, v.panel_fill) != Color32::WHITE {
            pixel::legible(v.hyperlink_color, Color32::WHITE)
        } else {
            v.panel_fill
        }
    }

    pub fn thumbnail_tint(&self, bg: Color32) -> Color32 {
        if self.white_logo {
            pixel::legible(Color32::WHITE, bg)
        } else {
            Color32::WHITE
        }
    }
}

fn white_silhouette(img: &RgbaImage) -> bool {
    // Faint antialiasing around the current white logo should not disable contrast.
    img.pixels().all(|p| p[3] < 8 || p.0[..3] == [255; 3])
}

pub struct Prompt {
    path: PathBuf,
    op: Operation,
    original: PackInfo,
    draft: PackInfo,
}

#[derive(Clone, Default, PartialEq)]
struct PackInfo {
    name: String,
    author: String,
    description: String,
    major: u32,
    minor: u32,
}

fn read_pack(path: &Path) -> Result<serde_json::Value> {
    let bytes = fs::read(path.join("pack.json"))?;
    let meta: serde_json::Value =
        serde_json::from_slice(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes))?;
    ensure!(meta.is_object(), tr("pack.json no es válido."));
    Ok(meta)
}

impl PackInfo {
    fn load(dir: &Path) -> Result<Self> {
        let meta = read_pack(dir)?;
        let version = |part: &str, fallback| {
            meta["Version"][part]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(fallback)
        };
        Ok(Self {
            name: meta["Name"]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| name(dir)),
            author: meta["Author"].as_str().unwrap_or_default().into(),
            description: meta["Description"].as_str().unwrap_or_default().into(),
            major: version("major", 1),
            minor: version("minor", 0),
        })
    }

    fn fields(&mut self, ui: &mut Ui) {
        ui.label(tr("Autor público"));
        pixel::text_field(
            ui,
            TextEdit::singleline(&mut self.author).desired_width(f32::INFINITY),
        );
        ui.label(tr("Descripción"));
        ScrollArea::vertical().max_height(108.).show(ui, |ui| {
            pixel::text_field(
                ui,
                TextEdit::multiline(&mut self.description)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
        });
        ui.horizontal(|ui| {
            ui.label(tr("Versión"));
            ui.add(DragValue::new(&mut self.major))
                .on_hover_text("Version.major");
            ui.label(".");
            ui.add(DragValue::new(&mut self.minor))
                .on_hover_text("Version.minor");
        });
    }
}

pub fn valid(title: &str) -> bool {
    !title.is_empty()
        && !title.ends_with('.')
        && title.len() < 100
        && !title.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|'])
        && !title.chars().any(char::is_control)
}

pub(super) fn card(
    ui: &mut Ui,
    size: Vec2,
    path: &Path,
    count: usize,
    cover: &Cover,
    popup_open: bool,
    actions: impl FnOnce(&mut Ui, Rect, bool),
) -> bool {
    let width = size.x;
    let accent = ui.visuals().hyperlink_color;
    let (r, res) = ui.allocate_exact_size(size, Sense::click());
    if res.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let p = ui.painter_at(r);
    let image = Rect::from_min_size(r.min + Vec2::splat(4.), Vec2::splat(width - 8.));
    let more = Rect::from_min_size(image.left_top() + vec2(8., 8.), Vec2::splat(36.));
    let hovered = !popup_open && ui.rect_contains_pointer(r);
    pixel::card(&p, r, hovered);
    let tex = &cover.texture;
    let fit = tex.size_vec2() * (image.width() / tex.size_vec2().max_elem());
    p.rect_filled(image, 0., cover.background(ui.visuals()));
    p.image(
        tex.id(),
        Rect::from_center_size(image.center(), fit),
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        Color32::WHITE,
    );
    actions(ui, more, hovered);
    let title = name(path);
    let label = p.layout(
        title.clone(),
        FontId::proportional(pixel::TYPE),
        ui.visuals().text_color(),
        f32::INFINITY,
    );
    let line = Rect::from_min_size(image.left_bottom() + vec2(12., 8.), vec2(width - 32., 26.));
    p.with_clip_rect(line.intersect(p.clip_rect())).galley(
        line.min,
        label,
        ui.visuals().text_color(),
    );
    let mut count_label = if count == 1 {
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

    !popup_open && !ui.rect_contains_pointer(more) && res.on_hover_text(title).clicked()
}
pub(super) fn dots(
    ui: &mut Ui,
    path: &Path,
    rect: Rect,
    card_hovered: bool,
) -> Option<(Id, Response)> {
    let id = ui.id().with(("actions", path));
    // Register the hit target even before the pointer enters the card so a
    // quick click on the dots cannot fall through to the explorer.
    let hit = ui
        .interact(rect, id.with("button"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if !card_hovered && !ui.memory(|m| m.is_popup_open(id)) {
        return None;
    }
    if hit.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    let active = ui.memory(|m| m.is_popup_open(id));
    if !active {
        hit.clone().on_hover_text(tr("Opciones del proyecto"));
    }
    let fill = if hit.hovered() || hit.is_pointer_button_down_on() || active {
        ui.visuals().widgets.hovered.bg_fill
    } else {
        ui.visuals().window_fill
    };
    let text = ui.visuals().text_color();
    let dots = if pixel::auto_contrast(ui.ctx()) {
        pixel::legible(text, fill)
    } else {
        text
    };
    ui.painter().rect(
        rect,
        0.,
        fill,
        Stroke::new(pixel::UNIT, dots),
        StrokeKind::Inside,
    );
    for x in [-8., 0., 8.] {
        ui.painter().rect_filled(
            Rect::from_center_size(rect.center() + vec2(x, 0.), Vec2::splat(4.)),
            0.,
            dots,
        );
    }
    Some((id, hit))
}
pub fn menu(
    ui: &mut Ui,
    path: &Path,
    rect: Rect,
    card_hovered: bool,
    cover: &Cover,
) -> Option<Operation> {
    let (id, hit) = dots(ui, path, rect, card_hovered)?;
    let mut op = None;
    egui::popup::popup_below_widget(
        ui,
        id,
        &hit,
        egui::popup::PopupCloseBehavior::CloseOnClick,
        |ui| {
            ui.set_width(232.);
            ui.spacing_mut().item_spacing.y = pixel::UNIT;
            for (kind, icon, label) in [
                (EditImage, None, tr("Editar imagen")),
                (EditInfo, Some("ui/pencil_simple"), tr("Editar información")),
                (Copy, Some("ui/copy"), tr("Duplicar")),
                (Folder, Some("ui/folder_open"), tr("Abrir carpeta")),
                (Delete, Some("ui/trash"), tr("Eliminar")),
            ] {
                if matches!(kind, Copy | Delete) {
                    ui.separator();
                }
                let (row, hit) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 30.), Sense::click());
                if hit.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                hit.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));
                let hovered = hit.hovered() || hit.is_pointer_button_down_on() || hit.has_focus();
                let mut fg = ui.visuals().text_color();
                let p = ui.painter_at(row);
                if hovered {
                    let bg = if kind == Delete {
                        fg = Color32::WHITE;
                        DELETE_HOVER
                    } else {
                        ui.visuals().widgets.hovered.bg_fill
                    };
                    p.rect_filled(row, 0., bg);
                }
                let center = row.left_center() + vec2(18., 0.);
                if let Some(name) = icon {
                    icons::draw_in(&p, name, center, row, fg);
                } else {
                    let size = cover.texture.size_vec2();
                    let bg = if hovered {
                        ui.visuals().widgets.hovered.bg_fill
                    } else {
                        ui.visuals().window_fill
                    };
                    p.image(
                        cover.texture.id(),
                        Rect::from_center_size(center, size * (20. / size.max_elem())),
                        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                        cover.thumbnail_tint(bg),
                    );
                }
                p.text(
                    row.left_center() + vec2(36., 0.),
                    Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(pixel::TYPE),
                    fg,
                );
                if hit.clicked() {
                    op = Some(kind);
                    ui.memory_mut(|m| m.close_popup());
                }
            }
        },
    );
    op
}

#[test]
fn white_logo_contrast_is_limited_to_default_covers() -> Result<()> {
    let ctx = Context::default();
    let path = std::env::temp_dir().join(format!("ts-cover-{}", std::process::id()));
    fs::create_dir_all(&path)?;
    let mut art = pixel::emblem();
    art.save(path.join(ICON))?;
    let mut cover = Cover::load(&ctx, &path);
    assert_eq!(cover.white_logo, white_silhouette(&art));
    cover.white_logo = true;
    for theme in [Visuals::light(), Visuals::dark()] {
        let bg = cover.background(&theme);
        assert_eq!(pixel::legible(Color32::WHITE, bg), Color32::WHITE);
        assert_eq!(
            cover.thumbnail_tint(theme.window_fill),
            pixel::legible(Color32::WHITE, theme.window_fill)
        );
    }
    art[(0, 0)] = image::Rgba([40, 80, 220, 255]);
    assert!(!white_silhouette(&art));
    art.save(path.join(ICON))?;
    let cover = Cover::load(&ctx, &path);
    let theme = Visuals::light();
    assert_eq!(cover.background(&theme), theme.panel_fill);
    assert_eq!(cover.thumbnail_tint(theme.window_fill), Color32::WHITE);
    fs::remove_file(path.join(ICON))?;
    fs::remove_dir(path)?;
    Ok(())
}

#[test]
fn only_hovered_project_option_has_a_background() {
    let ctx = Context::default();
    let path = Path::new("Prueba");
    let cover = Cover::load(&ctx, path);
    let frame = |pos| {
        let input = RawInput {
            // Sample the final theme color after the popup's opening fade.
            predicted_dt: 0.2,
            events: vec![Event::PointerMoved(pos)],
            ..Default::default()
        };
        ctx.run(input, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                let id = ui.id().with(("actions", path));
                ui.memory_mut(|m| m.open_popup(id));
                let more = Rect::from_min_size(pos2(20., 20.), Vec2::splat(36.));
                menu(ui, path, more, true, &cover);
            });
        })
    };
    let backgrounds = |out: &FullOutput| {
        out.shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Rect(row) if row.rect.size() == vec2(232., 30.) => {
                    assert!(row.stroke.is_empty());
                    Some(row.fill)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    for theme in [Visuals::light(), Visuals::dark()] {
        let regular = theme.widgets.hovered.bg_fill;
        ctx.set_visuals(theme);
        frame(Pos2::ZERO);
        let idle = frame(Pos2::ZERO);
        assert!(backgrounds(&idle).is_empty());
        for (label, expected) in [
            ("Editar información", regular),
            ("Duplicar", regular),
            ("Eliminar", DELETE_HOVER),
        ] {
            let pos = idle
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.job.text == label => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap();
            assert_eq!(backgrounds(&frame(pos)), vec![expected]);
        }
    }
}

fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir(to)?;
    for item in walkdir::WalkDir::new(from).min_depth(1) {
        let e = item?;
        let target = to.join(e.path().strip_prefix(from)?);
        if e.file_type().is_dir() {
            fs::create_dir(target)?;
        } else {
            ensure!(
                e.file_type().is_file(),
                tr("El proyecto contiene un enlace externo.")
            );
            fs::copy(e.path(), target)?;
        }
    }
    Ok(())
}

impl App {
    pub(crate) fn data_for(&self, path: &Path) -> PathBuf {
        self.state.join(path.file_name().unwrap())
    }

    pub fn project_action(&mut self, ctx: &Context, path: PathBuf, op: Operation) -> Result<()> {
        if op == EditImage {
            return self.open_canvas(ctx, path, ICON.into());
        }
        if op == Folder {
            return open_folder(&path);
        }
        let mut original = name(&path);
        if op == Copy {
            for i in 1.. {
                let suffix = if i == 1 {
                    format!(" - {}", i18n::name("Copia"))
                } else {
                    format!(" - {} {i}", i18n::name("Copia"))
                };
                let mut base = name(&path);
                while base.len() + suffix.len() >= 100 {
                    base.pop();
                }
                original = format!("{base}{suffix}");
                let candidate = self.root.join(format!("TerraSprite-{original}"));
                if !candidate.exists() && !self.data_for(&candidate).exists() {
                    break;
                }
            }
        }
        let original = if op == EditInfo {
            PackInfo::load(&path)?
        } else {
            PackInfo {
                name: original,
                ..Default::default()
            }
        };
        self.project_prompt = Some(Prompt {
            path,
            op,
            draft: original.clone(),
            original,
        });
        Ok(())
    }

    pub fn project_dialog(&mut self, ctx: &Context) -> Result<()> {
        let Some(mut prompt) = self.project_prompt.take() else {
            return Ok(());
        };
        let mut cancel = false;
        let mut apply = false;
        let mut save = false;
        let pending: Vec<_> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(_, tab)| tab.project == prompt.path && tab.editor.dirty)
            .map(|(i, _)| i)
            .collect();
        let modal = Modal::new("project-action".into()).show(ctx, |ui| {
        ui.visuals_mut().interact_cursor=Some(CursorIcon::PointingHand);
            ui.set_width(if prompt.op == EditInfo || (prompt.op == Delete && !pending.is_empty()) { 540. } else { 390. });
            let label = match prompt.op {
                EditInfo => tr("Guardar"),
                Copy => tr("Duplicar"),
                Delete => tr("Eliminar"),
                EditImage | Folder => unreachable!(),
            };
            if prompt.op == Delete {
                ui.heading(tr("¿Eliminar proyecto?"));
                ui.label(i18n::insert(
                    "«{}» dejará de aparecer en Mis proyectos y en Terraria.",
                    name(&prompt.path)
                ));
                ui.label(
                    tr("El paquete y sus capas se moverán a la carpeta de eliminados de TerraSprite."),
                );
                if !pending.is_empty() {
                    ui.label(tr("Se cerrarán los lienzos del proyecto. Hay cambios sin guardar en estos archivos."));
                    ScrollArea::vertical().max_height(180.).show(ui, |ui| {
                        for &i in &pending {
                            ui.label(self.tabs[i].editor.key.display().to_string());
                        }
                    });
                }
            } else {
                if prompt.op == EditInfo {
                    ui.heading(format!("{} · pack.json", tr("Editar información")));
                } else {
                    ui.heading(format!("{label} proyecto"));
                }
                ui.label(tr("Nombre del proyecto"));
                pixel::primary_field(ui, TextEdit::singleline(&mut prompt.draft.name).desired_width(f32::INFINITY));
                if prompt.op == EditInfo {
                    prompt.draft.fields(ui);
                    if !valid(prompt.draft.name.trim()) || prompt.draft.author.trim().is_empty() {
                        ui.label(tr("Indica un nombre válido y un autor."));
                    }
                }
                if prompt.op == Copy && !pending.is_empty() {
                    ui.label(tr("La copia incluirá la última versión guardada de cada archivo."));
                }
            }
            ui.add_space(8.);
            ui.horizontal(|ui| {
                cancel = ui.button(tr("Cancelar")).clicked();
                if prompt.op == Delete && !pending.is_empty() {
                    save = pixel::destructive(ui,tr("Guardar y eliminar")).clicked();
                    apply = save || pixel::destructive(ui,tr("Descartar y eliminar")).clicked();
                    return;
                }
                apply = pixel::command_button(ui,
                        prompt.op == Delete
                            || (valid(prompt.draft.name.trim())
                                && if prompt.op == EditInfo {
                                    !prompt.draft.author.trim().is_empty()
                                } else {
                                    prompt.draft.name.trim() != name(&prompt.path)
                                }),
                        prompt.op == Delete, Button::new(label),
                    )
                    .clicked();
            });
        });
        if apply {
            if save {
                for i in pending {
                    if let Err(err) = self.save_tab(ctx, i) {
                        self.project_prompt = Some(prompt);
                        return Err(err);
                    }
                }
            }
            if let Err(err) = self.apply_project(&prompt) {
                self.project_prompt = Some(prompt);
                return Err(err);
            }
            self.scan();
        } else if !cancel && !(modal.should_close() && prompt.draft == prompt.original) {
            self.project_prompt = Some(prompt);
        }
        Ok(())
    }

    fn apply_project(&mut self, p: &Prompt) -> Result<()> {
        let src = &p.path;
        ensure!(
            src.parent() == Some(self.root.as_path()) && src.join("pack.json").is_file(),
            tr("No se encuentra el proyecto.")
        );
        let data = self.data_for(src);
        if p.op == Delete {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos();
            let bin = self.state.join("Eliminados").join(stamp.to_string());
            let pack_bin = if self.state.components().next() == self.root.components().next() {
                bin.clone()
            } else {
                self.root
                    .parent()
                    .unwrap()
                    .join("TerraSprite-Eliminados")
                    .join(stamp.to_string())
            };
            fs::create_dir_all(&pack_bin)?;
            fs::create_dir_all(&bin)?;
            move_pair(
                src,
                &pack_bin.join(src.file_name().unwrap()),
                &data,
                &bin.join("Datos"),
            )?;
            // Project operations originate from Home. Keep the other packs open.
            self.tabs.retain(|tab| tab.project != *src);
            self.libraries.remove(src);
            return Ok(());
        }
        let title = p.draft.name.trim();
        ensure!(valid(title), tr("Nombre de proyecto no válido."));
        // Patch the existing document so extra fields (including Version keys)
        // from Terraria or other editors survive both edits and renames.
        let mut meta = read_pack(src)?;
        meta["Name"] = title.into();
        if p.op == EditInfo {
            ensure!(
                !p.draft.author.trim().is_empty(),
                tr("Indica un nombre válido y un autor.")
            );
            meta["Author"] = p.draft.author.trim().into();
            meta["Description"] = p.draft.description.as_str().into();
            if !meta["Version"].is_object() {
                meta["Version"] = serde_json::json!({});
            }
            meta["Version"]["major"] = p.draft.major.into();
            meta["Version"]["minor"] = p.draft.minor.into();
        }
        let json = serde_json::to_vec_pretty(&meta)?;
        if p.op == EditInfo && (title == p.original.name || title == name(src)) {
            return model::atomic(&src.join("pack.json"), &json);
        }
        let dst = self.root.join(format!("TerraSprite-{title}"));
        let dst_data = self.data_for(&dst);
        ensure!(
            !dst.try_exists()? && !dst_data.try_exists()?,
            tr("Ya existe un proyecto con ese nombre.")
        );
        if p.op == Copy {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos();
            let staging = self.root.join(format!(".ts-copy-{stamp}"));
            let local = self.state.join(format!(".ts-copy-{stamp}"));
            ensure!(!local.try_exists()?, tr("Ya hay una copia en curso."));
            fs::create_dir(&staging)?;
            let result = (|| -> Result<()> {
                let pack = staging.join("pack");

                copy_tree(src, &pack)?;
                if data.try_exists()? {
                    copy_tree(&data, &local)?;
                }
                model::atomic(&pack.join("pack.json"), &json)?;
                move_pair(&pack, &dst, &local, &dst_data)
            })();
            let _ = fs::remove_dir_all(staging);
            if local.is_dir() {
                let _ = fs::remove_dir_all(local);
            }
            result
        } else {
            move_pair(src, &dst, &data, &dst_data)?;
            if let Err(err) = model::atomic(&dst.join("pack.json"), &json) {
                move_pair(&dst, src, &dst_data, &data)?;
                return Err(err);
            }
            if let Some(mut lib) = self.libraries.remove(src) {
                lib.dir = dst.clone();
                lib.state = dst_data;
                self.libraries.insert(dst.clone(), lib);
                for tab in &mut self.tabs {
                    if tab.project == *src {
                        tab.project = dst.clone();
                    }
                }
            }
            Ok(())
        }
    }
}

pub(crate) fn move_pair(src: &Path, dst: &Path, data: &Path, dst_data: &Path) -> Result<()> {
    let has_data = data.try_exists()?;
    if has_data {
        fs::create_dir_all(dst_data.parent().unwrap())?;
        fs::rename(data, dst_data)?;
    }
    if let Err(err) = fs::rename(src, dst) {
        if has_data {
            fs::rename(dst_data, data)
                .context(tr("No se pudieron restaurar los datos del proyecto"))?;
        }
        return Err(err.into());
    }
    Ok(())
}

#[test]
fn edit_pack_info_with_and_without_a_rename() -> Result<()> {
    let ctx = Context::default();
    let tmp = tempfile::tempdir()?;
    let mut app = App::new(&ctx);
    app.root = tmp.path().join("packs");
    app.state = tmp.path().join("data");
    app.source = tmp.path().join("src");
    app.title = "Bosque".into();
    app.author = "A".into();
    let old = app.create()?;
    let mut json = read_pack(&old)?;
    json["Extra"] = true.into();
    json["Version"]["Extra"] = 3.into();
    fs::write(old.join("pack.json"), serde_json::to_vec(&json)?)?;
    app.open_canvas(&ctx, old.clone(), ICON.into())?;
    app.navigate(&ctx, Page::Home);
    app.project_action(&ctx, old.clone(), EditInfo)?;
    let mut prompt = app.project_prompt.take().unwrap();
    assert_eq!(prompt.draft.author, "A");
    assert_eq!((prompt.draft.major, prompt.draft.minor), (1, 0));
    prompt.draft.author.clear();
    assert!(app.apply_project(&prompt).is_err());
    assert_eq!(read_pack(&old)?, json);
    prompt.draft.author = "María".into();
    prompt.draft.description = "Noche\ncon estrellas".into();
    prompt.draft.major = 2;
    prompt.draft.minor = 12;
    app.apply_project(&prompt)?;
    assert!(old.join(ICON).is_file());
    assert!(PackInfo::load(&old)? == prompt.draft);
    prompt.draft.name = "Estrellas".into();
    app.apply_project(&prompt)?;
    let new = app.root.join("TerraSprite-Estrellas");
    assert_eq!(app.tabs[0].project, new);
    assert_eq!(
        read_pack(&new)?,
        serde_json::json!({
            "Name":"Estrellas", "Author":"María", "Description":"Noche\ncon estrellas",
            "Version":{"major":2, "minor":12, "Extra":3}, "Extra":true
        })
    );
    Ok(())
}

#[test]
fn project_actions() -> Result<()> {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    let base = std::env::temp_dir().join(format!(
        "ts-projects-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    app.root = base.join("packs");
    app.state = base.join("local");
    app.title = "Primero".into();
    app.author = "Prueba".into();
    let src = app.create()?;
    let data = app.data_for(&src);
    fs::create_dir_all(data.join("layers"))?;
    fs::write(data.join("layers/test.tsl"), "capas")?;
    fs::write(data.join("palette.json"), "[]")?;
    fs::create_dir_all(src.join("Content/Images"))?;
    fs::copy(src.join(ICON), src.join("Content/Images/test.png"))?;
    app.project_action(&ctx, src.clone(), Copy)?;
    let prompt = app.project_prompt.take().unwrap();
    app.apply_project(&prompt)?;
    let copy = app.root.join("TerraSprite-Primero - Copia");
    assert_eq!(library::edited(&copy).len(), 1);
    assert!(app.apply_project(&prompt).is_err());
    app.project_action(&ctx, src.clone(), EditInfo)?;
    let mut prompt = app.project_prompt.take().unwrap();
    prompt.draft.name = "Segundo".into();
    app.source = base.join("source");
    app.open_canvas(&ctx, src.clone(), ICON.into())?;
    app.navigate(&ctx, Page::Home);
    app.apply_project(&prompt)?;
    let renamed = app.root.join("TerraSprite-Segundo");
    assert!(!src.exists() && !data.exists());
    let meta: serde_json::Value = serde_json::from_slice(&fs::read(renamed.join("pack.json"))?)?;
    assert_eq!(meta["Name"], "Segundo");
    assert_eq!(meta["Author"], "Prueba");
    assert!(app.data_for(&renamed).join("palette.json").is_file());
    assert_eq!(app.tabs[0].project, renamed);
    assert_eq!(app.libraries[&renamed].state, app.data_for(&renamed));
    app.save_tab(&ctx, 0)?;
    assert!(!src.exists() && !data.exists());
    app.project_action(&ctx, renamed.clone(), Delete)?;
    assert!(renamed.exists());
    let delete = app.project_prompt.take().unwrap();
    app.apply_project(&delete)?;
    assert!(app.tabs.is_empty() && app.libraries.is_empty());
    assert!(!renamed.exists() && !app.data_for(&renamed).exists());
    let bin = fs::read_dir(app.state.join("Eliminados"))?
        .next()
        .unwrap()?
        .path();
    assert!(bin.join("TerraSprite-Segundo/pack.json").exists());
    assert!(bin.join("Datos/layers/test.tsl").exists());
    assert_eq!(
        fs::read_to_string(app.data_for(&copy).join("layers/test.tsl"))?,
        "capas"
    );
    fs::remove_dir_all(base)?;
    Ok(())
}
