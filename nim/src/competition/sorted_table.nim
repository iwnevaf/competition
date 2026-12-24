import std/hashes
import std/options
import std/typetraits
import competition/lambda
import competition/lazy_iterator

const
  competitionSortedWidth {.intdefine.} = 32
  competitionSortedLeast = competitionSortedWidth div 4
  competitionSortedNone = -1'i32

type
  CompetitionLeaf*[K, V] = object
    n, prev, next: int32
    keys: array[competitionSortedWidth, K]
    vals: array[competitionSortedWidth, V]
  CompetitionInner*[K] = object
    n: int32
    kids: array[competitionSortedWidth, int32]
    keys: array[competitionSortedWidth, K]
  SortedTable*[K, V] = object
    ## キーの昇順に並ぶ連想配列。Rust の `BTreeMap` に当たる。
    ##
    ## - 更新: `set`（登録・置き換え）・`addAt`・`chminAt`・`chmaxAt`・`insertIfAbsent`・`erase`・`popFirst`・`popLast`
    ## - 照会: `t[key]`・`lookup`・`hasKey`・`first`・`last`
    ## - 走査: `iter`・`range(l, r)`・`rangeFrom(l)`・`rangeUntil(r)`・`rangeThrough(r)`。`rev` で降順になる
    ##   （`range` 系では、`enumerate` を付けた後は使えない）。走査を使い終わるまで、表を変更しない
    ##
    ## `t[key]` は登録済みのキーにだけ使え、登録には `set` を使う。
    ## キーの順序は `<` で決め、`a < b` でも `b < a` でもないキーは同じとみなす。
    ## 宣言しただけの値は空の表になる。代入すると複製される。
    ##
    ## ```nim
    ## var t = initSortedTable[int, string]()
    ## t.set(10, "a")
    ## t.set(20, "b")
    ## doAssert t.rangeFrom(15).first == some((20, "b"))        # 15 以上で最小
    ## doAssert t.rangeThrough(15).rev.first == some((10, "a")) # 15 以下で最大
    ## ```
    leaves: seq[CompetitionLeaf[K, V]]
    inners: seq[CompetitionInner[K]]
    count, height: int
    root, tail, freeLeaf, freeInner: int32
  SortedSet*[K] = object
    ## 昇順に並ぶ集合。Rust の `BTreeSet` に当たる。
    ##
    ## `set(x, true)` で加え、`set(x, false)` か `erase(x)` で取り除く。`hasKey`・`first`・`last`・`popFirst`・`popLast` と、
    ## `iter`・`range`・`rangeFrom`・`rangeUntil`・`rangeThrough` を使える。
    ## 要素の比較、宣言しただけの値、代入の扱いは `SortedTable` と同じ。走査を使い終わるまで、集合を変更しない。
    ##
    ## ```nim
    ## var s = initSortedSet[int]()
    ## for x in [30, 10, 20]: s.set(x, true)
    ## doAssert s.rangeFrom(15).first == some(20)
    ## ```
    t: SortedTable[K, tuple[]]
  CompetitionPath = object
    node, at: array[16, int32]
  CompetitionPlace = object
    leaf, i: int32
  SortedCursor*[K, V, T] = object
    ## `SortedTable`・`SortedSet` の中の区間。
    p: ptr UncheckedArray[CompetitionLeaf[K, V]]
    a, b: CompetitionPlace

template competitionLeafAt(t, i: untyped): untyped =
  cast[ptr UncheckedArray[CompetitionLeaf[typeof(t).K, typeof(t).V]]](unsafeAddr t.leaves[0])[i]

template competitionInnerAt(t, i: untyped): untyped =
  cast[ptr UncheckedArray[CompetitionInner[typeof(t).K]]](unsafeAddr t.inners[0])[i]

proc competitionShift[N, T](a: var array[N, T]; src, dst, n: int) {.inline.} =
  if n > 0 and sizeof(T) > 0:
    let p = cast[ptr UncheckedArray[T]](addr a)
    moveMem(addr p[dst], addr p[src], n * sizeof(T))
    when not supportsCopyMem(T):
      if dst > src: zeroMem(addr p[src], min(dst - src, n) * sizeof(T))
      else: zeroMem(addr p[max(dst + n, src)], min(src - dst, n) * sizeof(T))

proc competitionCarry[N, T](a, b: var array[N, T]; src, dst, n: int) {.inline.} =
  if n > 0:
    let p = cast[ptr UncheckedArray[T]](addr a)
    copyMem(addr cast[ptr UncheckedArray[T]](addr b)[dst], addr p[src], n * sizeof(T))
    when not supportsCopyMem(T): zeroMem(addr p[src], n * sizeof(T))

template competitionKeys(node: untyped): untyped =
  cast[ptr UncheckedArray[typeof(node.keys[0])]](unsafeAddr node.keys)

