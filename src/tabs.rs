use super::*;

const HEADER: f32 = 42.;

fn snap_tab(p: &Painter, r: Rect) -> Rect {
    let scale = p.ctx().pixels_per_point();
    let align = |v: Pos2| ((v.to_vec2() * scale).round() / scale).to_pos2();
    Rect::from_min_max(align(r.min), align(r.max))
}

// Draw each pixel of the outline once. Only the active tab opens into the editor.
fn tab_frame(p: &Painter, r: Rect, v: &Visuals, active: bool, hovered: bool) -> Color32 {
    let r = snap_tab(p, r);
    let px = pixel::UNIT;
    let fill = if active {
        v.panel_fill
    } else if hovered {
        v.widgets.hovered.bg_fill
    } else {
        v.window_fill.lerp_to_gamma(v.extreme_bg_color, 0.68)
    };
    let edge = v.hyperlink_color;
    let mut mesh = Mesh::default();
    let l = r.left() + px;
    let right = r.right() - px;
    let top = r.top() + px;
    let bottom = if active { r.bottom() } else { r.bottom() - px };
    mesh.add_colored_rect(Rect::from_x_y_ranges(l..=right, r.top()..=top), edge);
    mesh.add_colored_rect(Rect::from_x_y_ranges(r.left()..=l, top..=bottom), edge);
    mesh.add_colored_rect(Rect::from_x_y_ranges(right..=r.right(), top..=bottom), edge);
    mesh.add_colored_rect(Rect::from_x_y_ranges(l..=right, top..=bottom), fill);
    if !active {
        mesh.add_colored_rect(Rect::from_x_y_ranges(l..=right, bottom..=r.bottom()), edge);
    }
    p.add(Shape::mesh(mesh));
    fill
}

fn tab_baseline(p: &Painter, bounds: Rect, opening: Option<Rect>, color: Color32) {
    let bounds = snap_tab(p, bounds);
    let opening = opening.map(|r| snap_tab(p, r));
    let y = bounds.bottom() - pixel::UNIT;
    let mut mesh = Mesh::default();
    let mut segment = |left: f32, right: f32| {
        if left < right {
            mesh.add_colored_rect(
                Rect::from_x_y_ranges(left..=right, y..=bounds.bottom()),
                color,
            );
        }
    };
    if let Some(r) = opening {
        segment(bounds.left(), r.left());
        segment(r.right(), bounds.right());
    } else {
        segment(bounds.left(), bounds.right());
    }
    p.add(Shape::mesh(mesh));
}

pub(super) fn preferences(ui: &mut Ui, active: &mut usize, labels: &[&str]) {
    let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEADER), Sense::hover());
    let mut opening = None;
    let mut left = bar.left();
    let gap = 4.;
    let widths: Vec<_> = labels
        .iter()
        .map(|s| {
            ui.painter()
                .layout_no_wrap(
                    (*s).to_owned(),
                    FontId::proportional(pixel::TYPE),
                    ui.visuals().text_color(),
                )
                .size()
                .x
                + 22.
        })
        .collect();
    let ratio =
        ((bar.width() - gap * (labels.len() - 1) as f32) / widths.iter().sum::<f32>()).min(1.);
    for (i, (&label, width)) in labels.iter().zip(widths).enumerate() {
        let mut r =
            Rect::from_min_size(pos2(left, bar.top()), vec2((width * ratio).floor(), HEADER));
        let hit = ui.interact(r, ui.id().with(("section", i)), Sense::click());
        if hit.clicked() {
            *active = i;
        }
        let on = *active == i;
        r.min.y += if on { 4. } else { 8. };
        if on {
            opening = Some(r);
        } else {
            r.max.y -= 4.;
        }
        let fill = tab_frame(ui.painter(), r, ui.visuals(), on, hit.hovered());
        ui.painter_at(r).text(
            r.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(pixel::TYPE),
            tab_color(ui, fill),
        );
        left = r.right() + gap;
    }
    tab_baseline(ui.painter(), bar, opening, ui.visuals().hyperlink_color);
}

