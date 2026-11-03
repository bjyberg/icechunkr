test_that("virtual chunks read only when their container is authorised", {
  skip_if(!nzchar(Sys.which("uv")), "needs uv to build the repo with icechunk-python")
  dir <- tempfile("vrepo"); dir.create(dir); on.exit(unlink(dir, recursive = TRUE))
  system2("uv", c("run", "-q", test_path("fixtures", "make_virtual_repo.py"), dir), stdout = FALSE, stderr = FALSE)
  repo <- file.path(dir, "repo")

  r <- Repository$open(repo)
  prefix <- r$virtual_chunk_containers()
  expect_length(prefix, 1)
  expect_error(r$readonly_session(branch = "main")$get("v/c/0"), "authoriz")

  r <- Repository$open(repo, virtual_containers = prefix)
  bytes <- r$readonly_session(branch = "main")$get("v/c/0")
  expect_equal(readBin(bytes, "integer", n = 4, size = 4), 0:3)

  expect_error(Repository$open(repo, virtual_containers = "ftp://x/"), "unsupported virtual")
})
