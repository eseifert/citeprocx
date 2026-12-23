#![no_main]

use citeprocx::{Limits, Locale};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = Locale::parse(data, &Limits::default());
});
