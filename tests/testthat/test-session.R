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

test_that("a session round-trips through bytes", {
  s <- r$readonly_session(tag = "v1")
  expect_type(s$as_bytes(), "raw")
  s2 <- Session$from_bytes(s$as_bytes())
  expect_equal(s2$snapshot_id(), s$snapshot_id())
  expect_equal(s2$get("zarr.json"), s$get("zarr.json"))
  expect_equal(s2$get("temp/zarr.json"), s$get("temp/zarr.json"))
  expect_equal(s2$get("temp/c/0/0"), s$get("temp/c/0/0"))
  expect_null(s2$get("nope/zarr.json"))
})

test_that("invalid session bytes are R errors", {
  expect_error(Session$from_bytes(raw()))
  expect_error(Session$from_bytes(charToRaw("not a session")))
})
