use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const LANGS: [&str; 5] = ["en-US", "es-ES", "fr-FR", "pt-BR", "zh-Hans"];
#[derive(Default, Serialize, Deserialize)]
struct Names {
    version: String,
    ids: HashMap<String, String>,
    labels: HashMap<String, [String; 5]>,
}

// Only inspect literal constants and embedded JSON. Never start Terraria or
// resolve its dependencies. Paths are passed as data, never script text.
#[cfg(windows)]
fn extract(exe: &Path) -> Result<Names> {
    use std::os::windows::process::CommandExt;
    let tmp = tempfile::tempdir()?;
    let script = r#"
$ErrorActionPreference='Stop'
$a=[Reflection.Assembly]::ReflectionOnlyLoad([IO.File]::ReadAllBytes($env:TS_GAME))
[Console]::WriteLine($a.GetName().Version.ToString())
$tables=@{Item='ItemID';NPC='NPCID';Projectile='ProjectileID';Tiles='TileID';Buff='BuffID';Wall='WallID';Gore='GoreID';Extra='ExtrasID';Armor_Head='ArmorIDs+Head';Armor='ArmorIDs+Body';Armor_Legs='ArmorIDs+Legs';Wings='ArmorIDs+Wing';Acc_HandsOn='ArmorIDs+HandOn';Acc_HandsOff='ArmorIDs+HandOff';Acc_Shoes='ArmorIDs+Shoe'}
foreach($part in 'Back','Front','Waist','Shield','Neck','Face','Balloon','Beard'){$tables["Acc_$part"]="ArmorIDs+$part"}
foreach($key in $tables.Keys){
 $type=$a.GetType("Terraria.ID."+$tables[$key])
 if(!$type){continue}
 foreach($field in $type.GetFields()){
  if(!$field.IsLiteral -or $field.Name -eq 'Count'){continue}
  $id=$field.GetRawConstantValue()
  if($id -isnot [string] -and $id -ge 0){[Console]::WriteLine($key+'_'+$id+'='+$field.Name)}
 }
}
foreach($lang in $env:TS_LANGS.Split(',')){
 foreach($group in 'Items','NPCs','Projectiles','Game'){
  $resource=$a.GetManifestResourceStream("Terraria.Localization.Content.$lang.$group.json")
  if($resource){
   $file=[IO.File]::Create([IO.Path]::Combine($env:TS_OUT,"$lang.$group"))
   try{$resource.CopyTo($file)}finally{$file.Dispose();$resource.Dispose()}
  }
 }
}
"#;
    let output = Command::new(
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default())
            .join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
    )
    .args([
        "-NoLogo",
        "-NonInteractive",
        "-NoProfile",
        "-Command",
        script,
    ])
    .env("TS_GAME", exe)
    .env("TS_OUT", tmp.path())
    .env("TS_LANGS", LANGS.join(","))
    .creation_flags(0x08000000)
    .output()?;
    anyhow::ensure!(output.status.success(), "Metadata unavailable");
    let out = String::from_utf8(output.stdout)?;
    let mut lines = out.lines();
    let mut names = Names {
        version: lines.next().unwrap_or_default().into(),
        ..Default::default()
    };
    for line in lines {
        if let Some((k, v)) = line.split_once('=') {
            names.ids.insert(k.into(), v.into());
        }
    }
    for (i, lang) in LANGS.iter().enumerate() {
        for file in ["Items", "NPCs", "Projectiles", "Game"] {
            if let Ok(text) = fs::read_to_string(tmp.path().join(format!("{lang}.{file}"))) {
                names.parse(i, &text);
            }
        }
    }
    anyhow::ensure!(
        names.ids.contains_key("Item_1") && names.labels.contains_key("ItemName.IronPickaxe"),
        "Incomplete metadata"
    );
    Ok(names)
}
#[cfg(not(windows))]
fn extract(_: &Path) -> Result<Names> {
    anyhow::bail!("Windows only")
}

