import competition

proc solve(sc: Scanner) =
  let a = sc.ints(sc.nextInt)
  echo a.windows(2).all(w => w[0] <= w[1]).yesNo

solve(initScanner(stdin.readAll))
