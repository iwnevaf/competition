import competition

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  let sums = sc.ints(n).prefixSums
  for _ in 0 ..< q:
    let (l, r) = (sc.nextInt, sc.nextInt)
    stdout.writeLine sums[r] - sums[l]

solve(initScanner(stdin.readAll))
