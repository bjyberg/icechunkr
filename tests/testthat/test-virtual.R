test_that("virtual chunks read only when their container is authorised", {
  skip_if(
    !nzchar(Sys.which("uv")),
    "needs uv to build the repo with icechunk-python"
  )
  dir <- tempfile("vrepo")
  dir.create(dir)
  on.exit(unlink(dir, recursive = TRUE))
  system2(
    "uv",
    c("run", "-q", test_path("fixtures", "make_virtual_repo.py"), dir),
    stdout = FALSE,
    stderr = FALSE
  )
  repo <- file.path(dir, "repo")

  r <- Repository$open(repo)
  prefix <- r$virtual_chunk_containers()
  expect_length(prefix, 1)
  expect_error(r$readonly_session(branch = "main")$get("v/c/0"), "authoriz")

  r <- Repository$open(repo, virtual_containers = prefix)
  s <- r$readonly_session(branch = "main")
  bytes <- s$get("v/c/0")
  expect_equal(readBin(bytes, "integer", n = 4, size = 4), 0:3)
  expect_equal(Session$from_bytes(s$as_bytes())$get("v/c/0"), bytes)

  expect_error(
    Repository$open(repo, virtual_containers = "ftp://x/"),
    "unsupported virtual"
  )
})

test_that("reads a virtual chunk from a public S3 container", {
  skip_if_not(
    nzchar(Sys.getenv("ICECHUNKR_TEST_NETWORK")),
    "set ICECHUNKR_TEST_NETWORK=1"
  )
  r <- Repository$open(
    "s3://us-west-2.opendata.source.coop/carbonplan/virtual-datasets/nex-gddp-cmip6/store.icechunk",
    region = "us-west-2",
    anonymous = TRUE,
    virtual_containers = "s3://nex-gddp-cmip6/"
  )
  expect_equal(r$virtual_chunk_containers(), "s3://nex-gddp-cmip6/")
  s <- r$readonly_session(branch = "main")
  expect_equal(s$getsize("ACCESS-CM2/historical/tasmax/c/0/0/0"), 674453)
  expect_length(s$get("ACCESS-CM2/historical/tasmax/c/0/0/0"), 674453)
})
