use image::{GenericImage, RgbaImage};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use super::Result;

const PACKED: &str = "assets/packed";

#[derive(Deserialize)]
struct Manifest {
    sheets: BTreeMap<String, Sheet>,
    assets: Vec<Asset>,
    scenes: Vec<Scene>,
    palette_lut: Lut,
    palette_lut_3d: Entry,
    island_layout: Entry,
    data_maps: BTreeMap<String, Entry>,
}

#[derive(Deserialize)]
struct Sheet {
    file: String,
    size: [u32; 2],
}

#[derive(Deserialize)]
struct Asset {
    id: String,
    sheet: String,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    pixels: [u32; 2],
    raw: PathBuf,
}

#[derive(Deserialize)]
struct Scene {
    id: String,
    file: String,
    pixels: [u32; 2],
}

#[derive(Deserialize)]
struct Entry {
    file: String,
    size: [u32; 2],
}

#[derive(Deserialize)]
struct Lut {
    file: String,
    width: u32,
}

#[derive(Deserialize)]
struct Palette {
    colors: BTreeMap<String, String>,
    lighting: BTreeMap<String, BTreeMap<String, String>>,
}

impl Manifest {
    fn read(repo: &Path) -> Result<Self> {
        Ok(serde_json::from_slice(&fs::read(
            repo.join(PACKED).join("manifest.json"),
        )?)?)
    }
}

pub fn list(repo: &Path) -> Result {
    let manifest = Manifest::read(repo)?;
    for sheet in manifest.sheets.values() {
        let count = manifest
            .assets
            .iter()
            .filter(|asset| asset.sheet == sheet.file)
            .count();
        println!(
            "{} · {} × {} · {count} recursos",
            sheet.file, sheet.size[0], sheet.size[1]
        );
    }
    println!(
        "{} recursos en atlas · {} escenas",
        manifest.assets.len(),
        manifest.scenes.len()
    );
    Ok(())
}

pub fn validate(repo: &Path) -> Result {
    let manifest = Manifest::read(repo)?;
    let palette = colors(repo)?;
    for sheet in manifest.sheets.values() {
        let path = safe_path(&repo.join(PACKED), Path::new(&sheet.file))?;
        let image = open(&path, sheet.size)?;
        check_palette(&sheet.file, &image, &palette)?;
    }
    let mut ids = BTreeSet::new();
    for asset in &manifest.assets {
        if !ids.insert(&asset.id) {
            return Err(format!("Identificador duplicado: {}.", asset.id).into());
        }
        validate_asset(repo, &manifest, asset, &palette)?;
    }
    for scene in &manifest.scenes {
        check_name(&scene.id)?;
        let path = safe_path(&repo.join(PACKED), Path::new(&scene.file))?;
        check_palette(&scene.file, &open(&path, scene.pixels)?, &palette)?;
    }
    let packed = repo.join(PACKED);
    for map in manifest.data_maps.values() {
        open(&safe_path(&packed, Path::new(&map.file))?, map.size)?;
    }
    for (file, size) in [
        (&manifest.palette_lut.file, [manifest.palette_lut.width, 1]),
        (&manifest.palette_lut_3d.file, manifest.palette_lut_3d.size),
    ] {
        check_palette(
            file,
            &open(&safe_path(&packed, Path::new(file))?, size)?,
            &palette,
        )?;
    }
    let layout: serde_json::Value = serde_json::from_slice(&fs::read(safe_path(
        &packed,
        Path::new(&manifest.island_layout.file),
    )?)?)?;
    if layout["size"].is_array() && layout["size"] != serde_json::json!(manifest.island_layout.size)
    {
        return Err("El plano de la isla tiene dimensiones distintas al manifiesto.".into());
    }
    println!(
        "{} recursos, {} escenas y {} mapas de datos validados.",
        manifest.assets.len(),
        manifest.scenes.len(),
        manifest.data_maps.len()
    );
    Ok(())
}