#[derive(Clone, PartialEq, Debug)]
pub(super) enum Page {
    Home,
    Explorer(PathBuf),
    Canvas(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Close {
    Tab(usize),
    All,
}

pub(super) struct Tab {
    pub project: PathBuf,
    pub editor: Editor,
}

impl Tab {
    fn interface(&self) -> bool {
        icons::key(&self.editor.key).is_some()
    }

    fn description(&self) -> String {
        let project = if self.interface() {
            tr("Interfaz").into()
        } else {
            name(&self.project)
        };
        format!("{project}  /  {}", self.editor.key.display())
    }

    fn draw(
        &self,
        ui: &mut Ui,
        width: f32,
        active: bool,
        dragging: bool,
        lifted: bool,
    ) -> (Rect, bool, Option<TabAction>) {
        let (id, slot) = ui.allocate_space(vec2(width, HEADER));
        let mut r = slot;
        r.min.y += if active { 4. } else { 8. };
        if !active {
            r.max.y -= 4.;
        }
        let r = snap_tab(ui.painter(), r);
        let close_rect = Rect::from_center_size(r.right_center() - vec2(17., 0.), Vec2::splat(24.));
        let label_rect = Rect::from_min_max(r.min, pos2(close_rect.left(), r.bottom()));
        let hit = ui.interact(label_rect, id, Sense::click_and_drag());
        let close = ui.interact(close_rect, id.with("close"), Sense::click());
        let p = ui.painter_at(r);
        let v = ui.visuals();
        let fill = tab_frame(
            &p,
            r,
            v,
            active,
            lifted || (!dragging && (hit.hovered() || close.hovered())),
        );
        self.editor.tab_thumbnail(
            &p,
            Rect::from_center_size(r.left_center() + vec2(18., 0.), Vec2::splat(22.)),
        );
        let text = self.editor.key.file_name().unwrap().to_string_lossy();
        let left = r.left() + 34.;
        let available = close_rect.left() - left - 4.;
        let text_color = tab_color(ui, fill);
        if available >= 18. {
            let layout = |title: &str| {
                let mut job = egui::text::LayoutJob::simple_singleline(
                    title.to_owned(),
                    FontId::proportional(pixel::TYPE),
                    text_color,
                );
                job.wrap.max_width = available;
                job.wrap.max_rows = 1;
                job.wrap.break_anywhere = true;
                p.layout_job(job)
            };
            let mut label = layout(&text);
            if label.elided {
                if let Some(stem) = text.strip_suffix(".xnb") {
                    label = layout(stem);
                }
            }
            p.galley(
                pos2(left, r.center().y - label.size().y / 2.).round(),
                label,
                text_color,
            );
        }
        if !dragging && close.hovered() {
            p.rect_filled(close_rect, 0., v.widgets.hovered.bg_fill);
        }
        if self.editor.dirty {
            unsaved_dot(&p, close_rect.center(), text_color);
        } else {
            icons::draw(&p, "menus/close", close_rect.center(), v.text_color());
        }
        let start = hit.drag_started_by(PointerButton::Primary);
        let result = if dragging || start {
            None
        } else if close.clicked() || hit.middle_clicked() {
            Some(TabAction::Close)
        } else if hit.clicked() {
            Some(TabAction::Focus)
        } else {
            None
        };
        if !dragging && !start {
            close.on_hover_text(if self.editor.dirty {
                tr("Cerrar lienzo · Cambios sin guardar")
            } else {
                tr("Cerrar lienzo")
            });
            hit.on_hover_text(self.description());
        }
        (r, start, result)
    }
}

enum TabAction {
    Focus,
    Close,
    Move(usize),
}

fn tab_color(ui: &Ui, fill: Color32) -> Color32 {
    let fg = ui.visuals().text_color();
    if pixel::auto_contrast(ui.ctx()) {
        pixel::legible(fg, fill)
    } else {
        fg
    }
}

fn unsaved_dot(p: &Painter, center: Pos2, color: Color32) {
    // A solid seven-pixel disc at the same scale as the other pixel controls.
    let mut mesh = Mesh::default();
    for (y, width) in [3., 5., 7., 7., 7., 5., 3.].into_iter().enumerate() {
        let row = center.round() + vec2(0., (y as f32 - 3.) * 2.);
        mesh.add_colored_rect(Rect::from_center_size(row, vec2(width * 2., 2.)), color);
    }
    p.add(Shape::mesh(mesh));
}

#[derive(Default)]
pub(super) struct TabBar {
    first: usize,
    slots: usize,
    reveal: bool,
    dragging: Option<usize>,
    shift_at: f64,
}

// Map the same document across a remove/insert, including its shifted neighbors.
fn moved_index(index: usize, from: usize, to: usize) -> usize {
    if index == from {
        to
    } else if from < index && index <= to {
        index - 1
    } else if to <= index && index < from {
        index + 1
    } else {
        index
    }
}

impl TabBar {
    pub(super) fn dragging(&self) -> bool {
        self.dragging.is_some()
    }

    fn drag_target(
        &mut self,
        ui: &Ui,
        bounds: Rect,
        width: f32,
        count: usize,
    ) -> Option<(usize, usize)> {
        let from = self.dragging?;
        let (pos, now, down, released, cancel) = ui.input(|i| {
            (
                i.pointer.interact_pos(),
                i.time,
                i.pointer.primary_down(),
                i.pointer.primary_released(),
                i.key_pressed(Key::Escape) || !i.focused,
            )
        });
        if cancel || from >= count || !down {
            self.dragging = None;
            ui.ctx().request_repaint();
            if cancel || from >= count || !released {
                return None;
            }
        }
        if down {
            ui.ctx().set_cursor_icon(CursorIcon::Default);
        }
        let pos = pos.filter(|p| bounds.contains(*p))?;
        let left = pos.x < bounds.left() + 18. && self.first > 0;
        let right = pos.x > bounds.right() - 18. && self.first + self.slots < count;
        if down && (left || right) {
            if now >= self.shift_at {
                if left {
                    self.first -= 1;
                } else {
                    self.first += 1;
                }
                self.shift_at = now + 0.24;
            }
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(40));
        } else {
            self.shift_at = now + 0.35;
        }
        let slot = ((pos.x - bounds.left() + 2.) / (width + 4.)) as usize;
        Some((from, self.first + slot.min(self.slots - 1)))
    }

    fn show(
        &mut self,
        ui: &mut Ui,
        tabs: &[Tab],
        active: Option<usize>,
        opening: &mut Option<Rect>,
    ) -> Option<(usize, TabAction)> {
        if tabs.is_empty() {
            self.first = 0;
            self.dragging = None;
            return None;
        }
        let mut result = None;
        // Reserve the thumbnail, close control and inter-tab gap even at minimum width.
        const MIN_PITCH: f32 = 70.;
        if tabs.len() as f32 * MIN_PITCH > ui.available_width() + 4. {
            ui.menu_button("…", |ui| {
                ScrollArea::vertical().max_height(350.).show(ui, |ui| {
                    for (i, tab) in tabs.iter().enumerate() {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(16.), Sense::hover());
                            let selected = active == Some(i);
                            let label = ui.selectable_label(selected, tab.description());
                            if tab.editor.dirty {
                                let fill = if selected || label.hovered() || label.has_focus() {
                                    ui.style()
                                        .interact_selectable(&label, selected)
                                        .weak_bg_fill
                                } else {
                                    ui.visuals().window_fill
                                };
                                unsaved_dot(ui.painter(), r.center(), tab_color(ui, fill));
                            }
                            if label.clicked() {
                                result = Some((i, TabAction::Focus));
                                ui.close_menu();
                            }
                        });
                    }
                });
            })
            .response
            .on_hover_text(tr("Todos los lienzos"));
        }

        // Never leave a clipped close button detached from its filename.
        let size = ui.available_size();
        let slots = (((size.x + 4.) / MIN_PITCH).floor() as usize).clamp(1, tabs.len());
        if self.reveal || slots != self.slots {
            if let Some(i) = active {
                self.first = self.first.clamp((i + 1).saturating_sub(slots), i);
            }
        }
        self.slots = slots;
        self.reveal = false;
        if ui.rect_contains_pointer(ui.available_rect_before_wrap()) {
            let delta = ui.input(|i| i.raw_scroll_delta.x + i.raw_scroll_delta.y);
            if delta < 0. {
                self.first += 1;
            }
            if delta > 0. {
                self.first = self.first.saturating_sub(1);
            }
        }
        self.first = self.first.min(tabs.len() - slots);
        let width = ((size.x + 4.) / slots as f32 - 4.).floor().min(210.);
        ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            let dragging = self.dragging();
            let preview = self.drag_target(ui, ui.max_rect(), width, tabs.len());
            for slot in self.first..self.first + slots {
                // Preview the inverse mapping. The documents themselves move only on release.
                let i = preview.map_or(slot, |(from, to)| moved_index(slot, to, from));
                let selected = active == Some(i);
                let (rect, start, action) =
                    tabs[i].draw(ui, width, selected, dragging, self.dragging == Some(i));
                if selected {
                    *opening = Some(rect);
                }
                if start && !dragging && tabs.len() > 1 {
                    self.dragging = Some(i);
                    self.shift_at = ui.input(|i| i.time) + 0.35;
                    ui.ctx().request_repaint();
                }
                if let Some(action) = action {
                    result = Some((i, action));
                }
            }
            if let Some((from, to)) = preview {
                if !self.dragging() && from != to {
                    result = Some((from, TabAction::Move(to)));
                }
            }
        });
        result
    }
}

impl App {
    fn move_tab(&mut self, from: usize, to: usize) {
        let tab = self.tabs.remove(from);
        self.tabs.insert(to, tab);
        if let Page::Canvas(ref mut index) = self.page {
            *index = moved_index(*index, from, to);
        }
        if let Some(Close::Tab(ref mut index)) = self.exit {
            *index = moved_index(*index, from, to);
        }
    }

