#![no_main]

use citeprocx::{Limits, StyleFile};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(StyleFile::Independent(style)) = StyleFile::parse(data, &Limits::default()) {
        assert!(style.warnings().len() <= 100);
        // Callers use the codes as file names.
        for code in style.locales(std::str::from_utf8(data).ok()) {
            assert!(code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
        }
    }
});
