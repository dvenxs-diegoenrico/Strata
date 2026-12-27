//! Carries only the art the Bevy game reads. The packed sheets and their manifest serve every
//! front of the art pipeline; this makes the small copies this game embeds, in `OUT_DIR`, and
//! leaves `assets/` alone:
//!
//! - `sprites.png`: the ground patterns and the twelve drawn characters (`atlas`), packed again.
//! - `manifest.json`: where those and the badge icons sit, without the notes of the pipeline.
//! - `water_normal.png`, `cloud_shadow_albedo.png`: at the size the shader reads them (`hd2d`).
//!
//! Tests in `atlas`, `icons` and `hd2d` compare each copy with its source.
use std::env;
use std::error::Error;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

#[path = "src/shrink.rs"]
mod shrink;

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

const SPRITES: &str = "sprites.png";
const ICONS: &str = "icons.png";
/// The ground patterns of the relief (`relief::SPRITES`).
const GROUND: [&str; 3] = ["terrain_", "water_", "vegetation_"];
/// The drawn people (`WOMEN` and `MEN` in `people`).
const PEOPLE: [&str; 12] = [
    "mara", "sela", "nia", "lumi", "yara", "zuri", "tomas", "iven", "odo", "kerr", "brann", "hale",
];
/// Texels per side of the HD textures as the game keeps them (`hd2d::TEXTURE_SIZE`).
const TEXTURE_SIZE: u32 = 128;

fn main() -> Result {
    let assets = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("../../assets");
    let out = PathBuf::from(env::var("OUT_DIR")?);
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/shrink.rs");
    sprites(&assets.join("packed"), &out)?;
    for name in ["water_normal.png", "cloud_shadow_albedo.png"] {
        let (width, height, rgba) = read(&assets.join("hd/textures").join(name))?;
        if width != height {
            return Err(format!("{name} is not square").into());
        }
        let small = shrink::shrink(&rgba, width, TEXTURE_SIZE);
        write(&out.join(name), TEXTURE_SIZE, TEXTURE_SIZE, &small)?;
    }
    Ok(())
}

fn wanted(id: &str) -> bool {
    GROUND.iter().any(|kind| id.starts_with(kind))
        || PEOPLE
            .iter()
            .any(|name| id.contains(&format!("_{name}-adult_")))
}

/// Packs the wanted sprites in rows, in the order of the sheet, and writes where they went.
fn sprites(packed: &Path, out: &Path) -> Result {
    let path = packed.join("manifest.json");
    println!("cargo::rerun-if-changed={}", path.display());
    let manifest: Value = serde_json::from_slice(&fs::read(&path)?)?;
    let listed = manifest["assets"].as_array().ok_or("no assets")?;
    let on = |sheet: &str| {
        let sheet = sheet.to_owned();
        listed.iter().filter(move |entry| entry["sheet"] == sheet)
    };
    let id = |entry: &Value| entry["id"].as_str().unwrap_or_default().to_owned();
    let number = |value: &Value| -> Result<usize> {
        Ok(value.as_u64().ok_or("the manifest lacks a number")? as usize)
    };

    let grid = &manifest["sheets"]["sprites"];
    let (cell_w, cell_h) = (number(&grid["cell"][0])?, number(&grid["cell"][1])?);
    let (width, _, sheet) = read(&packed.join(SPRITES))?;
    let width = width as usize;
    let columns = width / cell_w;
    let kept: Vec<&Value> = on(SPRITES).filter(|entry| wanted(&id(entry))).collect();
    let height = kept.len().div_ceil(columns) * cell_h;
    let mut small = vec![0u8; width * height * 4];
    let mut assets = Vec::new();
    for (at, entry) in kept.into_iter().enumerate() {
        let [x, y, w, h] = ["x", "y", "w", "h"].map(|key| number(&entry[key]));
        let (x, y, w, h) = (x?, y?, w?, h?);
        if w > cell_w || h > cell_h {
            return Err(format!("{} is larger than its cell", id(entry)).into());
        }
        let (left, top) = (at % columns * cell_w, at / columns * cell_h);
        for row in 0..h {
            let from = ((y + row) * width + x) * 4;
            let to = ((top + row) * width + left) * 4;
            small[to..to + w * 4].copy_from_slice(&sheet[from..from + w * 4]);
        }
        assets.push(json!({
            "id": id(entry), "sheet": SPRITES, "x": left, "y": top, "w": w, "h": h,
        }));
    }
    write(&out.join(SPRITES), width as u32, height as u32, &small)?;
    // The badges keep their sheet whole.
    assets.extend(on(ICONS).map(|entry| {
        json!({
            "id": entry["id"], "sheet": ICONS,
            "x": entry["x"], "y": entry["y"], "w": entry["w"], "h": entry["h"],
        })
    }));
    let manifest = json!({
        "sheets": {
            "sprites": { "file": SPRITES, "cell": [cell_w, cell_h], "size": [width, height] },
        },
        "assets": assets,
    });
    fs::write(out.join("manifest.json"), manifest.to_string())?;
    Ok(())
}

/// A PNG of 8 bits a channel, with or without alpha, as RGBA.
fn read(path: &Path) -> Result<(u32, u32, Vec<u8>)> {
    println!("cargo::rerun-if-changed={}", path.display());
    let mut reader = png::Decoder::new(BufReader::new(File::open(path)?)).read_info()?;
    let mut data = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or("a texture is too large")?
    ];
    let info = reader.next_frame(&mut data)?;
    data.truncate(info.buffer_size());
    let rgba = match (info.color_type, info.bit_depth) {
        (png::ColorType::Rgba, png::BitDepth::Eight) => data,
        (png::ColorType::Rgb, png::BitDepth::Eight) => data
            .chunks_exact(3)
            .flat_map(|texel| [texel[0], texel[1], texel[2], 255])
            .collect(),
        other => return Err(format!("{}: {other:?} is not handled", path.display()).into()),
    };
    Ok((info.width, info.height, rgba))
}

fn write(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result {
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    encoder.write_header()?.write_image_data(rgba)?;
    Ok(())
}
