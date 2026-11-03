// Port of icechunk-python (icechunk v2.3.1):
//   https://github.com/earth-mover/icechunk/tree/v2.3.1/icechunk-python/src
// Each file here matches the upstream file of the same name, and method names
// match too, so changes map 1:1. To port a method: copy the inner block_on body,
// drop py.detach and the RwLock, map errors with err(), keep the name.
// Deviations are marked NOTE: in place.

use extendr_api::prelude::*;
use std::sync::LazyLock;
use tokio::runtime::Runtime;

mod repository;
mod session;
mod storage;

// icechunk is async and R is not: one shared runtime, every call block_on()s it.
pub(crate) static RT: LazyLock<Runtime> =
    LazyLock::new(|| Runtime::new().expect("tokio runtime"));

// R errors carry a single message, so every icechunk error maps to one.
// icechunk messages end in an empty "context:" block; drop it.
pub(crate) fn err(e: impl std::fmt::Display) -> Error {
    let msg = e.to_string();
    let msg = msg.trim_end();
    Error::Other(msg.strip_suffix("context:").unwrap_or(msg).trim_end().to_string())
}

extendr_module! {
    mod icechunkr;
    use repository;
    use session;
}
