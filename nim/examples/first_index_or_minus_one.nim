import competition
import std/strutils

proc solve(input: string) =
  let tokens = input.splitWhitespace
  var values = tokens.iter.map(parseInt)
  let (n, x) = (values.next.get, values.next.get)
  echo values.take(n).position(v => v >= x).get(-1)

solve(stdin.readAll)
