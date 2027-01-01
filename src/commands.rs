use super::{
    adjustments::Adjustment, icons, settings, Button, Context, DragValue, Editor, Layer, Modal,
    Path, Result, ScrollArea, SelectionMode, TextEdit, ICON,
};
use crate::{i18n::tr, pixel};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Cut,
    Merged,
    PasteLayer,
    Fill,
    Stroke,
    FlipH,
    FlipV,
    Transform,
    Brush,
    Export,
    Replace,
    Negative,
    Text,
    SelectAll,
    InvertMask,
    NewLayer,
    DuplicateLayer,
    Shortcuts,
    History,
    Clockwise,
    Counterclockwise,
    HalfTurn,
    Left,
    Right,
    Up,
    Down,
    Mono,
    Lighter,
    Darker,
    Outline,
    DeleteLayer,
    LayerUp,
    LayerDown,
    Visibility,
    Lock,
    First,
    Last,
    Detect,
    Sheet,
    MirrorX,
    MirrorY,
    Center,
    Single,
    SelectOpaque,
    SelectColor,
    BrightnessContrast,
    HueSaturation,
    ColorCurve,
    SetSelectionMode(SelectionMode),
    LayerProperties,
    Hand,
    Fullscreen,
    RedoAlternate,
}
use self::Command::*;
// Append entries to preserve the indices of existing shortcut profiles.
pub const EXTRA: &[(Command, &str, &str)] = &[
    (Cut, "Cortar", "Ctrl+X"),
    (
        Merged,
        "Copiar todo lo visible en selección",
        "Ctrl+Shift+C",
    ),
    (PasteLayer, "Pegar en nueva capa", "Ctrl+Shift+V"),
    (Fill, "Rellenar", "Shift+F"),
    (Stroke, "Contornear", "S"),
    (FlipH, "Voltear horizontalmente", "Shift+H"),
    (FlipV, "Voltear verticalmente", "Shift+V"),
    (Transform, "Transformar selección", "Ctrl+T"),
    (Brush, "Nuevo pincel", "Ctrl+B"),
    (Export, "Nuevo sprite de la selección…", "Ctrl+Alt+N"),
    (Replace, "Reemplazar color…", "Shift+R"),
    (Negative, "Invertir colores", "Ctrl+I"),
    (Text, "Insertar texto…", "T"),
    (SelectAll, "Seleccionar todo", "Ctrl+A"),
    (InvertMask, "Invertir selección", "Ctrl+Shift+I"),
    (NewLayer, "Nueva capa", "Ctrl+N"),
    (DuplicateLayer, "Duplicar capa", "Ctrl+J"),
    (Shortcuts, "Atajos de teclado…", "Ctrl+Alt+Shift+K"),
    (History, "Historial de deshacer…", ""),
    (Clockwise, "Girar 90° a la derecha", ""),
    (Counterclockwise, "Girar 90° a la izquierda", ""),
    (HalfTurn, "Girar 180°", ""),
    (Left, "Desplazar a la izquierda", ""),
    (Right, "Desplazar a la derecha", ""),
    (Up, "Desplazar arriba", ""),
    (Down, "Desplazar abajo", ""),
    (Mono, "Escala de grises", ""),
    (Lighter, "Aclarar", ""),
    (Darker, "Oscurecer", ""),
    (Outline, "Contorno…", "Shift+O"),
    (DeleteLayer, "Eliminar capa", ""),
    (LayerUp, "Subir capa", ""),
    (LayerDown, "Bajar capa", ""),
    (Visibility, "Mostrar capa", ""),
    (Lock, "Bloquear capa", ""),
    (First, "Primer fotograma", "Home"),
    (Last, "Último fotograma", "End"),
    (Detect, "Detectar fotogramas", ""),
    (Sheet, "Ver hoja completa", ""),
    (MirrorX, "Simetría izquierda y derecha", ""),
    (MirrorY, "Simetría arriba y abajo", ""),
    (Center, "Centrar ejes de simetría", ""),
    (Single, "Pincel de una celda", ""),
    (SelectOpaque, "Seleccionar píxeles opacos", ""),
    (BrightnessContrast, "Brillo/Contraste…", ""),
    (HueSaturation, "Tono/Saturación…", "Ctrl+U"),
    (ColorCurve, "Curva de color…", "Ctrl+M"),
    (
        SetSelectionMode(SelectionMode::Replace),
        "Reemplazar selección",
        "1",
    ),
    (
        SetSelectionMode(SelectionMode::Add),
        "Añadir a la selección",
        "2",
    ),
    (
        SetSelectionMode(SelectionMode::Subtract),
        "Sustraer de la selección",
        "3",
    ),
    (
        SetSelectionMode(SelectionMode::Intersect),
        "Intersecar selección",
        "4",
    ),
    (LayerProperties, "Propiedades de la capa…", ""),
    (Hand, "Mano", "H"),
    (Fullscreen, "Pantalla completa", "F11"),
    (RedoAlternate, "Rehacer (alternativo)", "Ctrl+Shift+Z"),
    (SelectColor, "Seleccionar con mismo color actual", ""),
];
impl Command {
    pub fn index(self) -> usize {
        settings::LABELS.len() + EXTRA.iter().position(|e| e.0 == self).unwrap()
    }
}
pub(super) enum Dialog {
    History,
    Adjustment(Adjustment),
    Outline(super::outline::Outline),
    Color { from: [u8; 4], to: [u8; 4] },
    Text { value: String, height: u32 },
    Layer { name: String, opacity: f32 },
}

