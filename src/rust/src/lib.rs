// Ported from /based on icechunk-python (icechunk v2.3.1):
//   https://github.com/earth-mover/icechunk/blob/v2.3.1/icechunk-python/src/lib.rs
// File layout and method names follow upstream so changes map 1:1. The object
// model does not where R is simpler: no Storage class (open takes a path/URL),
// no py.detach (no GIL), no Arc<RwLock<..>> (single-threaded), no *_async twins,
// no error enum (R only sees a message).

use extendr_api::prelude::*;
use std::sync::LazyLock;
use tokio::runtime::Runtime;

mod repository;

// icechunk is async and R is not: one shared runtime, every call block_on()s it.
pub(crate) static RT: LazyLock<Runtime> =
    LazyLock::new(|| Runtime::new().expect("tokio runtime"));

// R errors carry a single message, so every icechunk error maps to one.
pub(crate) fn err(e: impl std::fmt::Display) -> Error {
    Error::Other(e.to_string())
}

extendr_module! {
    mod icechunkr;
    use repository;
}
