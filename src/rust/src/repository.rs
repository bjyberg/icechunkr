// Ported from icechunk-python (icechunk v2.3.1):
//   https://github.com/earth-mover/icechunk/blob/v2.3.1/icechunk-python/src/repository.rs
// Porting a method: copy the inner block_on body, drop py.detach and the RwLock,
// map errors with err(), keep the name.

use crate::{err, RT};
use extendr_api::prelude::*;
use icechunk::Repository as IcRepository;
use std::path::Path;

/// A versioned icechunk repository.
#[extendr]
pub(crate) struct Repository(IcRepository);

/// @export
#[extendr]
impl Repository {
    /// Open an existing repository at a local directory.
    // NOTE: python goes through a Storage object; here open builds it from the path.
    fn open(path: &str) -> Result<Self> {
        let storage = RT
            .block_on(icechunk::new_local_filesystem_storage(Path::new(path)))
            .map_err(err)?;
        let repo = RT.block_on(IcRepository::open(storage).execute()).map_err(err)?;
        Ok(Self(repo))
    }

    /// Branch names.
    fn list_branches(&self) -> Result<Vec<String>> {
        let b = RT.block_on(self.0.list_branches()).map_err(err)?;
        Ok(b.into_iter().collect())
    }

    /// Tag names.
    fn list_tags(&self) -> Result<Vec<String>> {
        let t = RT.block_on(self.0.list_tags()).map_err(err)?;
        Ok(t.into_iter().collect())
    }
}

extendr_module! {
    mod repository;
    impl Repository;
}
