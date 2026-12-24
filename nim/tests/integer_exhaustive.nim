## `gcd` を `uint16` と `int16` の全組み合わせ（最小値を除く）で確かめる。約 86 億組。
##
## `nim c -r -d:release --opt:speed --path:nim/src nim/tests/integer_exhaustive.nim <番号> <分割数>` で、
## 分割した一部だけを調べる。`run.nim` の対象には含めない。
import competition
import std/[os, strutils]

proc fill(a: int; row: var seq[int]) =
  ## `a` の約数を小さい順にたどり、その倍数に最大の公約数を記録する。
  for b in 0 ..< row.len: row[b] = b
  if a > 0:
    for d in 1 .. a:
      if a mod d == 0:
        for b in countup(0, row.len - 1, d): row[b] = d

proc main() =
  let (part, parts) = if paramCount() == 2: (paramStr(1).parseInt, paramStr(2).parseInt) else: (0, 1)
  var row = newSeq[int](1 shl 16)
  for a in countup(part, int(high(uint16)), parts):
    fill(a, row)
    for b in 0 .. int(high(uint16)):
      doAssert int(gcd(uint16(a), uint16(b))) == row[b], $(a, b)
    if a <= int(high(int16)):
      for b in 0 .. int(high(int16)):
        let g = int16(row[b])
        doAssert gcd(int16(a), int16(b)) == g and gcd(int16(-a), int16(b)) == g and
          gcd(int16(a), int16(-b)) == g and gcd(int16(-a), int16(-b)) == g, $(a, b)

main()