proc competitionLowerIn*[K](p: ptr UncheckedArray[K]; n: int; key: K): int {.inline.} =
  ## `p[0 ..< n]` のうち `key` より小さい要素の個数。`p` は昇順。
  mixin `<`
  var n = n
  while n > 1:
    let half = n shr 1
    result += half * ord(p[result + half - 1] < key)
    n -= half
  if n == 1: result += ord(p[result] < key)

proc competitionUpperIn*[K](p: ptr UncheckedArray[K]; n: int; key: K): int {.inline.} =
  ## `p[0 ..< n]` のうち `key` 以下の要素の個数。`p` は昇順。
  mixin `<`
  var n = n
  while n > 1:
    let half = n shr 1
    result += half * ord(not (key < p[result + half - 1]))
    n -= half
  if n == 1: result += ord(not (key < p[result]))

proc competitionDescend[K, V](t: SortedTable[K, V]; key: K): int32 {.inline.} =
  result = t.root
  for _ in 0 ..< t.height:
    template node: untyped = competitionInnerAt(t, result)
    result = node.kids[competitionUpperIn(competitionKeys(node), node.n - 1, key)]

proc competitionDescend[K, V](t: SortedTable[K, V]; key: K; path: var CompetitionPath): int32 {.inline.} =
  result = t.root
  for d in 0 ..< t.height:
    template node: untyped = competitionInnerAt(t, result)
    let i = competitionUpperIn(competitionKeys(node), node.n - 1, key)
    path.node[d] = result
    path.at[d] = int32(i)
    result = node.kids[i]

template competitionHas(leaf, i, key: untyped): bool =
  i < leaf.n and not (key < leaf.keys[i])

proc competitionValueAt*[K, V](t: SortedTable[K, V]; key: K): ptr V {.inline.} =
  ## `key` の値の場所。なければ `nil`。次に変更するまで有効。
  mixin `<`
  if t.count == 0: return nil
  let l = competitionDescend(t, key)
  template leaf: untyped = competitionLeafAt(t, l)
  let i = competitionLowerIn(competitionKeys(leaf), leaf.n, key)
  if competitionHas(leaf, i, key): result = unsafeAddr leaf.vals[i]

proc competitionNewLeaf[K, V](t: var SortedTable[K, V]): int32 =
  if t.freeLeaf > 0:
    result = t.freeLeaf - 1
    t.freeLeaf = competitionLeafAt(t, result).next
  else:
    result = int32(t.leaves.len)
    t.leaves.setLen(t.leaves.len + 1)

proc competitionNewInner[K, V](t: var SortedTable[K, V]): int32 =
  if t.freeInner > 0:
    result = t.freeInner - 1
    t.freeInner = competitionInnerAt(t, result).kids[0]
  else:
    result = int32(t.inners.len)
    t.inners.setLen(t.inners.len + 1)

proc competitionDropLeaf[K, V](t: var SortedTable[K, V]; i: int32) =
  competitionLeafAt(t, i).n = 0
  competitionLeafAt(t, i).next = t.freeLeaf
  t.freeLeaf = i + 1

proc competitionDropInner[K, V](t: var SortedTable[K, V]; i: int32) =
  competitionInnerAt(t, i).n = 0
  competitionInnerAt(t, i).kids[0] = t.freeInner
  t.freeInner = i + 1

proc competitionGrow[K, V](t: var SortedTable[K, V]; path: CompetitionPath; sep: sink K; kid: int32) =
  const half = competitionSortedWidth div 2
  var sep = sep
  var kid = kid
  for d in countdown(t.height - 1, 0):
    var id = path.node[d]
    var at = int(path.at[d])
    var up: K
    var made = competitionSortedNone
    if competitionInnerAt(t, id).n == competitionSortedWidth:
      made = competitionNewInner(t)
      template a: untyped = competitionInnerAt(t, id)
      template b: untyped = competitionInnerAt(t, made)
      competitionCarry(a.kids, b.kids, half, 0, competitionSortedWidth - half)
      competitionCarry(a.keys, b.keys, half, 0, competitionSortedWidth - half - 1)
      up = move(a.keys[half - 1])
      a.n = half
      b.n = competitionSortedWidth - half
      if at >= half:
        id = made
        at -= half
    template node: untyped = competitionInnerAt(t, id)
    competitionShift(node.kids, at + 1, at + 2, node.n - at - 1)
    competitionShift(node.keys, at, at + 1, node.n - 1 - at)
    node.keys[at] = move(sep)
    node.kids[at + 1] = kid
    inc node.n
    if made == competitionSortedNone: return
    sep = move(up)
    kid = made
  let top = competitionNewInner(t)
  template node: untyped = competitionInnerAt(t, top)
  node.n = 2
  node.kids[0] = t.root
  node.kids[1] = kid
  node.keys[0] = move(sep)
  t.root = top
  inc t.height

