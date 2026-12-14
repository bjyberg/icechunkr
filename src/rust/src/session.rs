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
/// - `$get(key, offset = NULL, length = NULL)`: the stored bytes as a raw vector, or
///   `NULL` if the key is missing. `offset`/`length` read a byte range; a negative
///   `offset` means the last `-offset` bytes. Sharded arrays need this.
/// - `$get_many(keys)`: the same for many keys at once, fetched concurrently; a
///   named list. Use it for cloud reads, where each key is a network round trip.
/// - `$exists(key)`: `TRUE` or `FALSE`.
/// - `$list_dir(prefix)`: keys and sub-prefixes directly under `prefix`.
/// - `$list_prefix(prefix)`: every key under `prefix`, recursively.
/// - `$as_bytes()`, `Session$from_bytes(raw)`: serialise and rebuild a session, e.g.
///   to use it in a fresh R worker process. These use the same session format as
///   icechunk-python's pickle hooks. Serialise the bytes, not the Rust pointer;
///   forked processes (e.g. `future::multicore`) are not supported.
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
    /// Bytes stored at `key`, or NULL if the key does not exist. `offset` and
    /// `length` select a byte range; a negative `offset` counts from the end.
    fn get(
        &self,
        key: &str,
        #[default = "NULL"] offset: Option<f64>,
        #[default = "NULL"] length: Option<f64>,
    ) -> Result<Nullable<Raw>> {
        let range = match (offset, length) {
            (None, None) => ByteRange::ALL,
            (Some(o), None) if o < 0.0 => ByteRange::Last(-o as u64),
            (Some(o), None) => ByteRange::from_offset(o as u64),
            (o, Some(l)) => {
                ByteRange::from_offset_with_length(o.unwrap_or(0.0) as u64, l as u64)
            }
        };
        match RT.block_on(self.0.get(key, &range)) {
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

    /// Fetch many keys concurrently. A named list of raw vectors; missing keys are NULL.
    fn get_many(&self, keys: Vec<String>) -> Result<List> {
        let ranges = keys.iter().map(|k| (k.clone(), ByteRange::ALL));
        let values = RT.block_on(self.0.get_partial_values(ranges)).map_err(err)?;
        let values: Result<Vec<Robj>> = values
            .into_iter()
            .map(|v| match v {
                Ok(b) => Ok(Raw::from_bytes(&b).into()),
                Err(StoreError { kind: StoreErrorKind::NotFound(_), .. }) => {
                    Ok(().into())
                }
                Err(e) => Err(err(e)),
            })
            .collect();
        List::from_names_and_values(keys, values?)
    }

    // Port of PySession.from_bytes / as_bytes in icechunk-python/src/session.rs.
    /// Rebuild a session from `as_bytes()`.
    fn from_bytes(bytes: Raw) -> Result<Self> {
        let session =
            icechunk::session::Session::from_bytes(bytes.as_slice()).map_err(err)?;
        Ok(Self::new(session))
    }

    /// Serialise the session so another R process can rebuild it with `from_bytes()`.
    fn as_bytes(&self) -> Result<Raw> {
        let bytes = self.0.session().blocking_read().as_bytes().map_err(err)?;
        Ok(Raw::from_bytes(&bytes))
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

// NOTE: R clears external pointers on unserialisation, including in the same
// process. Unlike Python's __setstate__, R6 has no automatic restore hook.
#[extendr]
fn session_is_valid(session: Robj) -> bool {
    <&Session>::try_from(&session).is_ok()
}

extendr_module! {
    mod session;
    impl Session;
    fn session_is_valid;
}
