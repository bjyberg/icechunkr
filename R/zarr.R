#' Use a session as an R-CF/zarr store
#'
#' Wraps a read-only `Session` in a `zarr::zarr_store` so the zarr package can
#' open and read arrays from it. Decoding is done by zarr.
#'
#' @param session A `Session` from `Repository$readonly_session()`.
#' @returns A `zarr::zarr_store`.
#' @examples
#' \dontrun{
#' s <- Repository$open("/data/repo")$readonly_session(branch = "main")
#' z <- zarr::zarr$new(as_zarr_store(s))
#' z$get_node("/temp")$read(NULL)
#' }
#' @export
as_zarr_store <- function(session) {
  if (!requireNamespace("zarr", quietly = TRUE)) {
    stop("install zarr to use as_zarr_store()")
  }
  # NOTE: defined inside the function so zarr and R6 stay in Suggests.
  Store <- R6::R6Class(
    "IcechunkStore",
    inherit = zarr::zarr_store,
    cloneable = FALSE,
    public = list(
      initialize = function(session) {
        super$initialize(read_only = TRUE, version = 3L)
        private$session <- session
      },
      # zarr's byte_range is c(start, end) with exclusive end, or -n for the last n bytes.
      get = function(key, prototype = NULL, byte_range = NULL) {
        if (length(byte_range) == 2) {
          private$session$get(
            key,
            offset = byte_range[1],
            length = byte_range[2] - byte_range[1]
          )
        } else {
          private$session$get(key, offset = byte_range)
        }
      },
      get_many = function(keys) unname(private$session$get_many(keys)),
      exists = function(key) private$session$exists(key),
      list_dir = function(prefix) private$session$list_dir(prefix),
      get_metadata = function(prefix) {
        key <- if (prefix == "/") {
          "zarr.json"
        } else {
          paste0(gsub("^/|/$", "", prefix), "/zarr.json")
        }
        raw <- private$session$get(key)
        if (is.null(raw)) {
          NULL
        } else {
          jsonlite::fromJSON(rawToChar(raw), simplifyDataFrame = FALSE)
        }
      }
    ),
    private = list(session = NULL)
  )
  Store$new(session)
}
