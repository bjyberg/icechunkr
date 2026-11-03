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

// R errors carry a single message, so an icechunk error and its chain of causes
// become one line. Each hop is trimmed of icechunk's empty "context:" block and
// consecutive repeats are dropped.
pub(crate) fn err(e: impl std::error::Error) -> Error {
    let mut parts: Vec<String> =
        std::iter::successors(Some(&e as &dyn std::error::Error), |e| e.source())
            .map(|e| {
                e.to_string()
                    .trim_end()
                    .trim_end_matches("context:")
                    .trim_end()
                    .to_string()
            })
            .collect();
    parts.dedup();
    Error::Other(parts.join(": "))
}

/// An error with just a message, for argument checks.
pub(crate) fn msg(m: impl Into<String>) -> Error {
    Error::Other(m.into())
}

extendr_module! {
    mod icechunkr;
    use repository;
    use session;
}
