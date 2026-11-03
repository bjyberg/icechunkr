// NOTE: python version splits Session and Store (store.rs) because zarr-python needs a
// Store object. Here the key methods live on Session; icechunk::Store wraps the session.

use crate::{err, RT};
use extendr_api::prelude::*;
use futures::TryStreamExt;
use icechunk::format::ByteRange;
use icechunk::store::{StoreError, StoreErrorKind};
use icechunk::Store;
use std::sync::Arc;
use tokio::sync::RwLock;

#[extendr]
pub(crate) struct Session(Store);

impl Session {
    pub(crate) fn new(session: icechunk::session::Session) -> Self {
        Self(RT.block_on(Store::from_session(Arc::new(RwLock::new(session)))))
    }
}

/// Icechunk session
///
/// A read-only view of one version of a repository, from
/// `Repository$readonly_session()`. Keys are Zarr v3 store keys such as
/// `"temp/zarr.json"` or `"temp/c/0/0"`.
///
/// @section Methods:
/// - `$snapshot_id()`: the snapshot this session reads.
/// - `$get(key)`: the stored bytes as a raw vector, or `NULL` if the key is missing.
/// - `$exists(key)`: `TRUE` or `FALSE`.
/// - `$list_dir(prefix)`: keys and sub-prefixes directly under `prefix`.
/// - `$list_prefix(prefix)`: every key under `prefix`, recursively.
/// - `$getsize(key)`: size in bytes.
///
/// To read arrays, wrap the session with [as_pizzarr_store()] or [as_zarr_store()].
///
/// @examples
/// \dontrun{
/// s <- Repository$open("/data/repo")$readonly_session(branch = "main")
/// s$list_dir("")
/// rawToChar(s$get("zarr.json"))
/// }
/// @export
#[extendr]
impl Session {
    /// Bytes stored at `key`, or NULL if the key does not exist.
    fn get(&self, key: &str) -> Result<Nullable<Raw>> {
        match RT.block_on(self.0.get(key, &ByteRange::ALL)) {
            Ok(b) => Ok(Nullable::NotNull(Raw::from_bytes(&b))),
            Err(StoreError { kind: StoreErrorKind::NotFound(_), .. }) => {
                Ok(Nullable::Null)
            }
            Err(e) => Err(err(e)),
        }
    }

    /// Id of the snapshot this session reads.
    fn snapshot_id(&self) -> String {
        RT.block_on(self.0.session().read()).snapshot_id().to_string()
    }

    /// check if key exists, return false if no (eg v2 .zarray)
    fn exists(&self, key: &str) -> Result<bool> {
        match RT.block_on(self.0.exists(key)) {
            Err(StoreError { kind: StoreErrorKind::NotFound(_), .. }) => Ok(false),
            r => r.map_err(err),
        }
    }

    /// Keys and sub-prefixes directly under `prefix`.
    fn list_dir(&self, prefix: &str) -> Result<Vec<String>> {
        RT.block_on(async { self.0.list_dir(prefix).await?.try_collect().await })
            .map_err(err)
    }

    /// Every key under `prefix`, recursively.
    fn list_prefix(&self, prefix: &str) -> Result<Vec<String>> {
        RT.block_on(async { self.0.list_prefix(prefix).await?.try_collect().await })
            .map_err(err)
    }

    /// Size of the value at `key` in bytes.
    fn getsize(&self, key: &str) -> Result<f64> {
        RT.block_on(self.0.getsize(key)).map(|n| n as f64).map_err(err)
    }
}

extendr_module! {
    mod session;
    impl Session;
}
