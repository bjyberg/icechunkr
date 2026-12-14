test_that("zarr reads an array through the store adapter", {
  skip_if_not_installed("zarr")
  s <- r$readonly_session(branch = "main")
  z <- zarr::zarr$new(as_zarr_store(s))
  a <- z$get_node("/temp")
  expect_equal(a$shape, c(4, 4))
  expected <- matrix(0:15, 4, byrow = TRUE)
  expected[expected == 0] <- NA # zarr reads the fill value (0) as NA
  expect_equal(a$read(NULL), expected)
})

test_that("zarr batch reads preserve order, duplicates and missing keys", {
  skip_if_not_installed("zarr")
  s <- r$readonly_session(branch = "main")
  st <- as_zarr_store(s)
  keys <- c("temp/c/0/0", "nope/zarr.json", "temp/zarr.json", "temp/c/0/0")
  expect_equal(st$get_many(keys), lapply(keys, s$get))
  expect_equal(st$get_many(character()), list())
})
