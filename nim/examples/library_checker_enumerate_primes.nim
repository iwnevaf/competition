import competition

proc solve(sc: Scanner) =
  let (n, a, b) = (sc.nextInt, sc.nextInt, sc.nextInt)
  let primes = primesUpTo(n)
  let selected = primes.iter.skip(b).stepBy(a).collect
  stdout.writeLine primes.len, " ", selected.len
  for p in selected: stdout.write p, " "
  stdout.write "\n"

solve(initScanner(stdin.readAll))
