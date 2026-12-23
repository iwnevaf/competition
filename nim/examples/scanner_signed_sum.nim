import competition

proc solve(sc: Scanner) =
  echo sc.ints(sc.nextInt).iter.sum

solve(initScanner(stdin.readAll))
