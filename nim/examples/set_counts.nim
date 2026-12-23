import competition

proc solve(sc: Scanner) =
  var counts: SortedCountTable[int]
  for _ in 0 ..< sc.nextInt:
    let (k, v) = (sc.nextInt, sc.nextInt)
    counts.set(k, v)
    stdout.writeLine counts.total, " ", counts.distinct

solve(initScanner(stdin.readAll))
