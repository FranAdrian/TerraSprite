use super::*;
use anyhow::{ensure, Context as _};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    sync::mpsc::{self, Receiver, TryRecvError},
    time::Duration,
};
use tempfile::TempPath;

const REPO: &str = match option_env!("GITHUB_REPOSITORY") {
    Some(repo) => repo,
    None => "FranAdrian/TerraSprite",
};
const BRANCH: Option<&str> = option_env!("GITHUB_REF_NAME");
const REVISION: Option<&str> = option_env!("GITHUB_SHA");
const LIMIT: u64 = 128 * 1024 * 1024;

#[derive(Clone)]
struct Asset {
    url: String,
    digest: String,
    size: u64,
}
fn sha(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|c| c.is_ascii_hexdigit())
}

fn release(head: &str, json: &Value) -> Option<Asset> {
    let tag = format!("build-{head}");
    if !sha(head, 40)
        || json["tag_name"] != tag
        || json["draft"] != false
        || json["prerelease"] != false
    {
        return None;
    }
    let asset = json["assets"]
        .as_array()?
        .iter()
        .find(|a| a["name"] == "TerraSprite.exe" && a["state"] == "uploaded")?;
    let url = format!("https://github.com/{REPO}/releases/download/{tag}/TerraSprite.exe");
    let digest = asset["digest"].as_str()?.strip_prefix("sha256:")?;
    let size = asset["size"].as_u64()?;
    if asset["browser_download_url"] != url || !sha(digest, 64) || !(1..=LIMIT).contains(&size) {
        return None;
    }
    Some(Asset {
        url,
        digest: digest.to_string(),
        size,
    })
}

fn client(seconds: u64) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .user_agent("TerraSprite")
        .https_only(true)
        .timeout(Duration::from_secs(seconds))
        .build()
}

fn check() -> Option<Asset> {
    let agent = client(8);
    let api = |path: &str| agent.get(&format!("https://api.github.com/repos/{REPO}/{path}"));
    let json = |req: ureq::Request| -> Option<Value> {
        serde_json::from_reader(req.call().ok()?.into_reader().take(4 * 1024 * 1024)).ok()
    };
    // Without a checked-out branch the commits endpoint uses the default branch.
    let mut request = api("commits").query("per_page", "1");
    if let Some(branch) = BRANCH {
        request = request.query("sha", branch);
    }
    let commits = json(request)?;
    let head = commits[0]["sha"].as_str()?;
    if !sha(head, 40) || Some(head) == REVISION {
        return None;
    }
    let asset = release(head, &json(api(&format!("releases/tags/build-{head}")))?)?;
    if let Some(base) = REVISION {
        if !sha(base, 40)
            || json(api(&format!("compare/{base}...{head}?per_page=1")))?["status"] != "ahead"
        {
            return None;
        }
    }
    Some(asset)
}

fn verify(asset: &Asset, bytes: &[u8]) -> Result<()> {
    ensure!(
        bytes.len() as u64 == asset.size
            && bytes.starts_with(b"MZ")
            && format!("{:x}", Sha256::digest(bytes)) == asset.digest,
        tr("La descarga no coincide con la versión publicada.")
    );
    Ok(())
}

fn download(asset: Asset) -> Result<TempPath> {
    let mut bytes = Vec::new();
    client(180)
        .get(&asset.url)
        .call()?
        .into_reader()
        .take(asset.size + 1)
        .read_to_end(&mut bytes)?;
    verify(&asset, &bytes)?;
    let exe = std::env::current_exe()?;
    let mut staged = tempfile::Builder::new()
        .prefix(".terrasprite-")
        .tempfile_in(exe.parent().unwrap())?;
    staged.write_all(&bytes)?;
    staged.as_file().sync_all()?;
    Ok(staged.into_temp_path())
}

// Stage on the same volume. If replacement or launching fails, restore the
// original before returning the error to the still-running editor.
fn replace(
    exe: &Path,
    staged: &Path,
    start: impl FnOnce(&Path) -> std::io::Result<()>,
) -> Result<PathBuf> {
    let backup = tempfile::Builder::new()
        .prefix(".terrasprite-")
        .suffix(".old.exe")
        .tempfile_in(exe.parent().unwrap())?
        .into_temp_path()
        .keep()?;
    if let Err(e) = fs::rename(exe, &backup) {
        let _ = fs::remove_file(backup);
        return Err(e.into());
    }
    if let Err(error) = fs::rename(staged, exe).and_then(|_| start(exe)) {
        fs::rename(&backup, exe)
            .with_context(|| i18n::insert("Copia de seguridad en {}", backup.display()))?;
        return Err(error.into());
    }
    Ok(backup)
}

