use super::*;

impl model::Stack {
    pub fn resize_canvas(&mut self, w: u32, h: u32, anchor: usize) {
        let dx = (w as i64 - self.w as i64) * (anchor % 3) as i64 / 2;
        let dy = (h as i64 - self.h as i64) * (anchor / 3) as i64 / 2;
        for layer in &mut self.layers {
            let mut buf = vec![0; w as usize * h as usize * 4];
            let length = w.min(self.w) as usize * 4;
            for row in 0..h.min(self.h) as i64 {
                let from = (((row + (-dy).max(0)) * self.w as i64 + (-dx).max(0)) * 4) as usize;
                let to = (((row + dy.max(0)) * w as i64 + dx.max(0)) * 4) as usize;
                buf[to..to + length].copy_from_slice(&layer.bytes[from..from + length]);
            }
            layer.bytes = std::sync::Arc::new(buf);
        }
        self.w = w;
        self.h = h;
    }
}
impl Editor {
    pub fn request_size(&mut self) {
        if self.key == Path::new(ICON) {
            self.resize = Some((self.stack.w, self.stack.h, 4));
        }
    }
    pub fn resizing(&self) -> bool {
        self.resize.is_some()
    }
    pub fn size_dialog(&mut self, ctx: &Context) {
        let Some((mut w, mut h, mut anchor)) = self.resize else {
            return;
        };
        let mut apply = false;
        let mut cancel = ctx.input(|i| i.key_pressed(Key::Escape));
        let modal = Modal::new("canvas-size".into()).show(ctx, |ui| {
            ui.set_width(360.);
            ui.heading(tr("Tamaño del lienzo"));
            ui.label(format!(
                "{}  /  {} × {} px",
                tr("Icono del proyecto"),
                self.stack.w,
                self.stack.h
            ));
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(tr("Ancho"));
                let opening = ui.ctx().read_response(ui.next_auto_id()).is_none();
                let width = ui.add(DragValue::new(&mut w).range(1..=2048).suffix(" px"));
                if opening {
                    pixel::focus_field(&width, w.to_string().len());
                }
                ui.label(tr("Alto"));
                ui.add(DragValue::new(&mut h).range(1..=2048).suffix(" px"));
            });
            ui.label(tr("Anclaje del dibujo"));
            ui.horizontal(|ui| {
                Grid::new("anchor").spacing(vec2(2., 2.)).show(ui, |ui| {
                    for i in 0..9 {
                        let (r, res) = ui.allocate_exact_size(Vec2::splat(32.), Sense::click());
                        if res.clicked() {
                            anchor = i
                        }
                        pixel::bevel(ui.painter(), r, i == anchor, res.hovered());
                        if i == anchor {
                            ui.painter().rect_filled(
                                r.shrink(12.),
                                0.,
                                ui.visuals().extreme_bg_color,
                            );
                        }
                        if i % 3 == 2 {
                            ui.end_row();
                        }
                    }
                });
                ui.vertical(|ui| {
                    ui.label(tr("Conserva la escala de los píxeles en todas las capas."));
                    if w < self.stack.w || h < self.stack.h {
                        ui.colored_label(
                            ui.visuals().hyperlink_color,
                            tr("Se recortará lo que quede fuera del lienzo."),
                        );
                    } else {
                        ui.label(tr("El espacio nuevo será transparente."));
                    }
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                apply = action(ui, tr("Aplicar").into());
                cancel |= ui.button(tr("Cancelar")).clicked();
            });
        });
        cancel |=
            modal.backdrop_response.clicked() && (w, h, anchor) == (self.stack.w, self.stack.h, 4);
        if apply && !cancel && (w, h) != (self.stack.w, self.stack.h) {
            self.record(self.stack.clone());
            self.stack.resize_canvas(w, h, anchor);
            self.refresh();
        }
        self.resize = if apply || cancel {
            None
        } else {
            Some((w, h, anchor))
        };
    }
}
#[test]
fn resize_layers() {
    let mut stack = model::Stack::new(RgbaImage::new(4, 4));
    stack.block(0, 0, 1, [255; 4], false);
    stack.layers.push(model::Layer::new("capa", vec![110; 64]));
    stack.layers[1].visible = false;
    let original = stack.clone();
    stack.resize_canvas(8, 6, 4);
    assert_eq!(stack.composite()[(2, 1)].0, [255; 4]);
    assert_eq!(stack.composite()[(0, 0)].0, [0; 4]);
    stack.resize_canvas(4, 4, 4);
    assert!(stack == original);
    stack.resize_canvas(8, 2, 8);
    assert_eq!(stack.layers[1].bytes.len(), 64);
    assert_eq!(stack.layers[1].bytes[16], 110);
}
