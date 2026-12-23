import competition

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var uf = initUnionFind(n)
  for _ in 0 ..< q:
    let (kind, u, v) = (sc.nextInt, sc.nextInt, sc.nextInt)
    if kind == 0: uf.unite(u, v)
    else: stdout.writeLine ord(uf.same(u, v))

solve(initScanner(stdin.readAll))
