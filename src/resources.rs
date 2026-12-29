//! Keep the editable copy in an extracted ZIP in sync with the verified EXE.
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::Path,
};

const INDEX: &str = "assets/TerraSprite.resources.json";
const CURRENT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/TerraSprite.resources.json"));
const FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/resources.rs"));
// The first ZIP containing resources predates the index. Use its published hashes,
// never a snapshot of a user's files, as the baseline for that first update.
const LEGACY: &[u8] = include_bytes!("resources-59c12d6.json");
// The other two unindexed releases changed only README.md (Windows line endings).
const LEGACY_GUIDES: [&str; 2] = [
    "ee4f9fcef942b664cbb51f5c5b7effe91378c5ddac2f299e96b490dadc273a23", // a768352
    "fb7438dbd9cb357cf800c808d1aae18d378ee8461b0e6a49768c40ad1b46d99c", // 49f3765
];
type Hashes = BTreeMap<String, String>;

pub fn sync_installation() -> Result<()> {
    let exe = std::env::current_exe()?;
    sync(exe.parent().unwrap(), FILES, CURRENT)
}

fn sync(root: &Path, files: &[(&str, &[u8])], current: &[u8]) -> Result<()> {
    if redirected(root, INDEX)? {
        return Ok(());
    }
    let index = root.join(INDEX);
    let previous = match fs::read(&index) {
        Ok(data) if data == current => return Ok(()),
        Ok(data) => data,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            // A standalone EXE can also have an assets/icons folder with overrides.
            if !root.join("assets/TerraSprite.ico").is_file()
                || !root.join("assets/TerraSpriteLogo.png").is_file()
            {
                return Ok(());
            }
            LEGACY.to_vec()
        }
        Err(e) => return Err(e.into()),
    };
    // A broken index cannot establish ownership of any existing file.
    let old: Hashes = serde_json::from_slice(&previous).unwrap_or_default();
    // Only the compiled list supplies destinations. Never follow paths supplied by
    // the old index or remove unrelated files, project data, or the source tree.
    for &(name, bytes) in files {
        if redirected(root, name)? {
            continue;
        }
        let path = root.join(name);
        let missing = match fs::read(&path) {
            Ok(data) => {
                if data == bytes {
                    continue;
                }
                let hash = format!("{:x}", Sha256::digest(data));
                let legacy_guide = name == "README.md"
                    && previous == LEGACY
                    && LEGACY_GUIDES.contains(&hash.as_str());
                if !legacy_guide && old.get(name) != Some(&hash) {
                    continue;
                }
                false
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => true,
            Err(e) => return Err(e).with_context(|| path.display().to_string()),
        };
        write_resource(&path, bytes, missing).with_context(|| path.display().to_string())?;
    }
    // Commit the index last. After an interruption the next start can safely
    // finish the update, skipping files that already match the new build.
    write_resource(&index, current, false).with_context(|| index.display().to_string())
}

