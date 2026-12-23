import competition
import std/strutils

proc solve(sc: Scanner) =
  let (n, m, s, t) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
  let g = Graph.directed(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt)))
  let goal = g.zeroOneBfsTo([s], t)
  if goal.isNone: echo -1
  else:
    echo goal.get.dist
    echo goal.get.path.join(" ")

solve(initScanner(stdin.readAll))
