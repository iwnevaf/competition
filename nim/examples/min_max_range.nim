import competition

proc solve(sc: Scanner) =
  let (a, b, c) = (sc.nextInt, sc.nextInt, sc.nextInt)
  echo max(a, max(b, c)) - min(a, min(b, c))

solve(initScanner(stdin.readAll))
