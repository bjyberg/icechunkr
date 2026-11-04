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

test_that("sessions open at a branch tip, tag, snapshot id or time", {
  h <- r$ancestry(branch = "main")
  tip <- r$readonly_session(branch = "main")
  expect_equal(tip$snapshot_id(), h$id[1])
  expect_equal(attrs(tip)$title, "icechunkr test fixture")
  expect_equal(r$readonly_session(tag = "v1")$snapshot_id(), h$id[2])
  expect_length(attrs(r$readonly_session(snapshot_id = h$id[2])), 0)
  expect_length(
    attrs(r$readonly_session(branch = "main", as_of = h$written_at[2])),
    0
  )
})

test_that("bad version arguments are R errors", {
  expect_error(r$readonly_session(), "exactly one")
  expect_error(r$readonly_session(branch = "main", tag = "v1"), "exactly one")
  expect_error(
    r$readonly_session(tag = "v1", as_of = Sys.time()),
    "needs `branch`"
  )
  expect_error(r$readonly_session(snapshot_id = "nope"), "invalid snapshot_id")
})