proc competitionInsert[K, V](t: var SortedTable[K, V]; path: CompetitionPath; leaf, i: int; key: sink K; val: sink V) =
  const half = competitionSortedWidth div 2
  if t.count == 0:
    discard competitionNewLeaf(t)
    competitionLeafAt(t, 0).prev = competitionSortedNone
    competitionLeafAt(t, 0).next = competitionSortedNone
  var id = int32(leaf)
  var i = i
  var made = competitionSortedNone
  if competitionLeafAt(t, id).n == competitionSortedWidth:
    made = competitionNewLeaf(t)
    template a: untyped = competitionLeafAt(t, id)
    template b: untyped = competitionLeafAt(t, made)
    let cut =
      if i == competitionSortedWidth and a.next == competitionSortedNone: competitionSortedWidth
      elif i == 0 and a.prev == competitionSortedNone: 0
      else: half
    competitionCarry(a.keys, b.keys, cut, 0, competitionSortedWidth - cut)
    competitionCarry(a.vals, b.vals, cut, 0, competitionSortedWidth - cut)
    a.n = int32(cut)
    b.n = int32(competitionSortedWidth - cut)
    b.prev = id
    b.next = a.next
    if a.next == competitionSortedNone: t.tail = made
    else: competitionLeafAt(t, a.next).prev = made
    a.next = made
    if i > cut or cut == competitionSortedWidth:
      id = made
      i -= cut
  template node: untyped = competitionLeafAt(t, id)
  competitionShift(node.keys, i, i + 1, node.n - i)
  competitionShift(node.vals, i, i + 1, node.n - i)
  node.keys[i] = key
  node.vals[i] = val
  inc node.n
  inc t.count
  if made != competitionSortedNone:
    competitionGrow(t, path, competitionLeafAt(t, made).keys[0], made)

template competitionRoomy(n: int32): bool =
  n > competitionSortedLeast and n < competitionSortedWidth

template competitionLocate(t, key, path, leaf, i, found: untyped) =
  mixin `<`
  var path {.noinit.}: CompetitionPath
  var leaf, i = 0
  var found = false
  if t.count > 0:
    if competitionRoomy(competitionLeafAt(t, t.tail).n) and not (key < competitionLeafAt(t, t.tail).keys[0]):
      leaf = t.tail
    elif competitionRoomy(competitionLeafAt(t, 0).n) and
        key < competitionLeafAt(t, 0).keys[competitionLeafAt(t, 0).n - 1]: leaf = 0
    else: leaf = competitionDescend(t, key, path)
    i = competitionLowerIn(competitionKeys(competitionLeafAt(t, leaf)), competitionLeafAt(t, leaf).n, key)
    found = competitionHas(competitionLeafAt(t, leaf), i, key)

proc competitionUnlink[K, V](t: var SortedTable[K, V]; path: CompetitionPath; level, at: int) =
  var at = at
  for d in countdown(level, 0):
    let id = path.node[d]
    template node: untyped = competitionInnerAt(t, id)
    node.keys[at] = default(K)
    competitionShift(node.keys, at + 1, at, node.n - 2 - at)
    competitionShift(node.kids, at + 2, at + 1, node.n - 2 - at)
    dec node.n
    if d == 0:
      if node.n == 1:
        t.root = node.kids[0]
        dec t.height
        competitionDropInner(t, id)
      return
    if node.n >= competitionSortedLeast: return
    let up = path.node[d - 1]
    template parent: untyped = competitionInnerAt(t, up)
    let k = min(int(path.at[d - 1]), parent.n - 2)
    let (x, y) = (parent.kids[k], parent.kids[k + 1])
    template a: untyped = competitionInnerAt(t, x)
    template b: untyped = competitionInnerAt(t, y)
    let (n, m) = (int(a.n), int(b.n))
    if n + m <= competitionSortedWidth:
      a.keys[n - 1] = move(parent.keys[k])
      competitionCarry(b.keys, a.keys, 0, n, m - 1)
      competitionCarry(b.kids, a.kids, 0, n, m)
      a.n = int32(n + m)
      competitionDropInner(t, y)
      at = k
      continue
    let want = (n + m) div 2
    if n < want:
      let c = want - n
      a.keys[n - 1] = move(parent.keys[k])
      competitionCarry(b.keys, a.keys, 0, n, c - 1)
      competitionCarry(b.kids, a.kids, 0, n, c)
      parent.keys[k] = move(b.keys[c - 1])
      competitionShift(b.keys, c, 0, m - 1 - c)
      competitionShift(b.kids, c, 0, m - c)
    else:
      let c = n - want
      competitionShift(b.keys, 0, c, m - 1)
      competitionShift(b.kids, 0, c, m)
      b.keys[c - 1] = move(parent.keys[k])
      competitionCarry(a.keys, b.keys, want, 0, c - 1)
      competitionCarry(a.kids, b.kids, want, 0, c)
      parent.keys[k] = move(a.keys[want - 1])
    a.n = int32(want)
    b.n = int32(n + m - want)
    return

