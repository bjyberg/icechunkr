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

test_that("the zarr store survives serialization in the same process", {
  skip_if_not_installed("zarr")
  s <- r$readonly_session(tag = "v1")
  st <- unserialize(serialize(as_zarr_store(s), NULL))
  expect_equal(
    st$get_metadata("/"),
    jsonlite::fromJSON(rawToChar(s$get("zarr.json")))
  )
  expect_equal(st$get("temp/c/0/0"), s$get("temp/c/0/0"))
  expect_true(st$exists("temp/zarr.json"))
  expect_false(st$exists("nope/zarr.json"))
  expect_setequal(st$list_dir(""), c("zarr.json", "temp"))
  # A restored and already-used store can be serialized again.
  st <- unserialize(serialize(st, NULL))
  expect_equal(
    st$get("temp/zarr.json", byte_range = c(0, 4)),
    head(s$get("temp/zarr.json"), 4)
  )
})

test_that("the zarr store works from a future worker process", {
  skip_if_not_installed("zarr")
  skip_if_not_installed("future")
  old_plan <- future::plan(future::multisession, workers = I(1))
  on.exit(future::plan(old_plan), add = TRUE)
  st <- as_zarr_store(r$readonly_session(branch = "main"))
  result <- future::value(future::future({
    list(
      pid = Sys.getpid(),
      data = st$get("temp/zarr.json"),
      tail = st$get("temp/zarr.json", byte_range = -4),
      batch = st$get_many(c("temp/c/0/0", "nope/zarr.json")),
      metadata = st$get_metadata("/temp"),
      exists = st$exists("temp/zarr.json"),
      listing = st$list_dir(""),
      store = st
    )
  }))
  expect_false(identical(result$pid, Sys.getpid()))
  expect_equal(result$data, st$get("temp/zarr.json"))
  expect_equal(result$tail, tail(result$data, 4))
  expect_equal(result$batch, list(st$get("temp/c/0/0"), NULL))
  expect_equal(result$metadata, st$get_metadata("/temp"))
  expect_true(result$exists)
  expect_setequal(result$listing, c("zarr.json", "temp"))
  expect_equal(result$store$get("temp/zarr.json"), result$data)
})

test_that("the zarr store rejects an inherited session after fork", {
  skip_on_os("windows")
  skip_if_not_installed("zarr")
  st <- as_zarr_store(r$readonly_session(branch = "main"))
  job <- parallel::mcparallel(
    tryCatch(st$get("temp/zarr.json"), error = conditionMessage)
  )
  result <- parallel::mccollect(job)[[1]]
  expect_match(result, "use future::multisession", fixed = TRUE)
})

test_that("zarr reads an array using parallel chunk workers", {
  skip_if_not_installed("zarr")
  skip_if_not_installed("future")
  skip_if_not_installed("future.apply")
  old_plan <- future::plan(future::multisession, workers = I(2))
  on.exit(future::plan(old_plan), add = TRUE)
  # The fixture has four chunks, below zarr's default threshold of twenty.
  # zarr_options() currently has no setter for this option.
  zarr_options <- get("Zarr.options", asNamespace("zarr"))
  old_threshold <- zarr_options$parallel_threshold
  zarr_options$parallel_threshold <- 0L
  on.exit(
    {
      zarr_options$parallel_threshold <- old_threshold
    },
    add = TRUE
  )
  st <- as_zarr_store(r$readonly_session(branch = "main"))
  a <- zarr::zarr$new(st)$get_node("/temp")
  expected <- matrix(0:15, 4, byrow = TRUE)
  expected[expected == 0] <- NA
  expect_equal(a$read(NULL), expected)
})
