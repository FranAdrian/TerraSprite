use image::{
    codecs::ico::{IcoEncoder, IcoFrame},
    imageops, ExtendedColorType, RgbaImage,
};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env, fs,
    io::Cursor,
    path::{Path, PathBuf},
    process::Command,
};

const LOGO: &str = "TerraSpriteLogo.aseprite";
// Preserve the single-pixel branches of the original 64px Aseprite logo.
fn menu_icon(src: &RgbaImage) -> RgbaImage {
    let mut icon = if src.width() == 64 {
        let rows = [2, 4, 8, 13, 18, 23, 27, 30, 32, 34, 38, 43, 48, 50, 56, 61];
        let cols = [2, 6, 10, 16, 19, 22, 28, 30, 34, 36, 44, 45, 48, 54, 58, 62];
        RgbaImage::from_fn(16, 16, |x, y| src[(cols[x as usize], rows[y as usize])])
    } else {
        imageops::resize(src, 16, 16, imageops::Nearest)
    };
    for p in icon.pixels_mut().filter(|p| p[3] != 0) {
        p.0[..3].fill(255);
    }
    icon
}

// Match home_logo's four one-pixel offsets against the light panel.
// Keep the editable PNG unoutlined so its theme and hover tints still work.
fn windows_icon(menu: &RgbaImage) -> RgbaImage {
    let mut icon = menu.clone();
    for (x, y, pixel) in menu.enumerate_pixels().filter(|(_, _, p)| p[3] != 0) {
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let pos = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
            if let Some(p) = icon.get_pixel_mut_checked(pos.0, pos.1) {
                if p[3] == 0 {
                    *p = image::Rgba([16, 92, 183, pixel[3]]);
                }
            }
        }
    }
    icon
}

fn export_logo(out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let file = asefile::AsepriteFile::read_file(Path::new(LOGO))?;
    let frame = file.frame(0).image();
    let (w, h) = frame.dimensions();
    let side = w.max(h);
    let mut square = RgbaImage::new(side, side);
    let rgba = RgbaImage::from_raw(w, h, frame.into_raw()).unwrap();
    imageops::replace(
        &mut square,
        &rgba,
        ((side - w) / 2).into(),
        ((side - h) / 2).into(),
    );
    let mut frames = Vec::new();
    let mut small = Vec::new();
    let mut full = Vec::new();
    imageops::resize(&square, 64, 64, imageops::Nearest)
        .write_to(&mut Cursor::new(&mut full), image::ImageFormat::Png)?;
    let menu = menu_icon(&square);
    menu.write_to(&mut Cursor::new(&mut small), image::ImageFormat::Png)?;
    let windows = windows_icon(&menu);
    for n in [16, 24, 32, 48, 64, 128, 256] {
        let icon = imageops::resize(&windows, n, n, imageops::Nearest);
        if n == 64 {
            icon.save(out.join("window.png"))?;
        }
        frames.push(IcoFrame::as_png(&icon, n, n, ExtendedColorType::Rgba8)?);
    }
    let mut ico = Vec::new();
    IcoEncoder::new(&mut ico).encode_images(&frames)?;
    fs::write(out.join("application.png"), small)?;
    fs::write(out.join("TerraSpriteLogo.png"), full)?;
    fs::write(out.join("TerraSprite.ico"), ico)?;
    Ok(())
}

// Embed the same files as the portable ZIP. The previous updater only downloads
// the verified EXE, so even its first restart can migrate an extracted ZIP.
fn export_resources(out: &Path) -> std::io::Result<()> {
    let mut files = BTreeMap::new();
    for name in ["README.md", "PIXELARTICONS-LICENSE.txt", "locales/ui.txt"] {
        println!("cargo:rerun-if-changed={name}");
        files.insert(name.to_owned(), PathBuf::from(name));
    }
    println!("cargo:rerun-if-changed=fonts");
    for entry in fs::read_dir("fonts")? {
        let path = entry?.path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if name.ends_with(".ttf") || name.ends_with("-OFL.txt") || name == "words.txt" {
            files.insert(format!("fonts/{name}"), path);
        }
    }
    for category in ["menus", "tools", "ui"] {
        let dir = format!("src/default-icons/{category}");
        println!("cargo:rerun-if-changed={dir}");
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            let name = path.file_name().unwrap().to_str().unwrap();
            if name.ends_with(".png") {
                files.insert(format!("assets/icons/{category}/{name}"), path);
            }
        }
    }
    files.insert(
        "assets/icons/application.png".into(),
        out.join("application.png"),
    );
    for name in ["TerraSprite.ico", "TerraSpriteLogo.png"] {
        files.insert(format!("assets/{name}"), out.join(name));
    }
    let mut hashes = BTreeMap::new();
    let mut embedded = String::from("&[\n");
    for (name, path) in files {
        let digest = Sha256::digest(fs::read(&path)?);
        let path = fs::canonicalize(path)?;
        embedded.push_str(&format!("({name:?}, include_bytes!({path:?})),\n"));
        hashes.insert(name, format!("{digest:x}"));
    }
    embedded.push(']');
    fs::write(out.join("resources.rs"), embedded)?;
    fs::write(
        out.join("TerraSprite.resources.json"),
        serde_json::to_vec_pretty(&hashes)?,
    )
}

fn main() {
    println!("cargo:rerun-if-changed={LOGO}");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for name in ["GITHUB_REPOSITORY", "GITHUB_REF_NAME", "GITHUB_SHA"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    export_logo(&out).expect("No se pudo convertir TerraSpriteLogo.aseprite");
    export_resources(&out).expect("No se pudieron preparar los recursos de TerraSprite");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    const RC: &str = "TerraSprite.rc";
    fs::write(out.join(RC), "1 ICON \"TerraSprite.ico\"\n").unwrap();
    let (mut compiler, resource) = if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let resource = out.join("logo.res");
        let mut rc = Command::new("rc.exe");
        rc.args(["/nologo", "/fo"]).arg(&resource).arg(RC);
        (rc, resource)
    } else {
        let resource = out.join("logo.o");
        let mut rc = Command::new("windres");
        rc.args(["-i", RC, "-O", "coff", "-o"]).arg(&resource);
        (rc, resource)
    };
    let status = compiler
        .current_dir(&out)
        .status()
        .expect("Falta el compilador de recursos de Windows (windres o rc.exe)");
    assert!(
        status.success(),
        "No se pudo compilar el icono de TerraSprite"
    );
    println!(
        "cargo:rustc-link-arg-bin=terrasprite={}",
        resource.display()
    );
}