proc competitionReset[K, V](t: var SortedTable[K, V]) =
  t.leaves.setLen(0)
  t.inners.setLen(0)
  t.count = 0
  t.height = 0
  t.root = 0
  t.tail = 0
  t.freeLeaf = 0
  t.freeInner = 0

proc competitionDelete[K, V](t: var SortedTable[K, V]; path: CompetitionPath; leaf, i: int) =
  template node: untyped = competitionLeafAt(t, leaf)
  when not supportsCopyMem(K): reset(node.keys[i])
  when not supportsCopyMem(V): reset(node.vals[i])
  dec t.count
  if t.count == 0:
    competitionReset(t)
    return
  dec node.n
  competitionShift(node.keys, i + 1, i, node.n - i)
  competitionShift(node.vals, i + 1, i, node.n - i)
  if node.n >= competitionSortedLeast or t.height == 0: return
  let up = path.node[t.height - 1]
  template parent: untyped = competitionInnerAt(t, up)
  let k = min(int(path.at[t.height - 1]), parent.n - 2)
  let (x, y) = (parent.kids[k], parent.kids[k + 1])
  template a: untyped = competitionLeafAt(t, x)
  template b: untyped = competitionLeafAt(t, y)
  let (n, m) = (int(a.n), int(b.n))
  if n + m <= competitionSortedWidth:
    competitionCarry(b.keys, a.keys, 0, n, m)
    competitionCarry(b.vals, a.vals, 0, n, m)
    a.n = int32(n + m)
    a.next = b.next
    if b.next == competitionSortedNone: t.tail = x
    else: competitionLeafAt(t, b.next).prev = x
    competitionDropLeaf(t, y)
    competitionUnlink(t, path, t.height - 1, k)
    return
  let want = (n + m) div 2
  if n < want:
    let c = want - n
    competitionCarry(b.keys, a.keys, 0, n, c)
    competitionCarry(b.vals, a.vals, 0, n, c)
    competitionShift(b.keys, c, 0, m - c)
    competitionShift(b.vals, c, 0, m - c)
  else:
    let c = n - want
    competitionShift(b.keys, 0, c, m)
    competitionShift(b.vals, 0, c, m)
    competitionCarry(a.keys, b.keys, want, 0, c)
    competitionCarry(a.vals, b.vals, want, 0, c)
  a.n = int32(want)
  b.n = int32(n + m - want)
  parent.keys[k] = b.keys[0]

proc iterPull*[K, V, T](s: var SortedCursor[K, V, T]; o: var T): bool {.inline.} =
  if s.a == s.b: return false
  template leaf: untyped = s.p[s.a.leaf]
  when T is K: o.competitionLend(leaf.keys[s.a.i])
  else:
    o[0].competitionLend(leaf.keys[s.a.i])
    when T is (K, V): o[1].competitionLend(leaf.vals[s.a.i])
    else: o[1] = true
  inc s.a.i
  if s.a.i == leaf.n and leaf.next != competitionSortedNone: s.a = CompetitionPlace(leaf: leaf.next)
  true

proc iterPullBack*[K, V, T](s: var SortedCursor[K, V, T]; o: var T): bool {.inline.} =
  if s.a == s.b: return false
  if s.b.i == 0:
    s.b.leaf = s.p[s.b.leaf].prev
    s.b.i = s.p[s.b.leaf].n
  dec s.b.i
  template leaf: untyped = s.p[s.b.leaf]
  when T is K: o.competitionLend(leaf.keys[s.b.i])
  else:
    o[0].competitionLend(leaf.keys[s.b.i])
    when T is (K, V): o[1].competitionLend(leaf.vals[s.b.i])
    else: o[1] = true
  true

iterator iterEach*[K, V, T](s: SortedCursor[K, V, T]): lent T {.inline.} =
  if s.a != s.b:
    let c = s
    var at = c.a
    when T isnot K:
      var t {.cursor, noinit.}: T
    while true:
      let leaf = addr c.p[at.leaf]
      let last = at.leaf == c.b.leaf
      let stop = if last: c.b.i else: leaf.n
      for i in at.i ..< stop:
        when T is K: yield leaf.keys[i]
        else:
          t[0].competitionLend(leaf.keys[i])
          when T is (K, V): t[1].competitionLend(leaf.vals[i])
          else: t[1] = true
          yield competitionAt(t)
      if last or leaf.next == competitionSortedNone: break
      at = CompetitionPlace(leaf: leaf.next)

