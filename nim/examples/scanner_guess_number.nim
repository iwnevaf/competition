import competition

proc solve(sc: Scanner) =
  let n = sc.nextInt
  proc atLeast(m: int): bool =
    echo "? ", m
    sc.nextString == ">="
  echo "! ", lastTrue(1 .. n, atLeast).get

solve(interactiveScanner())
