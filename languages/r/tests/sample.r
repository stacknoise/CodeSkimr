# Sample of the R pack (written for this repository).
library(R6)

limit <- 10

add <- function(x, y = 1) {
  if (x > limit && y > 0) {
    x + y
  } else {
    helper <- function(z) z * 2
    helper(x)
  }
}

scale = \(x) x * 2

print.counter <- function(x, ...) {
  for (i in seq_len(3)) cat(i)
  while (FALSE) break
  repeat break
  invisible(x)
}

Counter <- R6Class("Counter",
  public = list(
    n = 0,
    add = function(k = 1) {
      self$n <- self$n + k
      invisible(self)
    },
    reset = function() self$n <- 0
  ),
  private = list(
    secret = function() 1
  )
)

Account <- setRefClass("Account",
  fields = list(balance = "numeric"),
  methods = list(
    deposit = function(x) balance <<- balance + x
  )
)

setClass("Point", representation(x = "numeric"))
setGeneric("area", function(shape) standardGeneric("area"))
setMethod("area", "Point", function(shape) 0)

total <- dplyr::filter(data, a > 1)
obj$update(1)
