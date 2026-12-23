import direct_call
proc chain*[T](a: seq[T], k: T): auto = a.iter.map(x => x * k)
