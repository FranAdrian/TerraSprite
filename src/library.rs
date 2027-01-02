#[path = "animated.rs"]
mod animated;
#[path = "atlas.rs"]
mod atlas;
use super::*;
#[path = "textures.rs"]
mod textures;
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    sync::{mpsc, Arc},
    time::SystemTime,
};
pub use textures::TextureAction;
type ThumbSender = mpsc::SyncSender<(PathBuf, PathBuf)>;
type ThumbReceiver = mpsc::Receiver<(PathBuf, bool, Option<frames::Atlas>)>;
// Search and category indicators share a single one-second cycle.
fn filter_pulse(ui: &Ui) -> bool {
    let phase = ui.input(|i| i.time.rem_euclid(1.));
    pixel::animate_after(ui.ctx(), 0.5 - phase.rem_euclid(0.5));
    phase < 0.5
}

struct Thumb {
    dimensions: (u32, u32),
    tex: TextureHandle,
    count: usize,
    cover: usize,
    cols: usize,
    rows: usize,
}
impl Thumb {
    fn draw(&self, painter: &Painter, rect: Rect, list: bool, frame: usize, visuals: &Visuals) {
        let animated = self.count > 1;
        let (center, extent) = if list {
            (
                rect.left_center() + vec2(rect.height() * 0.5, 0.),
                rect.height() - 16.,
            )
        } else {
            // Reserve space for the frame count and filename at every zoom level.
            let mut area = rect.shrink(8.);
            area.min.y = rect.top() + if animated { 36. } else { 8. };
            area.max.y = rect.bottom() - 32.;
            (area.center(), area.size().min_elem().max(1.))
        };
        let unit = vec2(1. / self.cols as f32, 1. / self.rows as f32);
        let size = self.tex.size_vec2() * unit;
        let uv = pos2(
            (frame % self.cols) as f32 * unit.x,
            (frame / self.cols) as f32 * unit.y,
        );
        painter.image(
            self.tex.id(),
            Rect::from_center_size(center, size * (extent / size.max_elem())),
            Rect::from_min_size(uv, unit),
            Color32::WHITE,
        );
        if animated {
            let origin = if list {
                rect.right_center() - vec2(220., 14.)
            } else {
                rect.min + vec2(6., 6.)
            };
            let badge = Rect::from_min_size(origin, vec2(72., 28.));
            painter.rect_filled(badge, 0., visuals.extreme_bg_color);
            icons::draw(
                painter,
                "ui/film_strip",
                badge.left_center() + vec2(17., 0.),
                visuals.hyperlink_color,
            );
            painter.text(
                badge.center() + vec2(15., 0.),
                Align2::CENTER_CENTER,
                self.count.to_string(),
                FontId::proportional(pixel::TYPE),
                visuals.hyperlink_color,
            );
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Sort {
    Recent,
    Ascending,
    Descending,
}

pub struct Library {
    pub dir: PathBuf,
    pub source: PathBuf,
    pub state: PathBuf,
    all: Arc<[PathBuf]>,
    pub edited: HashMap<PathBuf, SystemTime>,
    favorites: BTreeSet<PathBuf>,
    index: atlas::Index,
    pub query: String,
    pub only: bool,
    animated: animated::Animated,
    list: bool,
    zoom: i32,
    modified_sort: Sort,
    atlas_sort: Sort,
    filter: Option<(bool, Sort, String)>,
    visible: Vec<usize>,
    reveal: Option<PathBuf>,
    highlight: Option<(PathBuf, f64)>,
    pub palettes: palettes::Palettes,
    cache: HashMap<PathBuf, Option<Thumb>>,
    hover: Option<(PathBuf, f64)>,
    tooltip_paused: bool,
    scroll_position: f32,
    send: ThumbSender,
    recv: ThumbReceiver,
}
pub fn image_data(img: &RgbaImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
}
pub fn edited(dir: &Path) -> HashSet<PathBuf> {
    let base = dir.join("Content/Images");
    walkdir::WalkDir::new(&base)
        .into_iter()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "png"))
        .map(|e| e.path().strip_prefix(&base).unwrap().with_extension("xnb"))
        .collect()
}
pub fn art(p: &Path) -> Result<RgbaImage> {
    if p.extension().is_some_and(|x| x == "png") {
        Ok(image::open(p)?.into_rgba8())
    } else {
        xnb::read(p)
    }
}
fn card_layout(list: bool, zoom: i32, width: f32, gap: f32) -> (usize, Vec2) {
    let step = zoom as f32;
    if list {
        return (1, vec2(width, 64. + step * 8.));
    }
    let cols = ((width + gap) / (134. + 16. * step + gap)).floor().max(1.) as usize;
    (
        cols,
        vec2(
            ((width + gap) / cols as f32 - gap).floor(),
            146. + 16. * step,
        ),
    )
}

impl Library {
    pub fn reset_explorer(&mut self) {
        self.query.clear();
        self.only = true;
        self.animated.enabled = false;
        self.index.filter = Default::default();
        self.filter = None;
    }
    pub fn catalog(source: &Path) -> Arc<[PathBuf]> {
        if source.as_os_str().is_empty() {
            return Arc::from([]);
        }
        let mut all: Vec<_> = walkdir::WalkDir::new(source)
            .into_iter()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "xnb"))
            .map(|e| e.path().strip_prefix(source).unwrap().to_owned())
            .collect();
        all.sort_by_cached_key(|p| {
            let name = p.file_stem().unwrap().to_string_lossy().to_lowercase();
            let prefix = name.trim_end_matches(|c: char| c.is_ascii_digit());
            (
                prefix.to_owned(),
                name[prefix.len()..].parse::<u32>().unwrap_or_default(),
                p.to_string_lossy().to_lowercase(),
            )
        });
        all.into()
    }
    fn thumbnails(ctx: Context, source: PathBuf, pack: PathBuf) -> (ThumbSender, ThumbReceiver) {
        let (send, rx) = mpsc::sync_channel::<(PathBuf, PathBuf)>(120);
        let (tx, recv) = mpsc::channel();
        std::thread::spawn(move || {
            while let Ok((key, path)) = rx.recv() {
                let modified = path.extension().is_some_and(|ext| ext == "png");
                let thumb = art(&path).ok().map(|img| {
                    let base = if modified {
                        xnb::read(&source.join(&key)).ok()
                    } else {
                        None
                    };
                    if let Some(other) =
                        frames::Companion::load(&key, &source, &pack, img.dimensions())
                    {
                        other.atlas(&key, img, base.as_ref())
                    } else {
                        frames::make_from(&key, img, base.as_ref())
                    }
                });
                if tx.send((key, modified, thumb)).is_err() {
                    break;
                }
                ctx.request_repaint()
            }
        });
        (send, recv)
    }
    pub fn reload_source(&mut self, source: &Path, catalog: Arc<[PathBuf]>, ctx: &Context) {
        self.source = source.to_owned();
        self.all = catalog;
        self.index.reset();
        self.animated = Default::default();
        self.filter = None;
        self.reveal = None;
        self.highlight = None;
        self.hover = None;
        self.cache.clear();
        // Discard outstanding thumbnail requests for the old installation.
        (self.send, self.recv) = Self::thumbnails(ctx.clone(), source.to_owned(), self.dir.clone());
    }
    pub fn new(dir: PathBuf, source: PathBuf, state: PathBuf, ctx: Context) -> Self {
        let state = state.join(dir.file_name().unwrap());
        let palettes = palettes::Palettes::load(&state);
        let all = Self::catalog(&source);
        let (send, recv) = Self::thumbnails(ctx, source.clone(), dir.clone());
        let base = dir.join("Content/Images");
        let edited: HashMap<_, _> = edited(&dir)
            .into_iter()
            .map(|key| {
                let saved = fs::metadata(base.join(&key).with_extension("png"))
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH);
                (key, saved)
            })
            .collect();
        let favorites: BTreeSet<PathBuf> = fs::read(state.join("favorites.json"))
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        Self {
            edited,
            favorites,
            dir,
            source,
            state,
            all,
            index: Default::default(),
            query: String::new(),
            only: true,
            animated: Default::default(),
            list: false,
            zoom: 0,
            modified_sort: Sort::Recent,
            atlas_sort: Sort::Ascending,
            filter: None,
            visible: Vec::new(),
            reveal: None,
            highlight: None,
            palettes,
            cache: HashMap::new(),
            hover: None,
            tooltip_paused: false,
            scroll_position: 0.,
            send,
            recv,
        }
    }
    pub fn png(&self, k: &Path) -> PathBuf {
        if icons::key(k).is_some() {
            return self.dir.join(k);
        }
        if k == Path::new(ICON) {
            return self.dir.join(ICON);
        }
        self.dir
            .join("Content/Images")
            .join(k)
            .with_extension("png")
    }
    pub fn layers(&self, k: &Path) -> PathBuf {
        if k == Path::new(ICON) {
            return self.state.join("project-icon.tsl");
        }
        self.state.join("layers").join(k).with_extension("tsl")
    }
    pub fn saved(&mut self, k: &Path) {
        if k == Path::new(ICON) {
            return;
        }
        let time = fs::metadata(self.png(k))
            .and_then(|m| m.modified())
            .unwrap_or_else(|_| SystemTime::now());
        self.edited.insert(k.to_owned(), time);
        self.filter = None;
        self.cache.remove(k);
        self.cache.retain(|other, _| !frames::related(other, k));
    }

    fn sort(&self) -> Sort {
        if self.only {
            self.modified_sort
        } else {
            self.atlas_sort
        }
    }

    // Only rebuild the ordered indices when the catalog, project or filters change.
    // The renderer visits just the visible rows, even with a full Terraria catalog.
    fn update_visible(&mut self) {
        let sort = self.sort();
        if self.filter.as_ref().is_some_and(|(only, order, query)| {
            *only == self.only && *order == sort && *query == self.query
        }) {
            return;
        }
        self.highlight = None;
        self.filter = Some((self.only, sort, self.query.clone()));
        if self.index.entries.len() != self.all.len() {
            self.index.rebuild(&self.all);
        }
        let raw = self.query.trim();
        let stem = raw
            .strip_suffix(".xnb")
            .or_else(|| raw.strip_suffix(".png"))
            .unwrap_or(raw);
        let exact = stem
            .rsplit_once('_')
            .is_some_and(|(_, n)| n.parse::<u32>().is_ok());
        let query = atlas::fold(
            raw.strip_prefix("ID ")
                .or_else(|| raw.strip_prefix("id "))
                .unwrap_or(stem),
        );
        self.animated.cancel();
        self.visible.clear();
        self.visible
            .extend(self.all.iter().enumerate().filter_map(|(i, key)| {
                ((!self.only || self.edited.contains_key(key) || self.favorites.contains(key))
                    && (!exact
                        || key
                            .file_stem()
                            .is_some_and(|s| s.eq_ignore_ascii_case(stem))
                        || key
                            .with_extension("")
                            .to_string_lossy()
                            .replace('\\', "/")
                            .eq_ignore_ascii_case(&stem.replace('\\', "/")))
                    && self.index.matches(i, &query))
                .then_some(i)
            }));
        // The original catalog already has natural numeric ordering. Stable sorting
        // preserves that order on ties, including within the pinned group.
        if sort != Sort::Recent && !self.index.files && self.index.has_names() {
            self.visible
                .sort_by_cached_key(|&i| atlas::fold(&self.index.entries[i].title));
        }
        if sort == Sort::Descending {
            self.visible.reverse();
        }
        if sort == Sort::Recent || !self.favorites.is_empty() {
            self.visible.sort_by_cached_key(|&i| {
                let key = &self.all[i];
                (
                    !self.favorites.contains(key),
                    (sort == Sort::Recent)
                        .then(|| std::cmp::Reverse(self.edited.get(key).copied())),
                )
            });
        }
    }

    fn modified_count(&self) -> usize {
        self.edited.len()
            + self
                .favorites
                .iter()
                .filter(|k| !self.edited.contains_key(*k))
                .count()
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            let pulse = !self.query.is_empty() && filter_pulse(ui);
            let accent = ui.visuals().hyperlink_color;
            let bg = if pulse {
                accent
            } else {
                ui.visuals().extreme_bg_color
            };
            let fg = pixel::legible(ui.visuals().text_color(), bg);
            let behind = ui.painter().add(Shape::Noop);
            let glass = ui.add(icons::image(
                ui,
                "ui/magnifying_glass",
                if pulse { fg } else { ui.visuals().text_color() },
            ));
            if pulse {
                ui.painter()
                    .set(behind, Shape::rect_filled(glass.rect.expand(2.), 0., bg));
            }
            const CLEAR_WIDTH: i8 = 26;
            let field = pixel::text_field(
                ui,
                TextEdit::singleline(&mut self.query)
                    .background_color(bg)
                    .text_color(fg)
                    .hint_text(tr("ID, nombre o archivo"))
                    .desired_width(196.)
                    .margin(Margin {
                        left: 5,
                        right: CLEAR_WIDTH,
                        top: 4,
                        bottom: 4,
                    }),
            );
            if !self.query.is_empty() {
                let r = Rect::from_center_size(
                    // TextEdit returns its inner rect, excluding the reserved margin.
                    field.rect.right_center() + vec2(f32::from(CLEAR_WIDTH) / 2., 0.),
                    Vec2::splat(22.),
                );
                let clear = ui
                    .interact(r, field.id.with("clear"), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                let mut color = fg;
                if clear.hovered() || clear.is_pointer_button_down_on() {
                    let bg = if pulse {
                        ui.visuals().extreme_bg_color
                    } else {
                        accent
                    };
                    let mut mesh = Mesh::default();
                    for (row, width) in [4., 6., 8., 10., 10., 10., 10., 8., 6., 4.]
                        .into_iter()
                        .enumerate()
                    {
                        mesh.add_colored_rect(
                            Rect::from_center_size(
                                r.center() + vec2(0., (row as f32 - 4.5) * pixel::UNIT),
                                vec2(width * pixel::UNIT, pixel::UNIT),
                            ),
                            bg,
                        );
                    }
                    ui.painter().add(Shape::mesh(mesh));
                    color = pixel::legible(color, bg);
                }
                ui.painter().text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    "×",
                    FontId::proportional(pixel::TYPE),
                    color,
                );
                if clear.clicked() {
                    self.query.clear();
                    field.request_focus();
                }
            }
            ui.separator();
            let modified_count = self.modified_count();
            ui.selectable_value(
                &mut self.only,
                true,
                format!("{} ({})", tr("Modificadas"), modified_count),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
            ui.selectable_value(
                &mut self.only,
                false,
                format!("{} ({})", tr("Todas"), self.all.len()),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
            ui.separator();
            let [grid, list] = pixel::compact_icon_strip(
                ui,
                [
                    ("ui/view_grid", tr("Cuadrícula"), 30., !self.list),
                    ("ui/view_list", tr("Lista"), 30., self.list),
                ],
            );
            if grid.hovered() || list.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if grid.clicked() || list.clicked() {
                self.list = list.clicked();
            }
            ui.separator();
            let sort = if self.only {
                ui.selectable_value(&mut self.modified_sort, Sort::Recent, tr("Recientes"))
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(tr("Últimas texturas guardadas en este proyecto"));
                &mut self.modified_sort
            } else {
                &mut self.atlas_sort
            };
            ui.selectable_value(sort, Sort::Ascending, "A-Z")
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(tr("Orden alfabético ascendente"));
            ui.selectable_value(sort, Sort::Descending, "Z-A")
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(tr("Orden alfabético descendente"));
            ui.separator();
            let before = self.index.files;
            ui.selectable_value(&mut self.index.files, false, tr("Nombre del juego"))
                .on_hover_cursor(CursorIcon::PointingHand);
            ui.selectable_value(&mut self.index.files, true, tr("Nombre de archivo"))
                .on_hover_cursor(CursorIcon::PointingHand);
            ui.separator();
            pixel::checkbox(ui, &mut self.animated.enabled, tr("Animados"));
            if self.index.filter_label(ui) || before != self.index.files {
                self.filter = None;
            }
        });
    }

    pub fn explorer(
        &mut self,
        ui: &mut Ui,
        action: &mut Option<source::Action>,
    ) -> Option<(PathBuf, TextureAction)> {
        ui.visuals_mut().interact_cursor = Some(CursorIcon::PointingHand);
        ui.horizontal(|ui| {
            ui.heading(tr("Explorador de texturas"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.menu_button(tr("Crear Atlas"), |ui| {
                    if ui.button(tr("Detectar automáticamente")).clicked() {
                        *action = Some(source::Action::Find);
                        ui.close_menu();
                    }
                    if ui.button(tr("Seleccionar manualmente…")).clicked() {
                        *action = Some(source::Action::Browse);
                        ui.close_menu();
                    }
                })
                .response
                .on_hover_text(if self.source.as_os_str().is_empty() {
                    tr("Buscar las texturas locales de Terraria").to_owned()
                } else {
                    self.source.display().to_string()
                });
            });
        });
        if self.all.is_empty() {
            ui.add_space(18.);
            ui.label(RichText::new(tr("No se encontraron las texturas de Terraria")).strong());
            ui.label(tr("Usa Crear Atlas para detectar Terraria o elegir la carpeta del juego. Los XNB se leen desde tu instalación."));
            ui.add_space(14.);
            ui.label(tr("Ruta habitual de Steam en Windows"));
            ui.add(Label::new(SOURCE).selectable(true).wrap());
            return None;
        }
        ui.add_space(8.);
        while let Ok((k, modified, v)) = self.recv.try_recv() {
            // Ignore in-flight PNGs after deleting a modification, and vice versa.
            if self.cache.contains_key(&k) && self.edited.contains_key(&k) == modified {
                self.cache.insert(
                    k,
                    v.map(|a| Thumb {
                        dimensions: a.dimensions,
                        tex: ui
                            .ctx()
                            .load_texture("thumb", a.image, TextureOptions::NEAREST),
                        count: a.count,
                        cover: a.cover,
                        cols: a.cols,
                        rows: a.rows,
                    }),
                );
            }
        }
        self.toolbar(ui);
        self.atlas_view(ui)
    }
    fn cards(&mut self, ui: &mut Ui) -> Option<(PathBuf, TextureAction)> {
        self.update_visible();
        let animated = self.animated.enabled;
        let order = self.sort();
        let keys = self
            .animated
            .matches(ui, &self.all, &self.visible, &self.source, &self.dir);
        if keys.is_empty() {
            self.hover = None;
            if self.animated.scanning() {
                return None;
            }
            if self.only && self.modified_count() == 0 {
                ui.label(tr(
                    "Todavía no has modificado ninguna textura en este proyecto.",
                ));
                if ui.button(tr("Ver todas las texturas")).clicked() {
                    self.only = false;
                    self.query.clear();
                }
            } else {
                ui.label(tr("Sin resultados. Prueba otro nombre o filtro."));
            }
            return None;
        }

        // Reserve the whole scrollbar gutter before laying out virtualized rows.
        let scroll = &mut ui.spacing_mut().scroll;
        scroll.floating = false;
        scroll.bar_inner_margin = 8.;
        let gap = ui.spacing().item_spacing.x;
        let width = ui.available_width() - ui.spacing().scroll.allocated_width();
        let viewport = ui.available_rect_before_wrap();
        let steps = pixel::zoom_steps(ui, viewport);
        let old_zoom = self.zoom;
        self.zoom = (self.zoom.saturating_add(steps)).clamp(-2, 10);
        let (cols, size) = card_layout(self.list, self.zoom, width, gap);
        let salt = (
            &self.dir,
            &self.source,
            &self.query,
            &self.index.filter,
            self.only,
            animated,
            self.list,
            order,
        );
        let mut scroll = ScrollArea::vertical()
            .auto_shrink([false, false])
            .id_salt(salt);
        let now = ui.input(|i| i.time);
        if let Some(target) = self.reveal.take() {
            if let Some(index) = keys.iter().position(|&i| self.all[i] == target) {
                let pitch = size.y + ui.spacing().item_spacing.y;
                let offset = (index / cols) as f32 * pitch + (size.y - viewport.height()) / 2.;
                let end = keys.len().div_ceil(cols) as f32 * pitch - viewport.height();
                scroll = scroll.vertical_scroll_offset(offset.clamp(0., end.max(0.)));
                self.highlight = Some((target, now + 2.5));
            }
        } else if self.zoom != old_zoom {
            // Keep the texture under the pointer in view when the column count changes.
            let id = ui.make_persistent_id(Id::new(salt));
            let old_y = egui::scroll_area::State::load(ui.ctx(), id).map_or(0., |s| s.offset.y);
            let (old_cols, old_size) = card_layout(self.list, old_zoom, width, gap);
            let offset = ui.ctx().pointer_hover_pos().unwrap_or(viewport.min) - viewport.min;
            let row = (offset.y + old_y) / (old_size.y + ui.spacing().item_spacing.y);
            let col = ((offset.x / (old_size.x + gap)) as usize).min(old_cols - 1);
            let item = (row.floor() as usize * old_cols + col).min(keys.len() - 1);
            let pitch = size.y + ui.spacing().item_spacing.y;
            let target = ((item / cols) as f32 + row.fract()) * pitch - offset.y;
            let end = keys.len().div_ceil(cols) as f32 * pitch - viewport.height();
            scroll = scroll.vertical_scroll_offset(target.max(0.).min(end.max(0.)));
        }
        if let Some((_, until)) = &self.highlight {
            if now < *until {
                pixel::animate_after(ui.ctx(), *until - now);
            } else {
                self.highlight = None;
            }
        }
        let scroll_id = ui.make_persistent_id(Id::new(salt));
        let y = egui::scroll_area::State::load(ui.ctx(), scroll_id).map_or(0., |s| s.offset.y);
        let (wheel, moved) = ui.input(|i| {
            (
                i.raw_scroll_delta != Vec2::ZERO,
                i.pointer.delta() != Vec2::ZERO,
            )
        });
        if (wheel && ui.rect_contains_pointer(viewport)) || y != self.scroll_position {
            self.tooltip_paused = true;
        } else if moved {
            self.tooltip_paused = false;
        }
        self.scroll_position = y;
        let mut pick = None;
        let mut hover = None;
        let mut keep = HashSet::new();
        scroll.show_rows(ui, size.y, keys.len().div_ceil(cols), |ui, rows| {
            for row in rows {
                ui.horizontal(|ui| {
                    for &index in keys.iter().skip(row * cols).take(cols) {
                        let key = &self.all[index];
                        keep.insert(key.clone());
                        let edited = self.edited.contains_key(key);
                        let favorite = self.favorites.contains(key);
                        if !self.cache.contains_key(key) {
                            let path = if edited {
                                self.dir
                                    .join("Content/Images")
                                    .join(key)
                                    .with_extension("png")
                            } else {
                                self.source.join(key)
                            };
                            if self.send.try_send((key.clone(), path)).is_ok() {
                                self.cache.insert(key.clone(), None);
                            }
                        }
                        let (_, rect) = ui.allocate_space(size);
                        // Scrolling can reuse a row while a context menu is open.
                        let id = ui.make_persistent_id((&self.dir, key));
                        let res = ui
                            .interact(rect, id, Sense::click())
                            .on_hover_cursor(CursorIcon::PointingHand);
                        let painter = ui.painter_at(rect);
                        pixel::card(&painter, rect, res.hovered());
                        let accent = ui.visuals().hyperlink_color;
                        if let Some(Some(t)) = self.cache.get(key) {
                            let mut frame = t.cover;
                            if t.count > 1 && res.hovered() {
                                let start = self
                                    .hover
                                    .as_ref()
                                    .filter(|(k, _)| k == key)
                                    .map_or(now, |(_, time)| *time);
                                hover = Some((key.clone(), start));
                                frame = frames::playback(
                                    key,
                                    t.count as u32,
                                    ((now - start) * 8.) as u32,
                                )
                                .0 as usize;
                                pixel::animate_after(ui.ctx(), 0.04);
                            }
                            let mut art = rect;
                            if !self.list
                                && self.index.entries[index].id.is_some()
                                && !self.index.files
                            {
                                art.max.y -= 18.;
                            }
                            t.draw(&painter, art, self.list, frame, ui.visuals());
                        }
                        let entry = &self.index.entries[index];
                        let name = if self.index.files {
                            key.file_stem().unwrap().to_string_lossy()
                        } else {
                            std::borrow::Cow::Borrowed(entry.title.as_str())
                        };
                        let number = entry.number();
                        let font = FontId::proportional(pixel::TYPE);
                        if self.list {
                            let text = painter.with_clip_rect(Rect::from_min_max(
                                rect.min,
                                rect.max - vec2(170., 0.),
                            ));
                            text.text(
                                rect.left_center() + vec2(size.y + 6., -11.),
                                Align2::LEFT_CENTER,
                                name.as_ref(),
                                font.clone(),
                                ui.visuals().text_color(),
                            );
                            text.text(
                                rect.left_center() + vec2(size.y + 6., 11.),
                                Align2::LEFT_CENTER,
                                if edited {
                                    format!(
                                        "Content\\Images\\{}",
                                        key.with_extension("png").display()
                                    )
                                } else {
                                    format!("Content\\Images\\{}", key.display())
                                },
                                font.clone(),
                                ui.visuals().text_color(),
                            );
                            painter.text(
                                rect.right_center()
                                    - vec2(16., if number.is_empty() { 0. } else { 10. }),
                                Align2::RIGHT_CENTER,
                                if edited {
                                    tr("Modificada")
                                } else {
                                    tr("Original")
                                },
                                font,
                                if edited {
                                    accent
                                } else {
                                    ui.visuals().text_color()
                                },
                            );
                        } else {
                            if edited && !favorite {
                                painter.circle_filled(
                                    rect.right_top() + vec2(-12., 12.),
                                    4.,
                                    accent,
                                );
                            }
                            if !self.index.files && !number.is_empty() {
                                painter.text(
                                    rect.center_bottom() - vec2(0., 38.),
                                    Align2::CENTER_CENTER,
                                    &number,
                                    FontId::proportional(16.),
                                    accent,
                                );
                            }
                            let limit = ((size.x - 12.) / 10.).floor().max(7.) as usize;
                            let label = if name.chars().count() > limit {
                                format!(
                                    "{}…{}",
                                    name.chars().take(limit / 2).collect::<String>(),
                                    name.chars()
                                        .skip(name.chars().count() - (limit - 1 - limit / 2))
                                        .collect::<String>()
                                )
                            } else {
                                name.into_owned()
                            };
                            painter.text(
                                rect.center_bottom() - vec2(0., 18.),
                                Align2::CENTER_CENTER,
                                label,
                                font,
                                ui.visuals().text_color(),
                            );
                        }
                        if self.list && !number.is_empty() {
                            painter.text(
                                rect.right_center() - vec2(16., -14.),
                                Align2::RIGHT_CENTER,
                                &number,
                                FontId::proportional(16.),
                                accent,
                            );
                        }
                        if favorite {
                            let center = if self.list {
                                rect.right_center() - vec2(144., 0.)
                            } else {
                                rect.right_top() + vec2(-17., 17.)
                            };
                            textures::star(&painter, center);
                        }
                        if self.highlight.as_ref().is_some_and(|(k, _)| k == key) {
                            textures::highlight(&painter, rect, accent);
                        }
                        res.context_menu(|ui| {
                            ui.visuals_mut().interact_cursor = Some(CursorIcon::PointingHand);
                            if let Some(action) =
                                textures::menu(ui, favorite, self.only, edited, key, entry)
                            {
                                pick = Some((key.clone(), action));
                                ui.close_menu();
                            }
                        });
                        if res.hovered()
                            && !self.tooltip_paused
                            && !res.context_menu_opened()
                            && !ui.input(|i| i.pointer.any_down())
                        {
                            let delay = 0.32 - ui.input(|i| i.pointer.time_since_last_movement());
                            if delay > 0. {
                                pixel::animate_after(ui.ctx(), delay as f64);
                            } else if let Some(pos) = ui.ctx().pointer_hover_pos() {
                                let tip = format!(
                                    "{}{}\n{}{}\n{}{}",
                                    entry.detail(),
                                    self.cache
                                        .get(key)
                                        .and_then(Option::as_ref)
                                        .map(|t| format!(
                                            "\n{} × {} px · {}: {}",
                                            t.dimensions.0,
                                            t.dimensions.1,
                                            tr("Fotogramas"),
                                            t.count
                                        ))
                                        .unwrap_or_default(),
                                    key.display(),
                                    if favorite {
                                        format!(" · {}", tr("Favorita"))
                                    } else {
                                        String::new()
                                    },
                                    tr("Ctrl + rueda para cambiar el tamaño"),
                                    tr("\nClic derecho para ver opciones")
                                );
                                // A painted tooltip never captures the next click or wheel event.
                                let p = ui.ctx().layer_painter(LayerId::new(
                                    Order::Tooltip,
                                    id.with("details"),
                                ));
                                let text = p.layout(
                                    tip,
                                    FontId::proportional(pixel::TYPE),
                                    ui.visuals().text_color(),
                                    440.,
                                );
                                let size = text.size() + Vec2::splat(20.);
                                let screen = ui.ctx().screen_rect().shrink(6.);
                                let x = (pos.x + 16.)
                                    .min(screen.right() - size.x)
                                    .max(screen.left());
                                let y = if pos.y + size.y + 22. <= screen.bottom() {
                                    pos.y + 22.
                                } else {
                                    (pos.y - size.y - 10.).max(screen.top())
                                };
                                let r = Rect::from_min_size(pos2(x, y), size);
                                p.rect(
                                    r,
                                    0.,
                                    ui.visuals().window_fill,
                                    Stroke::new(pixel::UNIT, ui.visuals().text_color()),
                                    StrokeKind::Inside,
                                );
                                p.galley(r.min + Vec2::splat(10.), text, ui.visuals().text_color());
                            }
                        }
                        if res.middle_clicked() {
                            pick = Some((key.clone(), TextureAction::Background));
                        } else if res.clicked() {
                            pick = Some((key.clone(), TextureAction::Open));
                        }
                    }
                });
            }
        });
        self.hover = hover;
        if self.cache.len() > 160 {
            self.cache.retain(|k, _| keep.contains(k));
        }
        pick
    }
}

