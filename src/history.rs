use super::*;
use std::sync::Arc;
use tools::Mask;

// Layers and committed selections are shared until the next edit. Cursor
// previews, drag paths and the clipboard do not belong to a history step.
pub(super) struct Snapshot {
    pub(super) stack: Stack,
    pub(super) mask: Arc<Mask>,
    under: Option<Stack>,
    paste: Option<tools::transform::Floating>,
    frame: u32,
    layout: (u32, u32, u32),
    step: u32,
}

impl Editor {
    fn snapshot(&self, stack: Stack) -> Snapshot {
        Snapshot {
            stack,
            mask: self.tools.mask.clone(),
            under: self.tools.under.clone(),
            paste: self.tools.paste.clone(),
            frame: self.frame,
            layout: self.layout,
            // During a grid change the existing mask is still in the old units.
            step: if !self.tools.mask.is_empty() && self.tools.grid != 0 {
                self.tools.grid
            } else {
                self.step
            },
        }
    }

    pub(super) fn record(&mut self, old: Stack) {
        self.pencil.reset();
        self.redo.clear();
        self.undo.push(self.snapshot(old));
        let cap = (96_000_000 / self.flat.as_raw().len()).clamp(1, 80);
        if self.undo.len() > cap {
            self.undo.drain(..self.undo.len() - cap);
        }
    }

    pub(super) fn set_selection(&mut self, mask: Mask) {
        if mask == *self.tools.mask {
            return;
        }
        self.record(self.stack.clone());
        self.tools.clear();
        self.tools.grid = self.step;
        self.tools.active = self.stack.active;
        self.tools.mask = Arc::new(mask);
    }

    pub(super) fn clear_selection(&mut self) {
        if !self.tools.mask.is_empty() || self.tools.paste.is_some() {
            self.record(self.stack.clone());
        }
        self.tools.clear();
    }

    pub(super) fn history(&mut self, redo: bool) {
        let from = if redo { &mut self.redo } else { &mut self.undo };
        let Some(target) = from.pop() else { return };
        self.pencil.reset();
        let current = self.snapshot(self.stack.clone());
        let to = if redo { &mut self.undo } else { &mut self.redo };
        to.push(current);

        let selection_changed = !self.tools.mask.is_empty()
            || !target.mask.is_empty()
            || target.paste.is_some()
            || self.tools.paste.is_some();
        self.tools.clear();
        self.last = None;
        self.play = false;
        self.compare = false;
        if self.stack != target.stack {
            self.stack = target.stack;
            self.refresh();
        }
        if self.layout != target.layout && selection_changed {
            self.change_layout(target.layout);
        }
        if self.layout == target.layout {
            self.frame = target.frame;
        }
        if selection_changed {
            self.step = target.step;
        }
        if !target.mask.is_empty() || target.paste.is_some() {
            self.tools.mask = target.mask;
            self.tools.under = target.under;
            self.tools.paste = target.paste;
        }
        self.tools.grid = self.step;
        self.tools.active = self.stack.active;
    }
}

#[test]
fn selection_history_preserves_pixels_grid_and_frame() -> Result<()> {
    let ctx = Context::default();
    let root = std::env::temp_dir().join(format!("ts-masks-{}", std::process::id()));
    let lib = Library::new(
        root.join("pack"),
        root.join("src"),
        root.join("data"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
    e.key = "sheet.xnb".into();
    e.stack = Stack::new(RgbaImage::new(16, 32));
    e.saved_stack = e.stack.clone();
    e.layout = (16, 16, 2);
    e.refresh();
    e.switch(1);
    let c = e.cell(1);
    e.tool = 4;
    e.gesture(c, (1, 2), false);
    e.gesture(c, (2, 3), false);
    assert!(e.undo.is_empty());
    e.finish_gesture(c);
    let first = e.tools.mask.clone();
    assert_eq!(first.len(), 4);
    e.set_selection((*first).clone());
    assert_eq!(e.undo.len(), 1);
    e.tools.mode = SelectionMode::Add;
    e.gesture(c, (5, 5), false);
    e.finish_gesture(c);
    let second = e.tools.mask.clone();
    assert_eq!(second.len(), 5);
    e.history(false);
    assert_eq!(e.tools.mask, first);
    e.history(false);
    assert!(e.tools.mask.is_empty());
    e.history(true);
    e.history(true);
    assert_eq!(e.tools.mask, second);
    assert!(!e.dirty);
    e.run_command(EditCommand::InvertMask)?;
    assert_eq!(e.tools.mask.len(), 59);
    e.history(false);
    e.run_command(EditCommand::Right)?;
    assert!(e.redo.is_empty());
    assert_ne!(e.tools.mask, second);
    assert!(!e.dirty);
    e.history(false);
    assert_eq!(e.tools.mask, second);
    e.run_command(EditCommand::Fill)?;
    assert_eq!(e.flat.pixels().filter(|p| p[3] != 0).count(), 20);
    e.clear_selection();
    e.history(false);
    assert!(e.dirty);
    assert_eq!(e.tools.mask, second);
    e.history(false);
    assert!(!e.dirty);
    assert_eq!(e.tools.mask, second);
    e.history(true);
    assert!(e.dirty);
    e.switch(0);
    e.step = 1;
    e.history(false);
    assert_eq!(e.frame, 1);
    assert_eq!(e.step, 2);
    assert_eq!(e.tools.mask, second);
    e.history(true);
    assert_eq!(e.frame, 0);
    assert_eq!(e.step, 1);
    assert!(e.tools.mask.is_empty());
    e.run_command(EditCommand::NewLayer)?;
    e.saved_stack = e.stack.clone();
    e.refresh();
    e.run_command(EditCommand::SelectAll)?;
    e.stack.active = 0;
    e.history(false);
    e.history(true);
    assert!(!e.dirty);
    Ok(())
}
