use super::*;
use editor::EditCommand as Op;

pub enum MenuAction {
    Update,
    Command(usize),
    Icons,
    Resize,
    ResetPanels,
    Layout(editor::LayoutAction),
    TogglePanel(usize),
    Palette(editor::PaletteAction),
    Source,
    Workshop,
    Quit,
}

// Intercept only clicks and wheel events outside the open menu hierarchy.
// Doing this before egui assigns the event prevents drawing, panning, or zooming
// the canvas underneath the menu while dismissing it.
pub fn dismiss_outside(ctx: &Context, input: &mut RawInput) {
    let Some((bar, bar_rect)) = ctx.data(|d| d.get_temp::<(Id, Rect)>(Id::new("top-menu"))) else {
        return;
    };
    let state = egui::menu::BarState::load(ctx, bar);
    let Some(root) = state.as_ref() else {
        return;
    };
    let mut pointer = ctx.pointer_hover_pos();
    let mut dismiss = false;
    input.events.retain(|e| {
        let pos = match e {
            Event::PointerMoved(p) => {
                pointer = Some(*p);
                return true;
            }
            Event::PointerButton {
                pos,
                button,
                pressed: true,
                ..
            } => {
                if *button == PointerButton::Primary && bar_rect.contains(*pos) {
                    return true;
                }
                *pos
            }
            Event::MouseWheel { .. } => match pointer {
                Some(p) => p,
                None => return true,
            },
            _ => return true,
        };
        if root.menu_state.read().area_contains(pos) {
            return true;
        }
        dismiss = true;
        false
    });
    if dismiss {
        egui::menu::BarState::default().store(ctx, bar);
        ctx.request_repaint();
    }
}

fn style_menu(ui: &mut Ui, width: f32) {
    ui.visuals_mut().interact_cursor = Some(CursorIcon::PointingHand);
    ui.set_width(width);
    ui.spacing_mut().item_spacing = vec2(6., 0.);
    ui.spacing_mut().button_padding = vec2(10., 1.);
    ui.spacing_mut().interact_size.y = 22.;
    if ui.ctx().screen_rect().height() < 730. {
        ui.spacing_mut().interact_size.y = 19.;
        ui.spacing_mut().button_padding.y = 0.;
    }
    ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
    let accent = ui.visuals().hyperlink_color;
    ui.visuals_mut().widgets.hovered.weak_bg_fill = accent;
    ui.visuals_mut().widgets.open.weak_bg_fill = accent;
    ui.visuals_mut().widgets.open.bg_stroke = Stroke::NONE;
}
fn rule(ui: &mut Ui) {
    let height = if ui.ctx().screen_rect().height() < 730. {
        4.
    } else {
        7.
    };
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let color = ui.visuals().text_color().gamma_multiply(0.42);
    let mut x = r.left();
    while x + 4. <= r.right() {
        ui.painter().rect_filled(
            Rect::from_min_size(pos2(x, r.center().y.round()), vec2(4., 2.)),
            0.,
            color,
        );
        x += 7.;
    }
}
struct Menu<'a> {
    app: &'a App,
    result: Option<MenuAction>,
}

