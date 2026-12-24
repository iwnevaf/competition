import competition

proc solve(sc: Scanner) =
  let (p, q) = (sc.nextInt, sc.nextInt)
  let g = gcd(p, q)
  echo p div g, " ", q div g, " ", ceilDiv(p, q)

solve(initScanner(stdin.readAll))