proc competitionPlaceOf[K, V](t: SortedTable[K, V]; key: K; after: static bool): CompetitionPlace {.inline.} =
  if t.count == 0: return
  let l = competitionDescend(t, key)
  template leaf: untyped = competitionLeafAt(t, l)
  let i = when after: competitionUpperIn(competitionKeys(leaf), leaf.n, key) else: competitionLowerIn(competitionKeys(leaf), leaf.n, key)
  if i == leaf.n and leaf.next != competitionSortedNone: CompetitionPlace(leaf: leaf.next)
  else: CompetitionPlace(leaf: l, i: int32(i))

proc competitionStop[K, V](t: SortedTable[K, V]): CompetitionPlace {.inline.} =
  if t.count > 0: result = CompetitionPlace(leaf: t.tail, i: competitionLeafAt(t, t.tail).n)

template competitionCursorOf(t, T, x, y: untyped): untyped =
  SortedCursor[typeof(t).K, typeof(t).V, T](
    p: if t.count > 0: cast[ptr UncheckedArray[CompetitionLeaf[typeof(t).K, typeof(t).V]]](unsafeAddr t.leaves[0]) else: nil,
    a: x, b: y)

proc competitionWhole*[K, V](t: SortedTable[K, V]; T: typedesc): auto {.inline.} =
  ## `iter`・`entries` の本体。
  SizedCursorIter[SortedCursor[K, V, T], T](
    c: competitionCursorOf(t, T, CompetitionPlace(), competitionStop(t)), n: t.count)

proc competitionBetween*[K, V](t: SortedTable[K, V]; T: typedesc; l, r: K): auto {.inline.} =
  ## `range` の本体。
  mixin `<`
  doAssert not (r < l), "range の始端が終端より大きい"
  CursorIter[SortedCursor[K, V, T], T](
    c: competitionCursorOf(t, T, competitionPlaceOf(t, l, false), competitionPlaceOf(t, r, false)))

proc competitionFrom*[K, V](t: SortedTable[K, V]; T: typedesc; l: K): auto {.inline.} =
  ## `rangeFrom` の本体。
  CursorIter[SortedCursor[K, V, T], T](
    c: competitionCursorOf(t, T, competitionPlaceOf(t, l, false), competitionStop(t)))

proc competitionTo*[K, V](t: SortedTable[K, V]; T: typedesc; r: K; through: static bool): auto {.inline.} =
  ## `rangeUntil`・`rangeThrough` の本体。
  CursorIter[SortedCursor[K, V, T], T](
    c: competitionCursorOf(t, T, CompetitionPlace(), competitionPlaceOf(t, r, through)))

proc competitionSortedBase*[K](s: SortedSet[K]): lent SortedTable[K, tuple[]] {.inline.} =
  ## 集合の中身。
  s.t

proc initSortedTable*[K, V](): SortedTable[K, V] {.inline.} =
  ## 空の表を作る。`O(1)`。
  discard

proc initSortedSet*[K](): SortedSet[K] {.inline.} =
  ## 空の集合を作る。`O(1)`。
  discard

template iter*[K, V](t: SortedTable[K, V]): untyped =
  ## `(キー, 値)` をキーの昇順に返す。`rev` も使える。全体で `O(n)`。
  ##
  ## 変数なら参照し、一時的な値なら所有する。使い終わるまで `t` を変更しない。
  block:
    template view(x: untyped): untyped = competitionWhole(x, (K, V))
    iterFrom(t, view)

template iter*[K](s: SortedSet[K]): untyped =
  ## 要素を昇順に返す。`rev` も使える。全体で `O(n)`。
  block:
    template view(x: untyped): untyped = competitionWhole(competitionSortedBase(x), K)
    iterFrom(s, view)

template entries*[K, V](t: SortedTable[K, V]): untyped =
  ## `(キー, 値)` をキーの昇順に返す。`iter` と同じ。全体で `O(n)`。
  iter(t)

template entries*[K](s: SortedSet[K]): untyped =
  ## `(要素, true)` を要素の昇順に返す。全体で `O(n)`。
  block:
    template view(x: untyped): untyped = competitionWhole(competitionSortedBase(x), (K, bool))
    iterFrom(s, view)

template range*[K, V](t: SortedTable[K, V]; l, r: K): untyped =
  ## キーが `l` 以上 `r` 未満の `(キー, 値)` を昇順に返す。`rev` も使える。`l > r` は `Defect`。
  ##
  ## 作るのに `O(log n)`、走査は 1 要素あたり償却 `O(1)`。
  block:
    template view(x: untyped): untyped = competitionBetween(x, (K, V), l, r)
    iterFrom(t, view)