impl Names {
    // Localization resources use JSON with comments and trailing commas.
    // Decode just the individual string pairs in the name sections.
    fn parse(&mut self, i: usize, text: &str) {
        let mut section = "";
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('}') {
                section = "";
                continue;
            }
            let Some((k, v)) = line.split_once(':') else {
                continue;
            };
            let k = k.trim().trim_matches('"');
            if matches!(
                k,
                "ItemName" | "NPCName" | "ProjectileName" | "MapObject" | "BuffName"
            ) {
                section = k;
                continue;
            }
            if section.is_empty() || !line.starts_with('"') {
                continue;
            }
            if let Some(Ok(value)) = serde_json::Deserializer::from_str(v)
                .into_iter::<String>()
                .next()
            {
                self.labels.entry(format!("{section}.{k}")).or_default()[i] = value;
            }
        }
    }
    fn load(exe: &Path, cache: &Path, force: bool) -> Result<Self> {
        use sha2::{Digest, Sha256};
        let hash = format!("{:x}", Sha256::digest(fs::read(exe)?));
        if !force {
            if let Ok(bytes) = fs::read(cache) {
                if let Ok((stamp, db)) = serde_json::from_slice::<(String, Self)>(&bytes) {
                    if stamp == hash {
                        return Ok(db);
                    }
                }
            }
        }
        let db = extract(exe)?;
        let _ = model::atomic(cache, &serde_json::to_vec(&(hash, &db))?);
        Ok(db)
    }
}

pub(super) fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'î' | 'ï' => 'i',
            'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ü' | 'û' => 'u',
            'ç' => 'c',
            _ => c,
        })
        .collect()
}
fn category(prefix: &str, internal: &str, path: &Path) -> (&'static str, String) {
    let group = match prefix {
        "Item" => {
            // Descriptive subgroups are hints, not item type IDs.
            let sub = if internal.is_empty() {
                "Item"
            } else if [
                "Pickaxe",
                "Axe",
                "Hammer",
                "Drill",
                "Chainsaw",
                "FishingPole",
                "Wrench",
                "BugNet",
                "PickSaw",
                "Picksaw",
            ]
            .iter()
            .any(|k| internal.ends_with(k))
            {
                "Herramientas"
            } else if [
                "Sword",
                "sword",
                "Bow",
                "Repeater",
                "Gun",
                "Staff",
                "Spear",
                "Yoyo",
                "Dagger",
                "Boomerang",
                "Blaster",
                "Rifle",
                "Whip",
                "Blade",
                "Cannon",
                "Katana",
                "Knives",
                "Flail",
                "Lance",
            ]
            .iter()
            .any(|k| internal.ends_with(k))
                || matches!(
                    internal,
                    "TerraBlade" | "Zenith" | "LastPrism" | "Minishark" | "Megashark"
                )
            {
                "Armas"
            } else if ["Potion", "Flask", "Food", "Soup", "Pie", "Elixir", "Ale"]
                .iter()
                .any(|k| internal.ends_with(k))
            {
                "Consumibles"
            } else if [
                "Bar", "Ore", "Shard", "Fragment", "Scale", "Dust", "Seed", "Seeds", "Wood",
                "Silk", "Gel", "Lens",
            ]
            .iter()
            .any(|k| internal.ends_with(k))
            {
                "Materiales"
            } else if [
                "Block",
                "Brick",
                "Wall",
                "Platform",
                "Fence",
                "Door",
                "Chair",
                "Table",
                "Chest",
                "Torch",
                "Lamp",
                "Chandelier",
                "Piano",
                "Bathtub",
                "Bed",
                "Banner",
            ]
            .iter()
            .any(|k| internal.ends_with(k))
            {
                "Construcción"
            } else if [
                "Wings", "Boots", "Shield", "Emblem", "Ring", "Necklace", "Gloves", "Balloon",
                "Charm", "Anklet",
            ]
            .iter()
            .any(|k| internal.ends_with(k))
            {
                "Accesorios"
            } else if [
                "Helmet",
                "Breastplate",
                "Greaves",
                "Chainmail",
                "Leggings",
                "Mask",
                "Hat",
                "Robe",
            ]
            .iter()
            .any(|k| internal.ends_with(k))
            {
                "Armaduras"
            } else {
                "Otros"
            };
            return ("Objetos", sub.into());
        }
        "NPC" | "NPC_Head" | "NPC_Head_Boss" => "NPC",
        "Projectile" => "Proyectiles",
        "Tiles"
            if internal.contains("Cage")
                || internal.ends_with("Jar")
                || internal.ends_with("Bowl") =>
        {
            return ("Bloques", "Jaulas y frascos".into())
        }
        "Tiles" => "Bloques",
        "Liquid" => return ("Líquidos", "Superficie".into()),
        "LiquidSlope" => return ("Líquidos", "Pendientes".into()),
        "Waterfall" => return ("Líquidos", "Cascadas".into()),
        "CageTop" => "Efectos",
        "Wall" => "Paredes",
        "Buff" => "Buff",
        "Gore" => "Gore",
        "Background" | "Cloud" | "Moon" | "Sky" | "Star" | "Planet" => "Fondos",
        "Glow" | "Extra" | "Flame" | "ItemFlame" | "Splash" => "Efectos",
        "Armor" | "Armor_Head" | "Armor_Legs" | "Female_Body" => "Armaduras",
        "Wings" => "Accesorios",
        p if p.starts_with("Acc_") => "Accesorios",
        p if p.starts_with("Player") => "Personaje",
        _ if path.starts_with("UI")
            || prefix.starts_with("Minimap")
            || matches!(prefix, "Cursor" | "InfoIcon" | "Map" | "Logo") =>
        {
            "Interfaz"
        }
        _ => "Otros",
    };
    let sub = if group == "Otros" || group == "Interfaz" {
        path.parent()
            .and_then(|p| p.file_name())
            .and_then(|p| p.to_str())
            .unwrap_or("General")
            .to_owned()
    } else {
        prefix.into()
    };
    (group, sub)
}

