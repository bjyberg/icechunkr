fixture <- test_path("fixtures", "test-repo")

test_that("opens a repo written by icechunk-python", {
  r <- Repository$open(fixture)
  expect_setequal(r$list_branches(), c("main", "dev"))
  expect_equal(r$list_tags(), "v1")
})

test_that("missing repo is an R error", {
  expect_error(Repository$open(tempfile()), "doesn't exist")
})

test_that("unknown URL scheme is an R error", {
  expect_error(Repository$open("ftp://x/y"), "unsupported scheme")
})

test_that("opens a public repo on S3", {
  skip_if_not(nzchar(Sys.getenv("ICECHUNKR_TEST_NETWORK")), "set ICECHUNKR_TEST_NETWORK=1")
  r <- Repository$open("s3://dynamical-noaa-hrrr/noaa-hrrr-forecast-48-hour/v0.1.0.icechunk",
                       region = "us-west-2", anonymous = TRUE)
  expect_true("main" %in% r$list_branches())
  s <- r$readonly_session(branch = "main")
  expect_true(s$exists("latitude/zarr.json"))
})