    pub(super) fn header(&mut self, ctx: &Context) -> Result<()> {
        let mut go = None;
        let mut close = None;
        let mut folder = false;
        let active = self.active();
        let interface = self.interface();
        TopBottomPanel::top("header")
            .exact_height(HEADER)
            .frame(Frame::side_top_panel(&ctx.style()).inner_margin(Margin::symmetric(8, 0)))
            .show_separator_line(self.tabs.is_empty())
            .show(ctx, |ui| {
                let bounds = ui.max_rect().expand2(vec2(8., 0.));
                let mut opening = None;
                ui.horizontal_centered(|ui| {
                    ui.add_space(6.);
                    let accent = ui.visuals().hyperlink_color;
                    let brand = ui.painter().layout_no_wrap(
                        "TerraSprite".into(),
                        FontId::proportional(pixel::TYPE),
                        accent,
                    );
                    let (home, hit) = ui.allocate_exact_size(
                        vec2(37. + brand.size().x.ceil() + 6., 34.),
                        Sense::click(),
                    );
                    let fg = ui.visuals().text_color();
                    let feedback = if hit.is_pointer_button_down_on() {
                        Some(accent.lerp_to_gamma(fg, 0.5))
                    } else if hit.hovered() {
                        Some(fg)
                    } else {
                        None
                    };
                    icons::home_logo(ui, home.left_center() + vec2(18., 0.), feedback);
                    ui.painter().galley_with_override_text_color(
                        pos2(
                            home.left() + 37.,
                            (home.center().y - brand.size().y / 2.).round(),
                        ),
                        brand,
                        feedback.unwrap_or(accent),
                    );
                    if hit
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(tr("Mis proyectos"))
                        .clicked()
                    {
                        go = Some(Page::Home);
                    }
                    if let Some(dir) = self.directory() {
                        let project = if interface {
                            tr("Interfaz").into()
                        } else {
                            name(dir)
                        };
                        let hint = if interface {
                            tr("Iconos de la interfaz").into()
                        } else {
                            format!("{} · {project}", tr("Explorador de texturas"))
                        };
                        let project_width = ui
                            .painter()
                            .layout_no_wrap(
                                project.clone(),
                                FontId::proportional(pixel::TYPE),
                                ui.visuals().text_color(),
                            )
                            .size()
                            .x;
                        if ui
                            .add_sized(
                                [(project_width + 58.).clamp(84., 166.), 32.],
                                icons::button(ui, "ui/folder_open", &project).truncate(),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text(hint)
                            .clicked()
                        {
                            if interface {
                                self.gallery = true;
                            } else {
                                go = Some(Page::Explorer(dir.to_owned()));
                            }
                        }
                    }
                    let (divider, _) = ui.allocate_exact_size(vec2(6., 28.), Sense::hover());
                    ui.painter().rect_filled(
                        Rect::from_center_size(divider.center(), vec2(pixel::UNIT, 28.)),
                        0.,
                        if self.tabs.is_empty() {
                            ui.visuals().extreme_bg_color
                        } else {
                            ui.visuals().hyperlink_color
                        },
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(i) = active {
                            if interface
                                && ui
                                    .button(tr("Restaurar original"))
                                    .on_hover_text(tr(
                                        "Recupera el diseño integrado. Guarda para aplicarlo.",
                                    ))
                                    .clicked()
                            {
                                self.tabs[i].editor.restore_icon();
                            }
                        } else {
                            if self.page == Page::Home {
                                folder = icon(ui, "ui/folder_open", tr("Abrir carpeta"));
                            } else if ui
                                .add(icons::button(ui, "ui/cloud_arrow_up", "Steam Workshop"))
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .clicked()
                            {
                                self.workshop = true;
                            }
                        }
                        if let Some((index, action)) =
                            self.tab_bar.show(ui, &self.tabs, active, &mut opening)
                        {
                            match action {
                                TabAction::Focus => go = Some(Page::Canvas(index)),
                                TabAction::Close => close = Some(Close::Tab(index)),
                                TabAction::Move(to) => self.move_tab(index, to),
                            }
                        }
                    });
                });
                if !self.tabs.is_empty() {
                    tab_baseline(ui.painter(), bounds, opening, ui.visuals().hyperlink_color);
                }
            });
        if let Some(target) = close {
            self.request_close(ctx, target);
        } else if let Some(page) = go {
            self.navigate(ctx, page);
        }
        if folder {
            fs::create_dir_all(&self.root)?;
            projects::open_folder(&self.root)?;
        }
        Ok(())
    }

    pub(super) fn active(&self) -> Option<usize> {
        match self.page {
            Page::Canvas(i) => Some(i),
            _ => None,
        }
    }

    pub(super) fn editor(&self) -> Option<&Editor> {
        self.active().map(|i| &self.tabs[i].editor)
    }

    pub(super) fn directory(&self) -> Option<&Path> {
        match &self.page {
            Page::Home => None,
            Page::Explorer(path) => Some(path),
            Page::Canvas(i) => Some(&self.tabs[*i].project),
        }
    }

    pub(super) fn interface(&self) -> bool {
        self.active().is_some_and(|i| self.tabs[i].interface())
    }

    fn prune_libraries(&mut self) {
        self.libraries.retain(|dir, _| {
            matches!(&self.page, Page::Explorer(p) if p == dir)
                || self.tabs.iter().any(|tab| tab.project == *dir)
        });
    }

    pub(super) fn navigate(&mut self, ctx: &Context, page: Page) {
        self.tab_bar.dragging = None;
        self.trash = None;
        self.page = page;
        match self.page {
            Page::Home => self.scan(),
            Page::Canvas(i) => {
                let editor = &mut self.tabs[i].editor;
                editor.resume(ctx);
                if let Some(colors) = self.tab_colors {
                    editor.set_click_colors(colors);
                }
                self.tab_bar.reveal = true;
            }
            Page::Explorer(_) => {}
        }
        self.prune_libraries();
        ctx.request_repaint();
    }

    pub(super) fn open_project(&mut self, ctx: &Context, dir: PathBuf) {
        let lib = self.libraries.entry(dir.clone()).or_insert_with(|| {
            Library::new(
                dir.clone(),
                self.source.clone(),
                self.state.clone(),
                ctx.clone(),
            )
        });
        lib.reset_explorer();
        self.navigate(ctx, Page::Explorer(dir));
    }

    pub(super) fn open_canvas(
        &mut self,
        ctx: &Context,
        project: PathBuf,
        key: PathBuf,
    ) -> Result<()> {
        let i = self.ensure_canvas(ctx, project, key)?;
        self.navigate(ctx, Page::Canvas(i));
        Ok(())
    }

    pub(super) fn ensure_canvas(
        &mut self,
        ctx: &Context,
        project: PathBuf,
        key: PathBuf,
    ) -> Result<usize> {
        // A document belongs to a pack. Two packs can edit the same XNB independently.
        if let Some(i) = self
            .tabs
            .iter()
            .position(|t| t.project == project && t.editor.key == key)
        {
            return Ok(i);
        }
        let lib = self.libraries.entry(project.clone()).or_insert_with(|| {
            if icons::key(&key).is_some() {
                Library::new(
                    project.clone(),
                    self.state.join("interface-source"),
                    self.state.join("interface"),
                    ctx.clone(),
                )
            } else {
                Library::new(
                    project.clone(),
                    self.source.clone(),
                    self.state.clone(),
                    ctx.clone(),
                )
            }
        });
        let mut editor = Editor::open(lib, key, ctx)?;
        editor.defaults(&self.prefs.canvas);
        editor.set_history_limits(self.prefs.history);
        // Start a fresh workspace with the pair saved by the first project.
        if self.tabs.is_empty() {
            self.tab_colors = Some(editor.click_colors());
        }
        self.tabs.push(Tab { project, editor });
        ctx.request_repaint();
        Ok(self.tabs.len() - 1)
    }

