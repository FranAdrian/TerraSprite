use super::*;
use crate::projects::move_pair;
use anyhow::ensure;

struct Entry {
    pack: PathBuf,
    data: PathBuf,
    stamp: u128,
    icon: projects::Cover,
    count: usize,
}
enum Choice {
    Restore(usize, String),
    Purge(usize),
}
pub struct Trash {
    entries: Vec<Entry>,
    choice: Option<Choice>,
}

fn folders(root: &Path) -> Result<Vec<PathBuf>> {
    if !root.try_exists()? {
        return Ok(vec![]);
    }
    let mut out = vec![];
    for child in fs::read_dir(root)? {
        let child = child?;
        if child.file_type()?.is_dir() {
            out.push(child.path());
        }
    }
    Ok(out)
}
impl Trash {
    pub fn read(app: &App, ctx: &Context) -> Result<Self> {
        let mut entries = vec![];
        let local = app.state.join("Eliminados");
        let other = app.root.parent().unwrap().join("TerraSprite-Eliminados");
        for base in [&local, &other] {
            for folder in folders(base)? {
                let Some(stamp) = folder
                    .file_name()
                    .and_then(|s| s.to_str())
                    .and_then(|s| s.parse::<u128>().ok())
                else {
                    continue;
                };
                for pack in folders(&folder)? {
                    if !pack
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .starts_with("TerraSprite-")
                        || !pack.join("pack.json").is_file()
                    {
                        continue;
                    }
                    let data = local.join(folder.file_name().unwrap()).join("Datos");
                    let icon = projects::Cover::load(ctx, &pack);
                    entries.push(Entry {
                        stamp,
                        count: library::edited(&pack).len(),
                        pack,
                        data,
                        icon,
                    });
                }
            }
        }
        entries.sort_by_key(|e| std::cmp::Reverse(e.stamp));
        Ok(Self {
            entries,
            choice: None,
        })
    }
}

impl Entry {
    fn finish(&self, app: &App, restore: Option<&str>) -> Result<()> {
        // Only operate on a package inside its original numeric trash directory.
        let stamp = self.stamp.to_string();
        let local = app.state.join("Eliminados").join(&stamp);
        let other = app
            .root
            .parent()
            .unwrap()
            .join("TerraSprite-Eliminados")
            .join(&stamp);
        let folder = self.pack.parent().unwrap();
        ensure!(
            (folder == local || folder == other)
                && self.data == local.join("Datos")
                && self
                    .pack
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("TerraSprite-")
                && self.pack.join("pack.json").is_file(),
            tr("El proyecto ya no se encuentra en la papelera.")
        );
        for path in [folder, &local, &self.pack, &self.data] {
            if path.try_exists()? {
                ensure!(
                    path.symlink_metadata()?.file_type().is_dir()
                        && path.canonicalize()?.parent()
                            == Some(path.parent().unwrap().canonicalize()?.as_path()),
                    tr("Carpeta de la papelera no válida.")
                );
            }
        }
        if let Some(title) = restore {
            let title = title.trim();
            ensure!(projects::valid(title), tr("Nombre no válido."));
            let dst = app.root.join(format!("TerraSprite-{title}"));
            let state = app.data_for(&dst);
            ensure!(
                !dst.try_exists()? && !state.try_exists()?,
                tr("Ya existe un proyecto con ese nombre. Elige otro.")
            );
            fs::create_dir_all(&app.root)?;
            let renamed = title != name(&self.pack);
            let json = if renamed {
                let mut meta: serde_json::Value =
                    serde_json::from_slice(&fs::read(self.pack.join("pack.json"))?)?;
                ensure!(meta.is_object(), tr("pack.json no es válido."));
                meta["Name"] = title.into();
                Some(serde_json::to_vec_pretty(&meta)?)
            } else {
                None
            };
            move_pair(&self.pack, &dst, &self.data, &state)?;
            if let Some(json) = json {
                if let Err(err) = model::atomic(&dst.join("pack.json"), &json) {
                    move_pair(&dst, &self.pack, &state, &self.data)?;
                    return Err(err);
                }
            }
        } else {
            if self.data.try_exists()? {
                fs::remove_dir_all(&self.data)?;
            }
            fs::remove_dir_all(&self.pack)?;
        }
        let _ = fs::remove_dir(folder);
        if folder != local {
            let _ = fs::remove_dir(local);
        }
        Ok(())
    }
}

