//! The saved game. The format, and the file on a desktop, are shared with the Bevy game in
//! `strata_panels::save`, so a game saved in one loads in the other. Only the browser's storage
//! stays here.
use std::collections::BTreeSet;
use strata_sim::demo_world::World;

pub use strata_panels::save::Slot;
use strata_panels::save::{decode, encode};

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
    use strata_panels::save::file;

    pub(super) fn write(bytes: &[u8]) -> Result<(), &'static str> {
        file::write(&file::default_path()?, bytes)
    }

    pub(super) fn read() -> Result<Vec<u8>, &'static str> {
        file::read(&file::default_path()?)
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    use strata_panels::save::MAX_FILE;

    const KEY: &str = "strata.partida.v1";

    pub(super) fn write(bytes: &[u8]) -> Result<(), &'static str> {
        let encoded = STANDARD.encode(bytes);
        quad_storage_sys::set(KEY, &encoded);
        if quad_storage_sys::get(KEY).as_deref() == Some(&encoded) {
            Ok(())
        } else {
            Err("El navegador no pudo guardar la partida.")
        }
    }

    pub(super) fn read() -> Result<Vec<u8>, &'static str> {
        let encoded = quad_storage_sys::get(KEY).ok_or("Todavía no hay una partida guardada.")?;
        if encoded.len() > MAX_FILE.div_ceil(3) * 4 {
            return Err("Tamaño de partida inválido.");
        }
        STANDARD
            .decode(encoded)
            .map_err(|_| "No se pudo leer la partida del navegador.")
    }
}
