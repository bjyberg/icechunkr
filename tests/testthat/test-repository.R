fixture <- test_path("fixtures", "test-repo")

test_that("opens a repo written by icechunk-python", {
  r <- Repository$open(fixture)
  expect_setequal(r$list_branches(), c("main", "dev"))
  expect_equal(r$list_tags(), "v1")
})

test_that("missing repo is an R error", {
  expect_error(Repository$open(tempfile()), "doesn't exist")
})
