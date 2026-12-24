import std/math
import std/options
import competition/lazy_iterator
import competition/algebra
import competition/monoid
import competition/prefix_sums

type SegmentTree*[M] = object
  ## 列の要素を更新しながら、区間の値を演算で左から順にまとめた結果を `O(log n)` で求める木。
  ##
  ## 長さ `n` の列 `a[0], a[1], …, a[n-1]` と、演算 `·`・単位元 `e` の組（モノイド `M`）を表す。
  ## 演算には `Additive[int]()`（和）・`Min[int]()`（最小値）・`Max[int]()`（最大値）か、
  ## `identity(m)` と `op(m, x, y)` を最上位で定義した自作の型の値を渡す。
  ## 演算は結合則を満たせばよく、可換でなくてもよい。
  ##
  ## - `values.segmentTree(m)`: 列 `values` から作る。
  ## - `initSegmentTree(n, m)`: 長さ `n` で、全要素が `e` の木を作る。
  ## - `a.set(i, x)`: `a[i] ← x`
  ## - `a.opAt(i, x)`: `a[i] ← a[i] · x`
  ## - `a.addAt(i, x)`: `a[i] ← a[i] + x`（`Additive` のとき）
  ## - `a.chminAt(i, x)`: `a[i] ← min(a[i], x)`（`Min` のとき）
  ## - `a.chmaxAt(i, x)`: `a[i] ← max(a[i], x)`（`Max` のとき）
  ## - `a.fold(l ..< r)`: `a[l] · a[l+1] · … · a[r-1]` を返す。
  ## - `a[i]`: 現在の値を読む。
  ## - `a.lookup(i)`: 範囲内なら `some(a[i])`、範囲外なら `none` を返す。
  ##
  ## 添字は 0 始まりで、長さは構築後に変わらない。計算量は、演算を `O(1)` とした場合の値。
  ## 構築と更新では、照会しない区間の値も計算する。連続するどの区間の値も、値の型で表せること。
  ## `a[i] = x` とは書けない。現在の値から計算して代入するときは `a.set(i, f(a[i]))` と書く。
  ##
  ## ```nim
  ## var a = [3, 1, 4].segmentTree(Additive[int]())
  ## doAssert a.fold(0 ..< 2) == 3 + 1
  ## a.set(1, 10)
  ## a.addAt(2, 5)
  ## doAssert a.fold(1 .. ^1) == 10 + 9
  ## doAssert a.values == @[3, 10, 9]
  ## ```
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
  ## 列 `values` を順に `a[0], a[1], …` とする木を作る。`O(n)`。
  ##
  ## `values` は `iter` を呼べる有限の列（配列・`seq`・遅延イテレータなど）で、空でもよい。
  ## 1 回だけ先頭から読む。`m` は演算を表す値。
  ##
  ## ```nim
  ## let a = [5, 2, 8].segmentTree(Min[int]())
  ## doAssert a.fold == 2
  ## ```
  mixin iter
  competitionInitSegmentTree(m, values.iter.collect)

proc initSegmentTree*[M](n: int; m: M): SegmentTree[M] =
  ## 長さ `n` で、全要素が演算の単位元（`Additive` なら 0）の木を作る。`O(n)`。`n < 0` なら `Defect`。
  ##
  ## ```nim
  ## let a = initSegmentTree(3, Additive[int]())
  ## doAssert a.values == @[0, 0, 0]
  ## ```
  competitionInitSegmentTree(m, competitionIdentities(n, m))

proc set*[M](a: var SegmentTree[M]; i: int; x: sink Value(M)) =
  ## `a[i] ← x`。位置 `i` の値を `x` に置き換える。
  ##
  ## 範囲外（`i < 0` か `i >= a.len`）なら、何も変更せずに `Defect`。`O(log n)`。
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  a.data[i] = x
  a.competitionPull(i)

proc opAt*[M](a: var SegmentTree[M]; i: int; x: Value(M)) =
  ## `a[i] ← a[i] · x`。`·` は木に渡した演算（`Additive` なら `+`、`Min` なら `min`）。
  ##
  ## 範囲外（`i < 0` か `i >= a.len`）なら、何も変更せずに `Defect`。`O(log n)`。
  mixin op
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  let value = op(a.monoid, a.data[i], x)
  a.data[i] = value
  a.competitionPull(i)

proc swap*[M](a: var SegmentTree[M]; i, j: int) =
  ## `a[i]` と `a[j]` の値を交換する。`i == j` なら何もしない。
  ##
  ## `i` か `j` が範囲外なら、何も変更せずに `Defect`。`O(log n)`。
  doAssert i in 0 ..< a.data.len and j in 0 ..< a.data.len, "添字が範囲外です"
  if i == j: return
  swap(a.data[i], a.data[j])
  a.competitionPull(i)
  a.competitionPull(j)