pub(super) struct Entry {
    group: &'static str,
    sub: String,
    pub(super) id: Option<u32>,
    internal: String,
    pub(super) title: String,
    search: String,
}
impl Entry {
    fn new(key: &Path, names: &Names, lang: usize) -> Self {
        let stem = key.file_stem().unwrap_or_default().to_string_lossy();
        let (prefix, id) = stem
            .rsplit_once('_')
            .and_then(|(p, s)| s.parse::<u32>().ok().map(|n| (p, Some(n))))
            .unwrap_or((&stem, None));
        let internal = names.ids.get(stem.as_ref()).cloned().unwrap_or_default();
        let (group, sub) = category(prefix, &internal, key);
        let section = match prefix {
            "Item" => "ItemName",
            "NPC" => "NPCName",
            "Projectile" => "ProjectileName",
            "Buff" => "BuffName",
            "Tiles" => "MapObject",
            _ if matches!(group, "Armaduras" | "Accesorios") => "ItemName",
            _ => "",
        };
        let mut search = fold(&key.to_string_lossy());
        search.push(' ');
        search.push_str(&fold(&internal));
        let mut title = String::new();
        if let Some(row) = names.labels.get(&format!("{section}.{internal}")) {
            for label in row {
                if !label.is_empty() {
                    search.push(' ');
                    search.push_str(&fold(label));
                }
            }
            for index in [lang, 0] {
                let label = &row[index];
                if !label.is_empty() && !label.contains('{') {
                    title = label.clone();
                    break;
                }
            }
        }
        if title.is_empty() {
            title = if internal.is_empty() {
                stem.into_owned()
            } else {
                internal.clone()
            };
        }
        Self {
            group,
            sub,
            id,
            internal,
            title,
            search,
        }
    }
    pub(super) fn game_name(&self) -> Option<&str> {
        (!self.internal.is_empty()).then_some(self.title.as_str())
    }
    pub(super) fn number(&self) -> String {
        self.id.map_or_else(String::new, |id| {
            if self.internal.is_empty() {
                format!("#{id}")
            } else {
                format!("ID {id}")
            }
        })
    }
    pub(super) fn detail(&self) -> String {
        let mut parts = vec![
            self.title.clone(),
            self.number(),
            self.internal.clone(),
            format!("{} / {}", tr(self.group), tr(&self.sub)),
        ];
        parts.retain(|s| !s.is_empty());
        if self.internal == self.title {
            parts.remove(0);
        }
        parts.join(" · ")
    }
}

