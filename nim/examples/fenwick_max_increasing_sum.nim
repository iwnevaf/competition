import competition

proc solve(sc: Scanner) =
  let n = sc.nextInt
  let (ranks, cc) = sc.ints(n).compress
  let weights = sc.ints(n)
  var best = initFenwickTree(cc.len, Max[int]())
  for (x, w) in ranks.iter.zip(weights):
    best.chmaxAt(x, max(best.prefixFold(x), 0) + w)
  echo max(best.prefixFold(cc.len), 0)

solve(initScanner(stdin.readAll))