proc fold*[M, A, B](a: SegmentTree[M]; range: HSlice[A, B]): Value(M) =
  ## 区間 `[l, r)` の値を左から順に演算した `a[l] · a[l+1] · … · a[r-1]` を返す。
  ##
  ## `·` は木に渡した演算（`Additive` なら `+`、`Min` なら `min`）。
  ## `a.fold(l ..< r)` のほか、両端を含む `l .. r`、末尾までの `l .. ^1` を渡せる。
  ## 空の区間（`l == r`）では単位元（`Additive` なら 0、`Min` なら型の最大値、`Max` なら型の最小値）を返す。
  ## `l < 0`・`l > r`・`r > a.len` なら `Defect`。`O(log n)`。
  ##
  ## ```nim
  ## let a = [3, 1, 4, 1].segmentTree(Additive[int]())
  ## doAssert a.fold(1 ..< 3) == 1 + 4
  ## doAssert a.fold(2 ..< 2) == 0
  ## ```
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
  ## 列の全体を左から順に演算した値を返す。空の列では演算の単位元（`Additive` なら 0）。`O(log n)`。
  a.fold(0 ..< a.data.len)

proc foldAll*[M](a: SegmentTree[M]): lent Value(M) {.inline.} =
  ## 列の全体を左から順に演算した値を `O(1)` で返す。空の列では演算の単位元（`Additive` なら 0）。
  if a.size > 1: return a.nodes[1]
  if a.data.len > 0: return a.data[0]
  a.nodes[0]

proc len*[M](a: SegmentTree[M]): int {.inline.} =
  ## 列の長さを返す。`O(1)`。
  a.data.len

proc isEmpty*[M](a: SegmentTree[M]): bool {.inline.} =
  ## 長さが 0 なら `true` を返す。`O(1)`。
  a.data.len == 0

proc values*[M](a: SegmentTree[M]): lent seq[Value(M)] {.inline.} =
  ## 現在の列 `@[a[0], a[1], …]` を返す。`O(1)`。`let` や `var` で受けると複製する。
  a.data

proc `[]`*[M](a: SegmentTree[M]; i: int): lent Value(M) {.inline.} =
  ## `a[i]` の現在の値を返す。範囲外なら `Defect`（`-d:danger` では検査しない）。`O(1)`。
  a.data[i]

proc hasKey*[M](a: SegmentTree[M]; i: int): bool {.inline.} =
  ## `i` が有効な添字（`0 <= i < a.len`）なら `true` を返す。`O(1)`。
  i in 0 ..< a.data.len

proc lookup*[M](a: SegmentTree[M]; i: int): Option[Value(M)] {.inline.} =
  ## `0 <= i < a.len` なら `some(a[i])`、範囲外なら `none` を返す。値は複製する。`O(1)`。
  if a.hasKey(i): result = some(a.data[i])

proc competitionSegmentTreeEntries[M](a: SegmentTree[M]): auto {.inline.} = a.data.iter.enumerate

template entries*[M](a: SegmentTree[M]): untyped =
  ## 添字と値の組 `(0, a[0]), (1, a[1]), …` を添字の昇順に返す遅延イテレータ。全体で `O(n)`。
  iterFrom(a, competitionSegmentTreeEntries)

proc addAt*[T](a: var SegmentTree[Additive[T]]; i: int; delta: T) =
  ## `a[i] ← a[i] + delta`。位置 `i` の値に `delta` を加える。
  ##
  ## 範囲外（`i < 0` か `i >= a.len`）なら、何も変更せずに `Defect`。`O(log n)`。
  a.opAt(i, delta)

proc chminAt*[T](a: var SegmentTree[Min[T]]; i: int; x: T): bool {.discardable.} =
  ## `x < a[i]` のときだけ `a[i] ← x` とする。
  ##
  ## 置き換えたら `true`、そうでなければ `false` を返す。戻り値は捨ててよい。
  ## 範囲外（`i < 0` か `i >= a.len`）なら、何も変更せずに `Defect`。`O(log n)`。
  mixin `<`
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  result = x < a.data[i]
  if result: a.set(i, x)

proc chmaxAt*[T](a: var SegmentTree[Max[T]]; i: int; x: T): bool {.discardable.} =
  ## `x > a[i]` のときだけ `a[i] ← x` とする。
  ##
  ## 置き換えたら `true`、そうでなければ `false` を返す。戻り値は捨ててよい。
  ## 範囲外（`i < 0` か `i >= a.len`）なら、何も変更せずに `Defect`。`O(log n)`。
  mixin `<`
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  result = a.data[i] < x
  if result: a.set(i, x)