impl Editor {
    pub fn has_command_dialog(&self) -> bool {
        self.edit_dialog.is_some()
            || self.brushes.pending_delete.is_some()
            || self.sample_edit.is_some()
            || self.incoming.is_some()
            || self.palette_prompt.is_some()
    }
    pub fn checked(&self, id: usize) -> bool {
        let layer = self.stack.layers.get(self.stack.active);
        match id {
            10 => self.play,
            11 => self.grid,
            12 => self.compare,
            i if i == Visibility.index() => layer.is_some_and(|l| l.visible),
            i if i == Lock.index() => layer.is_some_and(|l| l.locked),
            i if i == MirrorX.index() => self.symmetry[0],
            i if i == MirrorY.index() => self.symmetry[1],
            i if i == SetSelectionMode(self.tools.mode).index() => self.selecting(),
            _ => false,
        }
    }
    pub fn can_run(&self, cmd: Command) -> bool {
        let s = &self.stack;
        let selected = !self.tools.mask.is_empty();
        let idle = !self.play && !self.compare;
        match cmd {
            Hand | Shortcuts | Fullscreen | Center | MirrorX | MirrorY => true,
            RedoAlternate => self.available(5),
            History => !self.undo.is_empty() || !self.redo.is_empty(),
            Merged => !self.play,
            SelectColor | SelectAll | SelectOpaque | SetSelectionMode(_) => idle,
            InvertMask | Export | Brush => idle && selected,
            Single => self.tool < 2 && self.tips[self.tool] != Default::default(),
            PasteLayer => self.available(15),
            Outline => self.can_outline(),
            DeleteLayer => idle && s.layers.len() > 1 && !s.layers[s.active].locked,
            LayerUp => idle && s.active + 1 < s.layers.len(),
            LayerDown => idle && s.active > 0,
            Visibility | Lock | NewLayer | DuplicateLayer | LayerProperties => idle,
            First | Last => self.layout.2 > 1,
            Detect | Sheet => self.key != Path::new(ICON) && icons::key(&self.key).is_none(),
            _ => self.editable(),
        }
    }

