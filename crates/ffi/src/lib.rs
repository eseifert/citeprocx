//! C interface of citeprocx: `libciteprocx` and `citeprocx.h`.
//!
//! This is the only crate with `unsafe` code. It converts between C and Rust
//! and does nothing else. The rules that all functions follow stand at the
//! start of the header, see `cbindgen.toml`.

#![allow(non_camel_case_types)]

mod boundary;
mod changes;
mod citation;
mod document;
mod error;
mod languages;
mod limits;
mod locale;
#[cfg(any(target_family = "wasm", test))]
mod memory;
mod reference;
mod runs;
mod style;
mod texts;

pub use changes::*;
pub use citation::*;
pub use document::*;
pub use error::*;
pub use languages::*;
pub use limits::*;
pub use locale::*;
#[cfg(target_family = "wasm")]
pub use memory::*;
pub use reference::*;
pub use runs::*;
pub use style::*;
pub use texts::*;

/// Changes with every incompatible change of the functions in this header.
pub const CPX_ABI_VERSION: u32 = 1;

/// Returns the `CPX_ABI_VERSION` of the library. Programs that load it at run
/// time should compare it with that of the header they were made for.
#[unsafe(no_mangle)]
pub extern "C" fn cpx_abi_version() -> u32 {
    CPX_ABI_VERSION
}

/// Returns the version of the library as `major << 16 | minor << 8 | patch`.
#[unsafe(no_mangle)]
pub extern "C" fn cpx_version() -> u32 {
    let part = |text: &str| text.parse::<u32>().unwrap_or(0) & 0xff;
    (part(env!("CARGO_PKG_VERSION_MAJOR")) << 16)
        | (part(env!("CARGO_PKG_VERSION_MINOR")) << 8)
        | part(env!("CARGO_PKG_VERSION_PATCH"))
}

#[cfg(test)]
#[allow(clippy::undocumented_unsafe_blocks)]
mod tests;
