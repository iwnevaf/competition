import competition
import std/strutils

proc solve(input: string) =
  let tokens = input.splitWhitespace
  let h = tokens[0].parseInt
  let grid = tokens.iter.skip(2).take(h).collect
  let queries = tokens.iter.skip(h + 3).map(parseInt).collect
  queries.chunks(2).map(q => grid[q[0] - 1][q[1] - 1]).forEach(c => stdout.writeLine(c))

solve(stdin.readAll)
