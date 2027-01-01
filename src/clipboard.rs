use super::*;
use anyhow::Context as _;
use std::sync::Arc;
use tools::Mask;

// The OS gets a tightly cropped RGBA image. Within this session retain the exact
// selection (including selected transparent pixels) until the OS clipboard changes.
struct Contents {
    image: Arc<RgbaImage>,
    document: Option<Arc<()>>,
    origin: (u32, u32),
    mask: Arc<Mask>,
    external: bool,
}

pub(super) struct Clipboard(Context, Arc<()>);

#[cfg(windows)]
fn sequence() -> u32 {
    // This Win32 query doesn't open or read the clipboard.
    unsafe { windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber() }
}
#[cfg(not(windows))]
fn sequence() -> u32 {
    0
}

#[cfg(windows)]
fn has_image() -> bool {
    use windows_sys::Win32::System::DataExchange::{
        IsClipboardFormatAvailable, RegisterClipboardFormatA,
    };
    static PNG: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    // PNG is a null-terminated static byte string. Arboard also accepts CF_DIBV5.
    unsafe {
        let png = *PNG.get_or_init(|| RegisterClipboardFormatA(c"PNG".as_ptr().cast()));
        IsClipboardFormatAvailable(17) != 0 || (png != 0 && IsClipboardFormatAvailable(png) != 0)
    }
}
#[cfg(not(windows))]
fn has_image() -> bool {
    true
}

impl Clipboard {
    pub(super) fn new(ctx: &Context) -> Self {
        Self(ctx.clone(), Arc::new(()))
    }
    fn cached(&self) -> Option<Arc<Contents>> {
        let (seq, clip) = self
            .0
            .data(|d| d.get_temp::<(u32, Arc<Contents>)>(Id::new("sprite-clipboard")))?;
        (cfg!(test) || seq == sequence()).then_some(clip)
    }
    pub(super) fn available(&self) -> bool {
        self.cached().is_some() || (!cfg!(test) && has_image())
    }
    fn publish(&self, contents: Contents) -> Result<()> {
        if !cfg!(test) {
            let img = &contents.image;
            arboard::Clipboard::new()?
                .set_image(arboard::ImageData {
                    width: img.width() as usize,
                    height: img.height() as usize,
                    bytes: std::borrow::Cow::Borrowed(img.as_raw()),
                })
                .context(tr("No se pudo copiar la imagen al portapapeles de Windows"))?;
        }
        let seq = sequence();
        self.0
            .data_mut(|d| d.insert_temp(Id::new("sprite-clipboard"), (seq, Arc::new(contents))));
        Ok(())
    }
    fn read(&self) -> Result<Arc<Contents>> {
        if let Some(clip) = self.cached() {
            return Ok(clip);
        }
        anyhow::ensure!(!cfg!(test), tr("No se ha copiado ninguna imagen."));
        let image = arboard::Clipboard::new()?
            .get_image()
            .context(tr("No se pudo leer la imagen del portapapeles"))?;
        let image = RgbaImage::from_raw(
            image.width.try_into()?,
            image.height.try_into()?,
            image.bytes.into_owned(),
        )
        .context(tr("Tamaño de imagen incorrecto"))?;
        Ok(Arc::new(Contents {
            image: Arc::new(image),
            document: None,
            origin: (0, 0),
            mask: Default::default(),
            external: true,
        }))
    }
}

impl Editor {
    pub(super) fn selection_image(&self, merged: bool) -> (RgbaImage, (u32, u32)) {
        let cell = self.cell(self.frame);
        let s = self.step;
        let mask = &self.tools.mask;
        let mut start = (0, 0);
        let mut end = (cell.w, cell.h);
        if !mask.is_empty() {
            start = end;
            end = (0, 0);
            for &(x, y) in mask.iter() {
                let (x, y) = (x as u32 * s, y as u32 * s);
                start.0 = start.0.min(x);
                start.1 = start.1.min(y);
                end.0 = end.0.max(x + s).min(cell.w);
                end.1 = end.1.max(y + s).min(cell.h);
            }
        }
        let source = if self.compare {
            self.original_pixels.as_raw()
        } else if merged {
            self.flat.as_raw()
        } else {
            &self.stack.layers[self.stack.active].bytes
        };
        let img = RgbaImage::from_fn(end.0 - start.0, end.1 - start.1, |x, y| {
            let (u, v) = (start.0 + x, start.1 + y);
            if !self.tools.allows(u / s, v / s) {
                return image::Rgba([0; 4]);
            }
            let i = (((cell.y + v) * self.stack.w + cell.x + u) * 4) as usize;
            image::Rgba(source[i..i + 4].try_into().unwrap())
        });
        (img, start)
    }
    pub(super) fn copy_cells(&self) -> Result<()> {
        self.copy_source(false)
    }
    pub(super) fn copy_source(&self, merged: bool) -> Result<()> {
        let (image, origin) = self.selection_image(merged);
        self.clipboard.publish(Contents {
            image: Arc::new(image),
            document: Some(self.clipboard.1.clone()),
            origin,
            mask: self.tools.mask.clone(),
            external: false,
        })
    }
    pub(super) fn paste_cells(&mut self) -> Result<()> {
        self.paste_into(false)
    }
    pub(super) fn paste_into(&mut self, new_layer: bool) -> Result<()> {
        if !self.available(15) {
            return Ok(());
        }
        let clip = self.clipboard.read()?;
        self.place_image(&clip, new_layer);
        Ok(())
    }
    fn place_image(&mut self, clip: &Contents, new_layer: bool) {
        let c = self.cell(self.frame);
        let s = self.step;
        let (width, height) = clip.image.dimensions();
        let other = clip
            .document
            .as_ref()
            .is_some_and(|source| !Arc::ptr_eq(source, &self.clipboard.1));
        let floating =
            other || clip.external || !clip.mask.is_empty() || (width, height) != (c.w, c.h);
        let paste = tools::transform::Floating::new(
            clip.image.clone(),
            c,
            s,
            if other || width > c.w || height > c.h {
                None
            } else {
                Some(clip.origin)
            },
        );
        let before = self.stack.clone();
        if new_layer {
            self.stack.active += 1;
            self.stack.layers.insert(
                self.stack.active,
                Layer::new(
                    crate::i18n::name("Pegado"),
                    vec![0; self.flat.as_raw().len()],
                ),
            );
        }
        let base = self.stack.clone();
        let mask = paste.draw(&mut self.stack, c, s);
        if (mask.is_empty() && !clip.image.pixels().any(|p| p[3] != 0))
            || (!floating && self.stack == before)
        {
            self.stack = before;
            return;
        }
        self.record(before);
        self.tools.clear();
        self.refresh();
        if floating {
            self.tools.mask = mask.into();
            self.tools.grid = s;
            self.tools.active = self.stack.active;
            self.tools.under = Some(base);
            self.tools.paste = Some(paste);
            self.tool = 7;
        }
    }
}

