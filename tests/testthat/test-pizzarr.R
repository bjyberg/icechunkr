test_that("pizzarr reads an array through the store adapter", {
  skip_if_not_installed("pizzarr")
  s <- r$readonly_session(branch = "main")
  st <- as_pizzarr_store(s)
  expect_false(st$is_writeable())
  z <- pizzarr::zarr_open(st, path = "temp", mode = "r")
  expect_equal(z$get_shape(), c(4, 4))
  expect_equal(z$get_item("...")$data, matrix(0:15, 4, byrow = TRUE))
})