template range*[K](s: SortedSet[K]; l, r: K): untyped =
  ## `l` 以上 `r` 未満の要素を昇順に返す。`rev` も使える。`l > r` は `Defect`。
  ##
  ## 作るのに `O(log n)`、走査は 1 要素あたり償却 `O(1)`。
  block:
    template view(x: untyped): untyped = competitionBetween(competitionSortedBase(x), K, l, r)
    iterFrom(s, view)

template rangeFrom*[K, V](t: SortedTable[K, V]; l: K): untyped =
  ## キーが `l` 以上の `(キー, 値)` を昇順に返す。`rev` も使える。
  ##
  ## 作るのに `O(log n)`、走査は 1 要素あたり償却 `O(1)`。
  block:
    template view(x: untyped): untyped = competitionFrom(x, (K, V), l)
    iterFrom(t, view)

template rangeFrom*[K](s: SortedSet[K]; l: K): untyped =
  ## `l` 以上の要素を昇順に返す。`rev` も使える。
  ##
  ## 作るのに `O(log n)`、走査は 1 要素あたり償却 `O(1)`。
  block:
    template view(x: untyped): untyped = competitionFrom(competitionSortedBase(x), K, l)
    iterFrom(s, view)

template rangeUntil*[K, V](t: SortedTable[K, V]; r: K): untyped =
  ## キーが `r` 未満の `(キー, 値)` を昇順に返す。`rev` も使える。
  ##
  ## 作るのに `O(log n)`、走査は 1 要素あたり償却 `O(1)`。
  block:
    template view(x: untyped): untyped = competitionTo(x, (K, V), r, false)
    iterFrom(t, view)

template rangeUntil*[K](s: SortedSet[K]; r: K): untyped =
  ## `r` 未満の要素を昇順に返す。`rev` も使える。
  ##
  ## 作るのに `O(log n)`、走査は 1 要素あたり償却 `O(1)`。
  block:
    template view(x: untyped): untyped = competitionTo(competitionSortedBase(x), K, r, false)
    iterFrom(s, view)

template rangeThrough*[K, V](t: SortedTable[K, V]; r: K): untyped =
  ## キーが `r` 以下の `(キー, 値)` を昇順に返す。`rev` も使える。
  ##
  ## 作るのに `O(log n)`、走査は 1 要素あたり償却 `O(1)`。
  block:
    template view(x: untyped): untyped = competitionTo(x, (K, V), r, true)
    iterFrom(t, view)

template rangeThrough*[K](s: SortedSet[K]; r: K): untyped =
  ## `r` 以下の要素を昇順に返す。`rev` も使える。
  ##
  ## 作るのに `O(log n)`、走査は 1 要素あたり償却 `O(1)`。
  block:
    template view(x: untyped): untyped = competitionTo(competitionSortedBase(x), K, r, true)
    iterFrom(s, view)

proc len*[K, V](t: SortedTable[K, V]): int {.inline.} =
  ## 登録したキーの個数を返す。`O(1)`。
  t.count

proc len*[K](s: SortedSet[K]): int {.inline.} =
  ## 要素の個数を返す。`O(1)`。
  s.t.count

proc isEmpty*[K, V](t: SortedTable[K, V]): bool {.inline.} =
  ## 登録したキーがないかを返す。`O(1)`。
  t.count == 0

proc isEmpty*[K](s: SortedSet[K]): bool {.inline.} =
  ## 要素がないかを返す。`O(1)`。
  s.t.count == 0

proc hasKey*[K, V](t: SortedTable[K, V]; key: K): bool {.inline.} =
  ## `key` が登録されているかを返す。`O(log n)`。
  competitionValueAt(t, key) != nil

proc hasKey*[K](s: SortedSet[K]; key: K): bool {.inline.} =
  ## `key` が含まれるかを返す。`O(log n)`。
  competitionValueAt(s.t, key) != nil

proc lookup*[K, V](t: SortedTable[K, V]; key: K): Option[V] {.inline.} =
  ## `key` の値の複製を `some` で返す。なければ `none`。`O(log n)`。
  let p = competitionValueAt(t, key)
  if p != nil: result = some(p[])

proc lookup*[K](s: SortedSet[K]; key: K): Option[bool] {.inline.} =
  ## 含まれるなら `some(true)`、なければ `none`。`O(log n)`。
  if s.hasKey(key): result = some(true)

proc `[]`*[K, V](t: SortedTable[K, V]; key: K): lent V {.inline.} =
  ## `key` の値を複製せずに読む。なければ `Defect`。`O(log n)`。
  let p = competitionValueAt(t, key)
  doAssert p != nil, "キーがない"
  p[]

proc `[]`*[K, V](t: var SortedTable[K, V]; key: K): var V {.inline.} =
  ## `key` の値をその場で書き換える。なければ `Defect`。`O(log n)`。
  let p = competitionValueAt(t, key)
  doAssert p != nil, "キーがない"
  p[]