impl Trash {
    pub(super) fn confirming(&self) -> bool {
        self.choice.is_some()
    }
    pub(super) fn cards(&mut self, ui: &mut Ui, size: Vec2, popup_open: bool) {
        if self.entries.is_empty() {
            ui.label(tr("La papelera está vacía."));
        }
        for (i, e) in self.entries.iter().enumerate() {
            let restore = projects::card(
                ui,
                size,
                &e.pack,
                e.count,
                &e.icon,
                popup_open,
                |ui, more, hovered| {
                    let Some((id, hit)) = projects::dots(ui, &e.pack, more, hovered) else {
                        return;
                    };
                    egui::popup::popup_below_widget(
                        ui,
                        id,
                        &hit,
                        egui::popup::PopupCloseBehavior::CloseOnClick,
                        |ui| {
                            ui.visuals_mut().interact_cursor = Some(CursorIcon::PointingHand);
                            ui.set_width(300.);
                            ui.spacing_mut().item_spacing.y = pixel::UNIT;
                            if ui.button(tr("Restaurar")).clicked() {
                                self.choice = Some(Choice::Restore(i, name(&e.pack)));
                            }
                            ui.separator();
                            let button =
                                icons::button(ui, "ui/trash", tr("Eliminar definitivamente"));
                            if pixel::command_button(ui, true, true, button).clicked() {
                                self.choice = Some(Choice::Purge(i));
                            }
                        },
                    );
                },
            );
            if restore {
                self.choice = Some(Choice::Restore(i, name(&e.pack)));
            }
        }
    }
}
impl App {
    pub fn show_trash(&mut self, ctx: &Context) -> Result<()> {
        let Some(mut trash) = self.trash.take() else {
            return Ok(());
        };
        let mut apply = false;
        let mut cancel = false;
        if let Some(choice) = &mut trash.choice {
            let modal=Modal::new("trash-choice".into()).show(ctx,|ui|{
            ui.visuals_mut().interact_cursor=Some(CursorIcon::PointingHand); ui.set_width(410.);
            match choice{
                Choice::Restore(_,title)=>{
                    ui.heading(tr("Restaurar proyecto"));
                    ui.label(tr("Nombre en Mis proyectos"));
                    pixel::primary_field(ui, TextEdit::singleline(title).desired_width(f32::INFINITY));
                    let dst=self.root.join(format!("TerraSprite-{}",title.trim()));
                    let valid=projects::valid(title.trim());
                    let conflict=valid && (dst.exists() || self.data_for(&dst).exists());
                    if conflict{ui.label(tr("Ese nombre ya está en uso. Escribe otro para conservar ambos proyectos."));}
                    ui.horizontal(|ui|{
                        cancel=ui.button(tr("Cancelar")).clicked();
                        apply=ui.add_enabled(valid && !conflict,Button::new(tr("Restaurar"))).clicked();
                    });
                }
                Choice::Purge(i)=>{
                    ui.heading(tr("¿Eliminar definitivamente?"));
                    ui.label(i18n::insert("Se borrarán «{}», sus texturas, capas y ajustes. Esta acción no se puede deshacer.",name(&trash.entries[*i].pack)));
                    ui.separator();
                    ui.horizontal(|ui|{
                        cancel=ui.button(tr("Cancelar")).clicked();
                        apply=pixel::destructive(ui,tr("Eliminar para siempre")).clicked();
                    });
                }
            }
        });
            let unchanged = match choice {
                Choice::Restore(i, title) => *title == name(&trash.entries[*i].pack),
                Choice::Purge(_) => true,
            };
            if cancel || (unchanged && modal.should_close()) {
                trash.choice = None;
                apply = false;
            }
        }
        if apply {
            let (i, title) = match trash.choice.take().unwrap() {
                Choice::Restore(i, s) => (i, Some(s)),
                Choice::Purge(i) => (i, None),
            };
            let result = trash.entries[i].finish(self, title.as_deref());
            if result.is_ok() {
                trash.entries.remove(i);
                self.scan();
            }
            self.trash = Some(trash);
            result?;
        } else {
            self.trash = Some(trash);
        }
        Ok(())
    }
}

