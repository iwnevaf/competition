import competition
import std/strutils

proc solve(input: string) =
  let tokens = input.splitWhitespace
  let s = tokens[2]
  let sums = once(0).chain(s.iter.scan(0, (acc, c) => (acc += ord(c == 'a'); some(acc)))).collect
  let queries = tokens.iter.skip(3).map(parseInt).collect
  for q in queries.chunks(2): stdout.writeLine sums[q[1]] - sums[q[0]]

solve(stdin.readAll)
