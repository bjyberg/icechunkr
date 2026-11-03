use crate::session::Session;
use crate::storage::from_url;
use crate::{err, RT};
use extendr_api::prelude::*;
use icechunk::repository::VersionInfo;
use icechunk::Repository as IcRepository;

#[extendr]
pub(crate) struct Repository(IcRepository);

/// Icechunk repository
///
/// A versioned Icechunk repository. Create one with `Repository$open()`.
///
/// @section Methods:
/// - `Repository$open(path, region = NULL, endpoint = NULL, anonymous = FALSE)`:
///   open a repository from a local directory or a `s3://`, `gs://`,
///   `az://account/container/` or `https://` URL. Cloud credentials come from the
///   environment unless `anonymous = TRUE`.
/// - `$list_branches()`, `$list_tags()`: character vectors of names.
/// - `$readonly_session(branch = NULL, tag = NULL)`: a [Session] at that version.
///   Give exactly one of `branch` or `tag`.
///
/// @examples
/// \dontrun{
/// r <- Repository$open("s3://bucket/repo", region = "us-west-2", anonymous = TRUE)
/// r$list_branches()
/// }
/// @export
#[extendr]
impl Repository {
    /// Open an existing repository from a local directory or a URL
    /// Cloud credentials come from the environment unless `anonymous`.
    fn open(
        path: &str,
        #[default = "NULL"] region: Option<String>,
        #[default = "NULL"] endpoint: Option<String>,
        #[default = "FALSE"] anonymous: bool,
    ) -> Result<Self> {
        let storage = from_url(path, region, endpoint, anonymous)?;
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
