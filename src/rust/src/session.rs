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

/// A read-only view of one snapshot of a repository.
#[extendr]
pub(crate) struct Session(Store);

impl Session {
    pub(crate) fn new(session: icechunk::session::Session) -> Self {
        Self(RT.block_on(Store::from_session(Arc::new(RwLock::new(session)))))
    }
}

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
}

extendr_module! {
    mod session;
    impl Session;
}