proc set*[K, V](t: var SortedTable[K, V]; key: sink K; val: sink V) {.inline.} =
  ## `key` の値を `val` にする。登録済みのキー本体は残す。`O(log n)`。
  competitionLocate(t, key, path, leaf, i, found)
  if found: competitionLeafAt(t, leaf).vals[i] = val
  else: competitionInsert(t, path, leaf, i, key, val)

proc insertIfAbsent*[K, V](t: var SortedTable[K, V]; key: sink K; val: sink V): bool {.inline, discardable.} =
  ## `key` がなければ登録して `true`。あれば何もせず `false`。`O(log n)`。
  competitionLocate(t, key, path, leaf, i, found)
  if not found: competitionInsert(t, path, leaf, i, key, val)
  not found

proc addAt*[K, V](t: var SortedTable[K, V]; key: sink K; delta: sink V) {.inline.} =
  ## `key` の値に `+=` で `delta` を足す。なければ `delta` を登録する。`O(log n)`。
  mixin `+=`
  competitionLocate(t, key, path, leaf, i, found)
  if found: competitionLeafAt(t, leaf).vals[i] += delta
  else: competitionInsert(t, path, leaf, i, key, delta)

proc chminAt*[K, V](t: var SortedTable[K, V]; key: sink K; val: sink V): bool {.inline, discardable.} =
  ## `val` が `key` の値より小さいか、`key` がなければ `val` にして `true`。`O(log n)`。
  competitionLocate(t, key, path, leaf, i, found)
  if not found: competitionInsert(t, path, leaf, i, key, val)
  elif val < competitionLeafAt(t, leaf).vals[i]: competitionLeafAt(t, leaf).vals[i] = val
  else: return false
  true

proc chmaxAt*[K, V](t: var SortedTable[K, V]; key: sink K; val: sink V): bool {.inline, discardable.} =
  ## `val` が `key` の値より大きいか、`key` がなければ `val` にして `true`。`O(log n)`。
  competitionLocate(t, key, path, leaf, i, found)
  if not found: competitionInsert(t, path, leaf, i, key, val)
  elif competitionLeafAt(t, leaf).vals[i] < val: competitionLeafAt(t, leaf).vals[i] = val
  else: return false
  true

proc erase*[K, V](t: var SortedTable[K, V]; key: K): Option[V] {.inline, discardable.} =
  ## `key` を消し、消す前の値を返す。なければ `none`。`O(log n)`。
  competitionLocate(t, key, path, leaf, i, found)
  if found:
    result = some(move(competitionLeafAt(t, leaf).vals[i]))
    competitionDelete(t, path, leaf, i)

proc clear*[K, V](t: var SortedTable[K, V]) =
  ## 空にする。`O(n)`。
  competitionReset(t)

proc insertIfAbsent*[K](s: var SortedSet[K]; key: sink K; val: bool): bool {.inline, discardable.} =
  ## `val` が真で `key` がなければ加えて `true`。そうでなければ何もせず `false`。`O(log n)`。
  if val: result = s.t.insertIfAbsent(key, ())

proc erase*[K](s: var SortedSet[K]; key: K): Option[bool] {.inline, discardable.} =
  ## `key` を消し、含まれていたら `some(true)` を返す。なければ `none`。`O(log n)`。
  if s.t.erase(key).isSome: result = some(true)

proc set*[K](s: var SortedSet[K]; key: sink K; val: bool) {.inline.} =
  ## `val` が真なら `key` を加え、偽なら消す。`O(log n)`。
  if val: discard s.t.insertIfAbsent(key, ())
  else: discard s.t.erase(key)

proc clear*[K](s: var SortedSet[K]) =
  ## 空にする。`O(n)`。
  competitionReset(s.t)

proc first*[K, V](t: SortedTable[K, V]): Option[(K, V)] {.inline.} =
  ## 最小のキーとその値を返す。空なら `none`。`O(1)`。
  if t.count > 0: result = some((competitionLeafAt(t, 0).keys[0], competitionLeafAt(t, 0).vals[0]))

proc last*[K, V](t: SortedTable[K, V]): Option[(K, V)] {.inline.} =
  ## 最大のキーとその値を返す。空なら `none`。`O(1)`。
  if t.count > 0:
    let i = competitionLeafAt(t, t.tail).n - 1
    result = some((competitionLeafAt(t, t.tail).keys[i], competitionLeafAt(t, t.tail).vals[i]))

proc first*[K](s: SortedSet[K]): Option[K] {.inline.} =
  ## 最小の要素を返す。空なら `none`。`O(1)`。
  if s.t.count > 0: result = some(competitionLeafAt(s.t, 0).keys[0])

