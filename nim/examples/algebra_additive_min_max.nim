import competition

proc solve(sc: Scanner) =
  let (n, k) = (sc.nextInt, sc.nextInt)
  let a = sc.ints(n)
  let (add, smaller, larger) = (Additive[int](), Min[int](), Max[int]())
  let sum = a.iter.fold(identity(add), (x, y) => op(add, x, y))
  let smallest = a.iter.fold(identity(smaller), (x, y) => op(smaller, x, y))
  let largest = a.iter.fold(identity(larger), (x, y) => op(larger, x, y))
  echo sum, " ", smallest, " ", largest, " ", binaryPow(sum, k, add)

solve(initScanner(stdin.readAll))
