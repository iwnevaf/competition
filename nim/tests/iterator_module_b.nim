import iterator_module_a
import competition

proc twice*[T](a: seq[T]; k: T): seq[T] =
  a.chained(k).map(x => x + k).collect & @[a].nested(k)
