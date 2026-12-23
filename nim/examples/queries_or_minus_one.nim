import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  let a = sc.ints(n)
  echo sc.ints(q).iter.map(x => a.iter.position(v => v == x).orMinusOne).collect.join(" ")

solve(initScanner(stdin.readAll))
