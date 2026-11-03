r <- Repository$open(test_path("fixtures", "test-repo"))
attrs <- function(s) jsonlite::fromJSON(rawToChar(s$get("zarr.json")))$attributes

test_that("ancestry lists commits newest first", {
  h <- r$ancestry(branch = "main")
  expect_s3_class(h, "data.frame")
  expect_equal(h$message, c("add attrs", "add temp", "Repository initialized"))
  expect_equal(h$parent_id, c(h$id[2], h$id[3], NA))
  expect_s3_class(h$written_at, "POSIXct")
  expect_equal(h$metadata[1:2], c("{}", "{}"))
  expect_match(h$metadata[3], "is_root")
  expect_equal(r$ancestry(tag = "v1")$id, h$id[2:3])
})

test_that("sessions open by snapshot id and by time", {
  h <- r$ancestry(branch = "main")
  expect_length(attrs(r$readonly_session(snapshot_id = h$id[2])), 0)
  expect_length(attrs(r$readonly_session(branch = "main", as_of = h$written_at[2])), 0)
  expect_equal(attrs(r$readonly_session(branch = "main", as_of = Sys.time()))$title, "icechunkr test fixture")
})

test_that("bad version arguments are R errors", {
  expect_error(r$readonly_session(), "exactly one")
  expect_error(r$readonly_session(branch = "main", tag = "v1"), "exactly one")
  expect_error(r$readonly_session(tag = "v1", as_of = Sys.time()), "needs `branch`")
  expect_error(r$readonly_session(snapshot_id = "nope"), "invalid snapshot_id")
})

test_that("a session knows its version", {
  h <- r$ancestry(branch = "main")
  s <- r$readonly_session(branch = "main")
  expect_equal(s$snapshot_id(), h$id[1])
  expect_equal(r$readonly_session(tag = "v1")$snapshot_id(), h$id[2])
})
