import competition

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var a = sc.ints(n).fenwickTree(Additive[int]())
  for _ in 0 ..< q:
    case sc.nextInt
    of 0:
      let (p, x) = (sc.nextInt, sc.nextInt)
      a.addAt(p, x)
    of 1:
      let (p, x) = (sc.nextInt, sc.nextInt)
      a.set(p, x)
    of 2: stdout.writeLine a[sc.nextInt]
    else:
      let (l, r) = (sc.nextInt, sc.nextInt)
      stdout.writeLine a.fold(l ..< r)

solve(initScanner(stdin.readAll))
