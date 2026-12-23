import competition
import std/[algorithm, monotimes, random, sequtils, times]

const
  slow = defined(useMalloc)
  limit = initDuration(seconds = 5)

type Tagged = object
  ## 順序は `key` だけで決まる。
  key: int
  memo: string

proc `<`(a, b: Tagged): bool = a.key < b.key

proc fixedCases() =
  let none0: seq[int] = @[]
  let (r0, c0) = none0.compress
  doAssert r0.len == 0 and c0.isEmpty and c0.len == 0 and c0.values.len == 0
  doAssert c0.rank(1).isNone and c0.lowerBound(1) == 0 and c0.upperBound(1) == 0
  doAssert c0 == none0.initCoordinateCompression and c0 == CoordinateCompression[int]()
  let (r1, c1) = [30, 10, 20, 10].compress
  doAssert r1 == @[2, 0, 1, 0] and c1.values == @[10, 20, 30] and c1.len == 3 and c1.value(1) == 20
  for i in [-1, 3]: doAssertRaises(IndexDefect): discard c1.value(i)
  doAssert newSeqWith(5, 4'u8).compress == (newSeqWith(5, 0), [4'u8].initCoordinateCompression)
  doAssert [3, 1, 2].compress[0] == @[2, 0, 1]
  let (r2, c2) = [0, high(int), -5, low(int), -5].compress
  doAssert r2 == @[2, 3, 1, 0, 1] and c2.values == @[low(int), -5, 0, high(int)]
  doAssert c2.rank(low(int)) == some(0) and c2.rank(high(int)) == some(3)
  doAssert c2.upperBound(high(int)) == 4 and c2.lowerBound(low(int)) == 0

proc bounds() =
  let c = [10, 20, 30, 40].initCoordinateCompression
  for (x, lower, upper) in [(5, 0, 0), (10, 0, 1), (15, 1, 1), (20, 1, 2), (30, 2, 3), (40, 3, 4), (45, 4, 4)]:
    doAssert c.lowerBound(x) == lower and c.upperBound(x) == upper, $x
    doAssert c.rank(x) == (if lower < upper: some(lower) else: none(int)), $x
  let d = [-7, -2, 0, 3, 3, 9].initCoordinateCompression
  for x in -10 .. 12:
    doAssert d.lowerBound(x) == firstTrue(0 ..< d.len, i => d.value(i) >= x), $x
    doAssert d.upperBound(x) == firstTrue(0 ..< d.len, i => d.value(i) > x), $x

proc otherTypes() =
  let s = ["pear", "apple", "fig", "apple"].initCoordinateCompression
  doAssert s.values == @["apple", "fig", "pear"] and s.rank("fig") == some(1) and s.rank("kiwi").isNone
  doAssert s.lowerBound("kiwi") == 2 and s.upperBound("fig") == 2
  doAssert ["pear", "apple", "fig", "apple"].compress == (@[2, 0, 1, 0], s)
  let (r, c) = [(5, 0), (3, 1), (5, 2)].compress
  doAssert r == @[1, 0, 2] and c.len == 3
  let tags = [(2, "a"), (1, "b"), (2, "c"), (1, "d")].mapIt(Tagged(key: it[0], memo: it[1]))
  let (tr, tc) = tags.compress
  doAssert tr == @[1, 0, 1, 0] and tc.values.mapIt(it.memo) == @["b", "a"]
  doAssert tags.initCoordinateCompression.values.mapIt(it.memo) == @["b", "a"]

type
  Aligned = object
    ## 16 バイト境界に置く必要がある型。
    key {.align: 16.}: int
    memo: string
  Unique = object
    key: int

proc `=copy`(a: var Unique; b: Unique) {.error.}
proc `<`(a, b: Aligned): bool = a.key < b.key
proc `<`(a, b: Unique): bool = a.key < b.key

proc unusualTypes() =
  let aligned = (0 ..< 100).toSeq.mapIt(Aligned(key: it * 37 mod 50, memo: "memo " & $it))
  let c = aligned.initCoordinateCompression
  doAssert c.values.mapIt(it.key) == (0 ..< 50).toSeq and aligned.compress[1].values.mapIt(it.memo) == c.values.mapIt(it.memo)
  ## `<` だけを持ち、複製できない型。
  let u = [3, 1, 3, 2].iter.map(k => Unique(key: k)).initCoordinateCompression
  doAssert u.len == 3 and u.value(0).key == 1 and u.rank(Unique(key: 3)) == some(2) and u.rank(Unique(key: 0)).isNone
  doAssert u.lowerBound(Unique(key: 2)) == 1 and u.upperBound(Unique(key: 2)) == 2
  let (ranks, v) = [3, 1, 3, 2].iter.map(k => Unique(key: k)).compress
  doAssert ranks == @[2, 0, 2, 1] and v.len == 3