#[derive(Default, PartialEq, Eq, Hash, Clone)]
pub(super) enum Filter {
    #[default]
    All,
    Group(&'static str),
    Sub(&'static str, String),
}
#[derive(Default)]
pub(super) struct Index {
    pub(super) entries: Vec<Entry>,
    groups: BTreeMap<&'static str, BTreeMap<String, usize>>,
    pub(super) filter: Filter,
    pub(super) files: bool,
    names: Names,
    lang: usize,
    loading: Option<mpsc::Receiver<Names>>,
    started: bool,
    refresh: bool,
}
fn branch(
    ui: &mut Ui,
    state: &mut egui::collapsing_header::CollapsingState,
    label: impl FnOnce(&mut Ui),
) -> Response {
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 24. - ui.spacing().item_spacing.x).max(1.);
        ui.allocate_ui_with_layout(
            vec2(width, 24.),
            Layout::left_to_right(Align::Center),
            label,
        );
        let (r, hit) = ui.allocate_exact_size(Vec2::splat(24.), Sense::click());
        if hit.clicked() {
            state.toggle(ui);
        }
        let color = if hit.hovered() {
            ui.visuals().hyperlink_color
        } else {
            ui.visuals().text_color()
        };
        hit.on_hover_cursor(CursorIcon::PointingHand);
        let mut mesh = Mesh::default();
        for i in 0..4 {
            let d = (i as f32 - 1.5) * pixel::UNIT;
            let w = (7 - 2 * i) as f32 * pixel::UNIT;
            let (offset, size) = if state.is_open() {
                (vec2(0., d), vec2(w, pixel::UNIT))
            } else {
                (vec2(d, 0.), vec2(pixel::UNIT, w))
            };
            mesh.add_colored_rect(Rect::from_center_size(r.center() + offset, size), color);
        }
        ui.painter().add(Shape::mesh(mesh));
    })
    .response
}

