use super::*;
use anyhow::{bail, ensure, Context as _};
use std::collections::HashSet;

use palettes::{Color, Palettes};

#[derive(Clone, Copy)]
pub enum PaletteAction {
    New,
    Rename,
    Duplicate,
    Delete,
    Sort { hue: bool, descending: bool },
    Generate,
    Import,
    Export(&'static str),
}

impl PaletteAction {
    pub fn menu(ui: &mut Ui) -> Option<Self> {
        let mut action = None;
        for (label, command) in [
            (tr("Nueva paleta…"), Self::New),
            (tr("Renombrar paleta…"), Self::Rename),
            (tr("Duplicar paleta"), Self::Duplicate),
            (tr("Eliminar paleta…"), Self::Delete),
        ] {
            if pixel::command_button(
                ui,
                true,
                matches!(command, Self::Delete),
                Button::new(label),
            )
            .clicked()
            {
                action = Some(command);
            }
        }
        ui.separator();
        ui.menu_button(tr("Ordenar colores"), |ui| {
            for (label, hue) in [("HUE", true), (tr("Saturación"), false)] {
                ui.menu_button(label, |ui| {
                    for (text, descending) in [(tr("Ascendente"), false), (tr("Descendente"), true)]
                    {
                        if ui.button(text).clicked() {
                            action = Some(Self::Sort { hue, descending });
                        }
                    }
                });
            }
        });
        if ui
            .button(tr("Generar desde la textura…"))
            .on_hover_text(tr(
                "Todos los fotogramas y capas visibles, incluidos los cambios sin guardar",
            ))
            .clicked()
        {
            action = Some(Self::Generate);
        }
        if ui.button(tr("Importar paleta…")).clicked() {
            action = Some(Self::Import);
        }
        ui.menu_button(tr("Exportar paleta"), |ui| {
            for (ext, label) in [
                ("png", tr("PNG · Tira de colores")),
                ("hex", tr("HEX · Hexadecimal")),
                ("json", "JSON · TerraSprite"),
                ("gpl", tr("GPL · RGB sin alfa")),
            ] {
                if ui.button(label).clicked() {
                    action = Some(Self::Export(ext));
                }
            }
        });
        if action.is_some() {
            ui.close_menu();
        }
        action
    }
}

fn sort_colors(colors: &mut [Color], by_hue: bool, descending: bool) {
    // Use the same HSV conversion as the color editor. Stable ties keep the
    // user's ordering, including swatches that differ only in alpha.
    colors.sort_by_cached_key(|&[r, g, b, _]| {
        let hsv = egui::ecolor::Hsva::from_srgb([r, g, b]);
        let value = if by_hue {
            if hsv.s == 0. {
                2.
            } else {
                hsv.h
            }
        } else {
            hsv.s
        };
        (
            by_hue && hsv.s == 0.,
            if descending {
                !value.to_bits()
            } else {
                value.to_bits()
            },
        )
    });
}

#[test]
fn swatches_sort_stably_with_achromatic_colors_last_by_hue() {
    let red = [255, 0, 0, 100];
    let green = [0, 255, 0, 255];
    let blue = [0, 0, 255, 255];
    let gray = [55, 55, 55, 255];
    let pale = [255, 190, 190, 255];
    let mut colors = [blue, gray, red, green, pale];
    sort_colors(&mut colors, true, true);
    assert_eq!(colors, [blue, green, red, pale, gray]);
    sort_colors(&mut colors, true, false);
    assert_eq!(colors, [red, pale, green, blue, gray]);
    sort_colors(&mut colors, false, false);
    assert_eq!(colors, [gray, pale, red, green, blue]);
    sort_colors(&mut colors, false, true);
    assert_eq!(colors, [red, green, blue, pale, gray]);
}

pub(super) struct Incoming {
    title: &'static str,
    colors: Vec<Color>,
}

pub(super) enum Prompt {
    Name {
        value: String,
        colors: Option<Vec<Color>>,
    },
    Delete,
}

impl Prompt {
    fn name(book: &Palettes, colors: Option<Vec<Color>>) -> Self {
        let value = if colors.is_some() {
            (book.items.len() + 1..)
                .map(|n| format!("{} {n}", i18n::name("Paleta")))
                .find(|name| book.available(name, false))
                .unwrap()
        } else {
            book.current().name.clone()
        };
        Self::Name { value, colors }
    }

