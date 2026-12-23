## 列の区間集約を持つ型（`PrefixSums`・`SegmentTree`・`FenwickTree`）に共通の契約テスト。
import competition
import std/random

const lengths* = [0, 1, 2, 3, 4, 5, 7, 8, 9]

proc checkReads*[C, V](a: C; values: seq[V]) =
  ## 読み取りの操作を `seq` と比べる。
  let n = values.len
  doAssert a.values == values, $a.values & " != " & $values
  doAssert a.len == n
  doAssert a.isEmpty == (n == 0)
  var entries: seq[(int, V)]
  for i, x in values: entries.add (i, x)
  doAssert a.entries.collect == entries
  for i, x in values:
    doAssert a[i] == x
    doAssert a.lookup(i) == some(x)
    doAssert a.hasKey(i)
  for i in [-1, n, high(int), low(int)]:
    doAssert a.lookup(i).isNone
    doAssert not a.hasKey(i)
    doAssertRaises(Defect): discard a[i]

proc checkFold*[C, M, V](a: C; m: M; values: seq[V]) =
  ## 全区間を、左から順に演算した値と比べる。範囲の書き方と不正な区間も確かめる。
  let n = values.len
  for l in 0 .. n:
    var expected = identity(m)
    for r in l .. n:
      if r > l: expected = op(m, expected, values[r - 1])
      template check(range: untyped) =
        let actual = a.fold(range)
        doAssert actual == expected, "l=" & $l & " r=" & $r & " values=" & $values & " actual=" & $actual
      check(l ..< r)
      check(l .. r - 1)
      check(l .. ^(n - r + 1))
      check(^(n - l) .. ^(n - r + 1))
      if r == n: check(l .. ^1)
      if l == 0 and r == n:
        doAssert a.fold == expected, "values=" & $values
  template rejects(range: untyped) =
    doAssertRaises(Defect): discard a.fold(range)
  rejects(1 ..< 0)
  rejects(0 .. -2)
  rejects(-1 .. 0)
  rejects(-1 ..< -1)
  rejects(0 ..< n + 1)
  rejects(0 .. n)
  rejects(n + 1 ..< n + 1)
  rejects(n + 1 .. ^1)
  rejects(0 .. ^0)
  rejects(^(n + 1) .. ^1)
  rejects(0 .. high(int))
  rejects(high(int) .. ^1)
  rejects(low(int) .. high(int))
  rejects(low(int) .. low(int))

proc checkTree*[C, M, V](a: C; m: M; values: seq[V]) =
  ## 読み取りと、`M` で使える集約を `seq` と比べる。
  a.checkReads(values)
  when compiles(a.fold(0 ..< 0)): a.checkFold(m, values)
  when compiles(a.prefixFold(0)):
    var expected = identity(m)
    doAssert a.prefixFold(0) == expected
    for i, x in values:
      expected = op(m, expected, x)
      doAssert a.prefixFold(i + 1) == expected, "r=" & $(i + 1) & " values=" & $values
    for r in [-1, values.len + 1, high(int), low(int)]:
      doAssertRaises(Defect): discard a.prefixFold(r)

template randomUpdates*(build, canSet, m0, rng, value, a, values, i, x, extra: untyped) =
  ## `SegmentTree` と `FenwickTree` に共通の、更新の契約テスト。
  ##
  ## `opAt`、`canSet` なら `set`・`swap`、型ごとの更新 `extra` を混ぜ、毎回 `checkTree` で `seq` と比べる。
  block:
    let m = m0
    const seed = 150
    var rng = initRand(seed)
    for n in lengths.iter.chain(0 .. 20):
      var values: seq[Value(typeof(m))]
      for _ in 0 ..< n: values.add value
      var a = values.build(m)
      a.checkTree(m, values)
      let initial = values
      var steps = ""
      for step in 0 ..< (if n == 0: 0 else: 40):
        let (i, j, kind) = (rng.rand(n - 1), rng.rand(n - 1), rng.rand(3))
        let x = value
        steps.add $(kind, i, j, x) & " "
        try:
          if kind == 0:
            a.opAt(i, x)
            values[i] = op(m, values[i], x)
          elif kind == 1 or not canSet: extra
          else:
            when canSet:
              if kind == 2:
                a.set(i, x)
                values[i] = x
              else:
                a.swap(i, j)
                swap(values[i], values[j])
          a.checkTree(m, values)
        except Defect as e:
          raiseAssert "seed=" & $seed & " initial=" & $initial & " steps=" & steps & "\n" & e.msg

type Affine* = object
  ## `x -> a * x + b` の合成。左の関数を先に適用する。可換でない群。

type Mint* = Fp[998244353]

proc identity*(m: Affine): (Mint, Mint) = (one(Mint), zero(Mint))
proc op*(m: Affine; f, g: (Mint, Mint)): (Mint, Mint) = (f[0] * g[0], g[0] * f[1] + g[1])
proc inv*(m: Affine; f: (Mint, Mint)): (Mint, Mint) =
  let a = f[0].inv
  (a, -a * f[1])

type Matrix* = object
  ## 2 次の行列の積。値は 32 バイトで、参照で渡される。可換でない。

proc identity*(m: Matrix): array[4, int] = [1, 0, 0, 1]
proc op*(m: Matrix; a, b: array[4, int]): array[4, int] =
  const p = 1_000_003
  for i in 0 .. 1:
    for j in 0 .. 1: result[2 * i + j] = (a[2 * i] * b[j] + a[2 * i + 1] * b[2 + j]) mod p

type Concat* = object
  ## 文字列の連結。

proc identity*(m: Concat): string = ""
proc op*(m: Concat; a, b: string): string = a & b

type
  Unique* = object
    ## 複製できない値。
    value*: int
  Counting* = object
    ## 演算の回数を数える可換群。値の複製を要求しないことも確かめる。

proc `=copy`*(a: var Unique; b: Unique) {.error.}
proc `=dup`*(a: Unique): Unique {.error.}

var identityCalls*, opCalls*, invCalls*: int

proc identity*(m: Counting): Unique =
  inc identityCalls
  Unique(value: 0)
proc op*(m: Counting; a, b: Unique): Unique =
  inc opCalls
  Unique(value: a.value + b.value)
proc inv*(m: Counting; a: Unique): Unique =
  inc invCalls
  Unique(value: -a.value)
template isCommutative*(M: typedesc[Counting]): bool = true

proc resetCalls*() =
  ## 回数を 0 に戻す。
  identityCalls = 0
  opCalls = 0
  invCalls = 0

type Ordered* = object
  ## `op` が選んだ側を `tag` で区別できる値。
  key*, tag*: int

proc `<`*(a, b: Ordered): bool = a.key < b.key
proc low*(t: typedesc[Ordered]): Ordered = Ordered(key: low(int))
proc high*(t: typedesc[Ordered]): Ordered = Ordered(key: high(int))

type Tracked* = object
  ## 加算と比較の回数を `trackedCalls` に数える値。
  v*: int

var trackedCalls*: int

proc `+`*(a, b: Tracked): Tracked =
  inc trackedCalls
  Tracked(v: a.v + b.v)
proc `<`*(a, b: Tracked): bool =
  inc trackedCalls
  a.v < b.v
proc zero*(t: typedesc[Tracked]): Tracked = Tracked(v: 0)
proc low*(t: typedesc[Tracked]): Tracked = Tracked(v: low(int))
proc high*(t: typedesc[Tracked]): Tracked = Tracked(v: high(int))
