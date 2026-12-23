//! Promises of the interface that no other test would notice.

use citeprocx::{
    Abbreviations, Document, Error, Limits, Locale, Multilingual, Reference, Style, StyleFile,
};

#[test]
fn threads_can_share_everything_but_documents() {
    fn is_shared<T: Send + Sync + Clone + std::fmt::Debug>() {}
    is_shared::<Style>();
    is_shared::<StyleFile>();
    is_shared::<Locale>();
    is_shared::<Reference>();
    is_shared::<Abbreviations>();
    is_shared::<Multilingual>();
    is_shared::<Limits>();
    is_shared::<Error>();
    // A document can move to another thread.
    fn is_sent<T: Send>() {}
    is_sent::<Document>();
}
