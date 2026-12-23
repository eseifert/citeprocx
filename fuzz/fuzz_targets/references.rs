#![no_main]

use citeprocx::{Limits, Reference};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    for reference in Reference::parse_all(data, &Limits::default()).unwrap_or_default() {
        let _ = reference.id();
    }
});
