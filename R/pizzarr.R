#' Use a session as a pizzarr store
#'
#' Wraps a read-only `Session` in a `pizzarr::Store` so pizzarr can open and
#' read arrays from it. Decoding is done by pizzarr. Open with `mode = "r"`.
#'
#' @param session A `Session` from `Repository$readonly_session()`.
#' @returns A `pizzarr::Store`.
#' @examples
#' \dontrun{
#' s <- Repository$open("/data/repo")$readonly_session(branch = "main")
#' z <- pizzarr::zarr_open(as_pizzarr_store(s), path = "temp", mode = "r")
#' z$get_item("...")
#' }
#' @export
as_pizzarr_store <- function(session) {
  if (!requireNamespace("pizzarr", quietly = TRUE)) {
    stop("install pizzarr to use as_pizzarr_store()")
  }
  # NOTE: defined inside the function so pizzarr and R6 stay in Suggests.
  Store <- R6::R6Class(
    "IcechunkStore",
    inherit = pizzarr::Store,
    public = list(
      initialize = function(session) {
        super$initialize()
        private$session <- session
        private$writeable <- FALSE
        private$erasable <- FALSE
      },
      get_item = function(key) {
        v <- private$session$get(key)
        if (is.null(v)) {
          stop("KeyError: ", key)
        }
        v
      },
      contains_item = function(key) private$session$exists(key),
      listdir = function(path = NA) {
        private$session$list_dir(if (is.na(path)) "" else path)
      }
    ),
    private = list(session = NULL)
  )
  Store$new(session)
}
