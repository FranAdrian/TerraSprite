use super::*;
use anyhow::{ensure, Context as _};
use egui::emath::GuiRounding;

#[derive(Clone, Copy, PartialEq)]
pub enum TextureAction {
    Open,
    Background,
    Atlas,
    Favorite,
    Delete,
}

// Gold fill with a dark one-pixel outline, visible on both themes and on art.
pub(super) fn star(p: &Painter, center: Pos2) {
    let unit = pixel::UNIT;
    let origin = (center - Vec2::splat(5.5 * unit)).round_to_pixels(p.ctx().pixels_per_point());
    let mut mesh = Mesh::default();
    for (y, row) in [
        "     #     ",
        "    #+#    ",
        "    #+#    ",
        "####+++####",
        "#+++++++++#",
        " #+++++++# ",
        "  #+++++#  ",
        "  #++#++#  ",
        " #++# #++# ",
        " #+#   #+# ",
        " ##     ## ",
    ]
    .iter()
    .enumerate()
    {
        for (x, dot) in row.bytes().enumerate() {
            let color = match dot {
                b'#' => Color32::from_rgb(72, 44, 18),
                b'+' => Color32::from_rgb(255, 205, 58),
                _ => continue,
            };
            let pos = origin + vec2(x as f32, y as f32) * unit;
            mesh.add_colored_rect(Rect::from_min_size(pos, Vec2::splat(unit)), color);
        }
    }
    p.add(Shape::mesh(mesh));
}

pub(super) fn highlight(p: &Painter, rect: Rect, accent: Color32) {
    let px = pixel::UNIT;
    p.rect_stroke(
        rect.shrink(px),
        0.,
        Stroke::new(2. * px, accent),
        StrokeKind::Inside,
    );
}

