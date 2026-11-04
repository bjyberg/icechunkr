fixture <- test_path("fixtures", "test-repo")
r <- Repository$open(fixture)
attrs <- function(s) {
  jsonlite::fromJSON(rawToChar(s$get("zarr.json")))$attributes
}
