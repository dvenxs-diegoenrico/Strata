//! An `inventory` that collects nothing, in place of the crate of that name (see `[patch]` in the
//! workspace's `Cargo.toml`).
//!
//! Bevy's `Reflect` derive signs every type of the engine up in `inventory`, for editors, scene
//! files and remote inspectors that look types up by name. The sign-up runs before `main`, so the
//! linker has to keep the reflection code of every type, used or not. Strata has none of those
//! tools: here the sign-up is empty, and what nothing calls is left out of the program.
//!
//! If Strata ever loads Bevy scenes or animates by property name, take the `[patch]` out and turn
//! on Bevy's `reflect_auto_register`. Same names as inventory 0.3, only what Bevy uses.
#![no_std]
#![allow(non_camel_case_types)]

/// What can be collected. Nothing is.
pub trait Collect: Sync + Sized + 'static {}

mod value {
    pub use crate::list::iter::iter;
}

mod list {
    /// Everything submitted for `T`: always empty. Both a type and a value, like the original.
    pub enum iter<T> {
        #[doc(hidden)]
        __Phantom(core::marker::PhantomData<T>),
        iter,
    }

    pub use crate::value::*;
}

pub use list::*;

impl<T: Collect> IntoIterator for iter<T> {
    type Item = &'static T;
    type IntoIter = core::iter::Empty<&'static T>;

    fn into_iter(self) -> Self::IntoIter {
        core::iter::empty()
    }
}

#[macro_export]
macro_rules! collect {
    ($ty:ty) => {
        impl $crate::Collect for $ty {}
    };
}

/// Takes the submission and lets it go.
#[macro_export]
macro_rules! submit {
    ($($value:tt)*) => {};
}

#[cfg(test)]
mod tests {
    struct Entry;
    crate::collect!(Entry);
    crate::submit! { Entry }

    #[test]
    fn nothing_is_collected() {
        assert_eq!(crate::iter::<Entry>.into_iter().count(), 0);
        let _ = Entry;
    }
}