proc sources() =
  ## 値の列は、変数・一時的な値・イテレータ・ラムダを含む式のどれでも渡せる。
  let a = @[4, -1, 4, 9, -1]
  let (ranks, c) = a.compress
  doAssert a.iter.compress == (ranks, c) and @[4, -1, 4, 9, -1].compress == (ranks, c)
  doAssert a.iter.map(x => x + 1).compress[0] == ranks
  doAssert a.iter.map(x => x + 1).initCoordinateCompression.values == @[0, 5, 10]
  doAssert initScanner("4 -1 4 9 -1").readSeq(5, s => s.nextInt).compress == (ranks, c)
  doAssert initScanner("4 -1 4 9 -1").readSeq(5, s => s.nextInt).initCoordinateCompression == c
  doAssert initScanner("4 -1 4 9 -1").ints(5).compress == (ranks, c)
  doAssert "cab".compress[0] == @[2, 0, 1] and (2 .. 4).compress[0] == @[0, 1, 2]
  proc open(a: openArray[int]): seq[int] = a.compress[0]
  doAssert open(a) == ranks and open([5, 3]) == @[1, 0]
  var calls = 0
  doAssert (0 ..< 5).iter.map(x => (inc calls; -x)).compress[0] == @[4, 3, 2, 1, 0] and calls == 5
  doAssert ranks.iter.map(r => c.value(r)).collect == a and a.len == 5
  doAssert ranks.countTableDense(c.len) == @[2, 2, 1]

proc randomInputs(seed: int) =
  var r = initRand(seed)
  let bound = r.rand(1 .. 12)
  let a = newSeqWith(r.rand(29), r.rand(bound - 1) - bound div 2)
  let expected = a.sorted.deduplicate(true)
  let (ranks, c) = a.compress
  let note = "seed=" & $seed & " " & $a
  doAssert c.values == expected and c == a.initCoordinateCompression and ranks.len == a.len, note
  for i, x in a: doAssert c.value(ranks[i]) == x, note
  for x in -bound - 2 .. bound + 2:
    doAssert c.lowerBound(x) == expected.countIt(it < x) and c.upperBound(x) == expected.countIt(it <= x), note
    doAssert c.rank(x) == expected.iter.position(y => y == x), note

proc randomStable(seed: int) =
  ## 同じ値のうち最初のものが残る。比較が重い型と、ソートの区切りをまたぐ長さで確かめる。
  var r = initRand(seed)
  let bound = r.rand(1 .. 60)
  let tags = toSeq(0 ..< r.rand(200)).mapIt(Tagged(key: r.rand(bound), memo: "the memo of " & $it))
  let note = "seed=" & $seed
  var firsts: seq[Tagged]
  for x in tags.sortedByIt(it.key):
    if firsts.len == 0 or firsts[^1].key < x.key: firsts.add x
  let (ranks, c) = tags.compress
  doAssert c.values == firsts and tags.initCoordinateCompression.values == firsts, note
  for i, x in tags: doAssert firsts[ranks[i]].key == x.key, note
  let words = tags.mapIt("word " & $it.key)
  doAssert words.compress[1].values == words.sorted.deduplicate(true) and
    words.initCoordinateCompression == words.compress[1], note
  let pairs = tags.mapIt((it.key, int32(it.key mod 3)))
  doAssert pairs.compress[1].values == pairs.sorted.deduplicate(true), note

proc large() =
  ## 50 万個（値は `0 .. 10^9`）の `compress` と全要素の `rank` を、それぞれ `limit` 以内に終える（release だけ）。
  const n = 500_000
  var r = initRand(150)
  let a = newSeqWith(n, r.rand(1_000_000_000))
  var start = getMonoTime()
  let (ranks, c) = a.compress
  doAssert slow or getMonoTime() - start < limit, "compress に " & $(getMonoTime() - start) & " かかった"
  start = getMonoTime()
  for i, x in a: doAssert c.rank(x) == some(ranks[i])
  doAssert slow or getMonoTime() - start < limit, "rank に " & $(getMonoTime() - start) & " かかった"

fixedCases()
bounds()
otherTypes()
unusualTypes()
sources()
for seed in 1 .. 500: randomInputs(seed)
for seed in 1 .. 300: randomStable(seed)
large()
echo "ok"
