import competition
import std/[algorithm, strutils]

proc solve(sc: Scanner) =
  let n = sc.nextInt
  let ratios = sc.readSeq(n, s => initLazyRational(s.nextInt, s.nextInt))
  var order = (0 ..< n).iter.collect
  order.sort((i, j) => cmp(ratios[j], ratios[i]))
  echo order.iter.map(i => i + 1).collect.join(" ")
  echo ratios[order[0]].toRational

solve(initScanner(stdin.readAll))
