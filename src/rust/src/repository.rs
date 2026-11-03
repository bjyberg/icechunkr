use crate::session::Session;
use crate::storage::from_url;
use crate::{err, RT};
use chrono::{DateTime, Utc};
use extendr_api::prelude::*;
use futures::TryStreamExt;
use icechunk::format::SnapshotId;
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
/// - `$ancestry(branch = NULL, tag = NULL, snapshot_id = NULL)`: the commit history
///   behind that version, newest first, as a data frame with `id`, `parent_id`,
///   `message`, `written_at` and `metadata` (commit properties as a JSON string).
/// - `$readonly_session(branch = NULL, tag = NULL, snapshot_id = NULL, as_of = NULL)`:
///   a [Session] at that version. Give exactly one of `branch`, `tag` or
///   `snapshot_id`; `as_of` (a `POSIXct`) picks the last commit on `branch` at
///   or before that time.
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

    /// Commit history behind a version, newest first.
    fn ancestry(
        &self,
        #[default = "NULL"] branch: Option<String>,
        #[default = "NULL"] tag: Option<String>,
        #[default = "NULL"] snapshot_id: Option<String>,
    ) -> Result<Robj> {
        let version = version_info(branch, tag, snapshot_id, None)?;
        let snaps: Vec<_> = RT
            .block_on(async { self.0.ancestry(&version).await?.try_collect().await })
            .map_err(err)?;
        let mut written_at = Robj::from(
            snaps
                .iter()
                .map(|s| s.flushed_at.timestamp_micros() as f64 / 1e6) // convert to R POSIXct
                .collect::<Vec<_>>(),
        );
        written_at.set_class(["POSIXct", "POSIXt"])?;
        let parent_id = snaps.iter().map(|s| match &s.parent_id {
            Some(p) => Rstr::from(p.to_string()),
            None => Rstr::na(),
        });
        Ok(data_frame!(
            id = snaps.iter().map(|s| s.id.to_string()).collect::<Vec<_>>(),
            parent_id = Strings::from_values(parent_id),
            message = snaps.iter().map(|s| s.message.clone()).collect::<Vec<_>>(),
            written_at = written_at,
            metadata = snaps
                .iter()
                .map(|s| serde_json::to_string(&s.metadata).unwrap_or_default())
                .collect::<Vec<_>>()
        ))
    }

    /// Read-only session at a version: a branch tip, a tag, a snapshot id, or
    /// a branch as of a time.
    fn readonly_session(
        &self,
        #[default = "NULL"] branch: Option<String>,
        #[default = "NULL"] tag: Option<String>,
        #[default = "NULL"] snapshot_id: Option<String>,
        #[default = "NULL"] as_of: Option<f64>,
    ) -> Result<Session> {
        let version = version_info(branch, tag, snapshot_id, as_of)?;
        let session = RT.block_on(self.0.readonly_session(&version)).map_err(err)?;
        Ok(Session::new(session))
    }
}

/// python: args_to_version_info. `as_of` is seconds since the epoch (an R POSIXct).
fn version_info(
    branch: Option<String>,
    tag: Option<String>,
    snapshot_id: Option<String>,
    as_of: Option<f64>,
) -> Result<VersionInfo> {
    match (branch, tag, snapshot_id, as_of) {
        (Some(b), None, None, None) => Ok(VersionInfo::BranchTipRef(b)),
        (Some(b), None, None, Some(secs)) => {
            let at = DateTime::<Utc>::from_timestamp_micros((secs * 1e6) as i64)
                .ok_or_else(|| err("`as_of` is out of range"))?;
            Ok(VersionInfo::AsOf { branch: b, at })
        }
        (None, Some(t), None, None) => Ok(VersionInfo::TagRef(t)),
        (None, None, Some(s), None) => {
            let id = SnapshotId::try_from(s.as_str())
                .map_err(|_| err("invalid snapshot_id"))?;
            Ok(VersionInfo::SnapshotId(id))
        }
        (_, _, _, Some(_)) => Err(err("`as_of` needs `branch` and nothing else")),
        _ => Err(err("give exactly one of `branch`, `tag` or `snapshot_id`")),
    }
}

extendr_module! {
    mod repository;
    impl Repository;
}