pub(super) fn menu(
    ui: &mut Ui,
    favorite: bool,
    modified_view: bool,
    edited: bool,
    key: &Path,
    entry: &atlas::Entry,
) -> Option<TextureAction> {
    use TextureAction::*;
    ui.set_width(332.);
    ui.spacing_mut().item_spacing.y = pixel::UNIT;
    let mut chosen = None;
    let number = entry.id.map(|n| n.to_string());
    let filename = key.file_name().unwrap_or_default().to_string_lossy();
    let name = entry.game_name();
    let mut copying = false;
    for (action, label, copy) in [
        (Some(Atlas), tr("Ver en Atlas"), None),
        (
            Some(Favorite),
            if favorite {
                tr("Quitar de favoritos")
            } else {
                tr("Añadir a favoritos")
            },
            None,
        ),
        (None, tr("Copiar ID"), number.as_deref()),
        (None, tr("Copiar nombre del juego"), name),
        (
            None,
            tr("Copiar nombre del archivo"),
            Some(filename.as_ref()),
        ),
        (Some(Delete), tr("Eliminar"), None),
    ] {
        if (!modified_view && action == Some(Atlas))
            || (action == Some(Delete) && !(modified_view && edited))
        {
            continue;
        }
        if action == Some(Delete) || (action.is_none() && !copying) {
            ui.separator();
        }
        copying = action.is_none();
        let enabled = action.is_some() || copy.is_some();
        let (row, hit) = ui.allocate_exact_size(
            vec2(ui.available_width(), 30.),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        if enabled && hit.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        hit.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
        let p = ui.painter_at(row);
        let mut fg = ui.visuals().text_color();
        if !enabled {
            fg = ui.visuals().weak_text_color();
        } else if hit.hovered() || hit.is_pointer_button_down_on() || hit.has_focus() {
            let bg = if action == Some(Delete) {
                fg = Color32::WHITE;
                projects::DELETE_HOVER
            } else {
                ui.visuals().widgets.hovered.bg_fill
            };
            p.rect_filled(row, 0., bg);
        }
        let center = row.left_center() + vec2(18., 0.);
        match action {
            Some(Favorite) => star(&p, center),
            Some(Atlas) => icons::draw_in(&p, "ui/view_grid", center, row, fg),
            Some(Delete) => icons::draw_in(&p, "ui/trash", center, row, fg),
            Some(Open | Background) => unreachable!(),
            None => icons::draw_in(&p, "ui/copy", center, row, fg),
        }
        p.text(
            row.left_center() + vec2(36., 0.),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(pixel::TYPE),
            fg,
        );
        if hit.clicked() {
            if let Some(text) = copy {
                ui.ctx().copy_text(text.to_owned());
                ui.close_menu();
            }
            chosen = action;
        }
    }
    chosen
}

impl Library {
    fn write_favorites(&self, favorites: &BTreeSet<PathBuf>) -> Result<()> {
        model::atomic(
            &self.state.join("favorites.json"),
            &serde_json::to_vec_pretty(favorites)?,
        )
        .context(tr("No se pudieron guardar los favoritos de este proyecto"))
    }

    fn toggle_favorite(&mut self, key: &Path) -> Result<()> {
        ensure!(
            self.all.iter().any(|p| p == key),
            tr("No se encontraron las texturas de Terraria")
        );
        let mut next = self.favorites.clone();
        if !next.remove(key) {
            next.insert(key.to_owned());
        }
        self.write_favorites(&next)?;
        self.favorites = next;
        self.filter = None;
        self.reveal = None;
        Ok(())
    }

    fn delete_png(&mut self, key: &Path) -> Result<()> {
        // Only allow project copies indexed from Content/Images.
        ensure!(
            self.edited.contains_key(key)
                && key.extension().is_some_and(|ext| ext == "xnb")
                && key
                    .components()
                    .all(|part| matches!(part, std::path::Component::Normal(_))),
            tr("Esta textura no pertenece a las modificaciones del proyecto.")
        );
        let png = self.png(key);
        fs::remove_file(&png)
            .with_context(|| i18n::insert("No se pudo eliminar {}", png.display()))?;
        self.edited.remove(key);
        self.cache.remove(key);
        self.cache.retain(|other, _| !frames::related(other, key));
        self.hover = None;
        self.filter = None;
        self.reveal = None;
        self.highlight = None;
        Ok(())
    }

    fn remove_local_data(&mut self, key: &Path) -> Result<()> {
        let layers = self.layers(key);
        let mut result = Ok(());
        for path in [layers.with_extension("view.json"), layers] {
            if let Err(e) = fs::remove_file(&path) {
                if e.kind() != std::io::ErrorKind::NotFound {
                    result = Err(anyhow::anyhow!(
                        "{} {e}",
                        i18n::insert(
                            "Se eliminó el PNG, pero no se pudo quitar {}.",
                            path.display()
                        )
                    ));
                }
            }
        }

        result
    }
}

impl App {
    pub(crate) fn texture_action(
        &mut self,
        ctx: &Context,
        dir: PathBuf,
        key: PathBuf,
        action: TextureAction,
    ) -> Result<()> {
        use TextureAction::*;
        match action {
            Open => return self.open_canvas(ctx, dir, key),
            Background => {
                self.ensure_canvas(ctx, dir, key)?;
            }
            Atlas => {
                let lib = self.libraries.get_mut(&dir).unwrap();
                lib.only = false;
                lib.animated.enabled = false;
                lib.query.clear();
                lib.index.filter = Default::default();
                lib.filter = None;
                lib.reveal = Some(key);
            }
            Favorite => self
                .libraries
                .get_mut(&dir)
                .unwrap()
                .toggle_favorite(&key)?,
            Delete => self.delete_texture = Some((dir, key)),
        }
        ctx.request_repaint();
        Ok(())
    }

    pub(crate) fn texture_dialog(&mut self, ctx: &Context) -> Result<()> {
        let Some((dir, key)) = self.delete_texture.as_ref() else {
            return Ok(());
        };
        let tab = self
            .tabs
            .iter()
            .position(|t| t.project == *dir && t.editor.key == *key);
        let dirty = tab.is_some_and(|i| self.tabs[i].editor.dirty);
        let mut cancel = false;
        let mut confirm = false;
        let modal = Modal::new("delete-modified-texture".into()).show(ctx, |ui| {
        ui.visuals_mut().interact_cursor=Some(CursorIcon::PointingHand);
            ui.set_width(430.);
            ui.heading(tr("¿Eliminar la modificación?"));
            ui.label(RichText::new(key.with_extension("png").display().to_string()).strong());
            ui.label(i18n::insert(
                "Se eliminarán el PNG, sus capas y los ajustes de fotogramas de «{}». El XNB original de Terraria se conservará.",
                name(dir)
            ));
            if dirty {
                ui.label(RichText::new(tr("La pestaña se cerrará y se perderán los cambios sin guardar.")).strong());
            } else if tab.is_some() {
                ui.label(tr("También se cerrará la pestaña de esta textura."));
            }
            ui.add_space(6.);
            ui.horizontal(|ui| {
                cancel = ui.button(tr("Cancelar")).clicked();
                let label = if dirty { tr("Descartar y eliminar") } else { tr("Eliminar") };
                confirm = ui.add(Button::new(RichText::new(label).color(Color32::WHITE))
                    .fill(projects::DELETE_HOVER)).clicked();
            });
        });
        if confirm {
            let (dir, key) = self.delete_texture.take().unwrap();
            let lib = self
                .libraries
                .get_mut(&dir)
                .context(tr("Ya no está abierto este proyecto."))?;
            lib.delete_png(&key)?;
            let cleanup = lib.remove_local_data(&key);
            if let Some(i) = tab {
                self.finish_close(ctx, Close::Tab(i));
            }
            ctx.request_repaint();
            cleanup?;
        } else if cancel || modal.should_close() {
            self.delete_texture = None;
        }
        Ok(())
    }
}

#[test]
fn recency_and_favorites_are_local_to_each_pack() -> Result<()> {
    let root = std::env::temp_dir().join(format!("ts-fav-{}", std::process::id()));
    let source = root.join("source");
    let data = root.join("data");
    let pack = root.join("pack");
    let other = root.join("other");
    let keys = ["Item_1", "Item_2", "Item_10", "More/Item_2"]
        .map(|n| PathBuf::from(n).with_extension("xnb"));
    for (key, rank) in keys.iter().zip([3, 1, 4, 2]) {
        model::atomic(&source.join(key), b"original")?;
        for dir in [&pack, &other] {
            let png = dir.join("Content/Images").join(key).with_extension("png");
            model::atomic(&png, b"modified")?;
            fs::File::options().write(true).open(&png)?.set_modified(
                SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1000000000 + rank),
            )?;
        }
    }
    let ctx = Context::default();
    let load = |dir: &Path| Library::new(dir.to_owned(), source.clone(), data.clone(), ctx.clone());
    let order = |lib: &mut Library| {
        lib.update_visible();
        lib.visible
            .iter()
            .map(|&i| keys.iter().position(|k| k == &lib.all[i]).unwrap())
            .collect::<Vec<_>>()
    };
    let mut lib = load(&pack);
    assert_eq!(order(&mut lib), [2, 0, 3, 1]);
    lib.toggle_favorite(&keys[1])?;
    lib.toggle_favorite(&keys[3])?;
    assert_eq!(order(&mut lib), [3, 1, 2, 0]);
    drop(lib);
    let mut lib = load(&pack);
    assert_eq!(order(&mut lib), [3, 1, 2, 0]);
    assert_eq!(order(&mut load(&other)), [2, 0, 3, 1]);
    lib.modified_sort = Sort::Ascending;
    assert_eq!(order(&mut lib), [1, 3, 0, 2]);
    lib.modified_sort = Sort::Descending;
    assert_eq!(order(&mut lib), [3, 1, 2, 0]);
    lib.only = false;
    assert_eq!(order(&mut lib), [1, 3, 0, 2]);
    lib.only = true;
    lib.modified_sort = Sort::Recent;
    lib.toggle_favorite(&keys[1])?;
    model::atomic(&lib.png(&keys[1]), b"new version")?;
    lib.saved(&keys[1]);
    assert_eq!(order(&mut lib), [3, 1, 2, 0]);
    lib.query = "more/".replace('/', std::path::MAIN_SEPARATOR_STR);
    assert_eq!(order(&mut lib), [3]);
    assert!(lib.delete_png(Path::new(ICON)).is_err());
    assert!(lib.delete_png(Path::new("../other.xnb")).is_err());
    lib.delete_png(&keys[3])?;
    lib.remove_local_data(&keys[3])?;
    assert_eq!(order(&mut lib), [3]);
    assert_eq!(fs::read(source.join(&keys[3]))?, b"original");
    assert_eq!(fs::read(load(&other).png(&keys[3]))?, b"modified");
    let mut reopened = load(&pack);
    assert!(reopened.favorites.contains(&keys[3]));
    reopened.toggle_favorite(&keys[3])?;
    assert!(load(&pack).favorites.is_empty());
    reopened.toggle_favorite(&keys[3])?;
    let mut original = load(&pack);
    assert!(original.only);
    assert_eq!(order(&mut original), [3, 1, 2, 0]);
    assert_eq!(original.modified_count(), 4);
    original.toggle_favorite(&keys[3])?;
    assert_eq!(order(&mut original), [1, 2, 0]);
    assert_eq!(original.modified_count(), 3);
    assert!(!original.png(&keys[3]).exists());
    drop(lib);
    fs::remove_dir_all(root)?;
    Ok(())
}
