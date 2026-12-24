import std/options
import competition/lazy_iterator
import competition/algebra
import competition/monoid

proc prefixSums*[C, T](values: C; zero: T): seq[T] =
  ## 先頭からの和の列 `@[zero, v[0], v[0] + v[1], …]` を返す（`v` は `values` の列）。`O(n)`。
  ##
  ## 戻り値 `s` は長さ `n + 1` で、`s[k]` は先頭 `k` 個の和。区間 `l ..< r` の和は `s[r] - s[l]` で求める。
  ## `zero` には 0 を渡す。`values` が空なら `@[zero]` を返す。すべての `s[k]` が型に収まること。
  mixin iter, `+`
  let it = values.iter
  when iterSized(typeof(it)): result = newSeqOfCap[T](iterLen(it) + 1)
  result.add zero
  for x in it: result.add result[^1] + x

proc prefixSums*[C](values: C): auto =
  ## 先頭からの和の列 `@[0, v[0], v[0] + v[1], …]` を返す（`v` は `values` の列）。`O(n)`。
  ##
  ## `s[k]` は先頭 `k` 個の和で、区間 `l ..< r` の和は `s[r] - s[l]`。先頭の 0 には `zero(T)` を使う。
  ##
  ## ```nim
  ## let s = [3, 1, 4].prefixSums
  ## doAssert s == @[0, 3, 4, 8]
  ## doAssert s[3] - s[1] == 1 + 4
  ## ```
  mixin iter, zero
  prefixSums(values, zero(IterItem(typeof(values.iter))))

proc competitionRange*[A, B](range: HSlice[A, B]; len: int): (int, int) {.inline.} =
  ## 長さ `len` の列に対する範囲を、検査して半開区間の `(始点, 終点)` に直す。`^k` は末尾から数える。
  template position(x: untyped): int =
    when x is BackwardsIndex: len - int(x)
    elif x isnot SomeInteger: {.error: "範囲は整数か ^k で指定する".}
    else:
      when x is SomeUnsignedInt: doAssert x <= typeof(x)(min(uint64(high(typeof(x))), uint64(high(int)))), "不正な区間です"
      int(x)
  let (first, last) = (position(range.a), position(range.b))
  doAssert first >= 0 and last < len and first - 1 <= last, "不正な区間です"
  (first, last + 1)

proc competitionIdentities*[M](n: int; m: M): seq[Value(M)] =
  ## 単位元を `n` 個並べた列。
  mixin identity
  doAssert n >= 0, "長さが負です"
  result = newSeqOfCap[Value(M)](n)
  for _ in 0 ..< n: result.add identity(m)

type PrefixSums*[M] = object
  ## 更新のない列の、区間の値を演算でまとめた結果を `O(1)` で求める。
  ##
  ## 列 `a[0], a[1], …, a[n-1]` と、逆元のある演算 `·`（群 `M`）を表す。演算には `Additive[int]()`（和）か、
  ## `identity(m)`・`op(m, x, y)`・`inv(m, x)` を最上位で定義した自作の型の値を渡す。可換でなくてもよい。
  ##
  ## - `initPrefixSums(values, m)`: 列 `values` から作る。
  ## - `a.fold(l ..< r)`: `a[l] · a[l+1] · … · a[r-1]` を返す。
  ## - `a[i]`・`a.values`: 元の値・元の列を読む。
  ## - `a.lookup(i)`: 範囲内なら `some(a[i])`、範囲外なら `none` を返す。
  ##
  ## 先頭からの和も計算するので、すべての `a[0] · … · a[k-1]` が値の型で表せること
  ## （符号付き整数の和では、型の最小値にもならないこと）。
  ## 更新があるなら `FenwickTree`、最小値など逆元のない演算なら `SegmentTree` を使う。
  ##
  ## ```nim
  ## let a = initPrefixSums([3, -1, 4], Additive[int]())
  ## doAssert a.fold(1 ..< 3) == -1 + 4
  ## doAssert a.fold(2 ..< 2) == 0
  ## doAssert a[1] == -1
  ## ```
  data, prefixes: seq[Value(M)]
  monoid: M

