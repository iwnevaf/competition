import competition
import std/sets

proc solve(sc: Scanner) =
  let (_, q) = (sc.nextInt, sc.nextInt)
  var seen: HashSet[int]
  for _ in 0 ..< q:
    let (i, present) = (sc.nextInt, sc.nextInt == 1)
    seen.set(i, present)
    stdout.writeLine seen.len

solve(initScanner(stdin.readAll))
