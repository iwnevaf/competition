import competition
import std/sets

proc solve(sc: Scanner) =
  let a = sc.ints(sc.nextInt)
  let sum = a.iter.map(x => initRational(1, x)).sum
  let slopes = a.iter.enumerate.map((i, x) => initRational(i + 1, x)).collect(HashSet)
  echo sum.numer, " ", sum.denom
  echo slopes.len

solve(initScanner(stdin.readAll))
