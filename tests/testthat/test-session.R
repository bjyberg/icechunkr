test_that("reads keys from a branch", {
  s <- r$readonly_session(branch = "main")
  expect_setequal(s$list_dir(""), c("zarr.json", "temp"))
  expect_setequal(s$list_dir("temp"), c("zarr.json", "c"))
  expect_setequal(
    s$list_prefix("temp"),
    c("temp/zarr.json", paste0("temp/c/", c("0/0", "0/1", "1/0", "1/1")))
  )
  expect_equal(s$getsize("temp/zarr.json"), length(s$get("temp/zarr.json")))
  expect_true(s$exists("temp/zarr.json"))
  expect_false(s$exists("nope/zarr.json"))
  expect_null(s$get("nope/zarr.json"))
})

test_that("get_many fetches keys concurrently, NULL for missing", {
  s <- r$readonly_session(branch = "main")
  keys <- c("temp/c/0/0", "nope/zarr.json", "temp/zarr.json")
  m <- s$get_many(keys)
  expect_named(m, keys)
  expect_equal(m[[1]], s$get(keys[1]))
  expect_null(m[[2]])
  expect_equal(m[[3]], s$get(keys[3]))
})

test_that("get reads byte ranges", {
  s <- r$readonly_session(branch = "main")
  full <- s$get("temp/zarr.json")
  expect_equal(s$get("temp/zarr.json", offset = 0, length = 4), head(full, 4))
  expect_equal(s$get("temp/zarr.json", offset = 5), full[-(1:5)])
  expect_equal(s$get("temp/zarr.json", offset = -4), tail(full, 4))
})
