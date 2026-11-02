r <- Repository$open(test_path("fixtures", "test-repo"))

test_that("readonly_session needs exactly one of branch or tag", {
  expect_error(r$readonly_session(), "exactly one")
  expect_error(r$readonly_session(branch = "main", tag = "v1"), "exactly one")
})

test_that("reads keys from a branch", {
  s <- r$readonly_session(branch = "main")
  expect_setequal(s$list_dir(""), c("zarr.json", "temp"))
  expect_setequal(s$list_dir("temp"), c("zarr.json", "c"))
  expect_true(s$exists("temp/zarr.json"))
  expect_false(s$exists("nope/zarr.json"))
  expect_null(s$get("nope/zarr.json"))
  meta <- jsonlite::fromJSON(rawToChar(s$get("temp/zarr.json")))
  expect_equal(meta$shape, c(4, 4))
})

test_that("a tag sees the older snapshot", {
  attrs <- function(s) jsonlite::fromJSON(rawToChar(s$get("zarr.json")))$attributes
  expect_length(attrs(r$readonly_session(tag = "v1")), 0)
  expect_equal(attrs(r$readonly_session(branch = "main"))$title, "icechunkr test fixture")
})
