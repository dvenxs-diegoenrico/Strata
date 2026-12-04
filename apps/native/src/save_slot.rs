use std::collections::BTreeSet;
use strata_sim::demo_world::World;
use strata_sim::hash::Hasher;
use strata_sim::replay::{self, MAX_SAVE_BYTES};

const MAGIC: &[u8; 8] = b"STRATAB1";
const MAX_FILE: usize = MAX_SAVE_BYTES + 16 * 1024 * 1024;

pub struct Slot {
    pub world: World,
    pub watched: BTreeSet<usize>,
    pub followed: Option<usize>,
}

pub fn save(
    world: &World,
    watched: &BTreeSet<usize>,
    followed: Option<usize>,
) -> Result<(), &'static str> {
    platform::write(&encode(world, watched, followed))
}

pub fn load() -> Result<Slot, &'static str> {
    decode(&platform::read()?)
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use super::MAX_FILE;
    use std::env;
    use std::fs::{self, File, OpenOptions};
    use std::io::{Read, Write};
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    pub(super) fn write(bytes: &[u8]) -> Result<(), &'static str> {
        let path = slot_path()?;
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

    pub(super) fn read() -> Result<Vec<u8>, &'static str> {
        let file = File::open(slot_path()?).map_err(|error| {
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

    fn slot_path() -> Result<PathBuf, &'static str> {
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

#[cfg(target_arch = "wasm32")]
mod platform {
    use super::MAX_FILE;

    #[link(wasm_import_module = "env")]
    extern "C" {
        fn strata_web_save(data: *const u8, size: usize) -> i32;
        fn strata_web_size() -> i32;
        fn strata_web_load(data: *mut u8, size: usize) -> i32;
    }

    #[no_mangle]
    extern "C" fn strata_crate_version() -> u32 {
        1
    }

    pub(super) fn write(bytes: &[u8]) -> Result<(), &'static str> {
        // The host synchronously copies exactly this immutable slice.
        let result = unsafe { strata_web_save(bytes.as_ptr(), bytes.len()) };
        if result == 1 {
            Ok(())
        } else {
            Err("El navegador no pudo guardar la partida.")
        }
    }

    pub(super) fn read() -> Result<Vec<u8>, &'static str> {
        let size = unsafe { strata_web_size() };
        let size = match size {
            0 => return Err("Todavía no hay una partida guardada."),
            n if n > 0 && n as usize <= MAX_FILE => n as usize,
            _ => return Err("No se pudo abrir la partida del navegador."),
        };
        let mut bytes = vec![0; size];
        // The host copies into this allocated slice only when the recorded size matches.
        let result = unsafe { strata_web_load(bytes.as_mut_ptr(), size) };
        if result == 1 {
            Ok(bytes)
        } else {
            Err("No se pudo leer la partida del navegador.")
        }
    }
}

fn encode(world: &World, watched: &BTreeSet<usize>, followed: Option<usize>) -> Vec<u8> {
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

fn decode(bytes: &[u8]) -> Result<Slot, &'static str> {
    if !bytes.starts_with(MAGIC) {
        return replay::restore(bytes).map(|world| Slot {
            world,
            watched: BTreeSet::new(),
            followed: None,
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
    let world = replay::restore(&data[16..16 + len])?;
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
    })
}

fn word(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[..4].try_into().expect("validated byte range"))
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
}
