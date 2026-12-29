use crate::i18n::tr;
use anyhow::{ensure, Result};
use image::RgbaImage;
use std::{io::Read, path::Path};
fn byte(r: &mut &[u8]) -> Result<usize> {
    let mut b = [0];
    r.read_exact(&mut b)?;
    Ok(b[0] as usize)
}
fn word(r: &mut &[u8]) -> Result<usize> {
    Ok(byte(r)? * 256 + byte(r)?)
}
fn int(r: &mut &[u8]) -> Result<usize> {
    let mut b = [0; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b) as usize)
}
pub fn read(path: &Path) -> Result<RgbaImage> {
    let data = std::fs::read(path)?;
    ensure!(
        data.starts_with(b"XNBw\x05") && data.len() >= 10,
        tr("XNB incompatible")
    );
    let mut r = &data[6..];
    ensure!(int(&mut r)? == data.len(), tr("XNB incompleto"));
    let mut raw = Vec::new();
    if data[5] & 128 != 0 {
        let size = int(&mut r)?;
        ensure!(size <= 268435456, tr("XNB demasiado grande"));
        let mut decoder = lzxd::Lzxd::new(lzxd::WindowSize::KB64);
        while raw.len() < size {
            let first = byte(&mut r)?;
            let (count, len) = if first == 255 {
                (word(&mut r)?, word(&mut r)?)
            } else {
                (32768, first * 256 + byte(&mut r)?)
            };
            ensure!(
                count > 0 && count <= 32768 && len > 0 && len <= r.len(),
                tr("Bloque LZX inválido")
            );
            raw.extend_from_slice(decoder.decompress_next(&r[..len], count)?);
            r = &r[len..];
        }
        ensure!(raw.len() == size, tr("Longitud incorrecta"));
        r = &raw;
    }
    ensure!(byte(&mut r)? == 1, tr("Lectores XNB incompatibles"));
    let mut len = byte(&mut r)?;
    if len >= 128 {
        len = (len & 127) + (byte(&mut r)? << 7)
    }
    ensure!(
        r.len() >= len + 4 && r.starts_with(b"Microsoft.Xna.Framework.Content.Texture2DReader"),
        tr("Se esperaba Texture2D")
    );
    r = &r[len + 4..];
    ensure!(
        byte(&mut r)? == 0 && byte(&mut r)? == 1 && int(&mut r)? == 0,
        tr("Formato no RGBA")
    );
    let w = int(&mut r)?;
    let h = int(&mut r)?;
    ensure!(
        w > 0
            && h > 0
            && w <= 16384
            && h <= 16384
            && int(&mut r)? > 0
            && int(&mut r)? == w * h * 4
            && r.len() >= w * h * 4,
        tr("Dimensiones incorrectas")
    );
    let mut pixels = r[..w * h * 4].to_vec();
    for p in pixels.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a > 0 {
            for c in &mut p[..3] {
                *c = (((*c as u32) * 255 + a / 2) / a).min(255) as u8;
            }
        } else {
            p.fill(0)
        }
    }
    Ok(RgbaImage::from_raw(w as u32, h as u32, pixels).unwrap())
}
#[test]
#[ignore]
fn catalog() {
    let mut n = 0;
    for e in walkdir::WalkDir::new(crate::SOURCE)
        .into_iter()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|v| v == "xnb"))
    {
        read(e.path()).unwrap_or_else(|err| panic!("{}: {err}", e.path().display()));
        n += 1;
    }
    println!("{n} XNB");
    assert!(n > 0);
}
