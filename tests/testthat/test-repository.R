test_that("opens a repo written by icechunk-python", {
  expect_setequal(r$list_branches(), c("main", "dev"))
  expect_equal(r$list_tags(), "v1")
})

test_that("missing repo is an R error", {
  expect_error(Repository$open(tempfile()), "doesn't exist")
})

test_that("unknown URL scheme is an R error", {
  expect_error(Repository$open("ftp://x/y"), "unsupported scheme")
})

test_that("opens a public repo over S3 and over HTTPS", {
  skip_if_not(
    nzchar(Sys.getenv("ICECHUNKR_TEST_NETWORK")),
    "set ICECHUNKR_TEST_NETWORK=1"
  )
  path <- "noaa-hrrr-forecast-48-hour/v0.1.0.icechunk"
  for (r in list(
    Repository$open(
      paste0("s3://dynamical-noaa-hrrr/", path),
      region = "us-west-2",
      anonymous = TRUE
    ),
    Repository$open(paste0(
      "https://dynamical-noaa-hrrr.s3.us-west-2.amazonaws.com/",
      path
    ))
  )) {
    expect_true("main" %in% r$list_branches())
    expect_true(r$readonly_session(branch = "main")$exists(
      "latitude/zarr.json"
    ))
  }
})