    pub(super) fn save_tab(&mut self, ctx: &Context, i: usize) -> Result<()> {
        let tab = &mut self.tabs[i];
        let lib = self.libraries.get_mut(&tab.project).unwrap();
        tab.editor.save(lib)?;
        if tab.interface() {
            icons::reload(ctx);
        } else if self.page == Page::Home {
            self.scan();
        }
        Ok(())
    }

    pub(super) fn any_dirty(&self) -> bool {
        self.tabs.iter().any(|t| t.editor.dirty)
    }

    pub(super) fn request_close(&mut self, ctx: &Context, target: Close) {
        self.tab_bar.dragging = None;
        let dirty = match target {
            Close::Tab(i) => self.tabs[i].editor.dirty,
            Close::All => self.any_dirty(),
        };
        if dirty {
            self.exit = Some(target);
        } else {
            self.finish_close(ctx, target);
        }
    }

    pub(super) fn finish_close(&mut self, ctx: &Context, target: Close) {
        self.exit = None;
        let Close::Tab(i) = target else {
            self.tabs.clear();
            self.page = Page::Home;
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        };
        let closed = self.tabs.remove(i);
        self.tab_bar.reveal = true;
        match self.page {
            Page::Canvas(active) if active == i => {
                let next = if !self.tabs.is_empty() {
                    Page::Canvas(i.min(self.tabs.len() - 1))
                } else if closed.interface() || closed.editor.key == Path::new(ICON) {
                    self.gallery = closed.interface();
                    Page::Home
                } else {
                    Page::Explorer(closed.project)
                };
                self.navigate(ctx, next);
            }
            Page::Canvas(active) if active > i => self.page = Page::Canvas(active - 1),
            _ => {}
        }
        self.prune_libraries();
        ctx.request_repaint();
    }

