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
fn icon_size(src: &RgbaImage, size: u32) -> RgbaImage {
    // Pixel hinting for the 64px logo. Sample the one-pixel branches and the
    // transparent gaps separately in the small sizes. All colors, including
    // transparency, come from the current Aseprite composite.
    let (rows, top, bottom): (&[u32], &[u32], &[u32]) = match (src.width(), size) {
        (64, 16) => (
            &[2, 4, 8, 13, 18, 23, 27, 30, 32, 34, 38, 43, 48, 50, 56, 61],
            &[2, 6, 10, 16, 19, 22, 28, 30, 34, 36, 44, 45, 48, 54, 58, 62],
            &[2, 6, 10, 16, 19, 22, 28, 30, 34, 36, 44, 45, 48, 54, 58, 62],
        ),
        (64, 24) => (
            &[
                0, 2, 4, 6, 9, 13, 16, 19, 23, 26, 28, 30, 32, 33, 37, 40, 44, 46, 48, 50, 53, 56,
                60, 62,
            ],
            &[
                1, 4, 7, 10, 13, 16, 18, 19, 22, 26, 29, 30, 34, 36, 39, 42, 45, 47, 49, 52, 55,
                57, 60, 62,
            ],
            &[
                0, 3, 6, 9, 12, 16, 19, 22, 24, 27, 29, 30, 34, 36, 38, 41, 44, 47, 49, 52, 56, 58,
                60, 63,
            ],
        ),
        (64, 32) => (
            &[
                0, 2, 4, 6, 9, 11, 13, 15, 17, 18, 20, 22, 24, 26, 28, 30, 32, 33, 35, 37, 40, 41,
                44, 45, 48, 50, 51, 53, 56, 59, 61, 63,
            ],
            &[
                1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 20, 22, 24, 26, 28, 30, 33, 35, 37, 39, 41, 43,
                45, 47, 49, 51, 53, 55, 57, 59, 61, 63,
            ],
            &[
                1, 3, 5, 7, 9, 11, 13, 14, 16, 18, 20, 22, 24, 27, 28, 31, 33, 36, 38, 40, 42, 44,
                46, 49, 51, 53, 55, 57, 59, 61, 62, 63,
            ],
        ),
        _ => return imageops::resize(src, size, size, imageops::Nearest),
    };
    RgbaImage::from_fn(size, size, |x, y| {
        let row = rows[y as usize];
        let cols = if row < 31 { top } else { bottom };
        src[(cols[x as usize], row)]
    })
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
    for n in [16, 24, 32, 48, 64, 128, 256] {
        let mut icon = icon_size(&square, n);
        // The pack cover keeps the source artwork. Windows and Home use
        // the white application silhouette at every resolution.
        if n == 64 {
            icon.write_to(&mut Cursor::new(&mut full), image::ImageFormat::Png)?;
        }
        for p in icon.pixels_mut().filter(|p| p[3] != 0) {
            p.0[..3].fill(255);
        }
        if n == 16 {
            icon.write_to(&mut Cursor::new(&mut small), image::ImageFormat::Png)?;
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
