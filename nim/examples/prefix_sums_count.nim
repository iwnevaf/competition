import competition

proc solve(sc: Scanner) =
  let (_, q) = (sc.nextInt, sc.nextInt)
  let counts = initPrefixSums(sc.nextString.iter.map(c => ord(c == 'a')), Additive[int]())
  for _ in 0 ..< q:
    let (l, r) = (sc.nextInt, sc.nextInt)
    stdout.writeLine counts.fold(l ..< r)

solve(initScanner(stdin.readAll))
