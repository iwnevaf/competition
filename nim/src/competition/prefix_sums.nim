import std/options
import competition/lazy_iterator
import competition/algebra
import competition/monoid

proc prefixSums*[C, T](values: C; zero: T): seq[T] =
  ## 累積和を返す。先頭は `zero`（加法単位元）で、`k` 番目は先頭 `k` 個の和。`O(n)`。
  ##
  ## `values` は 1 回だけ先頭から回す。空なら `@[zero]`。加算とオーバーフロー時の挙動は要素の `+` に従う。
  mixin iter, `+`
  let it = values.iter
  when iterSized(typeof(it)): result = newSeqOfCap[T](iterLen(it) + 1)
  result.add zero
  for x in it: result.add result[^1] + x

proc prefixSums*[C](values: C): auto =
  ## 要素の型 `T` の `zero(T)` から始まる累積和を返す。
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
  ## 群 `M` の演算で、更新のない列を区間集約する。元の値と累積値を保持する。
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
  ## 有限の `values` を 1 回だけ先頭から読み、群 `m` で構築する。時間・空間は `O(n)`。
  ##
  ## 符号付き整数の加法では、累積値は型の範囲内かつ最小値以外とする。
  mixin iter
  competitionInitPrefixSums(m, values.iter.collect)

proc fold*[M, A, B](a: PrefixSums[M]; range: HSlice[A, B]): Value(M) {.inline.} =
  ## 区間を左から順に集約する。空区間は単位元。逆元と演算を各 1 回使い `O(1)`。
  ##
  ## `l ..< r`・`l .. r`・`l .. ^1` で指定する。不正な区間なら `Defect`。区間の値が型に収まることを前提とする。
  mixin inv, op
  let (l, r) = competitionRange(range, a.data.len)
  op(a.monoid, inv(a.monoid, a.prefixes[l]), a.prefixes[r])

proc fold*[M](a: PrefixSums[M]): Value(M) {.inline.} =
  ## 列の全体を集約する。空の列では単位元。`O(1)`。
  a.fold(0 ..< a.data.len)

proc len*[M](a: PrefixSums[M]): int {.inline.} =
  ## 元の列の長さ。
  a.data.len

proc isEmpty*[M](a: PrefixSums[M]): bool {.inline.} =
  ## 元の列が空か。
  a.data.len == 0

proc values*[M](a: PrefixSums[M]): lent seq[Value(M)] {.inline.} =
  ## 元の値を添字の順に並べた列。
  a.data

proc `[]`*[M](a: PrefixSums[M]; i: int): lent Value(M) {.inline.} =
  ## 元の値を返す。範囲外なら `Defect`。
  a.data[i]

proc hasKey*[M](a: PrefixSums[M]; i: int): bool {.inline.} =
  ## `i` が有効な添字か。
  i in 0 ..< a.data.len

proc lookup*[M](a: PrefixSums[M]; i: int): Option[Value(M)] {.inline.} =
  ## 元の値の複製を返す。範囲外なら `none`。
  if a.hasKey(i): result = some(a.data[i])

proc competitionPrefixSumsEntries[M](a: PrefixSums[M]): auto {.inline.} = a.data.iter.enumerate

template entries*[M](a: PrefixSums[M]): untyped =
  ## `(添字, 元の値)` を添字の昇順に返す遅延イテレータ。
  iterFrom(a, competitionPrefixSumsEntries)
