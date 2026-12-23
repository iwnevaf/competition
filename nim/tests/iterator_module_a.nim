import competition

proc chained*[T](a: seq[T]; k: T): auto =
  a.iter.map(x => x * k)

proc nested*[T](a: seq[seq[T]]; k: T): seq[T] =
  a.iter.flatMap(r => r.iter.map(x => x + k + T(r.len))).collect

proc named*[T](sum: T; count: seq[T]): T =
  count.iter.map(sum => sum * 2).map(count => count + sum).fold(T(0), (first, last) => first + last)
