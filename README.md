# icechunkr

<!-- badges: start -->
[![extendr](https://img.shields.io/badge/extendr-*-276DC2)](https://extendr.github.io/extendr/extendr_api/)
<!-- badges: end -->

R bindings to [icechunk](https://icechunk.io). Store and versioning only; array decoding is left to
the R Zarr packages.

```r
r <- Repository$open("/data/my-repo")
r$list_branches()
r$list_tags()
```

## Design

A port of [icechunk-python](https://github.com/earth-mover/icechunk/tree/v2.3.1/icechunk-python)
(v2.3.1). Rust files and method names match as much as possible to the Python implementation.
