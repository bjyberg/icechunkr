test_that("pizzarr reads an array through the store adapter", {
  skip_if_not_installed("pizzarr")
  s <- Repository$open(test_path("fixtures", "test-repo"))$readonly_session(branch = "main")
  z <- pizzarr::zarr_open(as_pizzarr_store(s), path = "temp")
  expect_equal(z$get_shape(), c(4, 4))
  expect_equal(z$get_item("...")$data, matrix(0:15, 4, byrow = TRUE))
})