impl Index {
    pub(super) fn has_names(&self) -> bool {
        !self.names.ids.is_empty()
    }
    pub(super) fn reset(&mut self) {
        *self = Self {
            refresh: true,
            files: self.files,
            ..Default::default()
        };
    }
    pub(super) fn rebuild(&mut self, keys: &[PathBuf]) {
        self.lang = i18n::game_language();
        self.groups.clear();
        self.entries = keys
            .iter()
            .map(|k| {
                let e = Entry::new(k, &self.names, self.lang);
                *self
                    .groups
                    .entry(e.group)
                    .or_default()
                    .entry(e.sub.clone())
                    .or_default() += 1;
                e
            })
            .collect();
        if let Filter::Sub(group, sub) = &self.filter {
            if !self
                .groups
                .get(group)
                .is_some_and(|children| children.contains_key(sub))
            {
                self.filter = Filter::Group(group)
            }
        }
    }
    pub(super) fn matches(&self, i: usize, text: &str) -> bool {
        let e = &self.entries[i];
        let ok = match &self.filter {
            Filter::All => true,
            Filter::Group(g) => *g == e.group,
            Filter::Sub(g, s) => *g == e.group && *s == e.sub,
        };
        ok && (text.is_empty()
            || if let Ok(id) = text.parse::<u32>() {
                e.id == Some(id)
            } else {
                e.search.contains(text)
            })
    }
    fn sync(&mut self, ctx: &Context, source: &Path, state: &Path, keys: &[PathBuf]) -> bool {
        if !self.started {
            self.started = true;
            if let (Some(root), Some(data)) =
                (source.parent().and_then(Path::parent), state.parent())
            {
                let exe = root.join("Terraria.exe");
                if exe.is_file() {
                    let cache = data.join("atlas-names-v1.json");
                    let force = self.refresh;
                    let (tx, rx) = mpsc::channel();
                    self.loading = Some(rx);
                    let ctx = ctx.clone();
                    std::thread::spawn(move || {
                        let names = Names::load(&exe, &cache, force).unwrap_or_default();
                        let _ = tx.send(names);
                        ctx.request_repaint();
                    });
                }
            }
        }
        let mut dirty = self.lang != i18n::game_language() || self.entries.len() != keys.len();
        if let Some(rx) = &self.loading {
            match rx.try_recv() {
                Ok(db) => {
                    self.names = db;
                    self.loading = None;
                    dirty = true;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.loading = None,
                Err(_) => {}
            }
        }
        if dirty {
            self.rebuild(keys);
        }
        dirty
    }
    pub(super) fn filter_label(&mut self, ui: &mut Ui) -> bool {
        if self.filter == Filter::All {
            return false;
        }
        ui.separator();
        let label = format!(
            "{} ×",
            match &self.filter {
                Filter::Group(g) => tr(g),
                Filter::Sub(_, s) => tr(s),
                Filter::All => unreachable!(),
            }
        );
        let bg = if filter_pulse(ui) {
            ui.visuals().hyperlink_color
        } else {
            ui.visuals().widgets.inactive.weak_bg_fill
        };
        let fg = pixel::legible(ui.visuals().text_color(), bg);
        if ui
            .add(Button::new(RichText::new(label).color(fg)).fill(bg))
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            self.filter = Filter::All;
            return true;
        }
        false
    }
    fn sidebar(&mut self, ui: &mut Ui, only: &mut bool) {
        ui.set_width(226.);
        ui.spacing_mut().scroll.floating = false;
        let mut label = |ui: &mut Ui, current: &mut Filter, value: Filter, name: &str, n: usize| {
            let selected = *current == value && (!*only || value != Filter::All);
            let mut text = RichText::new(format!("{} ({n})", tr(name)));
            let normal = ui.visuals().selection.bg_fill;
            if selected && value != Filter::All {
                let bg = if filter_pulse(ui) {
                    ui.visuals().hyperlink_color
                } else {
                    ui.visuals().extreme_bg_color
                };
                text = text.color(pixel::legible(ui.visuals().text_color(), bg));
                ui.visuals_mut().selection.bg_fill = bg;
            }
            let hit = ui
                .add(SelectableLabel::new(selected, text))
                .on_hover_cursor(CursorIcon::PointingHand);
            ui.visuals_mut().selection.bg_fill = normal;
            if hit.clicked() {
                *only = false;
                *current = value;
            }
        };
        ScrollArea::vertical()
            .id_salt("atlas-groups")
            .show(ui, |ui| {
                ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                label(
                    ui,
                    &mut self.filter,
                    Filter::All,
                    "Todas",
                    self.entries.len(),
                );
                ui.separator();
                for (&group, children) in &self.groups {
                    let total = children.values().sum();
                    if children.len() <= 1 {
                        label(ui, &mut self.filter, Filter::Group(group), group, total);
                        continue;
                    }
                    let id = ui.make_persistent_id(("atlas", group));
                    let mut state =
                        egui::collapsing_header::CollapsingState::load_with_default_open(
                            ui.ctx(),
                            id,
                            false,
                        );
                    let head = branch(ui, &mut state, |ui| {
                        label(ui, &mut self.filter, Filter::Group(group), group, total)
                    });
                    state.show_body_indented(&head, ui, |ui| {
                        for (sub, n) in children {
                            let value = Filter::Sub(group, sub.clone());
                            label(ui, &mut self.filter, value, sub, *n);
                        }
                    });
                }
            });
    }
}

impl Library {
    pub(super) fn atlas_view(&mut self, ui: &mut Ui) -> Option<(PathBuf, TextureAction)> {
        if self
            .index
            .sync(ui.ctx(), &self.source, &self.state, &self.all)
        {
            self.filter = None;
        }
        let old = self.index.filter.clone();
        ui.horizontal(|ui| {
            if self.index.loading.is_some() {
                ui.spinner();
            } else if !self.index.names.version.is_empty() {
                ui.label(format!("Terraria {}", self.index.names.version));
            } else {
                ui.label(tr("Solo archivos"));
            }
        });
        ui.add_space(6.);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| self.index.sidebar(ui, &mut self.only));
            ui.separator();

