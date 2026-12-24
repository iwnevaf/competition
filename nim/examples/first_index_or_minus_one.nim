import competition

proc solve(sc: Scanner) =
  let (n, x) = (sc.nextInt, sc.nextInt)
  echo sc.ints(n).iter.position(v => v >= x).orMinusOne

solve(initScanner(stdin.readAll))