impl Menu<'_> {
    fn item(&mut self, ui: &mut Ui, label: &str, enabled: bool, action: MenuAction) {
        if ui.add_enabled(enabled, Button::new(label)).clicked() {
            self.result = Some(action);
            ui.close_menu();
        }
    }
    fn command(&mut self, ui: &mut Ui, id: usize) {
        let app = self.app;
        let enabled = match id {
            16 | 19 => true,
            17 => app.page != Page::Home,
            n if n == Op::Shortcuts.index() || n == Op::Fullscreen.index() => true,
            _ => app.editor().is_some_and(|e| e.available(id)),
        };
        let checked = if id == Op::Fullscreen.index() {
            settings::fullscreen(ui.ctx())
        } else {
            app.editor().is_some_and(|e| e.checked(id))
        };
        let label = match id {
            19 => tr("Preferencias…"),
            28 => tr("Eliminar"),
            _ => settings::label(id),
        };
        let name = match id {
            6 => Some("menus/fit"),
            7 => Some("menus/save"),
            8 => Some("menus/previous"),
            9 => Some("menus/next"),
            10 => Some("menus/play"),
            11 => Some("menus/grid"),
            12 => Some("menus/original"),
            16 => Some("menus/new"),
            17 => Some("menus/projects"),
            18 => Some("menus/close"),
            20..=26 => Some(
                app.editor()
                    .map_or(icons::TOOLS[id - 16], |e| e.tool_icon(id - 16)),
            ),
            27 => Some("ui/deselect"),
            0..=3 => Some(icons::TOOLS[id]),
            i if i >= settings::LABELS.len() => match editor::EXTRA[i - settings::LABELS.len()].0 {
                Op::SetSelectionMode(mode) => Some(mode.icon()),
                Op::Hand => Some("tools/hand"),
                Op::InvertMask => Some("ui/selection_invert"),
                Op::Brush => Some("ui/brush_add"),
                Op::Clockwise => Some("ui/rotate_right"),
                Op::Counterclockwise => Some("ui/rotate_left"),
                Op::FlipH => Some("ui/flip_h"),
                Op::FlipV => Some("ui/flip_v"),
                _ => None,
            },
            _ => None,
        };
        let prefix = if name.is_some()
            || matches!(id, 10..=12)
            || [Op::Visibility, Op::Lock, Op::Fullscreen]
                .iter()
                .any(|c| c.index() == id)
        {
            "     "
        } else {
            ""
        };
        let shortcut = match (id, app.prefs.menu_key(id, app.active().is_some())) {
            (14, "C") => "Ctrl+C",
            (15, "V") => "Ctrl+V",
            (_, key) => key,
        };
        let mirror = id == Op::MirrorX.index() || id == Op::MirrorY.index();
        let button = Button::new(format!("{prefix}{label}")).shortcut_text(if id == 5 {
            [shortcut, &app.prefs.keys[Op::RedoAlternate.index()]]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" / ")
        } else if mirror {
            format!("{shortcut}     ")
        } else {
            shortcut.to_owned()
        });
        let button = if name.is_some_and(|n| n.starts_with("tools/")) {
            button.min_size(vec2(0., 26.))
        } else {
            button
        };
        let hit = pixel::command_button(
            ui,
            enabled,
            id == 28 || id == Op::DeleteLayer.index(),
            button,
        );
        let p = if mirror {
            hit.rect.right_center() - vec2(16., 0.)
        } else {
            hit.rect.left_center() + vec2(14., 0.)
        };
        let tint = if enabled {
            ui.visuals().text_color()
        } else {
            ui.visuals().text_color().gamma_multiply(0.4)
        };
        if checked {
            let line = Stroke::new(2f32, tint);
            ui.painter()
                .line_segment([p - vec2(5., 0.), p + vec2(-1., 4.)], line);
            ui.painter()
                .line_segment([p + vec2(-1., 4.), p + vec2(6., -4.)], line);
        } else if let Some(name) = name {
            icons::draw(ui.painter(), name, p, tint);
        }
        if hit.clicked() {
            self.result = Some(MenuAction::Command(id));
            ui.close_menu();
        }
    }
    fn ops(&mut self, ui: &mut Ui, entries: &[Op]) {
        for cmd in entries {
            self.command(ui, cmd.index());
        }
    }
    fn submenu(&mut self, ui: &mut Ui, label: &str, entries: &[Op]) {
        ui.menu_button(label, |ui| {
            style_menu(ui, 312.);
            self.ops(ui, entries);
        });
    }
    fn edit(&mut self, ui: &mut Ui) {
        use Op::*;
        style_menu(ui, 398.);
        for id in [4, 5, History.index()] {
            self.command(ui, id);
        }
        rule(ui);
        self.command(ui, Cut.index());
        self.command(ui, 14);
        self.command(ui, Merged.index());
        self.command(ui, 15);
        self.submenu(ui, tr("Pegado especial"), &[PasteLayer]);
        self.command(ui, 28);
        self.command(ui, SelectColor.index());
        rule(ui);
        self.ops(ui, &[Fill]);
        rule(ui);
        self.submenu(ui, tr("Girar"), &[Clockwise, Counterclockwise, HalfTurn]);
        self.ops(ui, &[FlipH, FlipV, Transform]);
        self.submenu(ui, tr("Desplazar"), &[Left, Right, Up, Down]);
        rule(ui);
        self.ops(ui, &[Brush, Export]);
        rule(ui);
        self.ops(ui, &[Replace, Negative]);
        ui.menu_button(tr("Ajustes"), |ui| {
            style_menu(ui, 312.);
            self.ops(ui, &[BrightnessContrast, HueSaturation, ColorCurve]);
            rule(ui);
            self.ops(ui, &[Lighter, Darker, Mono]);
        });
        self.submenu(ui, tr("Efectos"), &[Outline]);
        self.command(ui, Text.index());
        rule(ui);
        self.item(ui, tr("Iconos de la interfaz…"), true, MenuAction::Icons);
        self.command(ui, Shortcuts.index());
        self.command(ui, 19);
    }
}

