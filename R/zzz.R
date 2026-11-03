# R6 methods defined inside functions reference these; silence R CMD check.
utils::globalVariables(c("private", "super"))