pub fn rebuild(repo: &Path, output: &Path) -> Result {
    fs::create_dir_all(output)?;
    let output = output.canonicalize()?;
    if output.starts_with(repo.join("assets").canonicalize()?) {
        return Err("Elige una salida fuera de assets para preservar los PNG fuente.".into());
    }
    let manifest = Manifest::read(repo)?;
    let palette = colors(repo)?;
    let mut sheets = BTreeMap::new();
    for sheet in manifest.sheets.values() {
        // The original atlas supplies unlisted art, so retain it while placing all source sprites.
        let path = safe_path(&repo.join(PACKED), Path::new(&sheet.file))?;
        sheets.insert(sheet.file.as_str(), open(&path, sheet.size)?);
    }
    for asset in &manifest.assets {
        let image = validate_asset(repo, &manifest, asset, &palette)?;
        sheets
            .get_mut(asset.sheet.as_str())
            .expect("validated sheet")
            .copy_from(&image, asset.x, asset.y)?;
    }
    for (file, sheet) in sheets {
        let target = safe_path(&output, Path::new(file))?;
        sheet.save_with_format(target, image::ImageFormat::Png)?;
    }
    let preserved = [
        "manifest.json",
        "asset_index.md",
        manifest.palette_lut.file.as_str(),
        manifest.palette_lut_3d.file.as_str(),
        manifest.island_layout.file.as_str(),
    ];
    for file in preserved
        .into_iter()
        .chain(manifest.data_maps.values().map(|m| m.file.as_str()))
        .chain(manifest.scenes.iter().map(|scene| scene.file.as_str()))
    {
        let source = safe_path(&repo.join(PACKED), Path::new(file))?;
        let destination = safe_path(&output, Path::new(file))?;
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(source, destination)?;
    }
    println!("{}", output.display());
    Ok(())
}

fn validate_asset(
    repo: &Path,
    manifest: &Manifest,
    asset: &Asset,
    palette: &BTreeSet<[u8; 3]>,
) -> Result<RgbaImage> {
    check_name(&asset.id)?;
    let sheet = manifest
        .sheets
        .values()
        .find(|sheet| sheet.file == asset.sheet)
        .ok_or_else(|| format!("{} tiene un atlas desconocido.", asset.id))?;
    if [asset.w, asset.h] != asset.pixels
        || asset.w == 0
        || asset.h == 0
        || u64::from(asset.x) + u64::from(asset.w) > u64::from(sheet.size[0])
        || u64::from(asset.y) + u64::from(asset.h) > u64::from(sheet.size[1])
    {
        return Err(format!("Rectángulo inválido: {}.", asset.id).into());
    }
    if !asset.raw.starts_with("assets/raw_generated") {
        return Err(format!("PNG fuente fuera del catálogo: {}.", asset.raw.display()).into());
    }
    let source = safe_path(repo, &asset.raw)?;
    let override_path = repo
        .join("assets/hand_refined")
        .join(format!("{}.png", asset.id));
    let source_image = open(&source, asset.pixels)?;
    check_sprite(asset, &source_image, palette)?;
    if override_path.is_file() {
        let image = open(&override_path, asset.pixels)?;
        check_sprite(asset, &image, palette)?;
        Ok(image)
    } else {
        Ok(source_image)
    }
}

fn safe_path(root: &Path, path: &Path) -> Result<PathBuf> {
    if path.as_os_str().is_empty()
        || !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(format!("Ruta inválida en el manifiesto: {}.", path.display()).into());
    }
    Ok(root.join(path))
}

fn open(path: &Path, [w, h]: [u32; 2]) -> Result<RgbaImage> {
    let image = image::open(path)
        .map_err(|error| format!("{}: {error}", path.display()))?
        .into_rgba8();
    if image.dimensions() != (w, h) {
        return Err(format!(
            "{} mide {:?}, se esperaba {w} × {h}.",
            path.display(),
            image.dimensions()
        )
        .into());
    }
    Ok(image)
}

fn colors(repo: &Path) -> Result<BTreeSet<[u8; 3]>> {
    let palette: Palette = serde_json::from_slice(&fs::read(
        repo.join("data/art/palettes/strata_core_v1.json"),
    )?)?;
    palette
        .colors
        .values()
        .chain(palette.lighting.values().flat_map(BTreeMap::values))
        .map(|hex| {
            let invalid = || format!("Color inválido: {hex}.");
            let digits = hex
                .strip_prefix('#')
                .filter(|value| value.len() == 6 && value.is_ascii())
                .ok_or_else(invalid)?;
            let value = u32::from_str_radix(digits, 16).map_err(|_| invalid())?;
            let [_, r, g, b] = value.to_be_bytes();
            Ok([r, g, b])
        })
        .collect()
}

fn check_palette(name: &str, image: &RgbaImage, palette: &BTreeSet<[u8; 3]>) -> Result {
    if image.pixels().any(|pixel| {
        let [r, g, b, alpha] = pixel.0;
        alpha != 0 && (alpha != 255 || !palette.contains(&[r, g, b]))
    }) {
        return Err(format!("{name} contiene píxeles fuera de paleta o semitransparentes.").into());
    }
    Ok(())
}

