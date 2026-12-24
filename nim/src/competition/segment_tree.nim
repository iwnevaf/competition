import std/math
import std/options
import competition/lazy_iterator
import competition/algebra
import competition/monoid
import competition/prefix_sums

type SegmentTree*[M] = object
  ## 一点を更新しながら、区間をモノイド `M` の演算で左から順に集約する木。
  ##
  ## 長さは構築後に変わらない。構築と記憶領域は `O(n)`。可換性や逆元は要求しない。
  ## 節点が持つ区間の値と、照会の途中で作る値は表現できること。
  data, nodes: seq[Value(M)]
  size: int
  monoid: M

proc competitionPullLeaf[M](a: var SegmentTree[M]; node: int) {.inline.} =
  mixin op
  let l = 2 * node - a.size
  if l + 1 < a.data.len: a.nodes[node] = op(a.monoid, a.data[l], a.data[l + 1])
  elif l < a.data.len: a.nodes[node] = op(a.monoid, a.data[l], a.nodes[0])

proc competitionPull[M](a: var SegmentTree[M]; i: int) {.inline.} =
  mixin op
  if a.size == 1: return
  var node = (a.size + i) shr 1
  a.competitionPullLeaf(node)
  while node > 1:
    node = node shr 1
    a.nodes[node] = op(a.monoid, a.nodes[2 * node], a.nodes[2 * node + 1])

proc competitionInitSegmentTree[M](m: sink M; data: sink seq[Value(M)]): SegmentTree[M] =
  mixin identity, op
  result = SegmentTree[M](data: data, monoid: m)
  result.size = nextPowerOfTwo(max(result.data.len, 1))
  result.nodes = newSeqOfCap[Value(M)](result.size)
  for _ in 0 ..< result.size: result.nodes.add identity(result.monoid)
  let middle = max(result.size div 2, 1)
  for node in countdown(result.size - 1, middle): result.competitionPullLeaf(node)
  for node in countdown(middle - 1, 1):
    result.nodes[node] = op(result.monoid, result.nodes[2 * node], result.nodes[2 * node + 1])

proc segmentTree*[C, M](values: C; m: M): SegmentTree[M] =
  ## 有限の `values` を 1 回だけ先頭から読み、モノイド `m` の木を作る。時間・空間は `O(n)`。
  mixin iter
  competitionInitSegmentTree(m, values.iter.collect)

proc initSegmentTree*[M](n: int; m: M): SegmentTree[M] =
  ## 長さ `n` で、全要素が単位元の木を作る。時間・空間は `O(n)`。`n < 0` は `Defect`。
  competitionInitSegmentTree(m, competitionIdentities(n, m))

proc set*[M](a: var SegmentTree[M]; i: int; x: sink Value(M)) =
  ## 位置 `i` の値を `x` にする。`O(log n)`。範囲外なら変更せずに `Defect`。
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  a.data[i] = x
  a.competitionPull(i)

proc opAt*[M](a: var SegmentTree[M]; i: int; x: Value(M)) =
  ## 位置 `i` の値を `op(m, 現在値, x)` にする。`O(log n)`。範囲外なら変更せずに `Defect`。
  mixin op
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  let value = op(a.monoid, a.data[i], x)
  a.data[i] = value
  a.competitionPull(i)

proc swap*[M](a: var SegmentTree[M]; i, j: int) =
  ## 2 つの位置の値を交換する。`O(log n)`。どちらかが範囲外なら変更せずに `Defect`。
  doAssert i in 0 ..< a.data.len and j in 0 ..< a.data.len, "添字が範囲外です"
  if i == j: return
  swap(a.data[i], a.data[j])
  a.competitionPull(i)
  a.competitionPull(j)

proc fold*[M, A, B](a: SegmentTree[M]; range: HSlice[A, B]): Value(M) =
  ## 区間を左から順に集約する。空区間は単位元。`O(log n)`。
  ##
  ## `l ..< r`・`l .. r`・`l .. ^1` で指定する。不正な区間なら `Defect`。
  mixin identity, op
  let (first, last) = competitionRange(range, a.data.len)
  var (l, r) = (first + a.size, last + a.size)
  var left = identity(a.monoid)
  var right = identity(a.monoid)
  template level(nodes, base: untyped) =
    if (l and 1) == 1:
      left = op(a.monoid, left, nodes[l - base])
      inc l
    if (r and 1) == 1:
      dec r
      right = op(a.monoid, nodes[r - base], right)
    l = l shr 1
    r = r shr 1
  if l < r: level(a.data, a.size)
  while l < r: level(a.nodes, 0)
  op(a.monoid, left, right)

proc fold*[M](a: SegmentTree[M]): Value(M) {.inline.} =
  ## 列の全体を集約する。空の列では単位元。
  a.fold(0 ..< a.data.len)

proc foldAll*[M](a: SegmentTree[M]): lent Value(M) {.inline.} =
  ## 全体の集約値を `O(1)` で返す。空の列では単位元。
  if a.size > 1: return a.nodes[1]
  if a.data.len > 0: return a.data[0]
  a.nodes[0]

proc len*[M](a: SegmentTree[M]): int {.inline.} =
  ## 要素数。
  a.data.len

proc isEmpty*[M](a: SegmentTree[M]): bool {.inline.} =
  ## 要素がないか。
  a.data.len == 0

proc values*[M](a: SegmentTree[M]): lent seq[Value(M)] {.inline.} =
  ## 現在の値を添字の順に並べた列。
  a.data

proc `[]`*[M](a: SegmentTree[M]; i: int): lent Value(M) {.inline.} =
  ## 現在の値を返す。範囲外なら `Defect`。更新には `set` などを使う。
  a.data[i]

proc hasKey*[M](a: SegmentTree[M]; i: int): bool {.inline.} =
  ## `i` が有効な添字か。
  i in 0 ..< a.data.len

proc lookup*[M](a: SegmentTree[M]; i: int): Option[Value(M)] {.inline.} =
  ## 現在の値の複製を返す。範囲外なら `none`。
  if a.hasKey(i): result = some(a.data[i])

proc competitionSegmentTreeEntries[M](a: SegmentTree[M]): auto {.inline.} = a.data.iter.enumerate

template entries*[M](a: SegmentTree[M]): untyped =
  ## `(添字, 現在の値)` を添字の昇順に返す遅延イテレータ。
  iterFrom(a, competitionSegmentTreeEntries)

proc addAt*[T](a: var SegmentTree[Additive[T]]; i: int; delta: T) =
  ## 位置 `i` の値に `delta` を加える。`O(log n)`。範囲外なら変更せずに `Defect`。
  a.opAt(i, delta)

proc chminAt*[T](a: var SegmentTree[Min[T]]; i: int; x: T): bool {.discardable.} =
  ## `x` が現在値より小さいときだけ置き換え、`true` を返す。`O(log n)`。範囲外なら変更せずに `Defect`。
  mixin `<`
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  result = x < a.data[i]
  if result: a.set(i, x)

proc chmaxAt*[T](a: var SegmentTree[Max[T]]; i: int; x: T): bool {.discardable.} =
  ## `x` が現在値より大きいときだけ置き換え、`true` を返す。`O(log n)`。範囲外なら変更せずに `Defect`。
  mixin `<`
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  result = a.data[i] < x
  if result: a.set(i, x)
