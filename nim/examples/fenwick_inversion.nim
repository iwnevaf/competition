import competition

proc solve(sc: Scanner) =
  let (ranks, cc) = sc.ints(sc.nextInt).compress
  var seen = initFenwickTree(cc.len, Additive[int]())
  var answer = 0
  for i, x in ranks:
    answer += i - seen.prefixFold(x + 1)
    seen.addAt(x, 1)
  echo answer

solve(initScanner(stdin.readAll))
