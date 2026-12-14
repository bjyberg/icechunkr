use crate::{err, msg, RT};
use extendr_api::prelude::*;
use icechunk::config::{
    AzureCredentials, Credentials, GcsCredentials, S3Credentials, S3Options,
};
use icechunk::storage::StorageResult;
use icechunk::{storage, Storage};
use std::collections::HashMap;
use std::sync::Arc;

type ObjectStore = Arc<dyn Storage + Send + Sync>;

/// Pick a storage backend from a path or URL, like obstore's `from_url()`.
pub(crate) fn from_url(
    path: &str,
    region: Option<String>,
    endpoint: Option<String>,
    anonymous: bool,
) -> Result<ObjectStore> {
    match path.split_once("://") {
        Some(("s3", rest)) => s3_storage(rest, region, endpoint, anonymous),
        Some(("gs", rest)) => gcs_storage(rest, anonymous),
        Some(("az", rest)) => azure_storage(rest, anonymous),
        Some(("http" | "https", _)) => storage::new_http_storage(path, None, None),
        Some((scheme, _)) => {
            return Err(msg(format!("unsupported scheme `{scheme}://`")))
        }
        None => {
            // Absolute, so sessions restored from bytes work in any directory.
            let path = std::path::absolute(path).map_err(err)?;
            RT.block_on(storage::new_local_filesystem_storage(&path))
        }
    }
    .map_err(err)
}

/// `bucket/prefix` on S3 or an S3-compatible endpoint. Credentials from the
/// environment unless anonymous
fn s3_storage(
    bucket_prefix: &str,
    region: Option<String>,
    endpoint: Option<String>,
    anonymous: bool,
) -> StorageResult<ObjectStore> {
    let (bucket, prefix) = split_prefix(bucket_prefix);
    let mut opts = S3Options::default().with_anonymous(anonymous);
    if let Some(r) = region {
        opts = opts.with_region(r);
    }
    if let Some(e) = endpoint {
        opts = opts.with_allow_http(e.starts_with("http://")).with_endpoint_url(e);
    }
    let creds = if anonymous { S3Credentials::Anonymous } else { S3Credentials::FromEnv };
    RT.block_on(storage::new_s3_object_store_storage(
        opts,
        bucket,
        prefix,
        Some(creds),
        vec![],
        vec![],
    ))
}

/// `bucket/prefix` on GCS.
fn gcs_storage(bucket_prefix: &str, anonymous: bool) -> StorageResult<ObjectStore> {
    let (bucket, prefix) = split_prefix(bucket_prefix);
    let creds =
        if anonymous { GcsCredentials::Anonymous } else { GcsCredentials::FromEnv };
    storage::new_gcs_storage(bucket, prefix, Some(creds), None, vec![], vec![])
}

/// `account/container/prefix` on Azure Blob Storage.
fn azure_storage(account_rest: &str, anonymous: bool) -> StorageResult<ObjectStore> {
    let (account, rest) = account_rest.split_once('/').unwrap_or((account_rest, ""));
    let (container, prefix) = split_prefix(rest);
    let creds =
        if anonymous { AzureCredentials::Anonymous } else { AzureCredentials::FromEnv };
    RT.block_on(storage::new_azure_blob_storage(
        account.to_string(),
        container,
        prefix,
        Some(creds),
        None,
    ))
}

/// Credentials for virtual chunk containers, keyed by container url prefix.
/// Picked by scheme: cloud containers use the environment (or anonymous),
/// file:// and http(s):// need none.
pub(crate) fn virtual_credentials(
    prefixes: Vec<String>,
    anonymous: bool,
) -> Result<HashMap<String, Option<Credentials>>> {
    prefixes
        .into_iter()
        .map(|p| {
            let creds = match p.split_once("://").map(|(s, _)| s) {
                // Scheme aliases are the ones icechunk accepts for container prefixes.
                Some("s3" | "tigris") => Credentials::S3(if anonymous {
                    S3Credentials::Anonymous
                } else {
                    S3Credentials::FromEnv
                }),
                Some("gs" | "gcs") => Credentials::Gcs(if anonymous {
                    GcsCredentials::Anonymous
                } else {
                    GcsCredentials::FromEnv
                }),
                Some("az" | "azure" | "abfs") => Credentials::Azure(if anonymous {
                    AzureCredentials::Anonymous
                } else {
                    AzureCredentials::FromEnv
                }),
                Some("file") => Credentials::LocalFileSystemAccess,
                Some("http" | "https") => Credentials::HttpAccess,
                _ => {
                    return Err(msg(format!("unsupported virtual chunk container `{p}`")))
                }
            };
            Ok((p, Some(creds)))
        })
        .collect()
}

/// `"bucket/some/prefix"` -> `("bucket", Some("some/prefix"))`; no slash -> no prefix.
fn split_prefix(s: &str) -> (String, Option<String>) {
    let (bucket, prefix) = s.split_once('/').unwrap_or((s, ""));
    (bucket.to_string(), (!prefix.is_empty()).then(|| prefix.to_string()))
}