            if old != self.index.filter {
                self.filter = None;
            }
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                self.cards(ui)
            })
            .inner
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters() {
        let keys = ["Item_1.xnb", "NPC_1.xnb", "Item_10.xnb", "UI/Icon.xnb"].map(PathBuf::from);
        let mut ix = Index::default();
        ix.names.ids.insert("Item_1".into(), "IronPickaxe".into());
        ix.names
            .parse(0, "\"ItemName\": {\n\"IronPickaxe\": \"Iron Pickaxe\",\n}");
        ix.names.parse(
            1,
            "\"ItemName\": {\n\"IronPickaxe\": \"Pico de hierro\",\n}",
        );
        ix.rebuild(&keys);
        for query in [
            "IronPickaxe",
            "iron pickaxe",
            "1",
            "pico de hierro",
            "Item_1.xnb",
        ] {
            assert!(ix.matches(0, &fold(query)));
        }
        assert!(!ix.matches(2, "1"));
        ix.filter = Filter::Sub("Objetos", "Herramientas".into());
        assert!(!ix.matches(1, "1"));
        assert!(ix.matches(0, "1"));
    }
    #[test]
    fn copies_game_metadata_as_plain_text() {
        let ctx = Context::default();
        let key = Path::new("Folder/Item_1.xnb");
        let mut db = Names::default();
        db.ids.insert("Item_1".into(), "IronPickaxe".into());
        db.labels.entry("ItemName.IronPickaxe".into()).or_default()[1] = "Pico de hierro".into();
        let entry = Entry::new(key, &db, 1);
        let frame = |events| {
            ctx.run(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        textures::menu(ui, false, false, false, key, &entry);
                    });
                },
            )
        };
        for (name, expected) in [
            ("Copiar ID", "1"),
            ("Copiar nombre del juego", "Pico de hierro"),
            ("Copiar nombre del archivo", "Item_1.xnb"),
        ] {
            let out = frame(vec![]);
            let pos = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.job.text == name => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap();
            frame(vec![Event::PointerMoved(pos)]);
            let click = |pressed| {
                frame(vec![Event::PointerButton {
                    pos,
                    pressed,
                    button: PointerButton::Primary,
                    modifiers: Modifiers::NONE,
                }])
            };
            click(true);
            let out = click(false);
            assert!(out
                .platform_output
                .commands
                .iter()
                .any(|c| matches!(c,egui::OutputCommand::CopyText(t) if t==expected)));
        }
    }

    #[test]
    fn expandable_groups_have_named_children() {
        let ctx = Context::default();
        ctx.style_mut(|s| s.animation_time = 0.);
        let mut ix = Index::default();
        ix.names.ids.insert("Item_1".into(), "IronPickaxe".into());
        let keys = (1..=210)
            .map(|n| PathBuf::from(format!("Item_{n}.xnb")))
            .collect::<Vec<_>>();
        ix.rebuild(&keys);
        let mut only = true;
        let mut frame = |ix: &mut Index, events| {
            ctx.run(
                RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 640.))),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| ix.sidebar(ui, &mut only));
                },
            )
        };
        for name in ["triangle", "Herramientas (1)"] {
            frame(&mut ix, vec![]);
            let out = frame(&mut ix, vec![]);
            let pos = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Mesh(m)
                        if name == "triangle" && m.calc_bounds().size() == vec2(8., 14.) =>
                    {
                        Some(m.calc_bounds().center())
                    }
                    Shape::Text(t) if t.galley.job.text == name => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing {name}"));
            frame(&mut ix, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(
                    &mut ix,
                    vec![Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
        }
        assert!(!only);
        assert!(ix.matches(0, ""));
        assert!(!ix.matches(199, ""));
    }

    #[test]
    #[ignore]
    fn installed_names() -> Result<()> {
        let source = Path::new(SOURCE);
        let dir = tempfile::tempdir()?;
        let exe = source
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("Terraria.exe");
        let names = Names::load(&exe, &dir.path().join("metadata.json"), true)?;
        let all = Library::catalog(source);
        let entries = all
            .iter()
            .map(|p| Entry::new(p, &names, 1))
            .collect::<Vec<_>>();
        eprintln!(
            "Terraria {}: {} assets, {} IDs, {} localized labels",
            names.version,
            all.len(),
            entries.iter().filter(|e| !e.internal.is_empty()).count(),
            entries
                .iter()
                .zip(all.iter())
                .filter(|(e, p)| !e.internal.is_empty()
                    && e.title != e.internal
                    && e.title != p.file_stem().unwrap().to_string_lossy())
                .count()
        );
        assert_eq!(
            Entry::new(Path::new("Item_1.xnb"), &names, 1).title,
            "Pico de hierro"
        );
        assert_eq!(
            Entry::new(Path::new("NPC_1.xnb"), &names, 0).title,
            "Blue Slime"
        );
        Ok(())
    }
}
