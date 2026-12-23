import competition

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var a = sc.ints(n).segmentTree(Min[int]())
  for _ in 0 ..< q:
    case sc.nextInt
    of 0:
      let (p, x) = (sc.nextInt, sc.nextInt)
      a.chminAt(p, x)
    of 1:
      let (p, x) = (sc.nextInt, sc.nextInt)
      a.set(p, x)
    of 2:
      let (l, r) = (sc.nextInt, sc.nextInt)
      stdout.writeLine a.fold(l ..< r)
    else: stdout.writeLine a[sc.nextInt]

solve(initScanner(stdin.readAll))