#[cfg(test)]
impl Library {
    pub fn has_thumbs(&self) -> bool {
        self.cache.values().any(|v| v.is_some())
    }
}

#[test]
fn explorer_wheel_resizes_textures_in_both_views() {
    let ctx = Context::default();
    let root = std::env::temp_dir().join("ts-zoom-explorer");
    let mut lib = Library::new(
        root.join("project"),
        root.join("source"),
        root.join("state"),
        ctx.clone(),
    );
    let key = PathBuf::from("Test.xnb");
    lib.all = Arc::from([key.clone()]);
    lib.only = false;
    let image = ctx.load_texture(
        "thumb",
        ColorImage::new([4, 8], Color32::WHITE),
        TextureOptions::NEAREST,
    );
    let id = image.id();
    lib.cache.insert(
        key,
        Some(Thumb {
            dimensions: (4, 8),
            tex: image,
            count: 2,
            cover: 0,
            cols: 1,
            rows: 2,
        }),
    );
    let draw = |lib: &mut Library, pos: Pos2, ctrl: bool, delta: f32| {
        let modifiers = if ctrl {
            Modifiers::CTRL
        } else {
            Modifiers::NONE
        };
        let mut events = vec![Event::PointerMoved(pos)];
        if delta != 0. {
            events.push(Event::MouseWheel {
                unit: MouseWheelUnit::Line,
                delta: vec2(0., delta),
                modifiers,
            });
        }
        let out = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1024., 768.))),
                events,
                modifiers,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    lib.explorer(ui, &mut None);
                });
            },
        );
        out.shapes
            .iter()
            .find(|s| s.shape.texture_id() == id)
            .unwrap()
            .shape
            .visual_bounding_rect()
    };
    for list in [false, true] {
        lib.list = list;
        let base = draw(&mut lib, Pos2::ZERO, false, 0.);
        let p = base.center();
        assert_eq!(draw(&mut lib, p, false, 1.).size(), base.size());
        assert_eq!(draw(&mut lib, pos2(20., 15.), true, 1.).size(), base.size());
        assert!(draw(&mut lib, p, true, 1.).width() > base.width());
        assert!(draw(&mut lib, p, true, -2.).width() < base.width());
        assert_eq!(draw(&mut lib, p, true, 1.).size(), base.size());
    }
}