proc last*[K](s: SortedSet[K]): Option[K] {.inline.} =
  ## 最大の要素を返す。空なら `none`。`O(1)`。
  if s.t.count > 0:
    result = some(competitionLeafAt(s.t, s.t.tail).keys[competitionLeafAt(s.t, s.t.tail).n - 1])

proc competitionPop[K, V](t: var SortedTable[K, V]; back: static bool): Option[(K, V)] =
  if t.count == 0: return
  var path {.noinit.}: CompetitionPath
  var leaf = t.root
  for d in 0 ..< t.height:
    path.node[d] = leaf
    path.at[d] = when back: competitionInnerAt(t, leaf).n - 1 else: 0
    leaf = competitionInnerAt(t, leaf).kids[path.at[d]]
  let i = when back: int(competitionLeafAt(t, leaf).n) - 1 else: 0
  result = some((move(competitionLeafAt(t, leaf).keys[i]), move(competitionLeafAt(t, leaf).vals[i])))
  competitionDelete(t, path, leaf, i)

proc popFirst*[K, V](t: var SortedTable[K, V]): Option[(K, V)] {.discardable.} =
  ## 最小のキーとその値を取り除いて返す。空なら `none`。`O(log n)`。
  competitionPop(t, false)

proc popLast*[K, V](t: var SortedTable[K, V]): Option[(K, V)] {.discardable.} =
  ## 最大のキーとその値を取り除いて返す。空なら `none`。`O(log n)`。
  competitionPop(t, true)

proc popFirst*[K](s: var SortedSet[K]): Option[K] {.discardable.} =
  ## 最小の要素を取り除いて返す。空なら `none`。`O(log n)`。
  var r = competitionPop(s.t, false)
  if r.isSome: result = some(move(r.get[0]))

proc popLast*[K](s: var SortedSet[K]): Option[K] {.discardable.} =
  ## 最大の要素を取り除いて返す。空なら `none`。`O(log n)`。
  var r = competitionPop(s.t, true)
  if r.isSome: result = some(move(r.get[0]))

template competitionSame(s, t, T: untyped): bool =
  block:
    var same = s.count == t.count
    if same:
      var a = competitionWhole(s, T)
      var b = competitionWhole(t, T)
      competitionSlot(x, typeof(a))
      competitionSlot(y, typeof(b))
      while same and a.iterPull(x) and b.iterPull(y): same = x == y
    same

proc `==`*[K, V](a, b: SortedTable[K, V]): bool =
  ## 登録した `(キー, 値)` がすべて等しいかを返す。作り方によらない。`O(n)`。
  mixin `==`
  competitionSame(a, b, (K, V))

proc `==`*[K](a, b: SortedSet[K]): bool =
  ## 要素がすべて等しいかを返す。作り方によらない。`O(n)`。
  mixin `==`
  competitionSame(a.t, b.t, K)

proc hash*[K, V](t: SortedTable[K, V]): Hash =
  ## `==` と矛盾しないハッシュ値を返す。`O(n)`。
  mixin hash
  for x in competitionWhole(t, (K, V)).iterEach: result = result !& hash(x[0]) !& hash(x[1])
  result = !$result

proc hash*[K](s: SortedSet[K]): Hash =
  ## `==` と矛盾しないハッシュ値を返す。`O(n)`。
  mixin hash
  for x in competitionWhole(s.t, K).iterEach: result = result !& hash(x)
  result = !$result

proc `$`*[K, V](t: SortedTable[K, V]): string =
  ## `{1: 2, 3: 4}` の形の文字列を返す。
  mixin `$`
  if t.count == 0: return "{:}"
  result = "{"
  for x in competitionWhole(t, (K, V)).iterEach:
    if result.len > 1: result.add ", "
    result.addQuoted x[0]
    result.add ": "
    result.addQuoted x[1]
  result.add "}"

proc `$`*[K](s: SortedSet[K]): string =
  ## `{1, 2}` の形の文字列を返す。
  mixin `$`
  result = "{"
  for x in competitionWhole(s.t, K).iterEach:
    if result.len > 1: result.add ", "
    result.addQuoted x
  result.add "}"

proc collect*[X: Iter](it: X; C: typedesc[SortedTable]): auto {.inline.} =
  ## `(キー, 値)` を `SortedTable` に集める。同じキーは後の値が残る。`O(n log n)`。
  type T = IterItem(X)
  var t: SortedTable[typeof(competitionArgOf(T)[0]), typeof(competitionArgOf(T)[1])]
  competitionDrain(it, x): t.set(competitionGive(X, x[0]), competitionGive(X, x[1]))
  t

proc collect*[X: Iter](it: X; C: typedesc[SortedSet]): SortedSet[IterItem(X)] {.inline.} =
  ## `SortedSet` に集める。`O(n log n)`。
  competitionDrain(it, x): result.set(competitionGive(X, x), true)
