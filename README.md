# icechunkr

<!-- badges: start -->
[![extendr](https://img.shields.io/badge/extendr-*-276DC2)](https://extendr.github.io/extendr/extendr_api/)
<!-- badges: end -->

R bindings to [icechunk](https://icechunk.io). Store and versioning only; array decoding is left to
the R Zarr packages.

> [!INFO]
> This package is a work in progress and currently only allows reading from an icechunk
> store. Writing may be added in the future.

```r
r <- Repository$open("/data/my-repo")            # or s3://, gs://, az://account/container/, https://
r$list_branches()
r$ancestry(branch = "main")                      # commit history, newest first
r$virtual_chunk_containers()                     # prefixes to pass as virtual_containers = on open
# e.g. CarbonPlan's NEX-GDDP-CMIP6, whose chunks live in NetCDF files on another bucket:
r <- Repository$open("s3://us-west-2.opendata.source.coop/carbonplan/virtual-datasets/nex-gddp-cmip6/store.icechunk",
                     region = "us-west-2", anonymous = TRUE, virtual_containers = "s3://nex-gddp-cmip6/")
s <- r$readonly_session(branch = "main")         # or tag =, snapshot_id =, as_of =
s$list_dir("")
s$get("temp/zarr.json")                          # raw bytes, NULL if missing
z <- pizzarr::zarr_open(as_pizzarr_store(s), path = "temp", mode = "r")   # arrays via pizzarr
z <- zarr::zarr$new(as_zarr_store(s))$get_node("/temp")       # or via R-CF/zarr
```

For parallel array reads, install `future` and `future.apply` and call
`future::plan(future::multisession, workers = 2)` before reading. The zarr package
uses workers for requests above its chunk threshold. Each worker reconstructs
the same snapshot session from bytes, as icechunk-python does when unpickling.
Forked workers (`future::multicore`) are not supported.

## Design

A port of [icechunk-python](https://github.com/earth-mover/icechunk/tree/v2.3.1/icechunk-python)
(v2.3.1). Rust files and method names match as much as possible to the Python implementation.
