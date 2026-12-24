import std/bitops
import std/options
import competition/lazy_iterator
import competition/algebra
import competition/monoid
import competition/prefix_sums

type FenwickTree*[M] = object
  ## 可換モノイド `M` の列を更新しながら、接頭辞を `O(log n)` で集約する Fenwick 木。
  ##
  ## 可換群なら任意の区間も集約できる。長さは構築後に変わらない。構築と記憶領域は `O(n)`。
  ## どの連続する区間の値も表現できること。可換群では、逆元と `set`・`swap` の差分も表現できること。
  data, nodes: seq[Value(M)]
  monoid: M

template competitionNeedsGroup(M: typedesc) =
  when M isnot Group:
    {.error: "逆元 inv(m, a) のないモノイドの FenwickTree では使えない".}

proc competitionInitFenwickTree[M](m: sink M; data: sink seq[Value(M)]): FenwickTree[M] =
  mixin identity, op, isCommutative
  when not isCommutative(M):
    {.error: "FenwickTree には、isCommutative(M) を true と定義した可換モノイドを渡す".}
  result = FenwickTree[M](data: data, monoid: m)
  result.nodes = newSeqOfCap[Value(M)](result.data.len)
  let e = identity(result.monoid)
  for k in 1 .. result.data.len:
    var node = op(result.monoid, e, result.data[k - 1])
    for bit in 0 ..< countTrailingZeroBits(k):
      node = op(result.monoid, result.nodes[k - (1 shl bit) - 1], node)
    result.nodes.add node

proc fenwickTree*[C, M](values: C; m: M): FenwickTree[M] =
  ## 有限の `values` を 1 回だけ先頭から読み、可換モノイド `m` の木を作る。時間・空間は `O(n)`。
  mixin iter
  competitionInitFenwickTree(m, values.iter.collect)

proc initFenwickTree*[M](n: int; m: M): FenwickTree[M] =
  ## 長さ `n` で、全要素が単位元の木を作る。時間・空間は `O(n)`。`n < 0` は `Defect`。
  competitionInitFenwickTree(m, competitionIdentities(n, m))

proc competitionApply[M](a: var FenwickTree[M]; i: int; x: Value(M)) {.inline.} =
  mixin op
  var k = i + 1
  while k <= a.nodes.len:
    a.nodes[k - 1] = op(a.monoid, a.nodes[k - 1], x)
    k += k and -k

proc opAt*[M](a: var FenwickTree[M]; i: int; x: Value(M)) =
  ## 位置 `i` の値を `op(m, 現在値, x)` にする。`O(log n)`。範囲外なら変更せずに `Defect`。
  mixin op
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  let value = op(a.monoid, a.data[i], x)
  a.competitionApply(i, x)
  a.data[i] = value

proc prefixFold*[M](a: FenwickTree[M]; r: int): Value(M) =
  ## 先頭 `r` 個の集約値を返す。`r = 0` なら単位元。`O(log n)`。`r` が `0 .. len` の範囲外なら `Defect`。
  mixin identity, op
  doAssert r in 0 .. a.data.len, "接頭辞の長さが範囲外です"
  result = identity(a.monoid)
  var rest = r
  var last = 0
  while rest != 0:
    let bit = 1 shl fastLog2(rest)
    last += bit
    rest -= bit
    result = op(a.monoid, result, a.nodes[last - 1])

proc set*[M](a: var FenwickTree[M]; i: int; x: sink Value(M)) =
  ## 位置 `i` の値を `x` にする。可換群だけで使える。`O(log n)`。範囲外なら変更せずに `Defect`。
  mixin inv, op
  competitionNeedsGroup(M)
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  a.competitionApply(i, op(a.monoid, inv(a.monoid, a.data[i]), x))
  a.data[i] = x