    pub(super) fn layer_command(&mut self, command: Command) {
        if !self.can_run(command) {
            return;
        }
        self.last_layer_click = None;
        if command == LayerProperties {
            let layer = &self.stack.layers[self.stack.active];
            self.edit_dialog = Some(Dialog::Layer {
                name: layer.name.clone(),
                opacity: layer.opacity as f32 / 2.55,
            });
            return;
        }
        let before = self.stack.clone();
        let s = &mut self.stack;
        let i = s.active;
        match command {
            NewLayer | DuplicateLayer => {
                let layer = if command == NewLayer {
                    Layer::new(
                        &format!("{} {}", crate::i18n::name("Capa"), s.layers.len() + 1),
                        vec![0; self.flat.as_raw().len()],
                    )
                } else {
                    let mut copy = s.layers[i].clone();
                    copy.name.push(' ');
                    copy.name
                        .push_str(&crate::i18n::name("Copia").to_lowercase());
                    copy
                };
                s.layers.insert(i + 1, layer);
                s.active = i + 1;
            }
            DeleteLayer => {
                s.layers.remove(i);
                s.active = i.min(s.layers.len() - 1);
            }
            LayerUp | LayerDown => {
                let target = if command == LayerUp { i + 1 } else { i - 1 };
                s.layers.swap(i, target);
                s.active = target;
            }
            Visibility => s.layers[i].visible = !s.layers[i].visible,
            Lock => s.layers[i].locked = !s.layers[i].locked,
            _ => return,
        }
        self.reveal_layer = !matches!(command, Visibility | Lock);
        self.record(before);
        self.refresh();
    }
    pub(super) fn full_mask(&self) -> super::tools::Mask {
        let (w, h) = self.dims(self.cell(self.frame));
        (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).collect()
    }
    pub(super) fn filter_pixels(&mut self, mut filter: impl FnMut([u8; 4]) -> [u8; 4]) {
        let c = self.cell(self.frame);
        let before = self.stack.clone();
        let stride = self.stack.w;
        let target = std::sync::Arc::make_mut(&mut self.stack.layers[self.stack.active].bytes);
        for y in 0..c.h {
            for x in 0..c.w {
                if !self.tools.allows(x / self.step, y / self.step) {
                    continue;
                }
                let k = (((c.y + y) * stride + c.x + x) * 4) as usize;
                let px = &mut target[k..k + 4];
                let value = filter([px[0], px[1], px[2], px[3]]);
                px.copy_from_slice(&value);
            }
        }
        if before != self.stack {
            self.record(before);
            self.refresh();
        }
    }
    fn export_selection(&self) -> Result<()> {
        let Some(path) = rfd::FileDialog::new()
            .set_title(crate::i18n::native("Nuevo sprite de la selección"))
            .add_filter("PNG", &["png"])
            .set_file_name("sprite.png")
            .save_file()
        else {
            return Ok(());
        };
        self.selection_image(true)
            .0
            .save_with_format(path, image::ImageFormat::Png)?;
        Ok(())
    }
    pub(super) fn run_command(&mut self, command: Command) -> Result<()> {
        if !self.can_run(command) {
            return Ok(());
        }
        let c = self.cell(self.frame);
        let ink = self.ink;
        match command {
            History => self.edit_dialog = Some(Dialog::History),
            Outline => self.edit_dialog = Some(Dialog::Outline(super::outline::Outline::new(ink))),
            BrightnessContrast | HueSaturation | ColorCurve => {
                self.edit_dialog = Some(Dialog::Adjustment(Adjustment::new(command)));
            }
            Cut => {
                self.copy_cells()?;
                self.filter_pixels(|_| [0; 4]);
            }
            Merged => self.copy_source(true)?,
            PasteLayer => self.paste_into(true)?,
            Fill => self.filter_pixels(|_| ink),
            Stroke => {
                let (w, h) = self.dims(c);
                let inside = |x: i32, y: i32| {
                    x >= 0 && y >= 0 && x < w && y < h && self.tools.allows(x as u32, y as u32)
                };
                let mut border = HashSet::new();
                for y in 0..h {
                    for x in 0..w {
                        if inside(x, y)
                            && (!inside(x - 1, y)
                                || !inside(x + 1, y)
                                || !inside(x, y - 1)
                                || !inside(x, y + 1))
                        {
                            border.insert((x, y));
                        }
                    }
                }
                self.paint_mask(c, &border, ink);
            }
            FlipH | FlipV | Clockwise | Counterclockwise | HalfTurn | Transform => {
                if command == Transform {
                    if self.tools.mask.is_empty() {
                        self.set_selection(self.full_mask());
                    }
                    self.tool = 7;
                } else {
                    self.transform_command(command);
                }
            }
            Left => self.nudge((-1, 0)),
            Right => self.nudge((1, 0)),
            Up => self.nudge((0, -1)),
            Down => self.nudge((0, 1)),
            NewLayer | DuplicateLayer | DeleteLayer | LayerUp | LayerDown | Lock | Visibility
            | LayerProperties => self.layer_command(command),
            SetSelectionMode(mode) => {
                if !self.selecting() {
                    self.tool = 4;
                }
                self.tools.mode = mode;
            }
            SelectAll => self.set_selection(self.full_mask()),
            InvertMask => {
                let mut mask = self.full_mask();
                mask.retain(|p| !self.tools.mask.contains(p));
                self.set_selection(mask);
            }
            SelectOpaque | SelectColor => {
                let mut mask = HashSet::new();
                let layer = &self.stack.layers[self.stack.active];
                for y in 0..c.h {
                    for x in 0..c.w {
                        let k = (((c.y + y) * self.stack.w + c.x + x) * 4) as usize;
                        let matches = if command == SelectColor {
                            layer.bytes[k..k + 4] == self.ink
                        } else {
                            layer.bytes[k + 3] > 0
                        };
                        if matches {
                            mask.insert(((x / self.step) as i32, (y / self.step) as i32));
                        }
                    }
                }
                self.set_selection(mask);
            }
            Brush => self.brush_from_selection()?,
            Single => self.tips[self.tool] = Default::default(),
            Export => self.export_selection()?,
            Replace => {
                self.edit_dialog = Some(Dialog::Color {
                    from: ink,
                    to: self.secondary,
                })
            }
            Text => {
                self.edit_dialog = Some(Dialog::Text {
                    value: String::new(),
                    height: 10,
                })
            }
            Mono | Negative | Lighter | Darker => self.filter_pixels(|mut px| {
                if px[3] == 0 {
                    return px;
                }
                let gray =
                    ((px[0] as u32 * 299 + px[1] as u32 * 587 + px[2] as u32 * 114) / 1000) as u8;
                for i in 0..3 {
                    px[i] = match command {
                        Mono => gray,
                        Negative => 255 - px[i],
                        Lighter => px[i].saturating_add(16),
                        Darker => px[i].saturating_sub(16),
                        _ => unreachable!(),
                    };
                }
                px
            }),
            First => self.switch(0),
            Last => self.switch(self.layout.2 - 1),
            Sheet => self.change_layout((self.stack.w, self.stack.h, 1)),
            Detect => self.change_layout(self.detected),
            MirrorX => self.symmetry[0] = !self.symmetry[0],
            MirrorY => self.symmetry[1] = !self.symmetry[1],
            Center => self.pivot = [None; 2],
            Hand => self.choose_tool(super::HAND),
            RedoAlternate => self.history(true),
            Shortcuts | Fullscreen => {}
        }
        Ok(())
    }
}