impl App {
    pub fn menu(&self, ctx: &Context) -> Option<MenuAction> {
        let mut menu = Menu {
            app: self,
            result: None,
        };
        let editing = self.active().is_some();
        let project = self.directory().is_some() && !self.interface();
        TopBottomPanel::top("main-menu")
            .exact_height(34.)
            .show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    let bar = ui.id();
                    let rect = ui.max_rect();
                    ctx.data_mut(|d| d.insert_temp(Id::new("top-menu"), (bar, rect)));
                    ui.spacing_mut().button_padding = vec2(9., 3.);
                    ui.spacing_mut().item_spacing.x = 3.;
                    ui.visuals_mut().widgets.open.weak_bg_fill = ui.visuals().hyperlink_color;
                    ui.menu_button(tr("Archivo"), |ui| {
                        style_menu(ui, 284.);
                        for id in [16, 17, 7, 18] {
                            if id == 7 {
                                rule(ui);
                            }
                            menu.command(ui, id);
                        }
                        rule(ui);
                        menu.item(ui, tr("Carpeta de texturas…"), !editing, MenuAction::Source);
                        menu.item(ui, "Steam Workshop…", project, MenuAction::Workshop);
                        rule(ui);
                        menu.item(ui, tr("Salir"), true, MenuAction::Quit);
                    });
                    ui.menu_button(tr("Editar"), |ui| {
                        let height = ctx.screen_rect().height();
                        if height < 630. {
                            ui.set_width(418.);
                            ScrollArea::vertical()
                                .max_height(height - 64.)
                                .show(ui, |ui| menu.edit(ui));
                        } else {
                            menu.edit(ui);
                        }
                    });
                    ui.menu_button(tr("Sprite"), |ui| {
                        style_menu(ui, 314.);
                        menu.item(
                            ui,
                            tr("Tamaño del lienzo…"),
                            self.editor().is_some_and(|e| e.key == Path::new(ICON)),
                            MenuAction::Resize,
                        );
                        menu.ops(ui, &[Op::Detect, Op::Sheet]);
                        rule(ui);
                        ui.menu_button(tr("Herramientas"), |ui| {
                            style_menu(ui, 256.);
                            for i in [0, 1, 2, 3, 23, 24, 25, 26, Op::Hand.index()] {
                                menu.command(ui, i);
                            }
                        });
                        menu.command(ui, 13);
                        menu.command(ui, Op::Single.index());
                    });
                    ui.menu_button(tr("Paleta"), |ui| {
                        style_menu(ui, 326.);
                        ui.add_enabled_ui(editing, |ui| {
                            if let Some(action) = editor::PaletteAction::menu(ui) {
                                menu.result = Some(MenuAction::Palette(action));
                            }
                        });
                    });
                    ui.menu_button(tr("Capa"), |ui| {
                        style_menu(ui, 300.);
                        menu.ops(ui, &[Op::NewLayer, Op::DuplicateLayer, Op::DeleteLayer]);
                        rule(ui);
                        menu.ops(ui, &[Op::LayerUp, Op::LayerDown]);
                        rule(ui);
                        menu.ops(ui, &[Op::Visibility, Op::Lock]);
                        menu.command(ui, Op::LayerProperties.index());
                    });
                    ui.menu_button(tr("Fotograma"), |ui| {
                        style_menu(ui, 314.);
                        for i in [Op::First.index(), 8, 9, Op::Last.index()] {
                            menu.command(ui, i);
                        }
                        rule(ui);
                        menu.command(ui, settings::PLAYBACK);
                    });
                    ui.menu_button(tr("Selección"), |ui| {
                        style_menu(ui, 340.);
                        for i in [
                            Op::SelectAll.index(),
                            27,
                            Op::InvertMask.index(),
                            Op::SelectOpaque.index(),
                        ] {
                            menu.command(ui, i);
                        }
                        rule(ui);
                        for i in 20..=23 {
                            menu.command(ui, i);
                        }
                        rule(ui);
                        menu.ops(ui, &editor::SelectionMode::ALL.map(Op::SetSelectionMode));
                    });
                    ui.menu_button(tr("Vista"), |ui| {
                        style_menu(ui, 316.);
                        menu.command(ui, Op::Fullscreen.index());
                        for i in [6, 11, 12] {
                            menu.command(ui, i);
                        }
                        rule(ui);
                        menu.ops(ui, &[Op::MirrorX, Op::MirrorY, Op::Center]);
                        rule(ui);
                        ui.add_enabled_ui(editing, |ui| {
                            ui.menu_button(tr("Distribuciones"), |ui| {
                                style_menu(ui, 272.);
                                if let Some(action) = self.layouts.menu(ui) {
                                    menu.result = Some(MenuAction::Layout(action));
                                }
                            });
                            ui.menu_button(tr("Paneles"), |ui| {
                                style_menu(ui, 210.);
                                if let Some(editor) = self.editor() {
                                    for (id, label) in editor::PANEL_NAMES.iter().enumerate() {
                                        let mut visible = editor.panel_visible(id);
                                        let hit = pixel::checkbox(ui, &mut visible, tr(label));
                                        if hit.changed() {
                                            menu.result = Some(MenuAction::TogglePanel(id));
                                        }
                                        if id == 5 {
                                            hit.on_hover_text(tr(
                                                "Se muestra en documentos con varios fotogramas.",
                                            ));
                                        }
                                    }
                                }
                            });
                        });
                        menu.item(
                            ui,
                            tr("Restablecer paneles"),
                            editing,
                            MenuAction::ResetPanels,
                        );
                    });
                    if self.updates.button(ui) {
                        menu.result = Some(MenuAction::Update);
                    }
                });
            });
        menu.result
    }
}