proc swap*[M](a: var FenwickTree[M]; i, j: int) =
  ## 2 つの位置の値を交換する。可換群だけで使える。`O(log n)`。どちらかが範囲外なら変更せずに `Defect`。
  mixin inv, op
  competitionNeedsGroup(M)
  doAssert i in 0 ..< a.data.len and j in 0 ..< a.data.len, "添字が範囲外です"
  if i == j: return
  let delta = op(a.monoid, inv(a.monoid, a.data[i]), a.data[j])
  let back = inv(a.monoid, delta)
  var (p, q) = (i + 1, j + 1)
  while p != q and min(p, q) <= a.nodes.len:
    if p < q:
      a.nodes[p - 1] = op(a.monoid, a.nodes[p - 1], delta)
      p += p and -p
    else:
      a.nodes[q - 1] = op(a.monoid, a.nodes[q - 1], back)
      q += q and -q
  swap(a.data[i], a.data[j])

proc fold*[M, A, B](a: FenwickTree[M]; range: HSlice[A, B]): Value(M) =
  ## 区間を集約する。空区間は単位元。可換群だけで使える。`O(log n)`。
  ##
  ## `l ..< r`・`l .. r`・`l .. ^1` で指定する。不正な区間なら `Defect`。
  mixin inv, op
  competitionNeedsGroup(M)
  let (l, r) = competitionRange(range, a.data.len)
  op(a.monoid, inv(a.monoid, a.prefixFold(l)), a.prefixFold(r))

proc fold*[M](a: FenwickTree[M]): Value(M) {.inline.} =
  ## 列の全体を集約する。空の列では単位元。可換群だけで使える。`O(log n)`。
  a.fold(0 ..< a.data.len)

proc len*[M](a: FenwickTree[M]): int {.inline.} =
  ## 要素数。
  a.data.len

proc isEmpty*[M](a: FenwickTree[M]): bool {.inline.} =
  ## 要素がないか。
  a.data.len == 0

proc values*[M](a: FenwickTree[M]): lent seq[Value(M)] {.inline.} =
  ## 現在の値を添字の順に並べた列。
  a.data

proc `[]`*[M](a: FenwickTree[M]; i: int): lent Value(M) {.inline.} =
  ## 現在の値を返す。範囲外なら `Defect`。更新には `set` などを使う。
  a.data[i]

proc hasKey*[M](a: FenwickTree[M]; i: int): bool {.inline.} =
  ## `i` が有効な添字か。
  i in 0 ..< a.data.len

proc lookup*[M](a: FenwickTree[M]; i: int): Option[Value(M)] {.inline.} =
  ## 現在の値の複製を返す。範囲外なら `none`。
  if a.hasKey(i): result = some(a.data[i])

proc competitionFenwickTreeEntries[M](a: FenwickTree[M]): auto {.inline.} = a.data.iter.enumerate

template entries*[M](a: FenwickTree[M]): untyped =
  ## `(添字, 現在の値)` を添字の昇順に返す遅延イテレータ。
  iterFrom(a, competitionFenwickTreeEntries)

proc addAt*[T](a: var FenwickTree[Additive[T]]; i: int; delta: T) =
  ## 位置 `i` の値に `delta` を加える。`O(log n)`。範囲外なら変更せずに `Defect`。
  a.opAt(i, delta)

proc chminAt*[T](a: var FenwickTree[Min[T]]; i: int; x: T): bool {.discardable.} =
  ## `x` が現在値より小さいときだけ置き換え、`true` を返す。`O(log n)`。範囲外なら変更せずに `Defect`。
  mixin `<`
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  result = x < a.data[i]
  if result:
    a.competitionApply(i, x)
    a.data[i] = x

proc chmaxAt*[T](a: var FenwickTree[Max[T]]; i: int; x: T): bool {.discardable.} =
  ## `x` が現在値より大きいときだけ置き換え、`true` を返す。`O(log n)`。範囲外なら変更せずに `Defect`。
  mixin `<`
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  result = a.data[i] < x
  if result:
    a.competitionApply(i, x)
    a.data[i] = x