proc competitionInitPrefixSums[M](m: sink M; data: sink seq[Value(M)]): PrefixSums[M] =
  mixin identity, op, inv
  when M isnot Group: {.error: "PrefixSums には逆元 inv を持つ群が要る".}
  result = PrefixSums[M](data: data, monoid: m)
  result.prefixes = newSeqOfCap[Value(M)](result.data.len + 1)
  result.prefixes.add identity(result.monoid)
  for i in 0 ..< result.data.len:
    result.prefixes.add op(result.monoid, result.prefixes[i], result.data[i])

proc initPrefixSums*[C, M](values: C; m: M): PrefixSums[M] =
  ## 列 `values` を `a[0], a[1], …` とし、演算 `m` で区間を集約できるようにする。`O(n)`。
  ##
  ## `values` は `iter` を呼べる有限の列で、空でもよい。`m` は逆元のある演算（和なら `Additive[int]()`）。
  mixin iter
  competitionInitPrefixSums(m, values.iter.collect)

proc fold*[M, A, B](a: PrefixSums[M]; range: HSlice[A, B]): Value(M) {.inline.} =
  ## 区間 `l ..< r` の値を左から順に演算した `a[l] · a[l+1] · … · a[r-1]` を返す。`O(1)`。
  ##
  ## `·` は渡した演算（`Additive` なら `+`）。空の区間では単位元（`Additive` なら 0）を返す。
  ## 両端を含む `l .. r`、末尾までの `l .. ^1` も渡せる。`l < 0`・`l > r`・`r > a.len` なら `Defect`。区間の値も型で表せること。
  mixin inv, op
  let (l, r) = competitionRange(range, a.data.len)
  op(a.monoid, inv(a.monoid, a.prefixes[l]), a.prefixes[r])

proc fold*[M](a: PrefixSums[M]): Value(M) {.inline.} =
  ## 列の全体を演算した値を返す。空の列では単位元（`Additive` なら 0）。`O(1)`。
  a.fold(0 ..< a.data.len)

proc len*[M](a: PrefixSums[M]): int {.inline.} =
  ## 列の長さを返す。`O(1)`。
  a.data.len

proc isEmpty*[M](a: PrefixSums[M]): bool {.inline.} =
  ## 長さが 0 なら `true` を返す。`O(1)`。
  a.data.len == 0

proc values*[M](a: PrefixSums[M]): lent seq[Value(M)] {.inline.} =
  ## 元の列 `@[a[0], a[1], …]` を返す。`O(1)`。`let` や `var` で受けると複製する。
  a.data

proc `[]`*[M](a: PrefixSums[M]; i: int): lent Value(M) {.inline.} =
  ## 元の値 `a[i]` を返す。範囲外なら `Defect`（`-d:danger` では検査しない）。`O(1)`。
  a.data[i]

proc hasKey*[M](a: PrefixSums[M]; i: int): bool {.inline.} =
  ## `i` が有効な添字（`0 <= i < a.len`）なら `true` を返す。`O(1)`。
  i in 0 ..< a.data.len

proc lookup*[M](a: PrefixSums[M]; i: int): Option[Value(M)] {.inline.} =
  ## `0 <= i < a.len` なら元の値 `some(a[i])`、範囲外なら `none` を返す。値は複製する。`O(1)`。
  if a.hasKey(i): result = some(a.data[i])

proc competitionPrefixSumsEntries[M](a: PrefixSums[M]): auto {.inline.} = a.data.iter.enumerate

template entries*[M](a: PrefixSums[M]): untyped =
  ## 添字と元の値の組 `(0, a[0]), (1, a[1]), …` を添字の昇順に返す遅延イテレータ。全体で `O(n)`。
  iterFrom(a, competitionPrefixSumsEntries)
