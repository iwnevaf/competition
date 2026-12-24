import std/bitops
import std/options
import competition/lazy_iterator
import competition/algebra
import competition/monoid
import competition/prefix_sums

type FenwickTree*[M] = object
  ## 列の要素を更新しながら、先頭からの区間の値を演算でまとめた結果を `O(log n)` で求める木。
  ##
  ## 長さ `n` の列 `a[0], a[1], …, a[n-1]` と、可換な演算 `·`（可換モノイド `M`）を表す。演算には
  ## `Additive[int]()`（和）・`Min[int]()`・`Max[int]()` か、`identity`・`op` に加えて `isCommutative` を定義した自作の型の値を渡す。
  ##
  ## - `values.fenwickTree(m)`: 列 `values` から作る。
  ## - `initFenwickTree(n, m)`: 長さ `n` で、全要素が単位元の木を作る。
  ## - `a.opAt(i, x)`: `a[i] ← a[i] · x`
  ## - `a.addAt(i, x)`: `a[i] ← a[i] + x`（`Additive` のとき）
  ## - `a.chminAt(i, x)`: `a[i] ← min(a[i], x)`（`Min` のとき）
  ## - `a.chmaxAt(i, x)`: `a[i] ← max(a[i], x)`（`Max` のとき）
  ## - `a.set(i, x)`・`a.swap(i, j)`: 代入・交換（演算に逆元があるとき）
  ## - `a.prefixFold(r)`: 先頭 `r` 個の `a[0] · … · a[r-1]` を返す。
  ## - `a.fold(l ..< r)`: `a[l] · … · a[r-1]` を返す（演算に逆元があるとき）。
  ## - `a[i]`: 現在の値を読む。
  ##
  ## 符号付き整数の和には逆元があり、符号なし整数の和と `Min`・`Max` にはない。逆元のない演算で
  ## 任意の区間を集約するなら `SegmentTree` を使う。
  ##
  ## 長さは構築後に変わらない。連続するどの区間の値も、`set`・`swap` での値の差も、値の型で表せること。
  ## 符号付き整数の和で `fold`・`set`・`swap` を使うなら、どの区間の値も型の最小値にならないこと。
  ## `a[i] = x` とは書けない。
  ##
  ## ```nim
  ## var a = [3, 1, 4].fenwickTree(Additive[int]())
  ## a.addAt(1, 9)
  ## doAssert a.prefixFold(2) == 3 + 10
  ## doAssert a.fold(1 .. ^1) == 10 + 4
  ## ```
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
  ## 列 `values` を順に `a[0], a[1], …` とする木を作る。`O(n)`。
  ##
  ## `values` は `iter` を呼べる有限の列で、空でもよい。`m` は演算を表す値。
  mixin iter
  competitionInitFenwickTree(m, values.iter.collect)

proc initFenwickTree*[M](n: int; m: M): FenwickTree[M] =
  ## 長さ `n` で、全要素が演算の単位元（`Additive` なら 0、`Max` なら型の最小値）の木を作る。`O(n)`。`n < 0` なら `Defect`。
  competitionInitFenwickTree(m, competitionIdentities(n, m))

proc competitionApply[M](a: var FenwickTree[M]; i: int; x: Value(M)) {.inline.} =
  mixin op
  var k = i + 1
  while k <= a.nodes.len:
    a.nodes[k - 1] = op(a.monoid, a.nodes[k - 1], x)
    k += k and -k

proc opAt*[M](a: var FenwickTree[M]; i: int; x: Value(M)) =
  ## `a[i] ← a[i] · x`。`·` は木に渡した演算（`Additive` なら `+`、`Max` なら `max`）。
  ##
  ## 範囲外（`i < 0` か `i >= a.len`）なら、何も変更せずに `Defect`。`O(log n)`。
  mixin op
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  let value = op(a.monoid, a.data[i], x)
  a.competitionApply(i, x)
  a.data[i] = value

proc prefixFold*[M](a: FenwickTree[M]; r: int): Value(M) =
  ## 先頭 `r` 個の値を演算した `a[0] · a[1] · … · a[r-1]` を返す。`a[r]` は含まない。
  ##
  ## `·` は木に渡した演算（`Additive` なら `+`、`Max` なら `max`）。
  ## `r = 0` なら単位元（`Additive` なら 0、`Max` なら型の最小値）を返す。`r < 0` か `r > a.len` なら `Defect`。`O(log n)`。
  ##
  ## ```nim
  ## let a = [3, 1, 4].fenwickTree(Max[int]())
  ## doAssert a.prefixFold(2) == 3 # max(3, 1)
  ## ```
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
  ## `a[i] ← x`。位置 `i` の値を `x` に置き換える。逆元のある演算（符号付き整数の `Additive` など）で使える。
  ##
  ## 範囲外（`i < 0` か `i >= a.len`）なら、何も変更せずに `Defect`。`O(log n)`。差 `x - a[i]` も値の型で表せること。
  mixin inv, op
  competitionNeedsGroup(M)
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  a.competitionApply(i, op(a.monoid, inv(a.monoid, a.data[i]), x))
  a.data[i] = x

