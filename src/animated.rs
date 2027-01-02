use super::*;

// Keep frame information independent of the virtualized thumbnail cache.
#[derive(Default)]
pub(super) struct Animated {
    pub enabled: bool,
    known: Vec<Option<bool>>,
    results: Vec<usize>,
    pending: Option<mpsc::Receiver<Vec<(usize, bool)>>>,
    remaining: usize,
    dirty: bool,
}
impl Animated {
    pub fn scanning(&self) -> bool {
        self.remaining > 0
    }
    pub fn cancel(&mut self) {
        self.pending = None;
        self.remaining = 0;
        self.dirty = true;
    }
    pub fn matches<'a>(
        &'a mut self,
        ui: &mut Ui,
        keys: &Arc<[PathBuf]>,
        visible: &'a [usize],
        source: &Path,
        dir: &Path,
    ) -> &'a [usize] {
        if !self.enabled {
            self.cancel();
            return visible;
        }
        self.known.resize(keys.len(), None);
        if let Some(rx) = &self.pending {
            while let Ok(batch) = rx.try_recv() {
                self.remaining -= batch.len();
                for (i, animated) in batch {
                    self.known[i] = Some(animated);
                }
                self.dirty = true;
            }
            if self.remaining == 0 {
                self.pending = None;
            }
        }
        if self.dirty {
            self.results.clear();
            self.results.extend(
                visible
                    .iter()
                    .copied()
                    .filter(|&i| self.known[i] == Some(true)),
            );
            self.dirty = false;
            if self.pending.is_none() {
                let todo: Vec<_> = visible
                    .iter()
                    .copied()
                    .filter(|&i| self.known[i].is_none())
                    .collect();
                self.remaining = todo.len();
                if !todo.is_empty() {
                    let keys = keys.clone();
                    let source = source.to_owned();
                    let dir = dir.to_owned();
                    let ctx = ui.ctx().clone();
                    let (tx, rx) = mpsc::channel();
                    self.pending = Some(rx);
                    std::thread::spawn(move || {
                        for chunk in todo.chunks(96) {
                            let batch = chunk
                                .iter()
                                .map(|&i| {
                                    let key = &keys[i];
                                    let animated = xnb::read(&source.join(key)).is_ok_and(|img| {
                                        let s = frames::Sheet::detect(key, &img);
                                        frames::resolve(key, &img, s.as_ref()).2 > 1
                                            || (key == Path::new("Tiles_564.xnb")
                                                && frames::Companion::load(
                                                    key,
                                                    &source,
                                                    &dir,
                                                    img.dimensions(),
                                                )
                                                .is_some())
                                    });
                                    (i, animated)
                                })
                                .collect();
                            if tx.send(batch).is_err() {
                                break;
                            }
                            ctx.request_repaint();
                        }
                    });
                }
            }
        }
        if self.remaining > 0 {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!(
                    "{}  {} / {}",
                    tr("Analizando animaciones"),
                    visible.len() - self.remaining,
                    visible.len()
                ));
            });
        }
        &self.results
    }
}

#[test]
fn combined_filters_preserve_search_and_favorites() {
    let ctx = Context::default();
    let tmp = tempfile::tempdir().unwrap();
    let mut lib = Library::new(
        tmp.path().join("pack"),
        PathBuf::new(),
        tmp.path().join("state"),
        ctx.clone(),
    );
    lib.all = vec![
        "Tiles_326.xnb".into(),
        "Tiles_327.xnb".into(),
        "NPC_3.xnb".into(),
        "Tiles_328.xnb".into(),
    ]
    .into();
    lib.animated.known = vec![Some(true), Some(false), Some(true), Some(true)];
    lib.animated.enabled = true;
    lib.only = false;
    lib.index.filter = atlas::Filter::Group("Bloques");
    lib.query = "Tiles".into();
    let check = |lib: &mut Library, expected: &[usize]| {
        lib.update_visible();
        let _ = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                let results =
                    lib.animated
                        .matches(ui, &lib.all, &lib.visible, &lib.source, &lib.dir);
                assert_eq!(results, expected);
            });
        });
    };
    check(&mut lib, &[0, 3]);
    lib.query = "326".into();
    check(&mut lib, &[0]);
    lib.query = "Tiles_327".into();
    check(&mut lib, &[]);
    lib.animated.enabled = false;
    check(&mut lib, &[1]);
    lib.animated.enabled = true;
    lib.only = true;
    lib.query.clear();
    lib.favorites.insert("Tiles_328.xnb".into());
    check(&mut lib, &[3]);
}