// A linked icon or directory may belong to another installation. Leave it alone.
fn redirected(root: &Path, name: &str) -> io::Result<bool> {
    let mut path = root.to_owned();
    for part in Path::new(name) {
        path.push(part);
        match fs::symlink_metadata(&path) {
            Ok(meta) => {
                if meta.is_symlink() {
                    return Ok(true);
                }
                #[cfg(windows)]
                if meta.is_dir() {
                    use std::os::windows::fs::MetadataExt;
                    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
                    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                        return Ok(true);
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => break,
            Err(e) => return Err(e),
        }
    }
    Ok(false)
}

fn write_resource(path: &Path, bytes: &[u8], missing: bool) -> Result<()> {
    let parent = path.parent().unwrap();
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    if missing {
        file.persist_noclobber(path)?;
    } else {
        file.persist(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(files: &[(&str, &[u8])]) -> Vec<u8> {
        let hashes: Hashes = files
            .iter()
            .map(|(name, data)| (name.to_string(), format!("{:x}", Sha256::digest(data))))
            .collect();
        serde_json::to_vec_pretty(&hashes).unwrap()
    }

    #[test]
    fn embedded_resources_match_packaged_defaults() {
        assert_eq!(manifest(FILES), CURRENT);
        for &(key, data) in crate::icons::ALL {
            let name = format!("assets/icons/{key}.png");
            assert!(FILES.contains(&(name.as_str(), data)), "{name}");
        }
    }

    #[test]
    fn only_an_extracted_bundle_is_migrated() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        let logo = root.join("assets/icons/application.png");
        write_resource(&logo, b"my artwork", true)?;
        sync(root, FILES, CURRENT)?;
        assert!(!root.join(INDEX).exists());
        assert!(!root.join("fonts").exists());
        assert_eq!(fs::read(&logo)?, b"my artwork");

        // Simulate the two generated files shipped before the first manifest.
        for name in ["assets/TerraSprite.ico", "assets/TerraSpriteLogo.png"] {
            let (_, data) = FILES.iter().find(|(key, _)| *key == name).unwrap();
            write_resource(&root.join(name), data, true)?;
        }
        sync(root, FILES, CURRENT)?;
        assert_eq!(fs::read(&logo)?, b"my artwork");
        assert_eq!(fs::read(root.join(INDEX))?, CURRENT);
        for &(name, data) in FILES {
            if name != "assets/icons/application.png" {
                assert_eq!(fs::read(root.join(name))?, data, "{name}");
            }
        }
        Ok(())
    }

    #[test]
    fn updates_keep_custom_icons_settings_and_sources_across_versions() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        let pencil = "assets/icons/tools/pencil.png";
        let fill = "assets/icons/tools/fill.png";
        let defaults: &[(&str, &[u8])] = &[
            (pencil, b"pencil"),
            (fill, b"fill"),
            ("locales/ui.txt", b"ui"),
        ];
        write_resource(&root.join(INDEX), &manifest(defaults), true)?;
        for &(name, bytes) in defaults {
            write_resource(&root.join(name), bytes, true)?;
        }
        let personal = [
            pencil,
            "settings.json",
            "source/src/main.rs",
            "assets/icons/extra.png",
            "projects/my-pack/icon.png",
        ];
        for name in personal {
            write_resource(&root.join(name), b"mine", false)?;
        }
        for version in [b"second", b"third!"] {
            let files: &[(&str, &[u8])] = &[
                (pencil, version),
                (fill, version),
                ("locales/ui.txt", version),
                ("fonts/new.ttf", version),
            ];
            let index = manifest(files);
            sync(root, files, &index)?;
            sync(root, files, &index)?;
            for name in personal {
                assert_eq!(fs::read(root.join(name))?, b"mine", "{name}");
            }
            for name in [fill, "locales/ui.txt", "fonts/new.ttf"] {
                assert_eq!(fs::read(root.join(name))?, version, "{name}");
            }
        }
        Ok(())
    }

    #[test]
    fn partial_update_retries_without_overwriting_edits() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        let files: &[(&str, &[u8])] = &[("README.md", b"guide"), ("fonts/new.ttf", b"new")];
        let index = manifest(files);
        let blocked = root.join("fonts/new.ttf");
        fs::create_dir_all(&blocked)?;
        write_resource(&root.join(INDEX), b"{}", true)?;
        assert!(sync(root, files, &index).is_err());
        assert_eq!(fs::read(root.join(INDEX))?, b"{}");
        assert_eq!(fs::read(root.join("README.md"))?, b"guide");
        fs::write(root.join("README.md"), b"edited after interruption")?;
        fs::remove_dir(&blocked)?;
        sync(root, files, &index)?;
        assert_eq!(
            fs::read(root.join("README.md"))?,
            b"edited after interruption"
        );
        assert_eq!(fs::read(&blocked)?, b"new");
        assert_eq!(fs::read(root.join(INDEX))?, index);
        Ok(())
    }
}
