use crate::session::Session;
use crate::{err, RT};
use extendr_api::prelude::*;
use icechunk::repository::VersionInfo;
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

    /// Read-only session at the tip of `branch` or at `tag`. Give exactly one.
    fn readonly_session(
        &self,
        #[default = "NULL"] branch: Option<String>,
        #[default = "NULL"] tag: Option<String>,
    ) -> Result<Session> {
        let version = match (branch, tag) {
            (Some(b), None) => VersionInfo::BranchTipRef(b),
            (None, Some(t)) => VersionInfo::TagRef(t),
            _ => return Err(err("give exactly one of `branch` or `tag`")),
        };
        let session = RT.block_on(self.0.readonly_session(&version)).map_err(err)?;
        Ok(Session::new(session))
    }
}

extendr_module! {
    mod repository;
    impl Repository;
}