fn check_name(id: &str) -> Result {
    let mut parts = id.split('_');
    let category = parts.next().unwrap_or_default();
    let _culture = parts.next();
    let era = parts.next().unwrap_or_default();
    let _variant = parts.next();
    let state = parts.next().unwrap_or_default();
    let categories = [
        "terrain",
        "water",
        "vegetation",
        "prop",
        "building",
        "character",
        "portrait",
        "profession",
        "effect",
        "scene",
        "icon",
        "ui",
        "narrative",
        "fauna",
    ];
    let eras = [
        "origins",
        "village",
        "town",
        "institutions",
        "industry",
        "networks",
        "contemporary",
        "future",
    ];
    let states = [
        "base",
        "intact",
        "construction",
        "damaged",
        "idle",
        "working",
        "walking-a",
        "walking-b",
        "walking-c",
        "walking-d",
        "loop",
        "flow-1",
        "flow-2",
        "flow-3",
        "flap-a",
        "flap-b",
        "puff-a",
        "puff-b",
        "puff-c",
        "sleeping",
        "socializing",
        "eating",
        "carrying",
        "celebrating",
        "arguing",
        "grieving",
        "illness",
        "overlay",
        "dawn",
        "noon",
        "sunset",
        "night",
        "neutral",
        "content",
        "curious",
        "confident",
        "worried",
        "tired",
        "angry",
    ];
    let valid_segments = id.split(['_', '-']).all(|word| {
        !word.is_empty()
            && word
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    });
    if parts.next().is_some()
        || !valid_segments
        || !categories.contains(&category)
        || !eras.contains(&era)
        || !states.contains(&state)
    {
        return Err(format!("Identificador de arte inválido: {id}.").into());
    }
    Ok(())
}

fn check_sprite(asset: &Asset, image: &RgbaImage, palette: &BTreeSet<[u8; 3]>) -> Result {
    check_palette(&asset.id, image, palette)?;
    if !image.pixels().any(|pixel| pixel.0[3] == 255) {
        return Err(format!("{} es completamente transparente.", asset.id).into());
    }
    let pixel = |x, y| {
        let p = image.get_pixel(x, y);
        (p.0[3] != 0).then_some(p)
    };
    for y in 0..asset.h - 1 {
        for x in 0..asset.w - 1 {
            let [a, b, c, d] = [
                pixel(x, y),
                pixel(x + 1, y),
                pixel(x, y + 1),
                pixel(x + 1, y + 1),
            ];
            if a.is_some() && b.is_some() && a == d && b == c && a != b {
                return Err(format!("{} contiene un tramado de tablero.", asset.id).into());
            }
        }
    }
    let mut isolated = 0;
    for y in 1..asset.h - 1 {
        for x in 1..asset.w - 1 {
            let center = pixel(x, y);
            if center.is_some()
                && [
                    pixel(x - 1, y),
                    pixel(x + 1, y),
                    pixel(x, y - 1),
                    pixel(x, y + 1),
                ]
                .into_iter()
                .all(|neighbor| neighbor.is_some() && neighbor != center)
            {
                isolated += 1;
            }
        }
    }
    let limit = match asset.sheet.as_str() {
        "portraits.png" | "ui.png" => 40,
        "sprites_tall.png" => 26,
        _ => 14,
    };
    if isolated > limit {
        return Err(format!(
            "{} contiene {isolated} píxeles aislados. Límite: {limit}.",
            asset.id
        )
        .into());
    }
    Ok(())
}

/// `arte generate [salida]`: render every procedural asset from `data/art/recipes` into `salida/<carpeta>/<id>.png`
/// (same layout as `assets/raw_generated`). Refuses to write inside `assets`, so committed art is never overwritten.
pub fn generate(repo: &Path, output: &Path) -> Result {
    fs::create_dir_all(output)?;
    let output = output.canonicalize()?;
    if output.starts_with(repo.join("assets").canonicalize()?) {
        return Err("Elige una salida fuera de assets para preservar los PNG fuente.".into());
    }
    let pal = strata_art::palette::Palette::load(repo)?;
    let all = strata_art::generate::generate_all(repo)?;
    for g in &all {
        let dir = output.join(g.dir);
        fs::create_dir_all(&dir)?;
        strata_art::generate::to_image(&pal, g)?
            .save_with_format(dir.join(format!("{}.png", g.id)), image::ImageFormat::Png)?;
    }
    println!("{} recursos generados en {}", all.len(), output.display());
    Ok(())
}