#[derive(Default)]
pub struct Updates {
    checking: Option<Receiver<Option<Asset>>>,
    available: Option<Asset>,
    downloading: Option<Receiver<Result<TempPath>>>,
}
fn worker<T: Send + 'static>(
    ctx: &Context,
    task: impl FnOnce() -> T + Send + 'static,
) -> Receiver<T> {
    let (tx, rx) = mpsc::channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        if tx.send(task()).is_ok() {
            ctx.request_repaint();
        }
    });
    rx
}
impl Updates {
    pub fn new(ctx: &Context) -> Self {
        Self {
            checking: (!cfg!(test)).then(|| worker(ctx, check)),
            ..Default::default()
        }
    }
    pub fn button(&self, ui: &mut Ui) -> bool {
        if self.available.is_none() || self.downloading.is_some() {
            return false;
        }
        let (rect, hit) = ui.allocate_exact_size(vec2(30., 28.), Sense::click());
        if hit.hovered() {
            ui.painter()
                .rect_filled(rect, 0., ui.visuals().widgets.hovered.bg_fill);
        }
        let color = ui.visuals().hyperlink_color;
        let mut mesh = Mesh::default();
        for (y, bits) in [16, 16, 16, 146, 84, 56, 16, 257, 511u16]
            .into_iter()
            .enumerate()
        {
            for x in 0..9 {
                if bits & (1 << x) != 0 {
                    let p = rect.center() + vec2(x as f32 - 4., y as f32 - 4.) * pixel::UNIT;
                    mesh.add_colored_rect(
                        Rect::from_center_size(p, Vec2::splat(pixel::UNIT)),
                        color,
                    );
                }
            }
        }
        ui.painter().add(Shape::mesh(mesh));
        hit.on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(tr("Descargar, instalar y reiniciar TerraSprite"))
            .clicked()
    }
    pub fn busy(&self) -> bool {
        self.downloading.is_some()
    }
}

impl App {
    pub fn begin_update(&mut self, ctx: &Context) -> Result<()> {
        ensure!(
            !self.any_dirty(),
            tr("Guarda o cierra los documentos con cambios antes de actualizar.")
        );
        if let Some(asset) = self.updates.available.clone() {
            self.updates.downloading = Some(worker(ctx, move || download(asset)));
        }
        Ok(())
    }
    pub fn update_status(&mut self, ctx: &Context) -> Result<()> {
        if let Some(rx) = &self.updates.checking {
            match rx.try_recv() {
                Ok(result) => {
                    self.updates.available = result;
                    self.updates.checking = None;
                    ctx.request_repaint();
                }
                Err(TryRecvError::Disconnected) => self.updates.checking = None,
                Err(TryRecvError::Empty) => (),
            }
        }
        if let Some(rx) = &self.updates.downloading {
            let mut cancel = false;
            Modal::new("download".into()).show(ctx, |ui| {
                ui.heading(tr("Descargando actualización…"));
                cancel = ui.button(tr("Cancelar")).clicked();
            });
            if cancel {
                self.updates.downloading = None;
                return Ok(());
            }
            let result = match rx.try_recv() {
                Err(TryRecvError::Empty) => return Ok(()),
                Err(TryRecvError::Disconnected) => {
                    self.updates.downloading = None;
                    anyhow::bail!(tr("No se pudo descargar la actualización."));
                }
                Ok(result) => result,
            };
            self.updates.downloading = None;
            let staged = result.context(tr("No se pudo descargar la actualización."))?;
            ensure!(
                !self.any_dirty(),
                tr("Guarda o cierra los documentos con cambios antes de actualizar.")
            );
            let exe = std::env::current_exe()?;
            let old = replace(&exe, &staged, |path| Command::new(path).spawn().map(|_| ()))
                .context(tr("No se pudo instalar la actualización."))?;
            let _ = self_replace::self_delete_at(old);
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        Ok(())
    }
}

#[test]
fn menu_download_button_tracks_available_build() {
    let ctx = Context::default();
    let mut updates = Updates::default();
    let button_width = |updates: &Updates| {
        let mut width = 0.;
        let _ = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let left = ui.cursor().left();
                    assert!(!updates.button(ui));
                    width = ui.cursor().left() - left;
                });
            });
        });
        width
    };
    assert_eq!(button_width(&updates), 0.);
    updates.available = Some(Asset {
        url: String::new(),
        digest: String::new(),
        size: 100,
    });
    assert!(button_width(&updates) >= 30.);
    updates.downloading = Some(mpsc::channel().1);
    assert_eq!(button_width(&updates), 0.);
}

#[test]
fn only_exact_verified_release_is_installable() {
    let id = "a".repeat(40);
    let bytes = b"MZtest";
    let mut data = serde_json::json!({"tag_name":format!("build-{id}"),"draft":false,"prerelease":false,"assets":[{
        "name":"TerraSprite.exe","size":bytes.len(),"state":"uploaded","digest": format!("sha256:{:x}",Sha256::digest(bytes)),
        "browser_download_url":format!("https://github.com/{REPO}/releases/download/build-{id}/TerraSprite.exe")}]});
    let asset = release(&id, &data).unwrap();
    verify(&asset, bytes).unwrap();
    assert!(verify(&asset, b"MZfake").is_err());
    assert!(release(&"b".repeat(40), &data).is_none());
    data["assets"][0]["browser_download_url"] = "https://example.org/file.exe".into();
    assert!(release(&id, &data).is_none());
}

#[test]
fn replace_restores_previous_file_if_launch_fails() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let exe = dir.path().join("app.exe");
    let new = dir.path().join("download");
    fs::write(&exe, b"previous")?;
    fs::write(&new, b"next")?;
    assert!(replace(&exe, &new, |_| Err(std::io::Error::other("test"))).is_err());
    assert_eq!(fs::read(&exe)?, b"previous");
    fs::write(&new, b"next")?;
    let backup = replace(&exe, &new, |_| Ok(()))?;
    assert_eq!(fs::read(&exe)?, b"next");
    assert_eq!(fs::read(backup)?, b"previous");
    Ok(())
}