// Rasterize the program's own font at the logical brush resolution.
fn glyphs(text: &str, height: u32) -> Vec<(i32, i32)> {
    use ab_glyph::{point, Font, FontRef, ScaleFont};
    let font = FontRef::try_from_slice(include_bytes!("../fonts/Jersey10-Regular.ttf")).unwrap();
    let scaled = font.as_scaled(height as f32);
    let mut cursor = 0f32;
    let mut result = Vec::new();
    for ch in text.chars().take(128) {
        let mut g = scaled.scaled_glyph(ch);
        g.position = point(cursor.round(), scaled.ascent().round());
        cursor += scaled.h_advance(g.id);
        if let Some(outline) = font.outline_glyph(g) {
            let min = outline.px_bounds().min;
            outline.draw(|x, y, a| {
                if a >= 0.45 {
                    result.push((min.x as i32 + x as i32, min.y as i32 + y as i32));
                }
            });
        }
    }
    result
}
impl Editor {
    fn insert_text(&mut self, text: &str, points: &[(i32, i32)]) {
        if points.is_empty() {
            return;
        }
        let c = self.cell(self.frame);
        let (w, h) = self.dims(c);
        let dx = points.iter().map(|p| p.0).min().unwrap();
        let dy = points.iter().map(|p| p.1).min().unwrap();
        let mask: HashSet<_> = points
            .iter()
            .map(|&(x, y)| (x - dx, y - dy))
            .filter(|&(x, y)| x < w && y < h)
            .collect();
        self.record(self.stack.clone());
        self.tools.clear();
        self.stack.active += 1;
        self.stack.layers.insert(
            self.stack.active,
            Layer::new(text, vec![0; self.flat.as_raw().len()]),
        );
        for &(x, y) in &mask {
            self.stack.paint_cell(
                c,
                x as u32 * self.step,
                y as u32 * self.step,
                self.step,
                self.ink,
                false,
            );
        }
        self.refresh();
        self.tools.mask = mask.into();
        self.tools.grid = self.step;
        self.tools.active = self.stack.active;
        self.tool = 7;
    }
    pub(super) fn command_dialog(&mut self, ctx: &Context, canvas: &settings::CanvasPrefs) {
        let Some(mut dialog) = self.edit_dialog.take() else {
            return;
        };
        let mut close = false;
        let mut changed = false;
        let response=Modal::new("edit-command".into()).show(ctx,|ui|{
            ui.set_width(354.);
            match &mut dialog{
                Dialog::Outline(effect) => {
                    close = effect.show(ui, self, canvas);
                    changed = effect.changed();
                    return;
                }
                Dialog::Adjustment(adjustment) => {
                    close = adjustment.show(ui, self, canvas);
                    changed = adjustment.changed();
                    return;
                }
                Dialog::Layer { name, opacity } => {
                    ui.heading(tr("Propiedades de la capa"));
                    ui.label(tr("Nombre"));
                    let field = pixel::primary_field(ui, TextEdit::singleline(name).desired_width(f32::INFINITY));
                    crate::pixel::slider(ui, opacity, 0., 100., tr("Opacidad"), "%");
                    let alpha = (*opacity * 2.55).round() as u8;
                    let layer = &self.stack.layers[self.stack.active];
                    changed = name.trim() != layer.name || layer.opacity != alpha;
                    let valid = !name.trim().is_empty();
                    let enter = field.lost_focus() && ui.input(|i|i.key_pressed(eframe::egui::Key::Enter));
                    ui.horizontal(|ui| {
                        if ui.add_enabled(valid, Button::new(tr("Aplicar"))).clicked() || (valid && enter) {
                            if changed {
                                self.record(self.stack.clone());
                                let l = &mut self.stack.layers[self.stack.active];
                                l.name = name.trim().to_owned();
                                l.opacity = alpha;
                                self.refresh();
                            }
                            close = true;
                        }
                        close |= ui.button(tr("Cancelar")).clicked();
                    });
                    return;
                }
                Dialog::History=>{
                    close |= pixel::dialog_title(ui,tr("Historial de deshacer"));
                    let current=self.undo.len();
                    let count=current+self.redo.len();
                    let mut target=current;
                    ScrollArea::vertical().max_height(300.).show(ui,|ui|{
                        let states = self.redo.iter().map(|s| (&s.stack, s.mask.len()))
                            .chain([(&self.stack, self.tools.mask.len())])
                            .chain(self.undo.iter().rev().map(|s| (&s.stack, s.mask.len())));
                        for (n,(s, cells)) in (0..=count).rev().zip(states){
                            let label=if n==0{tr("Inicio del historial").into()}else if cells > 0 {
                                format!("{}  ·  {}  ·  {} ({})", n, s.layers[s.active].name,tr("Selección"), cells)
                            }else{format!("{}  ·  {}  ·  {} × {}",n,s.layers[s.active].name,s.w,s.h)};
                            if ui.selectable_label(current==n,label).clicked(){target=n;}
                        }
                    });
                    if target!=current{
                        for _ in 0..target.abs_diff(current){self.history(target>current);}
                        close=true;
                    }
                    ui.label(format!("{current} / {count}"));
                }
                Dialog::Color{from,to}=>{
                    close |= pixel::dialog_title(ui,tr("Reemplazar color"));
                    ui.horizontal(|ui|{
                        ui.label(tr("De"));
                        pixel::color_button(ui, from);
                        ui.label(tr("A"));
                        pixel::color_button(ui, to);
                    });
                    ui.label(tr("Busca el color exacto, incluido el alfa, en la capa y el fotograma actuales."));
                    changed=*from!=self.ink || *to!=self.secondary;
                    if ui.add_enabled(from!=to,Button::new(tr("Reemplazar"))).clicked(){
                        self.filter_pixels(|px|if px==*from{*to}else{px});
                        close=true;
                    }
                }
                Dialog::Text{value,height}=>{
                    close |= pixel::dialog_title(ui,tr("Insertar texto"));
                    pixel::primary_field(ui, TextEdit::singleline(value).char_limit(128).hint_text(tr("Texto")));
                    ui.add(DragValue::new(height).range(5..=96).prefix(format!("{}  ",tr("Tamaño"))));
                    let points=glyphs(value,*height);
                    let (w,h)=self.dims(self.cell(self.frame));
                    let width=points.iter().map(|p|p.0).max().unwrap_or(0)-points.iter().map(|p|p.0).min().unwrap_or(0)+1;
                    let rows=points.iter().map(|p|p.1).max().unwrap_or(0)-points.iter().map(|p|p.1).min().unwrap_or(0)+1;
                    ui.label(tr("Se creará una capa con el color principal. Puedes mover el texto después de insertarlo."));
                    if width>w||rows>h{ui.label(tr("Se recortará el texto que sobresalga del fotograma."));}
                    changed=!value.is_empty()||*height!=10;
                    if ui.add_enabled(!points.is_empty()&&self.ink[3]>0,Button::new(tr("Insertar"))).clicked(){
                        self.insert_text(value,&points);
                        close=true;
                    }
                }
            }

        });
        if !close && !(!changed && !response.any_popup_open && response.should_close()) {
            self.edit_dialog = Some(dialog);
        } else if !close && matches!(dialog, Dialog::Outline(_)) {
            self.restore_outline_preview();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::Library;
    use crate::model::Stack;
    use crate::RgbaImage;
    fn editor() -> Editor {
        let ctx = Context::default();
        let temp = std::env::temp_dir().join(format!("ts-commands-{}", std::process::id()));
        let l = Library::new(
            temp.join("pack"),
            temp.join("source"),
            temp.join("data"),
            ctx.clone(),
        );
        let mut e = Editor::open(&l, ICON.into(), &ctx).unwrap();
        e.key = "test.xnb".into();
        e.stack = Stack::new(RgbaImage::new(16, 32));
        e.layout = (16, 16, 2);
        e.frame = 1;
        e.refresh();
        e
    }
    #[test]
    fn visible_copy_respects_mask_and_pastes_to_current_layer() -> Result<()> {
        let mut e = editor();
        e.stack.block(0, 16, 2, [220, 0, 0, 255], false);
        e.stack.block(2, 16, 2, [220, 0, 0, 255], false);
        e.run_command(NewLayer)?;
        e.stack.block(4, 16, 2, [0, 220, 0, 255], false);
        e.run_command(NewLayer)?;
        e.stack.block(0, 16, 2, [0, 0, 220, 255], false);
        e.stack.layers[2].visible = false;
        e.stack.active = 1;
        e.refresh();
        e.set_selection([(0, 0), (2, 0)].into_iter().collect());
        e.run_command(Merged)?;
        e.switch(0);
        e.paste_cells()?;
        assert_eq!(e.stack.layers.len(), 3);
        assert_eq!(e.stack.active, 1);
        assert_eq!(e.flat[(0, 0)].0, [220, 0, 0, 255]);
        assert_eq!(e.flat[(2, 0)].0, [0; 4]);
        assert_eq!(e.flat[(4, 0)].0, [0, 220, 0, 255]);
        Ok(())
    }
    #[test]
    fn matching_color_is_exact_and_limited_to_the_active_frame() -> Result<()> {
        let mut e = editor();
        e.ink = [123, 45, 67, 192];
        e.stack.block(2, 2, 2, e.ink, false);
        e.stack.block(4, 20, 2, e.ink, false);
        e.stack.block(8, 20, 2, [123, 45, 67, 255], false);
        e.stack.block(10, 24, 2, e.ink, false);
        e.run_command(SelectColor)?;
        assert_eq!(*e.tools.mask, HashSet::from([(2, 2), (5, 4)]));
        e.history(false);
        assert!(e.tools.mask.is_empty());
        Ok(())
    }
    #[test]
    fn actions_preserve_frames_and_undo() -> Result<()> {
        let mut e = editor();
        std::sync::Arc::make_mut(&mut e.tools.mask).insert((1, 2));
        e.ink = [16, 32, 48, 255];
        e.run_command(Fill)?;
        assert_eq!(e.flat.pixels().filter(|p| p.0 == e.ink).count(), 4);
        e.run_command(Right)?;
        assert_eq!(e.flat[(4, 20)].0, e.ink);
        assert_eq!(e.flat[(2, 20)].0, [0; 4]);
        e.run_command(Cut)?;
        assert!(e.flat.pixels().all(|p| p[3] == 0));
        e.run_command(PasteLayer)?;
        assert_eq!(e.stack.layers.len(), 2);
        assert_eq!(e.flat[(4, 20)].0, e.ink);
        e.run_command(Negative)?;
        assert_eq!(e.flat[(4, 20)].0, [239, 223, 207, 255]);
        e.run_command(NewLayer)?;
        e.run_command(Merged)?;
        e.paste_cells()?;
        assert_eq!(e.stack.layers[2].bytes[(20 * 16 + 4) * 4], 239);
        e.run_command(Lock)?;
        assert!(!e.can_run(Fill));
        e.history(false);
        assert!(e.can_run(Fill));
        e.run_command(SelectAll)?;
        e.run_command(FlipH)?;
        assert_eq!(e.flat[(10, 20)].0, [239, 223, 207, 255]);
        e.run_command(SelectOpaque)?;
        assert_eq!(e.tools.mask.len(), 1);
        e.run_command(Brush)?;
        assert_eq!(e.brushes.points(0), &[(0, 0)]);
        let points = glyphs("A", 8);
        assert!(!points.is_empty());
        e.insert_text("A", &points);
        assert_eq!(e.stack.layers.len(), 4);
        assert!(e.flat.rows().take(16).flatten().all(|p| p[3] == 0));
        Ok(())
    }
    #[test]
    fn off_center_reflections() {
        let mut e = editor();
        e.symmetry = [true, true];
        e.pivot = [Some(12), Some(20)];
        let c = e.cell(1);
        assert_eq!(
            e.reflections(c, (1, 3)).collect::<Vec<_>>(),
            vec![(1, 3), (4, 3), (1, 6), (4, 6)]
        );
        assert_eq!(e.reflections(c, (7, 0)).collect::<Vec<_>>(), vec![(7, 0)]);
        e.tool = 8;
        e.gesture(c, (1, 3), false);
        e.finish_gesture(c);
        assert_eq!(e.flat.pixels().filter(|p| p[3] > 0).count(), 16);
        e.run_command(Center).unwrap();
        assert_eq!(e.pivot, [None; 2]);
        assert_eq!(e.symmetry, [true, true]);
    }
}