#[test]
fn edit_menu_small_window() {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    let frame = |app: &mut App, events: Vec<Event>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 640.))),
            events,
            ..Default::default()
        };
        ctx.run(input, |ctx| app.view(ctx).unwrap())
    };
    let locate = |out: &FullOutput, expected: &str| -> Rect {
        out.shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.job.text == expected => Some(t.visual_bounding_rect()),
                _ => None,
            })
            .unwrap_or_else(|| panic!("Falta {expected}"))
    };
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
    frame(&mut app, vec![]);
    let bar = frame(&mut app, vec![]);
    for section in [
        "Archivo",
        "Editar",
        "Sprite",
        "Paleta",
        "Capa",
        "Fotograma",
        "Selección",
        "Vista",
    ] {
        assert!(locate(&bar, section).right() < 960.);
    }
    click(&mut app, locate(&bar, "Editar").center());
    let open = frame(&mut app, vec![]);
    let prefs = locate(&open, "Preferencias…");
    assert!(prefs.bottom() < 640., "{prefs:?}");
    assert!(locate(&open, "Deshacer").top() > 30.);
    let adjustments = locate(&open, "Ajustes").center();
    frame(&mut app, vec![Event::PointerMoved(adjustments)]);
    let sub = frame(&mut app, vec![]);
    for command in [Op::BrightnessContrast, Op::HueSaturation, Op::ColorCurve] {
        let rect = locate(&sub, settings::label(command.index()));
        assert!(rect.right() < 960. && rect.bottom() < 640., "{rect:?}");
    }
    click(&mut app, prefs.center());
    assert!(app.dialog.is_some());
}