/// `arte pack [salida]`: pack the generated art into sheets, data maps, palette LUTs, scenes, island layout, manifest and index under `salida`.
pub fn pack(repo: &Path, output: &Path) -> Result {
    fs::create_dir_all(output)?;
    let output = output.canonicalize()?;
    if output.starts_with(repo.join("assets").canonicalize()?) {
        return Err(
            "Elige una salida fuera de assets para preservar los archivos empaquetados.".into(),
        );
    }
    let pal = strata_art::palette::Palette::load(repo)?;
    let rc = strata_art::recipes::Recipes::load(repo, true)?;
    let specs = strata_art::specs::expand_specs(&rc)?;
    let built = strata_art::assemble::assemble(
        &rc,
        &pal,
        strata_art::pack::pack(repo, &rc, &specs, &pal)?,
    )?;
    fs::create_dir_all(output.join("scenes"))?;
    for (name, im) in &built.images {
        im.save_with_format(output.join(name), image::ImageFormat::Png)?;
    }
    for (name, text) in &built.texts {
        fs::write(output.join(name), text)?;
    }
    println!(
        "{} imágenes y {} textos (manifest, layout, índice) en {}",
        built.images.len(),
        built.texts.len(),
        output.display()
    );
    Ok(())
}

/// `arte palette [salida]`: regenerate `strata_core_v1.json` (UI tokens, ramps and the three lighting grades).
/// Never writes inside `data/art/palettes`, so the committed palette is only replaced on purpose.
pub fn palette(repo: &Path, output: &Path) -> Result {
    fs::create_dir_all(output)?;
    let output = output.canonicalize()?;
    if output.starts_with(repo.join("data/art/palettes").canonicalize()?) {
        return Err("Elige una salida fuera de data/art/palettes para preservar la paleta.".into());
    }
    let path = output.join("strata_core_v1.json");
    fs::write(&path, strata_art::palette_gen::palette_json())?;
    println!("Paleta generada en {}", path.display());
    Ok(())
}

/// `arte verify`: the generator must reproduce every committed PNG in `assets/raw_generated` pixel for pixel.
/// Generated assets without a committed PNG are only counted (new art awaiting its first commit).
pub fn verify(repo: &Path) -> Result {
    let pal = strata_art::palette::Palette::load(repo)?;
    let all = strata_art::generate::generate_all(repo)?;
    let (mut same, mut fresh, mut bad) = (0, 0, vec![]);
    let mut seen = BTreeSet::new();
    for g in &all {
        let path = repo.join(format!("assets/raw_generated/{}/{}.png", g.dir, g.id));
        seen.insert(path.clone());
        if !path.exists() {
            fresh += 1;
            continue;
        }
        let mine = strata_art::generate::to_image(&pal, g)?;
        let want = image::open(&path)?.to_rgba8();
        let diff = mine
            .pixels()
            .zip(want.pixels())
            .filter(|(a, b)| a != b)
            .count();
        if mine.dimensions() != want.dimensions() || diff > 0 {
            bad.push(format!("{}/{}: {diff} píxeles distintos", g.dir, g.id));
        } else {
            same += 1;
        }
    }
    let mut orphans = vec![];
    for entry in fs::read_dir(repo.join("assets/raw_generated"))? {
        let dir = entry?.path();
        if !dir.is_dir() {
            continue;
        }
        for file in fs::read_dir(&dir)? {
            let file = file?.path();
            if file.extension().is_some_and(|e| e == "png") && !seen.contains(&file) {
                orphans.push(
                    file.strip_prefix(repo)
                        .unwrap_or(&file)
                        .display()
                        .to_string(),
                );
            }
        }
    }
    if !bad.is_empty() || !orphans.is_empty() {
        return Err(format!(
            "El generador no reproduce el arte guardado.\n{}\nSin receta: {}",
            bad.join("\n"),
            orphans.join(", ")
        )
        .into());
    }
    println!("{same} PNG reproducidos píxel a píxel · {fresh} nuevos sin PNG guardado");
    let committed = fs::read_to_string(repo.join("data/art/palettes/strata_core_v1.json"))?;
    if committed != strata_art::palette_gen::palette_json() {
        return Err(
            "La paleta generada no coincide con data/art/palettes/strata_core_v1.json.".into(),
        );
    }
    println!("Paleta idéntica a data/art/palettes/strata_core_v1.json");
    // The committed sheets contain no world kit, so compare them with a packing run that leaves it out.
    let rc = strata_art::recipes::Recipes::load(repo, false)?;
    let specs = strata_art::specs::expand_specs(&rc)?;
    let built = strata_art::assemble::assemble(
        &rc,
        &pal,
        strata_art::pack::pack(repo, &rc, &specs, &pal)?,
    )?;
    let files = strata_art::assemble::check_committed(repo, &built)?;
    println!("{files} archivos empaquetados (hojas, mapas, LUT, escenas, layout, manifest, índice) idénticos a assets/packed");
    Ok(())
}