#[test]
fn trash_roundtrip() -> Result<()> {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    let tmp = std::env::temp_dir().join(format!(
        "ts-bin-test-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    app.state = tmp.join("data");
    app.root = tmp.join("packs");
    let bin = app.state.join("Eliminados/123");
    let old = bin.join("TerraSprite-Prueba");
    fs::create_dir_all(&old)?;
    fs::create_dir_all(bin.join("Datos/layers"))?;
    fs::write(bin.join("Datos/layers/a.tsl"), "contenido")?;
    fs::write(
        old.join("pack.json"),
        r#"{"Name":"Prueba","Author":"Test"}"#,
    )?;
    let other = tmp.join("TerraSprite-Eliminados/987/TerraSprite-Otro");
    fs::create_dir_all(&other)?;
    fs::write(other.join("pack.json"), "{}")?;
    let mut bin_ui = Trash::read(&app, &ctx)?;
    assert_eq!(bin_ui.entries.len(), 2);
    let restored = app.root.join("TerraSprite-Prueba");
    fs::create_dir_all(&restored)?;
    assert!(bin_ui.entries[1].finish(&app, Some("Prueba")).is_err());
    assert!(old.exists());
    bin_ui.entries[1].finish(&app, Some("Recuperado"))?;
    let restored = app.root.join("TerraSprite-Recuperado");
    let json: serde_json::Value = serde_json::from_slice(&fs::read(restored.join("pack.json"))?)?;
    assert_eq!(json["Name"], "Recuperado");
    assert_eq!(
        fs::read_to_string(app.data_for(&restored).join("layers/a.tsl"))?,
        "contenido"
    );
    assert!(!old.exists());
    bin_ui.entries.remove(1);
    bin_ui.choice = Some(Choice::Purge(0));
    app.trash = Some(bin_ui);
    let _ = ctx.run(RawInput::default(), |ctx| app.show_trash(ctx).unwrap());
    assert!(other.exists());
    app.trash.as_ref().unwrap().entries[0].finish(&app, None)?;
    assert!(!other.exists());
    assert!(Trash::read(&app, &ctx)?.entries.is_empty());
    assert!(restored.exists());
    fs::remove_dir_all(tmp)?;
    Ok(())
}
#[test]
fn home_and_trash_zoom_independently() -> Result<()> {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    let temp = tempfile::tempdir()?;
    app.root = temp.path().join("packs");
    app.state = temp.path().join("data");
    app.projects.clear();
    let frame = |app: &mut App, ctrl: bool, delta: f32| {
        let modifiers = Modifiers {
            ctrl,
            ..Default::default()
        };
        let mut events = vec![Event::PointerMoved(pos2(500., 350.))];
        if delta != 0. {
            events.push(Event::MouseWheel {
                unit: MouseWheelUnit::Line,
                delta: vec2(0., delta),
                modifiers,
            });
        }
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 700.))),
                events,
                modifiers,
                ..Default::default()
            },
            |ctx| app.view(ctx).unwrap(),
        );
    };
    for _ in 0..3 {
        frame(&mut app, false, 0.);
    }
    frame(&mut app, false, 1.);
    assert_eq!(app.project_zoom, 0);
    frame(&mut app, true, 1.);
    assert_eq!((app.project_zoom, app.trash_zoom), (1, 0));
    app.trash = Some(Trash::read(&app, &ctx)?);
    for _ in 0..3 {
        frame(&mut app, false, 0.);
    }
    frame(&mut app, true, -1.);
    assert_eq!((app.project_zoom, app.trash_zoom), (1, -1));
    frame(&mut app, true, 1.);
    assert_eq!(app.trash_zoom, 0);
    Ok(())
}

#[test]
fn trash_uses_home_cards_and_active_underline() -> Result<()> {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    let temp = tempfile::tempdir()?;
    app.root = temp.path().join("packs");
    app.state = temp.path().join("data");
    app.projects.clear();
    let pack = app.state.join("Eliminados/123/TerraSprite-Prueba");
    fs::create_dir_all(&pack)?;
    fs::write(pack.join("pack.json"), "{}")?;
    let frame = |app: &mut App, events| {
        ctx.run(
            RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1024., 720.))),
                ..Default::default()
            },
            |ctx| app.view(ctx).unwrap(),
        )
    };
    let find = |out: &FullOutput, name: &str| {
        out.shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.job.text == name => {
                    Some(t.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Missing {name}"))
    };
    let click = |app: &mut App, pos| {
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
    frame(&mut app, vec![]);
    let home = frame(&mut app, vec![]);
    let projects = find(&home, "MIS PROYECTOS");
    let trash = find(&home, "PAPELERA");
    let underlined = |out: &FullOutput, pos: Pos2| {
        out.shapes.iter().any(|s|matches!(&s.shape, Shape::LineSegment{points,..} if points[0].x<pos.x && points[1].x>pos.x && points[0].y>pos.y && points[0].y<pos.y+24.))
    };
    assert!(underlined(&home, projects));
    click(&mut app, trash);
    let deleted = frame(&mut app, vec![Event::PointerMoved(pos2(900., 600.))]);
    assert!(underlined(&deleted, trash) && !underlined(&deleted, projects));
    let card = find(&deleted, "Prueba");
    click(&mut app, card);
    assert!(matches!(
        app.trash.as_ref().unwrap().choice,
        Some(Choice::Restore(..))
    ));
    app.trash.as_mut().unwrap().choice = None;
    frame(&mut app, vec![]);
    click(&mut app, projects);
    assert!(app.trash.is_none() && pack.exists());
    Ok(())
}
