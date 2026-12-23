import competition
import std/strutils

proc solve(input: string) =
  let tokens = input.splitWhitespace
  let n = tokens[0].parseInt
  let a = tokens.iter.skip(1).take(n).map(parseInt).collect
  echo if a.windows(2).all(w => w[0] <= w[1]): "Yes" else: "No"

solve(stdin.readAll)
