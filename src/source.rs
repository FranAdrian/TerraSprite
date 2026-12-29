use super::*;
use anyhow::Context as _;

pub enum Action {
    Find,
    Browse,
}

const IN_LIBRARY: &str = "steamapps/common/Terraria/Content/Images";

fn valid(dir: &Path) -> bool {
    dir.is_absolute() && dir.join("Item_1.xnb").is_file()
}

// Accept the folder shown by Steam's "Browse local files" as well as Images itself.
fn images(folder: &Path) -> Option<PathBuf> {
    std::iter::once(folder.to_owned())
        .chain(
            [
                "Content/Images",
                "Images",
                "Terraria/Content/Images",
                "common/Terraria/Content/Images",
                IN_LIBRARY,
            ]
            .map(|part| folder.join(part)),
        )
        .find(|p| valid(p))
        .map(|p| p.components().collect())
}

#[cfg(windows)]
fn registered_steam() -> impl Iterator<Item = PathBuf> {
    use windows_sys::{core::w, Win32::System::Registry::*};
    [
        (HKEY_CURRENT_USER, w!("SteamPath"), 0),
        (HKEY_LOCAL_MACHINE, w!("InstallPath"), RRF_SUBKEY_WOW6432KEY),
    ]
    .into_iter()
    .filter_map(|(key, value, flags)| {
        let mut buf = vec![0u16; 32768];
        let mut bytes = (buf.len() * 2) as u32;
        // SAFETY: both names are NUL-terminated, and bytes is the writable size of buf.
        let status = unsafe {
            RegGetValueW(
                key,
                w!("Software\\Valve\\Steam"),
                value,
                RRF_RT_REG_SZ | flags,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut bytes,
            )
        };
        if status != 0 || bytes < 2 {
            return None;
        }
        String::from_utf16(&buf[..bytes as usize / 2 - 1])
            .ok()
            .map(PathBuf::from)
    })
}