#[test]
fn selection_across_projects_preserves_holes_alpha_and_undo() -> Result<()> {
    let ctx = Context::default();
    let open = |project: &str, key: &str| {
        let dir = std::env::temp_dir().join(format!("ts-clip-{}-{}", std::process::id(), project));
        let lib = Library::new(
            dir.join("pack"),
            dir.join("source"),
            dir.join("state"),
            ctx.clone(),
        );
        let mut e = Editor::open(&lib, ICON.into(), &ctx).unwrap();
        e.key = key.into();
        e.step = 2;
        e.stack = Stack::new(RgbaImage::new(16, 16));
        e.layout = (16, 16, 1);
        e.refresh();
        e
    };
    let mut from = open("A", "Item_1.xnb");
    let c = from.cell(0);
    let red = [224, 17, 6, 132];
    from.stack.paint_cell(c, 4, 2, 2, red, false);
    from.stack.paint_cell(c, 6, 2, 2, [255; 4], false);
    from.refresh();
    from.set_selection(Mask::from([(2, 1), (4, 1), (4, 2)]));
    from.original_pixels = RgbaImage::from_pixel(16, 16, image::Rgba([5, 6, 7, 255]));
    from.compare = true;
    assert!(from.available(14));
    assert_eq!(from.selection_image(false).0[(0, 0)].0, [5, 6, 7, 255]);
    assert!(!from.available(15));
    from.compare = false;
    from.copy_cells()?;
    let clip = from.clipboard.cached().unwrap();
    assert_eq!(clip.image.dimensions(), (6, 4));
    assert_eq!(clip.image[(0, 0)].0, red);
    assert_eq!(clip.image[(2, 0)].0, [0; 4]);
    drop(from);
    let mut to = open("B", "Tile_5.xnb");
    let green = [1, 240, 4, 255];
    for x in [4, 6, 8] {
        to.stack.paint_cell(c, x, 6, 2, green, false);
    }
    to.refresh();
    let original = to.stack.clone();
    assert!(to.available(15));
    to.paste_cells()?;
    assert_eq!(to.flat[(4, 6)].0, red);
    assert_eq!(to.flat[(6, 6)].0, green);
    assert_eq!(to.flat[(8, 6)].0, green);
    assert_eq!(to.tools.mask.len(), 1);
    to.history(false);
    assert!(to.stack == original);
    to.run_command(EditCommand::PasteLayer)?;
    assert_eq!(to.stack.layers.len(), 2);
    assert_eq!(to.stack.layers[1].bytes[(6 * 16 + 4) * 4 + 3], 132);
    to.history(false);
    assert!(to.stack == original);
    let mut small = open("C", "Small.xnb");
    small.change_layout((6, 4, 8));
    small.paste_cells()?;
    assert_eq!(small.flat[(0, 0)].0, red);
    assert!(small.tools.mask.contains(&(0, 0)));
    let mut external = RgbaImage::new(8, 8);
    external[(6, 2)] = image::Rgba([90, 40, 130, 255]);
    to.place_image(
        &Contents {
            image: Arc::new(external),
            document: None,
            origin: (0, 0),
            mask: Default::default(),
            external: true,
        },
        false,
    );
    assert_eq!(to.flat[(4, 6)].0, green);
    assert_eq!(to.flat[(6, 2)].0, [90, 40, 130, 255]);
    Ok(())
}

#[test]
fn image_only_paste_falls_back_once_on_v_release() {
    use eframe::App as _;
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    app.page = Page::Canvas(0);
    let release = Event::Key {
        key: Key::V,
        physical_key: None,
        pressed: false,
        modifiers: Modifiers::CTRL,
        repeat: false,
    };
    let mut input = RawInput {
        events: vec![release.clone()],
        modifiers: Modifiers::CTRL,
        ..Default::default()
    };
    app.raw_input_hook(&ctx, &mut input);
    assert_eq!(input.events.len(), 2);
    let _ = ctx.run(input, |ctx| {
        assert_eq!(app.prefs.shortcut(ctx, false, true), Some(15))
    });
    let mut input = RawInput {
        events: vec![Event::Paste("texto".into()), release],
        ..Default::default()
    };
    app.raw_input_hook(&ctx, &mut input);
    assert_eq!(input.events.len(), 2);
}
