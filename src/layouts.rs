use super::*;
use dock::LayoutState;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
struct Preset {
    name: String,
    layout: LayoutState,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Book {
    entries: Vec<Preset>,
    active: Option<usize>,
}

pub enum LayoutAction {
    Save,
    Rename,
    Update,
    Load(usize),
}

struct Prompt {
    rename: bool,
    name: String,
    original: String,
    focus: bool,
}

pub struct Layouts {
    path: PathBuf,
    book: Book,
    prompt: Option<Prompt>,
}

impl Layouts {
    pub fn load(root: &Path) -> Self {
        let path = root.join("panel-layouts.json");
        let mut book = fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<Book>(&b).ok())
            .unwrap_or_default();
        if book.entries.iter().any(|e| !e.layout.valid()) {
            book.entries.retain(|e| e.layout.valid());
            book.active = None;
        }
        book.active = book.active.filter(|&i| i < book.entries.len());
        Self {
            path,
            book,
            prompt: None,
        }
    }
    pub fn editing(&self) -> bool {
        self.prompt.is_some()
    }
    pub fn menu(&self, ui: &mut Ui) -> Option<LayoutAction> {
        let mut action = None;
        if ui.button(tr("Guardar como…")).clicked() {
            action = Some(LayoutAction::Save);
        }
        let selected = self.book.active.is_some();
        if ui
            .add_enabled(selected, Button::new(tr("Renombrar distribución…")))
            .clicked()
        {
            action = Some(LayoutAction::Rename);
        }
        if ui
            .add_enabled(selected, Button::new(tr("Actualizar distribución")))
            .on_hover_text(tr(
                "Guarda la posición y visibilidad actuales en la distribución elegida",
            ))
            .clicked()
        {
            action = Some(LayoutAction::Update);
        }
        if !self.book.entries.is_empty() {
            ui.separator();
            ScrollArea::vertical()
                .max_height((ui.ctx().screen_rect().height() * 0.45).min(330.))
                .show(ui, |ui| {
                    for (i, preset) in self.book.entries.iter().enumerate() {
                        let hit = ui.add(
                            Button::new(&preset.name)
                                .truncate()
                                .selected(self.book.active == Some(i)),
                        );
                        if hit.on_hover_text(&preset.name).clicked() {
                            action = Some(LayoutAction::Load(i));
                        }
                    }
                });
        }
        if action.is_some() {
            ui.close_menu();
        }
        action
    }
    fn write(&mut self, book: Book) -> Result<()> {
        model::atomic(&self.path, &serde_json::to_vec(&book)?)?;
        self.book = book;
        Ok(())
    }
    pub fn action(&mut self, action: LayoutAction, editor: &mut Editor) -> Result<()> {
        let mut book = self.book.clone();
        match action {
            LayoutAction::Save | LayoutAction::Rename => {
                let rename = matches!(action, LayoutAction::Rename);
                let name = if rename {
                    book.entries[book.active.unwrap()].name.clone()
                } else {
                    String::new()
                };
                self.prompt = Some(Prompt {
                    rename,
                    original: name.clone(),
                    name,
                    focus: true,
                });
            }
            LayoutAction::Load(i) => {
                book.active = Some(i);
                self.write(book)?;
                editor.dock.apply(&self.book.entries[i].layout);
            }
            LayoutAction::Update => {
                if let Some(i) = book.active {
                    book.entries[i].layout = editor.dock.clone();
                    self.write(book)?;
                }
            }
        }
        Ok(())
    }
    fn duplicate(&self, name: &str, rename: bool) -> bool {
        self.book.entries.iter().enumerate().any(|(i, p)| {
            (!rename || Some(i) != self.book.active)
                && p.name.to_lowercase() == name.trim().to_lowercase()
        })
    }
    fn save(&mut self, editor: &Editor, rename: bool, name: &str) -> Result<()> {
        let name = name.trim().to_owned();
        anyhow::ensure!(
            !name.is_empty() && !self.duplicate(&name, rename),
            tr("Elige un nombre distinto para la distribución.")
        );
        let mut book = self.book.clone();
        if rename {
            book.entries[book.active.unwrap()].name = name;
        } else {
            book.active = Some(book.entries.len());
            book.entries.push(Preset {
                name,
                layout: editor.dock.clone(),
            });
        }
        self.write(book)
    }
    pub fn dialog(&mut self, ctx: &Context, editor: &Editor) -> Result<()> {
        let Some(mut p) = self.prompt.take() else {
            return Ok(());
        };
        let mut ok = false;
        let mut cancel = false;
        let modal = Modal::new("panel-layout-name".into()).show(ctx, |ui| {
            ui.set_width(334.);
            ui.heading(if p.rename {
                tr("Renombrar distribución")
            } else {
                tr("Guardar distribución")
            });
            let name = ui.add(
                TextEdit::singleline(&mut p.name)
                    .desired_width(f32::INFINITY)
                    .char_limit(48)
                    .hint_text(tr("Nombre de la distribución")),
            );
            if std::mem::take(&mut p.focus) {
                name.request_focus();
            }
            let duplicate = self.duplicate(&p.name, p.rename);
            if duplicate {
                ui.label(tr("Ya existe una distribución con ese nombre."));
            }
            let valid = !p.name.trim().is_empty() && !duplicate;
            ui.horizontal(|ui| {
                ok = ui.add_enabled(valid, Button::new(tr("Guardar"))).clicked()
                    || (valid && ctx.input(|i| i.key_pressed(Key::Enter)));
                cancel = ui.button(tr("Cancelar")).clicked();
            });
        });
        if ok {
            self.save(editor, p.rename, &p.name)?;
        } else if !cancel
            && !ctx.input(|i| i.key_pressed(Key::Escape))
            && !(modal.backdrop_response.clicked() && p.name == p.original)
        {
            self.prompt = Some(p);
        }
        Ok(())
    }
}

#[test]
fn named_layouts_are_independent_across_restarts() -> Result<()> {
    let ctx = Context::default();
    let root = std::env::temp_dir().join(format!("ts-layout-presets-{}", std::process::id()));
    let lib = Library::new(
        root.join("pack"),
        root.join("source"),
        root.join("state"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
    e.dock = Default::default();
    let mut layouts = Layouts::load(&root);
    layouts.save(&e, false, "Grande")?;
    e.toggle_panel(0);
    layouts.save(&e, false, "Pequeña")?;
    assert!(layouts.save(&e, false, "  grande  ").is_err());
    layouts.save(&e, true, "Compacta")?;
    let mut loaded = Layouts::load(&root);
    assert_eq!(loaded.book.entries.len(), 2);
    assert_eq!(loaded.book.entries[1].name, "Compacta");
    loaded.action(LayoutAction::Load(0), &mut e)?;
    assert!(e.panel_visible(0));
    e.toggle_panel(2);
    loaded.action(LayoutAction::Update, &mut e)?;
    loaded.action(LayoutAction::Load(1), &mut e)?;
    assert!(!e.panel_visible(0) && e.panel_visible(2));
    loaded.action(LayoutAction::Load(0), &mut e)?;
    assert!(e.panel_visible(0) && !e.panel_visible(2));
    assert!(!e.dirty);
    fs::remove_file(&loaded.path)?;
    Ok(())
}