    pub(super) fn close_dialog(&mut self, ctx: &Context) -> Result<()> {
        let Some(target) = self.exit else {
            return Ok(());
        };
        let dirty: Vec<_> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(i, tab)| {
                tab.editor.dirty && (target == Close::All || target == Close::Tab(*i))
            })
            .map(|(i, _)| i)
            .collect();
        let many = dirty.len() > 1;
        let mut save = false;
        let mut discard = false;
        let mut cancel = false;
        let modal = Modal::new("close-canvases".into()).show(ctx, |ui| {
            ui.set_width(440.);
            ui.heading(tr("¿Guardar los cambios?"));
            ScrollArea::vertical().max_height(240.).show(ui, |ui| {
                for &i in &dirty {
                    ui.label(self.tabs[i].description());
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                save = action(
                    ui,
                    if many {
                        tr("Guardar todo")
                    } else {
                        tr("Guardar")
                    }
                    .into(),
                );
                discard = pixel::destructive(
                    ui,
                    if many {
                        tr("Descartar todo")
                    } else {
                        tr("Descartar")
                    },
                )
                .clicked();
                cancel = ui.button(tr("Cancelar")).clicked();
            });
        });
        if cancel || modal.should_close() {
            self.exit = None;
        } else if save || discard {
            if save {
                for i in dirty {
                    self.save_tab(ctx, i)?;
                }
            }
            self.finish_close(ctx, target);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(app: &mut App, ctx: &Context, events: Vec<Event>) -> FullOutput {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 640.))),
            events,
            ..Default::default()
        };
        ctx.run(input, |ctx| app.view(ctx).unwrap())
    }
    fn click(app: &mut App, ctx: &Context, pos: Pos2) {
        click_button(app, ctx, pos, PointerButton::Primary);
    }
    fn click_button(app: &mut App, ctx: &Context, pos: Pos2, button: PointerButton) {
        frame(app, ctx, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                ctx,
                vec![Event::PointerButton {
                    pos,
                    pressed,
                    button,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
    }
    fn find(app: &mut App, ctx: &Context, label: &str) -> Rect {
        frame(app, ctx, vec![]);
        let out = frame(app, ctx, vec![]);
        out.shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.job.text == label => Some(t.visual_bounding_rect()),
                _ => None,
            })
            .unwrap_or_else(|| panic!("Falta {label}"))
    }
    fn shortcut(app: &mut App, ctx: &Context, key: Key) {
        for pressed in [true, false] {
            frame(
                app,
                ctx,
                vec![Event::Key {
                    key,
                    pressed,
                    physical_key: None,
                    repeat: false,
                    modifiers: Modifiers::CTRL,
                }],
            );
        }
    }
    #[test]
    fn brand_and_wordmark_respond_as_one_control() {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.projects.clear();
        let word = find(&mut app, &ctx, "TerraSprite");
        let logo = word.left_center() - vec2(20., 0.);
        let mut colors = |events| {
            let out = frame(&mut app, &ctx, events);
            let text = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.job.text == "TerraSprite" => t.override_text_color,
                    _ => None,
                })
                .unwrap();
            let image = out
                .shapes
                .iter()
                .rev()
                .find_map(|s| match &s.shape {
                    Shape::Mesh(m)
                        if m.calc_bounds().contains(logo)
                            && ctx
                                .tex_manager()
                                .read()
                                .meta(m.texture_id)
                                .is_some_and(|t| t.name == "application") =>
                    {
                        Some(m.vertices[0].color)
                    }
                    _ => None,
                })
                .unwrap();
            (text, image, out.platform_output.cursor_icon)
        };
        let idle = colors(vec![Event::PointerMoved(pos2(400., 400.))]);
        let over = colors(vec![Event::PointerMoved(logo)]);
        assert_eq!(over.2, CursorIcon::PointingHand);
        assert_eq!(over, colors(vec![Event::PointerMoved(word.center())]));
        let down = colors(vec![Event::PointerButton {
            pos: word.center(),
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        for (a, b) in [(idle, over), (over, down), (idle, down)] {
            assert_ne!(a.0, b.0);
            assert_ne!(a.1, b.1);
        }
    }

    #[test]
    fn tab_drag_keeps_document_and_history() -> Result<()> {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        let root = std::env::temp_dir().join(format!("ts-reorder-{}", std::process::id()));
        app.state = root.join("data");
        app.source = root.join("src");
        let pack = root.join("pack");
        for file in ["tools/pencil.png", "tools/fill.png", "tools/line.png"] {
            app.open_canvas(&ctx, pack.clone(), file.into())?;
        }
        shortcut(&mut app, &ctx, Key::I);
        assert!(app.editor().unwrap().dirty);
        let first = find(&mut app, &ctx, "pencil.png").center();
        let last = find(&mut app, &ctx, "line.png").center();
        let hovered = frame(&mut app, &ctx, vec![Event::PointerMoved(first)]);
        assert_eq!(hovered.platform_output.cursor_icon, CursorIcon::Default);
        let close = hovered
            .shapes
            .iter()
            .find(|s| {
                ctx.tex_manager()
                    .read()
                    .meta(s.shape.texture_id())
                    .is_some_and(|m| m.name == "menus/close")
            })
            .unwrap()
            .shape
            .visual_bounding_rect()
            .center();
        let hovered = frame(&mut app, &ctx, vec![Event::PointerMoved(close)]);
        assert_eq!(hovered.platform_output.cursor_icon, CursorIcon::Default);
        let drag = |app: &mut App, from: Pos2, to: Pos2, escape: bool| {
            let button = |pos, pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            frame(app, &ctx, vec![Event::PointerMoved(from)]);
            frame(app, &ctx, vec![button(from, true)]);
            frame(app, &ctx, vec![Event::PointerMoved(to)]);
            assert!(app.tab_bar.dragging());
            assert_eq!(
                frame(app, &ctx, vec![]).platform_output.cursor_icon,
                CursorIcon::Default
            );
            if escape {
                frame(
                    app,
                    &ctx,
                    vec![Event::Key {
                        key: Key::Escape,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
            frame(app, &ctx, vec![button(to, false)]);
            assert!(!app.tab_bar.dragging());
            assert_eq!(app.tabs.len(), 3);
            assert_eq!(app.editor().unwrap().key, Path::new("tools/line.png"));
            assert!(app.editor().unwrap().dirty);
        };
        drag(&mut app, last, first, true);
        drag(&mut app, last, first + vec2(0., 165.), false);
        assert_eq!(app.active(), Some(2));
        drag(&mut app, last, first, false);
        assert_eq!(app.active(), Some(0));
        assert_eq!(app.tabs[1].editor.key, Path::new("tools/pencil.png"));
        drag(&mut app, last, first, false);
        assert_eq!(app.active(), Some(1));
        assert_eq!(app.tabs[0].editor.key, Path::new("tools/fill.png"));
        assert_eq!(app.tabs[2].editor.key, Path::new("tools/pencil.png"));
        shortcut(&mut app, &ctx, Key::Z);
        assert!(!app.any_dirty());
        shortcut(&mut app, &ctx, Key::Y);
        assert!(app.editor().unwrap().dirty);
        app.request_close(&ctx, Close::Tab(0));
        assert_eq!(app.active(), Some(0));
        assert_eq!(app.editor().unwrap().key, Path::new("tools/line.png"));
        Ok(())
    }

    #[test]
    fn tab_drag_scrolls_past_visible_slots() {
        let ctx = Context::default();
        let bounds = Rect::from_min_size(Pos2::ZERO, vec2(458., HEADER));
        let mut bar = TabBar {
            slots: 3,
            dragging: Some(1),
            shift_at: 0.35,
            ..Default::default()
        };
        let mut step = |time, x, pressed: Option<bool>| {
            let pos = pos2(x, 20.);
            let mut events = vec![Event::PointerMoved(pos)];
            if let Some(pressed) = pressed {
                events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
            }
            let mut target = None;
            let _ = ctx.run(
                RawInput {
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        target = bar.drag_target(ui, bounds, 150., 5);
                    });
                },
            );
            target
        };
        assert_eq!(step(0., 230., Some(true)), Some((1, 1)));
        assert_eq!(step(0.2, 451., None), Some((1, 2)));
        assert_eq!(step(0.4, 451., None), Some((1, 3)));
        assert_eq!(step(0.7, 451., None), Some((1, 4)));
        assert_eq!(step(1., 451., None), Some((1, 4)));
        // Reversing direction also honors the initial 350 ms delay.
        assert_eq!(step(1.3, 4., None), Some((1, 2)));
        assert_eq!(step(1.4, 4., None), Some((1, 1)));
        assert_eq!(step(1.6, 4., Some(false)), Some((1, 1)));
        assert!(!bar.dragging());
    }

    #[test]
    fn tab_edges_join_without_overdraw() {
        let ctx = Context::default();
        let out = ctx.run(RawInput::default(), |ctx| {
            let p = ctx.layer_painter(LayerId::background());
            let bounds = Rect::from_min_size(Pos2::ZERO, vec2(340., HEADER));
            let a = Rect::from_min_max(pos2(10., 4.), pos2(160., HEADER));
            let b = Rect::from_min_max(pos2(164., 8.), pos2(314., HEADER - 4.));
            let v = Visuals::light();
            tab_frame(&p, a, &v, true, false);
            tab_frame(&p, b, &v, false, false);
            tab_baseline(&p, bounds, Some(a), v.hyperlink_color);
        });
        let mut lines = vec![];
        for s in out.shapes {
            match s.shape {
                Shape::Mesh(m) => {
                    for quad in m.vertices.chunks_exact(4) {
                        if quad[0].color == Visuals::light().hyperlink_color {
                            lines.push(Rect::from_min_max(quad[0].pos, quad[3].pos));
                        }
                    }
                }
                Shape::Rect(r) => {
                    assert_eq!(r.fill, Visuals::light().hyperlink_color);
                    lines.push(r.rect);
                }
                _ => {}
            }
        }
        assert_eq!(lines.len(), 9);
        for (i, r) in lines.iter().enumerate() {
            assert_eq!(r.size().min_elem(), pixel::UNIT);
            assert!(lines[..i]
                .iter()
                .all(|other| !r.intersect(*other).is_positive()));
        }
        for x in 0..340 {
            let p = pos2(x as f32 + 0.5, HEADER - 1.);
            assert_eq!(lines.iter().any(|r| r.contains(p)), !(12..158).contains(&x));
        }
    }
    #[test]
    #[ignore] // Needs an installed copy of Terraria.
    fn explorer_finds_terraria_and_shows_catalog() -> Result<()> {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        let root = std::env::temp_dir().join(format!("ts-find-{}", std::process::id()));
        app.state = root.join("state");
        app.source = root.join("missing");
        let project = root.join("pack");
        app.open_project(&ctx, project.clone());
        let create = find(&mut app, &ctx, "Crear Atlas");
        click(&mut app, &ctx, create.center());
        find(&mut app, &ctx, "Seleccionar manualmente…");
        let find_steam = find(&mut app, &ctx, "Detectar automáticamente");
        click(&mut app, &ctx, find_steam.center());
        assert_eq!(source::initial(&app.state), app.source);
        assert!(app.source.join("Item_1.xnb").is_file());
        assert!(!app.libraries[&project].only);
        let files = find(&mut app, &ctx, "Nombre de archivo");
        click(&mut app, &ctx, files.center());
        app.libraries.get_mut(&project).unwrap().query = "Item_1.xnb".into();
        for _ in 0..2 {
            let card = find(&mut app, &ctx, "Item_1");
            click_button(&mut app, &ctx, card.center(), PointerButton::Middle);
            assert!(matches!(&app.page, Page::Explorer(dir) if dir == &project));
            assert_eq!(app.tabs.len(), 1);
            assert_eq!(app.tabs[0].editor.key, Path::new("Item_1.xnb"));
            assert_eq!(app.libraries[&project].query, "Item_1.xnb");
        }
        app.libraries.get_mut(&project).unwrap().query.clear();
        find(&mut app, &ctx, "Crear Atlas");
        app.open_project(&ctx, project.clone());
        assert!(app.libraries[&project].only);
        find(&mut app, &ctx, "Ver todas las texturas");
        fs::remove_dir_all(root)?;
        Ok(())
    }
    #[test]
    fn modified_texture_context_actions() -> Result<()> {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        let root = std::env::temp_dir().join(format!("ts-context-texture-{}", std::process::id()));
        app.source = root.join("source");
        app.state = root.join("data");
        app.root = root.join("packs");
        let dir = app.root.join("TerraSprite-Test");
        let key = PathBuf::from("Folder/Item_121.xnb");
        let png = dir.join("Content/Images").join(&key).with_extension("png");
        let layers = app
            .data_for(&dir)
            .join("layers")
            .join(&key)
            .with_extension("tsl");
        let view = layers.with_extension("view.json");
        fs::create_dir_all(app.source.join("Folder"))?;
        for i in 1..=150 {
            fs::write(app.source.join(format!("Folder/Item_{i}.xnb")), b"original")?;
        }
        model::Stack::new(pixel::emblem()).save(&layers, &png)?;
        model::atomic(&view, b"{}")?;
        app.open_project(&ctx, dir.clone());
        let item = |app: &mut App, label: &str| {
            let at = find(app, &ctx, label).center();
            click(app, &ctx, at);
        };
        let right = |app: &mut App| {
            let at = find(app, &ctx, "Item_121").center();
            click_button(app, &ctx, at, PointerButton::Secondary);
        };
        app.libraries.get_mut(&dir).unwrap().query = "121".into();
        right(&mut app);
        assert!(app.tabs.is_empty());
        item(&mut app, "Ver en Atlas");
        assert!(!app.libraries[&dir].only && app.libraries[&dir].query.is_empty());
        let shown = find(&mut app, &ctx, "Item_121");
        assert!(shown.top() > 160. && shown.bottom() < 640.);
        right(&mut app);
        let out = frame(&mut app, &ctx, vec![]);
        assert!(!out
            .shapes
            .iter()
            .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.job.text=="Ver en Atlas")));
        item(&mut app, "Modificadas (1)");
        right(&mut app);
        item(&mut app, "Añadir a favoritos");
        app.navigate(&ctx, Page::Home);
        app.open_project(&ctx, dir.clone());
        let icons = frame(&mut app, &ctx, vec![]);
        let list = icons
            .shapes
            .iter()
            .find(|s| {
                ctx.tex_manager()
                    .read()
                    .meta(s.shape.texture_id())
                    .is_some_and(|m| m.name == "ui/view_list")
            })
            .unwrap()
            .shape
            .visual_bounding_rect();
        click(&mut app, &ctx, list.center());
        find(&mut app, &ctx, "Modificada");
        right(&mut app);
        item(&mut app, "Quitar de favoritos");
        right(&mut app);
        item(&mut app, "Añadir a favoritos");
        // An unsaved tab for the same key must only close on explicit confirmation.
        let mut editor = Editor::open(&app.libraries[&dir], ICON.into(), &ctx)?;
        editor.key = key.clone();
        editor.dirty = true;
        app.tabs.push(Tab {
            project: dir.clone(),
            editor,
        });
        right(&mut app);
        item(&mut app, "Eliminar");
        item(&mut app, "Cancelar");
        assert!(png.is_file() && app.tabs[0].editor.dirty);
        right(&mut app);
        item(&mut app, "Eliminar");
        item(&mut app, "Descartar y eliminar");
        assert!(app.tabs.is_empty() && app.delete_texture.is_none());
        assert!(app.libraries[&dir].edited.is_empty());
        assert!(!png.exists() && !layers.exists() && !view.exists());
        assert_eq!(fs::read(app.source.join(&key))?, b"original");
        let favorites = app.data_for(&dir).join("favorites.json");
        assert_eq!(
            serde_json::from_slice::<Vec<PathBuf>>(&fs::read(&favorites)?)?,
            vec![key.clone()]
        );
        assert!(app.libraries[&dir].only);
        find(&mut app, &ctx, "Modificadas (1)");
        find(&mut app, &ctx, "Original");
        app.libraries.get_mut(&dir).unwrap().query = "121".into();
        right(&mut app);
        item(&mut app, "Quitar de favoritos");
        assert_eq!(fs::read(&favorites)?, b"[]");
        item(&mut app, "Ver todas las texturas");
        app.libraries.get_mut(&dir).unwrap().query = "121".into();
        right(&mut app);
        item(&mut app, "Añadir a favoritos");
        let clear = find(&mut app, &ctx, "×").center();
        let hover = frame(&mut app, &ctx, vec![Event::PointerMoved(clear)]);
        assert_eq!(hover.platform_output.cursor_icon, CursorIcon::PointingHand);
        assert!(hover.shapes.iter().any(|s|matches!(&s.shape,
            Shape::Mesh(m) if m.vertices.len()==40 && m.calc_bounds().size()==Vec2::splat(20.) && m.calc_bounds().contains(clear)
        )));
        click(&mut app, &ctx, clear);
        assert!(app.libraries[&dir].query.is_empty());
        assert_eq!(
            serde_json::from_slice::<Vec<PathBuf>>(&fs::read(&favorites)?)?,
            vec![key.clone()]
        );
        assert!(!png.exists());
        drop(app);
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn explorer_controls_and_initial_filter() -> Result<()> {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        let root = std::env::temp_dir().join(format!("ts-explorer-{}", std::process::id()));
        app.source = root.join("src");
        app.state = root.join("state");
        let project = root.join("pack");
        fs::create_dir_all(app.source.join("Folder"))?;
        for name in ["Folder/A_10.xnb", "Folder/a_2.xnb", "Z.xnb"] {
            fs::write(app.source.join(name), [])?;
        }
        app.open_project(&ctx, project.clone());
        assert!(app.libraries[&project].only);
        for button in ["pack", "Steam Workshop"] {
            let at = find(&mut app, &ctx, button).center();
            assert_eq!(
                frame(&mut app, &ctx, vec![Event::PointerMoved(at)])
                    .platform_output
                    .cursor_icon,
                CursorIcon::PointingHand
            );
        }
        let all = find(&mut app, &ctx, "Ver todas las texturas");
        click(&mut app, &ctx, all.center());
        assert!(!app.libraries[&project].only);
        let first = find(&mut app, &ctx, "a_2");
        let next = find(&mut app, &ctx, "A_10");
        assert!(first.left() < next.left() && first.top() == next.top());
        let out = frame(&mut app, &ctx, vec![]);
        assert!(!out.shapes.iter().any(|s| matches!(&s.shape, Shape::Text(t)
            if matches!(t.galley.job.text.as_str(), "Cuadrícula" | "Lista"))));
        let icon = |name: &str| {
            let manager = ctx.tex_manager();
            let textures = manager.read();
            out.shapes
                .iter()
                .find(|s| {
                    textures
                        .meta(s.shape.texture_id())
                        .is_some_and(|t| t.name == name)
                })
                .unwrap_or_else(|| panic!("Falta {name}"))
                .shape
                .visual_bounding_rect()
        };
        let grid = icon("ui/view_grid");
        let list = icon("ui/view_list");
        assert!(list.left() > grid.right());
        for glyph in [grid, list] {
            assert_eq!(glyph.size(), Vec2::splat(7. * pixel::UNIT));
        }
        click(&mut app, &ctx, list.center());
        let reverse = find(&mut app, &ctx, "Z-A");
        click(&mut app, &ctx, reverse.center());
        let z = find(&mut app, &ctx, "Z");
        let ten = find(&mut app, &ctx, "A_10");
        let two = find(&mut app, &ctx, "a_2");
        assert!(z.top() < ten.top() && ten.top() < two.top());
        app.libraries.get_mut(&project).unwrap().query = "fOLDer".into();
        let out = frame(&mut app, &ctx, vec![]);
        let contains = |s: &str| {
            out.shapes
                .iter()
                .any(|v| matches!(&v.shape,Shape::Text(t) if t.galley.job.text==s))
        };
        assert!(contains("a_2") && !contains("Z"));
        click(&mut app, &ctx, grid.center());
        let two = find(&mut app, &ctx, "a_2");
        let ten = find(&mut app, &ctx, "A_10");
        assert!(ten.left() < two.left() && ten.top() == two.top());
        app.open_project(&ctx, project.clone());
        assert!(app.libraries[&project].only && app.libraries[&project].query.is_empty());
        drop(app);
        assert!(root.starts_with(std::env::temp_dir()));
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn ctrl_n_follows_current_page_with_a_canvas_open() -> Result<()> {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        let root = std::env::temp_dir().join(format!("ts-layer-key-{}", std::process::id()));
        app.state = root.join("data");
        app.source = root.join("src");
        app.root = root.join("projects");
        app.open_canvas(&ctx, root.join("pack"), ICON.into())?;
        frame(&mut app, &ctx, vec![]);
        assert_eq!(app.prefs.menu_key(16, true), "Ctrl+Shift+N");
        shortcut(&mut app, &ctx, Key::N);
        assert!(!app.new);
        assert!(app.any_dirty());
        assert!(find(&mut app, &ctx, "Capa 2").is_positive());
        shortcut(&mut app, &ctx, Key::Z);
        assert!(!app.any_dirty());
        for page in [Page::Home, Page::Explorer(root.join("pack"))] {
            app.navigate(&ctx, page.clone());
            frame(&mut app, &ctx, vec![]);
            assert_eq!(app.prefs.menu_key(16, false), "Ctrl+N");
            shortcut(&mut app, &ctx, Key::N);
            assert!(app.new);
            assert_eq!(app.page, page);
            assert!(!app.any_dirty());
            let cancel = find(&mut app, &ctx, "Cancelar");
            click(&mut app, &ctx, cancel.center());
            assert!(!app.new);
        }
        Ok(())
    }

    #[test]
    #[ignore]
    fn autotile_popup_selects_connection_and_restores_patch() -> Result<()> {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        let tmp = tempfile::tempdir()?;
        app.source = SOURCE.into();
        app.state = tmp.path().join("state");
        app.open_canvas(&ctx, tmp.path().join("pack"), "Tiles_326.xnb".into())?;
        let pos = find(&mut app, &ctx, "Autotiles · 3×3").center();
        click(&mut app, &ctx, pos);
        frame(&mut app, &ctx, vec![]);
        let out = frame(&mut app, &ctx, vec![]);
        let cells: Vec<_> = out
            .shapes
            .iter()
            .filter_map(|s| {
                let r = s.shape.visual_bounding_rect();
                (matches!(s.shape.texture_id(),TextureId::Managed(id) if id!=0)
                    && (r.width() - 24.).abs() < 0.1
                    && (r.height() - 24.).abs() < 0.1
                    && r.intersects(s.clip_rect))
                .then_some(r)
            })
            .collect();
        assert!(cells.len() >= 65, "{}", cells.len());
        click(&mut app, &ctx, cells[cells.len() - 65].center());
        let pos = find(&mut app, &ctx, "Autotiles · 1,1").center();
        click(&mut app, &ctx, pos);
        frame(&mut app, &ctx, vec![]);
        let out = frame(&mut app, &ctx, vec![]);
        let r = out
            .shapes
            .iter()
            .rev()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.job.text == "Bloques conectados" => {
                    Some(t.visual_bounding_rect())
                }
                _ => None,
            })
            .unwrap();
        click(&mut app, &ctx, r.center());
        find(&mut app, &ctx, "Autotiles · 3×3");
        assert!(!app.any_dirty());
        Ok(())
    }

    #[test]
    fn original_notice_and_frame_controls() -> Result<()> {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        let root = std::env::temp_dir().join(format!("ts-compare-{}", std::process::id()));
        app.state = root.join("state");
        app.source = root.join("source");
        app.open_canvas(&ctx, root.join("test"), ICON.into())?;
        app.tabs[0].editor.key = "sheet.xnb".into();
        let eye = find(&mut app, &ctx, "Ver original");
        let film = find(&mut app, &ctx, "Fotogramas");
        let fps = find(&mut app, &ctx, "8 fps");
        assert!(film.top() > eye.bottom());
        assert!(fps.right() < film.left() && fps.y_range().intersects(film.y_range()));
        let size = find(&mut app, &ctx, "1px");
        click(&mut app, &ctx, eye.center());
        assert!(app.editor().unwrap().checked(12));
        let notice = find(&mut app, &ctx, "Viendo original   ×");
        assert!(notice.top() > eye.bottom());
        assert_eq!(size, find(&mut app, &ctx, "1px"));
        click(&mut app, &ctx, pos2(430., 460.));
        assert!(app.editor().unwrap().checked(12));
        assert!(!app.any_dirty());
        click(&mut app, &ctx, notice.center());
        assert!(!app.editor().unwrap().checked(12));
        click(&mut app, &ctx, film.center());
        let split = find(&mut app, &ctx, "Hoja completa");
        assert!(find(&mut app, &ctx, "Detección automática").top() > film.bottom());
        assert!(split.top() > film.bottom());
        Ok(())
    }

    #[test]
    fn toolbar_transform_and_held_history() -> Result<()> {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        let root = std::env::temp_dir().join(format!("ts-toolbar-{}", std::process::id()));
        app.source = root.join("src");
        app.state = root.join("data");
        app.open_canvas(&ctx, root.join("pack"), ICON.into())?;
        frame(&mut app, &ctx, vec![]);
        shortcut(&mut app, &ctx, Key::A);
        let out = frame(&mut app, &ctx, vec![]);
        let flip = out
            .shapes
            .iter()
            .find(|s| {
                ctx.tex_manager()
                    .read()
                    .meta(s.shape.texture_id())
                    .is_some_and(|m| m.name == "ui/flip_v")
            })
            .expect("Voltear verticalmente")
            .shape
            .visual_bounding_rect();
        click(&mut app, &ctx, flip.center());
        assert!(app.any_dirty());
        shortcut(&mut app, &ctx, Key::J);
        for (key, command) in [(Key::Z, 4), (Key::Y, 5)] {
            // Select All, Flip Vertical and Duplicate Layer are three distinct edits.
            for pressed in [true, true, true, false] {
                frame(
                    &mut app,
                    &ctx,
                    vec![Event::Key {
                        key,
                        pressed,
                        physical_key: None,
                        repeat: false,
                        modifiers: Modifiers::CTRL,
                    }],
                );
            }
            assert!(!app.editor().unwrap().available(command));
            assert_eq!(app.editor().unwrap().available(27), key == Key::Y);
            assert_eq!(app.any_dirty(), key == Key::Y);
        }
        Ok(())
    }

    #[test]
    fn both_click_colors_follow_the_active_document() -> Result<()> {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        let dir = std::env::temp_dir().join(format!("ts-tab-colors-{}", std::process::id()));
        app.root = dir.join("packs");
        app.state = dir.join("data");
        app.source = dir.join("src");
        app.author = "Test".into();
        app.title = "A".into();
        let a = app.create()?;
        app.title = "B".into();
        let b = app.create()?;
        app.open_canvas(&ctx, a.clone(), ICON.into())?;
        let first = [[20, 40, 90, 255], [200, 50, 40, 80]];
        app.tabs[0].editor.set_click_colors(first);
        frame(&mut app, &ctx, vec![]);
        app.navigate(&ctx, Page::Home);
        app.open_canvas(&ctx, b, ICON.into())?;
        assert_eq!(app.editor().unwrap().click_colors(), first);
        let second = [[200, 100, 30, 205], [0; 4]];
        app.tabs[1].editor.set_click_colors(second);
        frame(&mut app, &ctx, vec![]);
        app.navigate(&ctx, Page::Canvas(0));
        assert_eq!(app.editor().unwrap().click_colors(), second);
        frame(&mut app, &ctx, vec![]);
        app.finish_close(&ctx, Close::Tab(0));
        assert_eq!(app.editor().unwrap().click_colors(), second);
        app.finish_close(&ctx, Close::Tab(0));
        app.open_canvas(&ctx, a, ICON.into())?;
        assert_eq!(app.editor().unwrap().click_colors(), second);
        Ok(())
    }

    #[test]
    fn tabs_keep_projects_separate_and_confirm_close() -> Result<()> {
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        let dir = std::env::temp_dir().join(format!("ts-tabs-{}", std::process::id()));
        app.root = dir.join("packs");
        app.state = dir.join("data");
        app.source = dir.join("src");
        app.author = "Test".into();
        app.title = "A".into();
        let a = app.create()?;
        app.title = "B".into();
        let b = app.create()?;
        app.open_canvas(&ctx, a.clone(), ICON.into())?;
        frame(&mut app, &ctx, vec![]);
        app.tabs[0].editor.palette_action = Some(editor::PaletteAction::Duplicate);
        frame(&mut app, &ctx, vec![]);
        assert_eq!(app.libraries[&a].palettes.active, 1);
        assert!(!app.any_dirty());
        shortcut(&mut app, &ctx, Key::I);
        assert!(app.any_dirty());
        let out = frame(&mut app, &ctx, vec![]);
        let label_color = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.job.text == ICON => Some(
                    t.override_text_color
                        .unwrap_or(t.galley.job.sections[0].format.color),
                ),
                _ => None,
            })
            .expect("Nombre de la pestaña");
        let indicator = |output: &FullOutput| {
            output.shapes.iter().find_map(|s| match &s.shape {
                Shape::Mesh(m)
                    if m.vertices.len() == 28 && m.calc_bounds().size() == Vec2::splat(14.) =>
                {
                    assert!(m.vertices.iter().all(|v| v.color == label_color));
                    Some(m.calc_bounds())
                }
                _ => None,
            })
        };
        let dot = indicator(&out).expect("Indicador de cambios sin guardar");
        let close_icon = |output: &FullOutput| {
            output.shapes.iter().any(|s| {
                let r = s.shape.visual_bounding_rect();
                r.center() == dot.center() && r.size() == Vec2::splat(16.)
            })
        };
        assert!(!close_icon(&out));
        assert!(!out
            .shapes
            .iter()
            .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.job.text == "Guardar")));
        let brand = find(&mut app, &ctx, "TerraSprite");
        click(&mut app, &ctx, brand.right_center() - vec2(2., 0.));
        assert_eq!(app.page, Page::Home);
        assert!(app.any_dirty() && app.exit.is_none());
        app.open_canvas(&ctx, b.clone(), ICON.into())?;
        assert!(!app.editor().unwrap().dirty);
        assert_eq!(app.libraries[&b].palettes.items.len(), 1);
        assert_eq!(app.libraries[&b].palettes.active, 0);
        assert_eq!(app.tabs.len(), 2);
        let first = find(&mut app, &ctx, ICON);
        click(&mut app, &ctx, first.center());
        assert_eq!(app.active(), Some(0));
        assert_eq!(app.libraries[&a].palettes.active, 1);
        find(&mut app, &ctx, "Paleta 1 copia");
        shortcut(&mut app, &ctx, Key::Z);
        assert!(!app.any_dirty());
        shortcut(&mut app, &ctx, Key::Y);
        assert!(app.editor().unwrap().dirty);
        app.open_canvas(&ctx, b.clone(), ICON.into())?;
        assert_eq!(app.tabs.len(), 2);
        let first = find(&mut app, &ctx, ICON);
        // First tab is 210 points wide, with a 34-point thumbnail gutter.
        click(&mut app, &ctx, pos2(first.left() + 159., first.center().y));
        assert_eq!(app.exit, Some(Close::Tab(0)));
        let cancel = find(&mut app, &ctx, "Cancelar");
        click(&mut app, &ctx, cancel.center());
        assert!(app.exit.is_none() && app.tabs[0].editor.dirty);
        assert_eq!(app.active(), Some(1));
        app.request_close(&ctx, Close::Tab(0));
        let save = find(&mut app, &ctx, "Guardar");
        click(&mut app, &ctx, save.center());
        assert_eq!(app.active(), Some(0));
        assert_eq!(app.directory(), Some(b.as_path()));
        assert_eq!(app.tabs.len(), 1);
        assert_ne!(library::art(&a.join(ICON))?, pixel::emblem());
        assert_eq!(library::art(&b.join(ICON))?, pixel::emblem());
        frame(&mut app, &ctx, vec![]);
        shortcut(&mut app, &ctx, Key::I);
        shortcut(&mut app, &ctx, Key::S);
        assert!(!app.any_dirty());
        let saved = frame(&mut app, &ctx, vec![]);
        assert!(close_icon(&saved));
        assert!(indicator(&saved).is_none());
        assert_ne!(library::art(&b.join(ICON))?, pixel::emblem());
        shortcut(&mut app, &ctx, Key::W);
        assert!(app.tabs.is_empty() && app.page == Page::Home);
        for path in [&a, &b] {
            app.open_canvas(&ctx, path.to_owned(), ICON.into())?;
            shortcut(&mut app, &ctx, Key::I);
        }
        app.navigate(&ctx, Page::Home);
        app.request_close(&ctx, Close::All);
        assert_eq!(app.exit, Some(Close::All));
        let save_all = find(&mut app, &ctx, "Guardar todo");
        click(&mut app, &ctx, save_all.center());
        assert!(app.tabs.is_empty() && app.exit.is_none());
        for path in [&a, &b] {
            assert_eq!(library::art(&path.join(ICON))?, pixel::emblem());
        }
        assert!(dir.starts_with(std::env::temp_dir()));
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
