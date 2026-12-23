import competition

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var a = sc.ints(n).fenwickTree(Additive[int]())
  for _ in 0 ..< q:
    let (kind, x, y) = (sc.nextInt, sc.nextInt, sc.nextInt)
    if kind == 0: a.addAt(x, y)
    else: stdout.writeLine a.fold(x ..< y)

solve(initScanner(stdin.readAll))
