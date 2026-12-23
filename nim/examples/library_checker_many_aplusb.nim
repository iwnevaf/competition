import competition

proc solve(sc: Scanner) =
  for _ in 0 ..< sc.nextInt: stdout.writeLine sc.nextInt + sc.nextInt

solve(initScanner(stdin.readAll))