#[test]
fn view_panel_menu_lists_all_panels_and_aligns_symmetry() -> Result<()> {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    let root = std::env::temp_dir().join("ts-menu-panels");
    let lib = Library::new(
        root.join("project"),
        root.join("source"),
        root.join("state"),
        ctx.clone(),
    );
    let editor = Editor::open(&lib, ICON.into(), &ctx)?;
    app.tabs.push(Tab {
        project: lib.dir.clone(),
        editor,
    });
    app.page = Page::Canvas(0);
    let frame = |events: Vec<Event>| {
        let mut result = None;
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 640.))),
            events,
            ..Default::default()
        };
        dismiss_outside(&ctx, &mut input);
        let out = ctx.run(input, |ctx| result = app.menu(ctx));
        (out, result)
    };
    let locate = |out: &FullOutput, text: &str| {
        out.shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.job.text == text => Some(t.visual_bounding_rect()),
                _ => None,
            })
            .unwrap_or_else(|| panic!("Falta {text}"))
    };
    let click = |pos| {
        frame(vec![Event::PointerMoved(pos)]);
        let event = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(vec![event(true)]);
        frame(vec![event(false)]).1
    };
    let first = frame(vec![]).0;
    click(locate(&first, "Vista").center());
    let view = frame(vec![]).0;
    let panels = locate(&view, "Paneles");
    assert!(panels.bottom() < locate(&view, "Restablecer paneles").top());
    for sym in [Op::MirrorX, Op::MirrorY, Op::Center] {
        assert!((locate(&view, settings::label(sym.index())).left() - panels.left()).abs() < 4.);
    }
    frame(vec![Event::PointerMoved(panels.center())]);
    let sub = frame(vec![]).0;
    for name in editor::PANEL_NAMES {
        let r = locate(&sub, name);
        assert!(r.right() <= 960. && r.bottom() <= 640.);
    }
    assert!(matches!(
        click(locate(&sub, "Capas").center()),
        Some(MenuAction::TogglePanel(3))
    ));
    let wheel = || Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: Vec2::Y,
        modifiers: Modifiers::NONE,
    };
    let still_open = frame(vec![wheel()]).0;
    locate(&still_open, "Vista previa");
    let outside = pos2(80., 550.);
    let closed = |out: &FullOutput| {
        !out.shapes
            .iter()
            .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.job.text=="Restablecer paneles"))
    };
    assert!(closed(
        &frame(vec![Event::PointerMoved(outside), wheel()]).0
    ));
    for button in [
        PointerButton::Primary,
        PointerButton::Secondary,
        PointerButton::Middle,
    ] {
        click(locate(&first, "Vista").center());
        let view = frame(vec![]).0;
        let distributions = locate(&view, "Distribuciones").center();
        frame(vec![Event::PointerMoved(distributions)]);
        let list = frame(vec![]).0;
        locate(&list, "Guardar como…");
        let out = frame(vec![
            Event::PointerMoved(outside),
            Event::PointerButton {
                pos: outside,
                button,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ])
        .0;
        assert!(closed(&out));
        frame(vec![Event::PointerButton {
            pos: outside,
            button,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
    }
    Ok(())
}
