//! La partida guardada: la repetición de la partida (semilla y órdenes) más la vida seguida y las
//! observadas, con una suma de control. Los guardados del juego anterior (macroquad) se siguen
//! cargando. Si al cargar la historia rehecha no es la guardada (cambiaron las reglas),
//! `Slot::notice` trae el aviso para el jugador.
use std::collections::BTreeSet;

use strata_sim::demo_world::World;
use strata_sim::hash::Hasher;
use strata_sim::replay::{self, MAX_SAVE_BYTES};

const MAGIC: &[u8; 8] = b"STRATAB1";
pub const MAX_FILE: usize = MAX_SAVE_BYTES + 16 * 1024 * 1024;

pub struct Slot {
    pub world: World,
    pub watched: BTreeSet<usize>,
    pub followed: Option<usize>,
    /// What to tell the player when the load rebuilt another history than the one saved
    /// (`replay::Fidelity::notice`), for example after an update changed the rules.
    pub notice: Option<&'static str>,
}

pub fn encode(world: &World, watched: &BTreeSet<usize>, followed: Option<usize>) -> Vec<u8> {
    let replay = replay::encode(world);
    let mut data = MAGIC.to_vec();
    data.extend_from_slice(&(replay.len() as u32).to_le_bytes());
    let current = followed.map_or(u32::MAX, |id| id as u32);
    data.extend_from_slice(&current.to_le_bytes());
    data.extend_from_slice(&replay);
    for &id in watched {
        data.extend_from_slice(&(id as u32).to_le_bytes());
    }
    for word in Hasher::default().bytes(&data).digest_parts() {
        data.extend_from_slice(&word.to_le_bytes());
    }
    data
}

pub fn decode(bytes: &[u8]) -> Result<Slot, &'static str> {
    if !bytes.starts_with(MAGIC) {
        return replay::restore_checked(bytes).map(|(world, fidelity)| Slot {
            world,
            watched: BTreeSet::new(),
            followed: None,
            notice: fidelity.notice(),
        });
    }
    if bytes.len() < 24 || bytes.len() > MAX_FILE {
        return Err("El guardado está incompleto.");
    }
    let (data, checksum) = bytes.split_at(bytes.len() - 8);
    let expected = [word(checksum), word(&checksum[4..])];
    if Hasher::default().bytes(data).digest_parts() != expected {
        return Err("Partida dañada.");
    }
    let len = word(&data[8..]) as usize;
    if len > MAX_SAVE_BYTES || len > data.len() - 16 {
        return Err("El guardado está incompleto.");
    }
    let (world, fidelity) = replay::restore_checked(&data[16..16 + len])?;
    let ids = &data[16 + len..];
    if !ids.len().is_multiple_of(4) || ids.len() / 4 > world.people().len() {
        return Err("Listado de seguidos inválido.");
    }
    let followed = match word(&data[12..]) {
        u32::MAX => None,
        id if world.try_person(id as usize).is_some() => Some(id as usize),
        _ => return Err("Habitante desconocido en la partida."),
    };
    let mut watched = BTreeSet::new();
    for chunk in ids.chunks_exact(4) {
        let id = word(chunk) as usize;
        if world.try_person(id).is_none() || !watched.insert(id) {
            return Err("Listado de seguidos inválido.");
        }
    }
    Ok(Slot {
        world,
        watched,
        followed,
        notice: fidelity.notice(),
    })
}

fn word(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[..4].try_into().expect("validated byte range"))
}

/// The save file on a desktop: written whole to a temporary file and renamed, so a crash never
/// leaves half a save.
#[cfg(not(target_arch = "wasm32"))]
pub mod file {
    use super::MAX_FILE;
    use std::env;
    use std::fs::{self, File, OpenOptions};
    use std::io::{Read, Write};
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    pub fn write(path: &Path, bytes: &[u8]) -> Result<(), &'static str> {
        let parent = path
            .parent()
            .ok_or("No se encontró la carpeta de la partida.")?;
        fs::create_dir_all(parent).map_err(|_| "No se pudo crear la carpeta de partidas.")?;
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let temporary = parent.join(format!("slot-{}-{nonce}.tmp", std::process::id()));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|_| "No se pudo abrir el archivo de guardado.")?;
        let written = file.write_all(bytes).and_then(|()| file.sync_all());
        drop(file);
        if written.and_then(|()| fs::rename(&temporary, path)).is_err() {
            let _ = fs::remove_file(&temporary);
            return Err("No se pudo guardar la partida.");
        }
        Ok(())
    }

    pub fn read(path: &Path) -> Result<Vec<u8>, &'static str> {
        let file = File::open(path).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                "Todavía no hay una partida guardada."
            } else {
                "No se pudo abrir la partida."
            }
        })?;
        let mut bytes = Vec::new();
        file.take((MAX_FILE + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|_| "No se pudo leer la partida.")?;
        Ok(bytes)
    }

    /// Where both games keep the one saved game.
    pub fn default_path() -> Result<PathBuf, &'static str> {
        let dir = if cfg!(windows) {
            env::var_os("LOCALAPPDATA").map(PathBuf::from)
        } else if cfg!(target_os = "macos") {
            env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
        } else {
            env::var_os("XDG_DATA_HOME")
                .filter(|path| PathBuf::from(path).is_absolute())
                .map(PathBuf::from)
                .or_else(|| {
                    env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
                })
        };
        dir.map(|base| base.join("Strata Demo").join("partida.strata"))
            .ok_or("El sistema no indicó una carpeta de partidas.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_more_than_ten_residents_and_reads_previous_raw_replays() {
        let mut world = World::new(42, 1_100);
        world.advance();
        let watched: BTreeSet<_> = (0..25).collect();
        let mut content = encode(&world, &watched, Some(24));
        let stored = decode(&content).unwrap();
        assert_eq!(stored.watched, watched);
        assert_eq!(stored.followed, Some(24));
        assert_eq!(stored.world.towns(), world.towns());
        let old = decode(&replay::encode(&world)).unwrap();
        assert!(old.watched.is_empty());
        assert!(old.followed.is_none());
        content[10] ^= 1;
        assert!(decode(&content).is_err());
    }

    #[test]
    fn a_campaign_that_loads_into_the_world_it_saved_has_nothing_to_report() {
        use strata_sim::campaign::{CampaignOptions, Difficulty};
        let mut world =
            World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..30 {
            world.advance_day();
        }
        let slot = decode(&encode(&world, &BTreeSet::new(), None)).unwrap();
        assert_eq!(slot.notice, None);
        assert_eq!(
            replay::state_digest(&slot.world),
            replay::state_digest(&world)
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_save_on_disk_comes_back_whole() {
        let dir = std::env::temp_dir().join(format!("strata-save-{}", std::process::id()));
        let path = dir.join("partida.strata");
        let mut world = World::new(9, 1_100);
        world.advance();
        assert!(file::read(&path).is_err());
        file::write(&path, &encode(&world, &BTreeSet::new(), None)).unwrap();
        let back = decode(&file::read(&path).unwrap()).unwrap();
        assert_eq!(back.world.towns(), world.towns());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
