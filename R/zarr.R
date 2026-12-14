#' Use a session as an R-CF/zarr store
#'
#' Wraps a read-only `Session` in a `zarr::zarr_store` so the zarr package can
#' open and read arrays from it. Decoding is done by zarr.
#'
#' Like icechunk-python's pickle hooks, the store carries session bytes and
#' reconstructs the session after R unserialises it. Use fresh worker processes
#' (e.g. `future::multisession`), not forked processes (`future::multicore`).
#' Parallel array reads also require `future.apply` and enough chunks to exceed
#' zarr's parallel threshold.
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
  # Port of IcechunkStore.__getstate__ / __setstate__ in icechunk-python.
  # NOTE: R6 has no pickle hooks, so restore the cleared pointer on first use.
  Store <- R6::R6Class(
    "IcechunkStore",
    inherit = zarr::zarr_store,
    parent_env = asNamespace("icechunkr"),
    cloneable = FALSE,
    public = list(
      initialize = function(session) {
        super$initialize(read_only = TRUE, version = 3L)
        private$bytes <- session$as_bytes()
        private$session <- session
        private$pid <- Sys.getpid()
      },
      # zarr's byte_range is c(start, end) with exclusive end, or -n for the last n bytes.
      get = function(key, prototype = NULL, byte_range = NULL) {
        if (length(byte_range) == 2) {
          private$get_session()$get(
            key,
            offset = byte_range[1],
            length = byte_range[2] - byte_range[1]
          )
        } else {
          private$get_session()$get(key, offset = byte_range)
        }
      },
      get_many = function(keys) unname(private$get_session()$get_many(keys)),
      exists = function(key) private$get_session()$exists(key),
      list_dir = function(prefix) private$get_session()$list_dir(prefix),
      get_metadata = function(prefix) {
        key <- if (prefix == "/") {
          "zarr.json"
        } else {
          paste0(gsub("^/|/$", "", prefix), "/zarr.json")
        }
        raw <- private$get_session()$get(key)
        if (is.null(raw)) {
          NULL
        } else {
          jsonlite::fromJSON(rawToChar(raw), simplifyDataFrame = FALSE)
        }
      }
    ),
    private = list(
      session = NULL,
      bytes = NULL,
      pid = NULL,
      get_session = function() {
        if (!session_is_valid(private$session)) {
          private$session <- Session$from_bytes(private$bytes)
          private$pid <- Sys.getpid()
        }
        if (Sys.getpid() != private$pid) {
          stop(
            "Icechunk sessions cannot be used after fork; use future::multisession."
          )
        }
        private$session
      }
    )
  )
  Store$new(session)
}