    fn show(&mut self, ctx: &Context, book: &mut Palettes) -> (bool, bool) {
        let mut apply = false;
        let mut cancel = false;
        let dialog = Modal::new("manage-palette".into()).show(ctx, |ui| {
            ui.set_width(324.);
            let (button, valid) = match self {
                Self::Delete => {
                    ui.heading(tr("Eliminar paleta"));
                    ui.label(i18n::insert_two(
                        "¿Eliminar «{}» y sus {} colores?",
                        &book.current().name,
                        book.current().colors.len(),
                    ));
                    if book.items.len() == 1 {
                        ui.label(tr("El proyecto quedará con una paleta vacía."));
                    }
                    (tr("Sí, eliminar"), true)
                }
                Self::Name { value, colors } => {
                    let rename = colors.is_none();
                    ui.heading(if rename {
                        tr("Renombrar paleta")
                    } else {
                        tr("Nueva paleta")
                    });
                    pixel::primary_field(
                        ui,
                        TextEdit::singleline(value).desired_width(f32::INFINITY),
                    );
                    let valid = book.available(value, rename);
                    if !valid {
                        ui.label(if value.trim().is_empty() {
                            tr("Escribe un nombre.")
                        } else {
                            tr("Ya existe una paleta con ese nombre.")
                        });
                    }
                    apply = valid && ui.input(|i| i.key_pressed(Key::Enter));
                    (if rename { tr("Guardar") } else { tr("Crear") }, valid)
                }
            };
            ui.horizontal(|ui| {
                apply |= pixel::command_button(
                    ui,
                    valid,
                    matches!(self, Self::Delete),
                    Button::new(button),
                )
                .clicked();
                cancel = ui.button(tr("Cancelar")).clicked();
            });
        });
        if apply {
            match self {
                Self::Delete => book.remove(),
                Self::Name { value, colors, .. } => {
                    let name = value.trim().to_owned();
                    if let Some(colors) = colors.take() {
                        book.add(name, colors);
                    } else {
                        book.current_mut().name = name;
                    }
                }
            }
            ctx.request_repaint();
        }
        (apply, apply || cancel || dialog.should_close())
    }
}

// Preserve scan order for sprites and for palette images made of color blocks.
fn unique(colors: impl Iterator<Item = Color>) -> Vec<Color> {
    let mut seen = HashSet::new();
    colors.filter(|&c| seen.insert(c)).collect()
}

fn texture_colors(image: &RgbaImage) -> Vec<Color> {
    unique(image.pixels().map(|p| p.0).filter(|c| c[3] != 0))
}

fn read_text(text: &str, gpl: bool) -> Result<Vec<Color>> {
    let mut colors = Vec::new();
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    if gpl {
        ensure!(
            lines.next().map(str::trim) == Some("GIMP Palette"),
            tr("Falta la cabecera GIMP Palette.")
        );
    }
    for line in lines.map(str::trim).filter(|s| !s.is_empty()) {
        let mut c = [255; 4];
        if gpl {
            if line.starts_with('#') || line.starts_with("Name:") || line.starts_with("Columns:") {
                continue;
            }
            let mut values = line.split_whitespace();
            for channel in &mut c[..3] {
                *channel = values
                    .next()
                    .context(tr("Falta un canal RGB."))?
                    .parse::<u8>()?;
            }
        } else {
            c = super::palette::parse_hex(line)
                .context(tr("Usa un color RRGGBB o RRGGBBAA por línea."))?;
        }
        colors.push(c);
    }
    Ok(colors)
}

fn load(path: &Path) -> Result<Vec<Color>> {
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    let colors = match ext.as_str() {
        "json" => serde_json::from_slice(&fs::read(path)?)?,
        "hex" | "gpl" => read_text(&fs::read_to_string(path)?, ext == "gpl")?,
        "png" => {
            let img = library::art(path)?;
            let pixels = img.pixels().map(|c| c.0);
            if img.height() == 1 || img.width() == 1 {
                pixels.collect()
            } else {
                unique(pixels)
            }
        }
        _ => bail!(tr("Usa una paleta PNG, HEX, JSON o GPL.")),
    };
    ensure!(!colors.is_empty(), tr("La paleta está vacía."));
    Ok(colors)
}

fn save(path: &Path, colors: &[Color], ext: &str) -> Result<()> {
    ensure!(!colors.is_empty(), tr("La paleta está vacía."));
    let bytes = match ext {
        "json" => serde_json::to_vec_pretty(colors)?,
        "hex" => colors
            .iter()
            .map(|&c| format!("{}\n", &palette::hex(c)[1..]))
            .collect::<String>()
            .into_bytes(),
        "gpl" => {
            let mut text = String::from("GIMP Palette\nName: TerraSprite\nColumns: 8\n#\n");
            for [r, g, b, _] in colors {
                text.push_str(&format!("{r:3} {g:3} {b:3}\n"));
            }
            text.into_bytes()
        }
        "png" => {
            let strip = RgbaImage::from_fn(colors.len().try_into()?, 1, |x, _| {
                image::Rgba(colors[x as usize])
            });
            let mut bytes = std::io::Cursor::new(Vec::new());
            strip.write_to(&mut bytes, image::ImageFormat::Png)?;
            bytes.into_inner()
        }
        _ => bail!(tr("Formato de paleta desconocido.")),
    };
    model::atomic(path, &bytes)
}

impl Editor {
    pub(super) fn palette_dialog(&mut self, ctx: &Context, lib: &mut Library) -> Result<bool> {
        use PaletteAction::*;
        if let Some(mut prompt) = self.palette_prompt.take() {
            let (changed, closed) = prompt.show(ctx, &mut lib.palettes);
            if !closed {
                self.palette_prompt = Some(prompt);
            }
            return Ok(changed);
        }
        if let Some(action) = self.palette_action.take() {
            self.drag_sample = None;
            let (title, colors) = match action {
                Duplicate => {
                    lib.palettes.duplicate();
                    ctx.request_repaint();
                    return Ok(true);
                }
                New | Rename | Delete => {
                    self.palette_prompt = Some(match action {
                        New => Prompt::name(&lib.palettes, Some(Vec::new())),
                        Rename => Prompt::name(&lib.palettes, None),
                        _ => Prompt::Delete,
                    });
                    ctx.request_repaint();
                    return Ok(false);
                }
                Sort { hue, descending } => {
                    sort_colors(&mut lib.palettes.current_mut().colors, hue, descending);
                    ctx.request_repaint();
                    return Ok(true);
                }
                Generate => {
                    let colors = texture_colors(&self.flat);
                    ensure!(
                        !colors.is_empty(),
                        tr("La textura no tiene píxeles visibles.")
                    );
                    (tr("Paleta de la textura"), colors)
                }
                Import => {
                    let Some(path) = rfd::FileDialog::new()
                        .set_title(crate::i18n::native("Importar paleta"))
                        .add_filter(
                            crate::i18n::native("Paletas"),
                            &["png", "hex", "json", "gpl"],
                        )
                        .pick_file()
                    else {
                        return Ok(false);
                    };
                    let colors = load(&path).map_err(|e| {
                        anyhow::anyhow!("{} {e}", tr("No se pudo importar la paleta."))
                    })?;
                    (tr("Importar paleta"), colors)
                }
                Export(ext) => {
                    ensure!(
                        !lib.palettes.current().colors.is_empty(),
                        tr("La paleta está vacía.")
                    );
                    let Some(mut path) = rfd::FileDialog::new()
                        .set_title(crate::i18n::native("Exportar paleta"))
                        .add_filter(ext.to_uppercase(), &[ext])
                        .set_file_name(format!("{}.{ext}", i18n::name("Paleta")))
                        .save_file()
                    else {
                        return Ok(false);
                    };
                    if path.extension().is_none() {
                        path.set_extension(ext);
                    }
                    ensure!(
                        path.extension()
                            .is_some_and(|s| s.eq_ignore_ascii_case(ext)),
                        "{}",
                        i18n::insert("Elige un archivo .{}.", ext)
                    );
                    save(&path, &lib.palettes.current().colors, ext)?;
                    return Ok(false);
                }
            };
            self.incoming = Some(Incoming { title, colors });
        }
        let Some(incoming) = self.incoming.take() else {
            return Ok(false);
        };
        let mut replace = false;
        let mut create = false;
        let mut add = false;
        let mut cancel = false;
        let modal = Modal::new("palette-import".into()).show(ctx, |ui| {
            ui.set_width(460.);
            ui.heading(incoming.title);
            ui.label(format!(
                "{0} {3} · {1} ({2} {3})",
                incoming.colors.len(),
                lib.palettes.current().name,
                lib.palettes.current().colors.len(),
                tr("colores")
            ));
            ui.spacing_mut().item_spacing.y = pixel::UNIT;
            ui.spacing_mut().scroll.floating = false;
            ScrollArea::vertical().max_height(196.).show_rows(
                ui,
                18.,
                incoming.colors.len().div_ceil(18),
                |ui, rows| {
                    for row in rows {
                        let (r, _) = ui.allocate_exact_size(vec2(360., 18.), Sense::hover());
                        for (i, &color) in
                            incoming.colors.iter().skip(row * 18).take(18).enumerate()
                        {
                            let box_rect = Rect::from_min_size(
                                r.min + vec2(i as f32 * (18. + pixel::UNIT), 0.),
                                Vec2::splat(18.),
                            );
                            palette::swatch(ui, box_rect, color);
                        }
                    }
                },
            );
            ui.add_space(10.);
            ui.horizontal_wrapped(|ui| {
                create = ui.button(tr("Nueva paleta…")).clicked();
                add = ui
                    .button(tr("Añadir nuevos"))
                    .on_hover_text(tr("Conservar el orden actual y evitar duplicados"))
                    .clicked();
                replace = ui.button(tr("Reemplazar")).clicked();
                cancel = ui.button(tr("Cancelar")).clicked();
            });
        });
        if create {
            self.palette_prompt = Some(Prompt::name(&lib.palettes, Some(incoming.colors)));
            ctx.request_repaint();
            return Ok(false);
        } else if replace {
            lib.palettes.current_mut().colors = incoming.colors;
        } else if add {
            let mut seen: HashSet<_> = lib.palettes.current().colors.iter().copied().collect();
            lib.palettes
                .current_mut()
                .colors
                .extend(incoming.colors.into_iter().filter(|c| seen.insert(*c)));
        } else {
            if !cancel && !modal.should_close() {
                self.incoming = Some(incoming);
            }
            return Ok(false);
        }
        ctx.request_repaint();
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_formats_roundtrip() -> Result<()> {
        let root = std::env::temp_dir().join(format!("ts-palette-io-{}", std::process::id()));
        let colors = [
            [3, 1, 4, 255],
            [19, 5, 8, 128],
            [7, 99, 240, 0],
            [3, 1, 4, 255],
        ];
        for ext in ["png", "hex", "json", "gpl"] {
            let path = root.join(format!("colors.{ext}"));
            save(&path, &colors, ext)?;
            let mut expected = colors;
            if ext == "gpl" {
                for color in &mut expected {
                    color[3] = 255;
                }
            }
            assert_eq!(load(&path)?, expected);
        }
        assert_eq!(
            read_text("\u{feff}#010203\nff090064", false)?,
            [[1, 2, 3, 255], [255, 9, 0, 100]]
        );
        assert_eq!(
            read_text("GIMP Palette\n# test\n  1  23 255 a color", true)?,
            [[1, 23, 255, 255]]
        );
        assert!(read_text("GIMP Palette\n255 256 0", true).is_err());
        assert!(read_text("aabbcg", false).is_err());
        assert!(load(&root.join("missing.hex")).is_err());
        assert!(root.starts_with(std::env::temp_dir()));
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn texture_palette_uses_visible_layers_and_all_frames() {
        let mut stack = Stack::new(RgbaImage::new(4, 8));
        let c = [50, 110, 85, 255];
        stack.block(0, 0, 2, c, false);
        stack.layers.push(Layer::new("Arriba", vec![0; 4 * 8 * 4]));
        stack.active = 1;
        stack.block(0, 4, 2, [10, 25, 30, 255], false);
        stack.layers[1].opacity = 100;
        assert_eq!(texture_colors(&stack.composite()), [c, [10, 25, 30, 100]]);
        stack.layers[1].visible = false;
        assert_eq!(texture_colors(&stack.composite()), [c]);
    }
}
