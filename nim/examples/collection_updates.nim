import competition

proc apply(a: var auto; k, x, delta, cap: int): int =
  a.set(k, x)
  a.addAt(k, delta)
  a.chminAt(k, cap)
  a.lookup(k).get

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var a = newSeq[int](n)
  for _ in 0 ..< q:
    let (k, x, delta, cap) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
    stdout.writeLine a.apply(k, x, delta, cap)

solve(initScanner(stdin.readAll))