fn library_paths(vdf: &str) -> impl Iterator<Item = PathBuf> + '_ {
    vdf.lines().filter_map(|line| {
        // New libraryfolders.vdf uses "path" entries. Older clients used numbered pairs.
        let mut fields = line.trim_start().strip_prefix('"')?.split('"');
        let key = fields.next()?;
        if !key.eq_ignore_ascii_case("path") && key.parse::<u32>().is_err() {
            return None;
        }
        if !fields.next()?.trim().is_empty() {
            return None;
        }
        let dir = PathBuf::from(fields.next()?.replace(r"\\", r"\"));
        fields.next()?;
        dir.is_absolute().then_some(dir)
    })
}

fn in_steam(root: &Path) -> Option<PathBuf> {
    let default = root.join(IN_LIBRARY);
    if valid(&default) {
        return Some(default);
    }
    ["steamapps/libraryfolders.vdf", "config/libraryfolders.vdf"]
        .into_iter()
        .filter_map(|file| fs::read_to_string(root.join(file)).ok())
        .find_map(|vdf| {
            library_paths(&vdf)
                .map(|p| p.join(IN_LIBRARY))
                .find(|p| valid(p))
        })
}

fn detect() -> Option<PathBuf> {
    if valid(Path::new(SOURCE)) {
        return Some(SOURCE.into());
    }
    let roots = ["ProgramFiles(x86)", "ProgramFiles"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(|p| PathBuf::from(p).join("Steam"));
    #[cfg(windows)]
    let roots = registered_steam().chain(roots);
    let mut tried = std::collections::HashSet::new();
    roots
        .filter(|p| p.is_absolute() && tried.insert(p.clone()))
        .find_map(|root| in_steam(&root))
        .or_else(|| {
            // Also check common standalone and secondary-library locations.
            [
                "C:/GOG Games",
                "C:/Program Files (x86)/GOG Galaxy/Games",
                "C:/Games",
                "C:/SteamLibrary/steamapps/common",
                "D:/SteamLibrary/steamapps/common",
                "D:/Steam/steamapps/common",
                "D:/GOG Games",
                "D:/Games",
            ]
            .into_iter()
            .map(|root| Path::new(root).join("Terraria/Content/Images"))
            .find(|path| valid(path))
        })
}

pub fn initial(state: &Path) -> PathBuf {
    fs::read_to_string(state.join("source.txt"))
        .ok()
        .and_then(|p| images(Path::new(p.trim())))
        .unwrap_or_default()
}

impl Action {
    pub fn choose(self, current: &Path) -> Result<Option<PathBuf>> {
        let folder = match self {
            Self::Find => detect().context(tr(
                "No se encontró Terraria. Selecciona la carpeta de instalación manualmente.",
            ))?,
            Self::Browse => {
                let mut picker = rfd::FileDialog::new().set_title(crate::i18n::native(
                    "Selecciona la carpeta de Terraria, Content o Images",
                ));
                if let Some(parent) = current.ancestors().find(|p| p.is_dir()) {
                    picker = picker.set_directory(parent);
                }
                let Some(folder) = picker.pick_folder() else {
                    return Ok(None);
                };
                images(&folder).context(
                    tr("No se encontró Item_1.xnb. Selecciona la carpeta de instalación de Terraria, Content o Images."),
                )?
            }
        };
        Ok(Some(folder))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_install_and_remember_manual_choice() -> Result<()> {
        let root = std::env::temp_dir().join(format!("ts-folder-{}", std::process::id()));
        let expected = root.join(IN_LIBRARY);
        fs::create_dir_all(&expected)?;
        fs::write(expected.join("Item_1.xnb"), [])?;
        for level in expected.ancestors().take(6) {
            assert_eq!(images(level).as_ref(), Some(&expected));
        }
        assert!(images(&root.join("other")).is_none());
        assert!(images(Path::new("")).is_none());
        let ctx = Context::default();
        let mut app = App::new(&ctx);
        app.state = root.join("state");
        app.source = root.join("missing");
        let pack = root.join("project");
        app.open_project(&ctx, pack.clone());
        let lib = app.libraries.get_mut(&pack).unwrap();
        lib.palettes.items[0].name = "Mi paleta".into();
        lib.query = "anterior".into();
        app.set_source(&ctx, expected.clone())?;
        let lib = &app.libraries[&pack];
        assert_eq!(lib.source, expected);
        assert_eq!(initial(&app.state), expected);
        assert_eq!(lib.palettes.items[0].name, "Mi paleta");
        assert!(lib.query.is_empty() && !lib.only);
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn secondary_steam_libraries_and_stale_entries() -> Result<()> {
        let root = std::env::temp_dir().join(format!("ts-steam-{}", std::process::id()));
        let extra = root.join("Biblioteca de juegos Ñ");
        let expected = extra.join(IN_LIBRARY);
        let steam = root.join("Steam");
        fs::create_dir_all(steam.join("steamapps"))?;
        fs::create_dir_all(&expected)?;
        let vdf = steam.join("steamapps/libraryfolders.vdf");
        let path = extra.display().to_string().replace('\\', r"\\");
        fs::write(&vdf, format!(
            "\"libraryfolders\"\n{{\n \"1\"\n {{\n\t\"path\"\t\"{path}\"\n\t\"apps\"\n\t{{\n\t\"105600\" \"999\"\n\t}}\n }}\n}}"
        ))?;
        assert!(in_steam(&steam).is_none());
        fs::write(expected.join("Item_1.xnb"), [])?;
        assert_eq!(in_steam(&steam).as_ref(), Some(&expected));
        fs::write(&vdf, format!("\"1\" \"{path}\""))?;
        assert_eq!(in_steam(&steam).as_ref(), Some(&expected));
        fs::write(&vdf, "\"path\" \"relative\"\n\"1\" \"incomplete")?;
        assert!(in_steam(&steam).is_none());
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