proc swap*[M](a: var FenwickTree[M]; i, j: int) =
  ## `a[i]` と `a[j]` の値を交換する。逆元のある演算（符号付き整数の `Additive` など）で使える。
  ##
  ## `i` か `j` が範囲外なら、何も変更せずに `Defect`。`O(log n)`。
  ## 差 `a[j] - a[i]` と、その逆元 `a[i] - a[j]` も値の型で表せること。符号付き整数の和では、差が型の最小値になってもいけない。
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
  ## 区間 `l ..< r` の値を演算した `a[l] · a[l+1] · … · a[r-1]` を返す。逆元のある演算（符号付き整数の `Additive` など）で使える。
  ##
  ## 空の区間では単位元（`Additive` なら 0）を返す。両端を含む `l .. r`、末尾までの `l .. ^1` も渡せる。
  ## `l < 0`・`l > r`・`r > a.len` なら `Defect`。先頭 `l` 個の値の逆元も、値の型で表せること。`O(log n)`。
  mixin inv, op
  competitionNeedsGroup(M)
  let (l, r) = competitionRange(range, a.data.len)
  op(a.monoid, inv(a.monoid, a.prefixFold(l)), a.prefixFold(r))

proc fold*[M](a: FenwickTree[M]): Value(M) {.inline.} =
  ## 列の全体を演算した値を返す。空の列では単位元。逆元のある演算で使える。`O(log n)`。
  a.fold(0 ..< a.data.len)

proc len*[M](a: FenwickTree[M]): int {.inline.} =
  ## 列の長さを返す。`O(1)`。
  a.data.len

proc isEmpty*[M](a: FenwickTree[M]): bool {.inline.} =
  ## 長さが 0 なら `true` を返す。`O(1)`。
  a.data.len == 0

proc values*[M](a: FenwickTree[M]): lent seq[Value(M)] {.inline.} =
  ## 現在の列 `@[a[0], a[1], …]` を返す。`O(1)`。`let` や `var` で受けると複製する。
  a.data

proc `[]`*[M](a: FenwickTree[M]; i: int): lent Value(M) {.inline.} =
  ## `a[i]` の現在の値を返す。範囲外なら `Defect`（`-d:danger` では検査しない）。`O(1)`。
  a.data[i]

proc hasKey*[M](a: FenwickTree[M]; i: int): bool {.inline.} =
  ## `i` が有効な添字（`0 <= i < a.len`）なら `true` を返す。`O(1)`。
  i in 0 ..< a.data.len

proc lookup*[M](a: FenwickTree[M]; i: int): Option[Value(M)] {.inline.} =
  ## `0 <= i < a.len` なら `some(a[i])`、範囲外なら `none` を返す。値は複製する。`O(1)`。
  if a.hasKey(i): result = some(a.data[i])

proc competitionFenwickTreeEntries[M](a: FenwickTree[M]): auto {.inline.} = a.data.iter.enumerate

template entries*[M](a: FenwickTree[M]): untyped =
  ## 添字と値の組 `(0, a[0]), (1, a[1]), …` を添字の昇順に返す遅延イテレータ。全体で `O(n)`。
  iterFrom(a, competitionFenwickTreeEntries)

proc addAt*[T](a: var FenwickTree[Additive[T]]; i: int; delta: T) =
  ## `a[i] ← a[i] + delta`。位置 `i` の値に `delta` を加える。
  ##
  ## 範囲外（`i < 0` か `i >= a.len`）なら、何も変更せずに `Defect`。`O(log n)`。
  a.opAt(i, delta)

proc chminAt*[T](a: var FenwickTree[Min[T]]; i: int; x: T): bool {.discardable.} =
  ## `x < a[i]` のときだけ `a[i] ← x` とする。
  ##
  ## 置き換えたら `true`、そうでなければ `false` を返す。戻り値は捨ててよい。
  ## 範囲外（`i < 0` か `i >= a.len`）なら、何も変更せずに `Defect`。`O(log n)`。
  mixin `<`
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  result = x < a.data[i]
  if result:
    a.competitionApply(i, x)
    a.data[i] = x

proc chmaxAt*[T](a: var FenwickTree[Max[T]]; i: int; x: T): bool {.discardable.} =
  ## `x > a[i]` のときだけ `a[i] ← x` とする。
  ##
  ## 置き換えたら `true`、そうでなければ `false` を返す。戻り値は捨ててよい。
  ## 範囲外（`i < 0` か `i >= a.len`）なら、何も変更せずに `Defect`。`O(log n)`。
  mixin `<`
  doAssert i in 0 ..< a.data.len, "添字が範囲外です"
  result = a.data[i] < x
  if result:
    a.competitionApply(i, x)
    a.data[i] = x
