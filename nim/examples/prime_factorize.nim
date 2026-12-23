import competition

proc solve(sc: Scanner) =
  let q = sc.nextInt
  let sieve = initSpfSieve(10_000_000)
  for _ in 0 ..< q:
    let factors = sieve.factorize(sc.nextInt)
    stdout.write factors.iter.map((_, e) => e).sum
    for (p, e) in factors:
      for _ in 0 ..< e: stdout.write " ", p
    stdout.write "\n"

solve(initScanner(stdin.readAll))
