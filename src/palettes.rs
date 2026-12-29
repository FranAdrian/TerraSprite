use crate::model;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

pub type Color = [u8; 4];

#[derive(Serialize, Deserialize)]
pub struct Palette {
    pub name: String,
    pub colors: Vec<Color>,
}

#[derive(Serialize, Deserialize)]
pub struct Palettes {
    pub items: Vec<Palette>,
    pub active: usize,
}

impl Palettes {
    pub fn load(state: &Path) -> Self {
        if let Some(mut set) = fs::read(state.join("palettes.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(|set| !set.items.is_empty())
        {
            set.active = set.active.min(set.items.len() - 1);
            return set;
        }
        // Older projects have a single RGBA array. Keep that file intact.
        let colors = fs::read(state.join("palette.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_else(|| {
                vec![
                    [255, 255, 255, 255],
                    [28, 27, 45, 255],
                    [108, 89, 183, 255],
                    [121, 180, 255, 255],
                    [83, 222, 180, 255],
                    [228, 239, 118, 255],
                    [255, 186, 94, 255],
                    [247, 106, 130, 255],
                ]
            });
        Self {
            items: vec![Palette {
                name: format!("{} 1", crate::i18n::name("Paleta")),
                colors,
            }],
            active: 0,
        }
    }

    pub fn save(&self, state: &Path) -> Result<()> {
        model::atomic(&state.join("palettes.json"), &serde_json::to_vec(self)?)
    }

    pub fn current(&self) -> &Palette {
        &self.items[self.active]
    }

    pub fn current_mut(&mut self) -> &mut Palette {
        &mut self.items[self.active]
    }

    pub fn available(&self, name: &str, rename: bool) -> bool {
        let key = name.trim().to_lowercase();
        !key.is_empty()
            && !self
                .items
                .iter()
                .enumerate()
                .any(|(idx, p)| !(rename && idx == self.active) && p.name.to_lowercase() == key)
    }

    pub fn suggested(&self, base: &str) -> String {
        if self.available(base, false) {
            return base.into();
        }
        for i in 2.. {
            let candidate = format!("{base} {i}");
            if self.available(&candidate, false) {
                return candidate;
            }
        }
        unreachable!()
    }

    pub fn add(&mut self, name: String, colors: Vec<Color>) {
        self.active = self.items.len();
        self.items.push(Palette { name, colors });
    }

    pub fn duplicate(&mut self) {
        let name = self.suggested(&format!("{} copia", self.current().name));
        self.add(name, self.current().colors.clone());
    }

    pub fn remove(&mut self) {
        self.items.remove(self.active);
        if self.items.is_empty() {
            self.add(format!("{} 1", crate::i18n::name("Paleta")), Vec::new());
        } else {
            self.active = self.active.min(self.items.len() - 1);
        }
    }
}

#[test]
fn legacy_and_project_palettes() -> Result<()> {
    let root = std::env::temp_dir().join(format!("ts-palette-book-{}", std::process::id()));
    let a = root.join("Pack A");
    let b = root.join("Pack B");
    let legacy = [[3, 7, 19, 128u8], [5, 4, 255, 0]];
    let bytes = serde_json::to_vec(&legacy)?;
    model::atomic(&a.join("palette.json"), &bytes)?;
    let mut book = Palettes::load(&a);
    assert_eq!(book.current().colors, legacy);
    assert!(!book.available("  pALeta 1  ", false));
    assert!(book.available("Paleta 1", true));
    assert!(!book.available(" ", true));
    book.duplicate();
    book.current_mut().colors.reverse();
    book.current_mut().name = "Piedra".into();
    book.save(&a)?;
    assert_eq!(fs::read(a.join("palette.json"))?, bytes);
    let mut again = Palettes::load(&a);
    assert_eq!(again.current().name, "Piedra");
    assert_eq!(again.current().colors, [legacy[1], legacy[0]]);
    assert_eq!(again.items[0].colors, legacy);
    assert_eq!(Palettes::load(&b).items.len(), 1);
    again.remove();
    assert_eq!(again.current().colors, legacy);
    again.remove();
    assert!(again.current().colors.is_empty());
    again.save(&a)?;
    assert!(Palettes::load(&a).current().colors.is_empty());
    assert!(root.starts_with(std::env::temp_dir()));
    fs::remove_dir_all(root)?;
    Ok(())
}
