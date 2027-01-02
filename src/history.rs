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
    variant: usize,
    frame: u32,
    layout: (u32, u32, u32),
    step: u32,
}

// Estimate retained allocations once, including shared layers and floating pastes.
#[derive(Default)]
struct Usage {
    seen: std::collections::HashSet<*const ()>,
    bytes: usize,
}
impl Usage {
    fn shared<T>(&mut self, data: &Arc<T>, bytes: usize) {
        if self.seen.insert(Arc::as_ptr(data).cast()) {
            self.bytes += bytes + size_of::<T>() + 2 * size_of::<usize>();
        }
    }
    fn mask(&mut self, mask: &Arc<Mask>) {
        let slots = (mask.capacity() * 8 / 7).next_power_of_two();
        self.shared(mask, slots * (size_of::<(i32, i32)>() + 1));
    }
    fn count(&mut self, state: &Snapshot) {
        self.bytes += size_of::<Snapshot>();
        for stack in std::iter::once(&state.stack).chain(&state.under) {
            self.bytes += stack.layers.capacity() * size_of::<crate::model::Layer>();
            for layer in &stack.layers {
                self.bytes += layer.name.capacity();
                self.shared(&layer.bytes, layer.bytes.capacity());
            }
        }
        self.mask(&state.mask);
        if let Some(paste) = &state.paste {
            self.shared(&paste.image, paste.image.as_raw().capacity());
            if let Some(mask) = &paste.selection {
                self.mask(mask);
            }
        }
    }
}

impl Editor {
    pub fn set_history_limits(&mut self, limits: settings::HistoryLimits) {
        self.limits = limits;
        self.trim_history();
    }
    fn trim_history(&mut self) {
        let mut usage = Usage::default();
        let mut keep = [0, 0];
        // Walk outwards from the current state, keeping both stacks contiguous.
        let stacks = [&self.undo, &self.redo];
        'budget: for depth in 0..self.undo.len().max(self.redo.len()) {
            for (i, stack) in stacks.iter().enumerate() {
                if depth >= stack.len() {
                    continue;
                }
                usage.count(&stack[stack.len() - depth - 1]);
                if keep[0] + keep[1] >= self.limits.steps as usize
                    || usage.bytes > self.limits.mib as usize * 1024 * 1024
                {
                    break 'budget;
                }
                keep[i] += 1;
            }
        }
        self.undo.drain(..self.undo.len() - keep[0]);
        self.redo.drain(..self.redo.len() - keep[1]);
    }

    fn snapshot(&self, stack: Stack) -> Snapshot {
        Snapshot {
            stack,
            mask: self.tools.mask.clone(),
            under: self.tools.under.clone(),
            paste: self.tools.paste.clone(),
            variant: self.variant,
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
        self.trim_history();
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
        self.trim_history();

        let selection_changed = !self.tools.mask.is_empty()
            || !target.mask.is_empty()
            || target.paste.is_some()
            || self.tools.paste.is_some();
        self.tools.clear();
        self.last = None;
        self.play = false;
        self.compare = false;
        if self.sheet.is_some() {
            if self.layout != target.layout {
                self.change_layout(target.layout);
            }
            self.variant = target.variant;
        }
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

#[test]
fn history_budget_counts_shared_layers_once_and_limits_both_stacks() -> Result<()> {
    let ctx = Context::default();
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let lib = Library::new(
        root.join("pack"),
        root.join("src"),
        root.join("data"),
        ctx.clone(),
    );
    let mut e = Editor::open(&lib, ICON.into(), &ctx)?;
    let mut limits = settings::HistoryLimits { steps: 3, mib: 1 };
    e.set_history_limits(limits);
    let mut stack = Stack::new(RgbaImage::new(400, 400));
    for opacity in 1..=5 {
        stack.layers[0].opacity = opacity;
        e.record(stack.clone());
    }
    assert_eq!(e.undo.len(), 3);
    assert_eq!(e.undo[0].stack.layers[0].opacity, 3);
    e.history(false);
    assert_eq!((e.undo.len(), e.redo.len()), (2, 1));
    limits.steps = 2;
    e.set_history_limits(limits);
    assert_eq!((e.undo.len(), e.redo.len()), (1, 1));
    Arc::make_mut(&mut stack.layers[0].bytes)[0] = 1;
    e.record(stack);
    assert_eq!((e.undo.len(), e.redo.len()), (1, 0));
    assert_eq!(e.undo[0].stack.layers[0].bytes[0], 1);
    Ok(())
}

#[test]
fn history_preferences_migrate_and_persist() -> Result<()> {
    let mut prefs: Settings = serde_json::from_str("{}")?;
    assert_eq!((prefs.history.steps, prefs.history.mib), (200, 256));
    prefs.history.steps = 420;
    prefs.history.mib = 1024;
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("settings.json");
    std::fs::write(&path, serde_json::to_vec(&prefs)?)?;
    assert!(Settings::load(&path).history == prefs.history);
    Ok(())
}
