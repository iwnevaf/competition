import competition
import std/tables

type Assoc = Table[int, int]

proc solve(sc: Scanner) =
  var a: Assoc
  for _ in 0 ..< sc.nextInt:
    let (kind, key) = (sc.nextInt, sc.nextInt)
    if kind == 0: a.set(key, sc.nextInt)
    else: stdout.writeLine a.lookup(key).get(0)

solve(initScanner(stdin.readAll))
