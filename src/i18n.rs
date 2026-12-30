use eframe::egui::{self, Ui};
use serde::{Deserialize, Serialize};
use std::{cell::Cell, collections::HashMap, sync::OnceLock};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    Spanish,
    #[default]
    English,
    Chinese,
    Hindi,
    Arabic,
    French,
    Bengali,
    Portuguese,
}
use Language::*;
const LANGUAGES: [(Language, &str); 8] = [
    (English, "English"),
    (Chinese, "简体中文"),
    (Hindi, "हिन्दी"),
    (Spanish, "Español"),
    (Arabic, "العربية"),
    (French, "Français"),
    (Bengali, "বাংলা"),
    (Portuguese, "Português"),
];
thread_local! {
    static CURRENT:Cell<Language> = const {Cell::new(if cfg!(test) {Spanish} else {English})};
}
pub fn game_language() -> usize {
    match CURRENT.get() {
        Spanish => 1,
        French => 2,
        Portuguese => 3,
        Chinese => 4,
        _ => 0,
    }
}
impl Language {
    pub fn activate(self) {
        CURRENT.set(self)
    }
}

const STRINGS: &str = include_str!("../locales/ui.txt");
type Catalog = HashMap<String, [String; 8]>;
fn catalog() -> &'static Catalog {
    static TABLE: OnceLock<Catalog> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut map = HashMap::new();
        for line in STRINGS.lines() {
            let line = line.replace(r"\n", "\n");
            let mut fields = line.split('|');
            let row: [String; 8] =
                std::array::from_fn(|_| display(fields.next().expect("Incomplete translation")));
            for suffix in ["", "…"] {
                map.insert(
                    format!("{}{suffix}", row[0]),
                    row.each_ref().map(|s| format!("{s}{suffix}")),
                );
            }
            if matches!(
                row[0].as_str(),
                "Mis proyectos" | "Papelera" | "Capas" | "Vista previa" | "Línea de tiempo"
            ) {
                map.insert(row[0].to_uppercase(), row.map(|s| s.to_uppercase()));
            }
        }
        map
    })
}
/// The native Windows file picker needs ordinary Unicode, not the custom UI face.
pub fn native(key: &str) -> &str {
    STRINGS
        .lines()
        .find_map(|line| {
            let (first, _) = line.split_once('|')?;
            (key == first)
                .then(|| line.split('|').nth(CURRENT.get() as usize))
                .flatten()
        })
        .unwrap_or(key)
}
/// Generated names are persistent Unicode. Prefer English for scripts whose
/// glyphs are composed only for static labels in this renderer.
pub fn name(key: &'static str) -> &'static str {
    if matches!(CURRENT.get(), Hindi | Arabic | Bengali) {
        return &catalog()[key][English as usize];
    }
    native(key)
}
pub fn tr(key: &str) -> &str {
    catalog()
        .get(key)
        .map(|row| row[CURRENT.get() as usize].as_str())
        .unwrap_or(key)
}
pub fn insert(key: &str, value: impl std::fmt::Display) -> String {
    tr(key).replacen("{}", &value.to_string(), 1)
}

pub fn insert_two(
    key: &str,
    first: impl std::fmt::Display,
    second: impl std::fmt::Display,
) -> String {
    let text = tr(key);
    let mut parts = text.split("{}");
    let (a, b, c) = (
        parts.next().unwrap(),
        parts.next().unwrap(),
        parts.next().unwrap(),
    );
    if CURRENT.get() == Arabic {
        format!("{a}{second}{b}{first}{c}")
    } else {
        format!("{a}{first}{b}{second}{c}")
    }
}
// Map complete shaped words to glyphs in the subset produced by build_scripts.py.
// Keep names, paths and user-entered data outside this conversion.
fn display(source: &str) -> String {
    static WORDS: OnceLock<HashMap<&str, char>> = OnceLock::new();
    let words = WORDS.get_or_init(|| {
        include_str!("../fonts/words.txt")
            .lines()
            .enumerate()
            .map(|(i, s)| (s, char::from_u32(0xe000 + i as u32).unwrap()))
            .collect()
    });
    let script = |c: char| matches!(c,'\u{600}'..='\u{6ff}'|'\u{900}'..='\u{9ff}');
    let mut rendered = String::new();
    let mut rest = source;
    while let Some(start) = rest.find(script) {
        rendered.push_str(&rest[..start]);
        rest = &rest[start..];
        let block = rest.chars().next().unwrap() as u32 / 128;
        let end = rest.find(|c| c as u32 / 128 != block).unwrap_or(rest.len());
        rendered.push(
            *words
                .get(&rest[..end])
                .unwrap_or_else(|| panic!("missing shaped glyph {:?} in {}", &rest[..end], source)),
        );
        rest = &rest[end..];
    }
    rendered.push_str(rest);
    if source.contains(|c| matches!(c, '\u{600}'..='\u{6ff}')) {
        return rendered
            .lines()
            .map(|line| line.split(' ').rev().collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
            .join("\n");
    }
    rendered
}
pub fn picker(ui: &mut Ui, language: &mut Language) {
    ui.add_space(8.);
    ui.columns(2, |columns| {
        for (i, (choice, name)) in LANGUAGES.into_iter().enumerate() {
            let col = &mut columns[i % 2];
            if col
                .add_sized(
                    [col.available_width(), 38.],
                    egui::Button::new(display(name)).selected(*language == choice),
                )
                .clicked()
            {
                *language = choice;
                col.ctx().request_repaint();
            }
        }
    });
    ui.add_space(10.);
    ui.collapsing("TerraSprite · SIL OFL 1.1 / MIT", |ui| {
        for (name, license) in [
            ("Noto Sans SC", include_str!("../fonts/NotoSansSC-OFL.txt")),
            (
                "Noto Sans Arabic",
                include_str!("../fonts/NotoSansArabic-OFL.txt"),
            ),
            (
                "Noto Sans Bengali",
                include_str!("../fonts/NotoSansBengali-OFL.txt"),
            ),
            (
                "Noto Sans Devanagari",
                include_str!("../fonts/NotoSansDevanagari-OFL.txt"),
            ),
            ("Jersey 10", include_str!("../fonts/Jersey10-OFL.txt")),
            (
                "Pixelarticons",
                include_str!("../PIXELARTICONS-LICENSE.txt"),
            ),
        ] {
            ui.collapsing(name, |ui| ui.label(license));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translations_and_fonts() {
        use ab_glyph::{Font, FontRef};
        let scripts =
            FontRef::try_from_slice(include_bytes!("../fonts/TerraSpriteScripts.ttf")).unwrap();
        let latin = FontRef::try_from_slice(crate::pixel::FONT).unwrap();
        let mut keys = std::collections::HashSet::new();
        for line in STRINGS.lines() {
            let line = line.replace(r"\n", "\n");
            let fields: Vec<_> = line.split('|').collect();
            assert_eq!(fields.len(), 8, "{line}");
            assert!(keys.insert(fields[0].to_owned()), "{line}");
            for text in &fields {
                assert!(!text.trim().is_empty());
                assert_eq!(
                    text.matches("{}").count(),
                    fields[0].matches("{}").count(),
                    "{text}"
                );
                for c in display(text).chars().filter(|c| !c.is_whitespace()) {
                    assert!(
                        latin.glyph_id(c).0 != 0 || scripts.glyph_id(c).0 != 0,
                        "{c:?} in {text}"
                    );
                }
            }
        }
        for key in crate::settings::LABELS
            .iter()
            .copied()
            .chain(crate::editor::EXTRA.iter().map(|t| t.1))
        {
            assert!(catalog().contains_key(key), "{key}");
        }
    }
    #[test]
    fn old_preferences_are_english_and_language_round_trips() {
        let mut settings: crate::Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings.language, English);
        for (language, name) in LANGUAGES {
            assert!(!display(name).is_empty());
            settings.language = language;
            let data = serde_json::to_string(&settings).unwrap();
            let loaded: crate::Settings = serde_json::from_str(&data).unwrap();
            assert_eq!(loaded.language, language);
            loaded.language.activate();
            assert_eq!(tr("Idioma"), display(native("Idioma")));
        }
        Spanish.activate();
    }
}
