import std/deques
import std/hashes
import std/importutils
import std/macros
import std/options
import std/sets
import std/tables
import std/typetraits
import competition/algebra
import competition/lambda
export options

type
  ViewIter*[T] = object
    ## 連続した要素の読み取り専用のビュー。`len`・`[]`・`==` も使える。
    p: ptr UncheckedArray[T]
    n: int
  RangeIter*[T, S] = object
    i, e: S
  CountIter*[T] = object
    i: T
  ArrayIter*[A, T] = object
    a: A
    i, e: int
  OnceIter*[T] = object
    v: T
    has: bool
  RepeatIter*[T] = object
    v: T
  TableIter*[K, V, T] = object
    p: ptr UncheckedArray[tuple[hcode: Hash, key: K, val: V]]
    i, n: int
  SetIter*[T] = object
    p: ptr UncheckedArray[tuple[hcode: Hash, key: T]]
    i, n: int
  DequeIter*[T] = object
    p: ptr UncheckedArray[T]
    mask, i, e: uint
  CursorIter*[C, T] = object
    ## コレクションが定めるカーソル `C` で、両端から取り出すイテレータ。
    ##
    ## `C` には `iterPull`・`iterPullBack`・`iterEach` を定義する。要素は複製せずに貸し、元の列に残るものに限る。
    c*: C
  SizedCursorIter*[C, T] = object
    ## 残りの個数 `n` が分かる `CursorIter`。
    c*: C
    n*: int
  HoldIter*[O, I, T] = object
    owner: ref O
    it: I
  WindowsIter*[E, T] = object
    a: ViewIter[E]
    k: int
  ChunksIter*[E, T] = object
    a: ViewIter[E]
    k: int
  CallIter*[F, T] = object
    f: F
  FromFnIter*[F, T] = object
    f: F
  SuccessorsIter*[F, T] = object
    v: T
    has: bool
    f: F
  MapIter*[I, F, T] = object
    it: I
    f: F
  FilterIter*[I, F, T] = object
    it: I
    f: F
  FilterMapIter*[I, F, T] = object
    it: I
    f: F
  MapWhileIter*[I, F, T] = object
    it: I
    f: F
  TakeWhileIter*[I, F, T] = object
    it: I
    f: F
    done: bool
  SkipWhileIter*[I, F, T] = object
    it: I
    f: F
    done: bool
  InspectIter*[I, F, T] = object
    it: I
    f: F
  ScanIter*[I, S, F, T] = object
    it: I
    st: S
    f: F
  FlattenFn* = object
    ## `flatten` で内側をそのまま返すことを表す。
  FlatIter*[I, F, J, B, T] = object
    it: I
    f: F
    cur: J
    box: B
    has, done: bool
  EnumerateIter*[I, T] = object
    it: I
    i: int
  ZipIter*[A, B, T] = object
    a: A
    b: B
  ChainIter*[A, B, T] = object
    a: A
    b: B
    aDone, bDone: bool
  RevIter*[I, T] = object
    it: I
  TakeIter*[I, T] = object
    it: I
    n: int
  SkipIter*[I, T] = object
    it: I
    n: int
  StepIter*[I, T] = object
    it: I
    k: int
    started: bool
  PeekIter*[I, V, T] = object
    it: I
    v: V
    got, has: bool
  CycleIter*[I, T] = object
    orig, it: I
    got: bool

  SourceIter* = ViewIter | RangeIter | CountIter | ArrayIter | OnceIter | RepeatIter | TableIter |
    SetIter | DequeIter | WindowsIter | ChunksIter | CallIter | FromFnIter | SuccessorsIter |
    CursorIter | SizedCursorIter
  AdapterIter* = HoldIter | MapIter | FilterIter | FilterMapIter | MapWhileIter | TakeWhileIter |
    SkipWhileIter | InspectIter | ScanIter | FlatIter | EnumerateIter | ZipIter | ChainIter | RevIter |
    TakeIter | SkipIter | StepIter | PeekIter | CycleIter
  BuiltinIter* = SourceIter | AdapterIter
  HasNext* = concept var it
    next(it) is Option
  CustomIter* = (not BuiltinIter) and HasNext
  Iter* = BuiltinIter | CustomIter
    ## 列 `x0, x1, …` を先頭から 1 つずつ計算する遅延イテレータ。`a.iter` で作り、操作をつなげて使う。
    ##
    ## - つなげる: `map`・`filter`・`enumerate`・`zip`・`rev`・`take`・`skip`・`flatMap` など。要素はまだ計算しない
    ## - 取り出す: `collect`・`sum`・`count`・`min`・`max`・`fold`・`all`・`any`・`find`・`position` など。`for x in it` でも回せる
    ##
    ## 取り出す操作は変数を進めないので、同じ変数から何度でも回せる。変数を進めるのは `next` と `nextIf` だけである。
    ## 元の変数より長く使わないこと。使っている間は、元の `seq` の長さを変えないこと。
    ## `proc next(it: var T): Option[Item]` を持つ型なら、どれも `Iter` として使える。
    ##
    ## ```nim
    ## let a = @[3, 1, 4, 1, 5]
    ## doAssert a.iter.filter(x => x > 2).map(x => x * x).sum == 50
    ## for (i, x) in a.iter.enumerate:
    ##   doAssert a[i] == x
    ## ```

template IterItem*(X: typedesc): typedesc =
  ## イテレータの要素の型。
  when X is BuiltinIter: X.T
  else:
    mixin next
    typeof(next(competitionArgOf(X)).get)

template iterLends*(X: typedesc): bool =
  ## `iterPull` が要素を複製せずに貸すか。貸した要素は次に進めるまで有効。
  when supportsCopyMem(IterItem(X)): true
  elif X is (ViewIter | TableIter | SetIter | DequeIter | CursorIter | SizedCursorIter): true
  elif X is (HoldIter | FilterIter | TakeWhileIter | SkipWhileIter | InspectIter | EnumerateIter | RevIter |
      TakeIter | SkipIter | StepIter | PeekIter | CycleIter): iterLends(X.I)
  elif X is (ZipIter | ChainIter): iterLends(X.A) and iterLends(X.B)
  elif X is FlatIter: iterLends(X.J)
  else: false

template competitionStays*(X: typedesc): bool =
  ## 貸した要素の中身が、次に進めた後も元の列に残るか。
  when supportsCopyMem(IterItem(X)): true
  elif X is (ViewIter | TableIter | SetIter | DequeIter | CursorIter | SizedCursorIter): true
  elif X is (HoldIter | FilterIter | TakeWhileIter | SkipWhileIter | InspectIter | EnumerateIter | RevIter |
      TakeIter | SkipIter | StepIter | PeekIter | CycleIter): competitionStays(X.I)
  elif X is (ZipIter | ChainIter): competitionStays(X.A) and competitionStays(X.B)
  else: false

template iterEndless*(X: typedesc): bool =
  ## 終わらないことが型で分かるか。
  when X is (CountIter | RepeatIter | CallIter): true
  elif X is (MapIter | EnumerateIter | InspectIter): iterEndless(X.I)
  else: false

template iterSized*(X: typedesc): bool =
  ## 残りの個数がすぐに分かるか（`iterLen` を使えるか）。
  when X is (ViewIter | RangeIter | ArrayIter | OnceIter | TableIter | SetIter | DequeIter | WindowsIter |
      ChunksIter | SizedCursorIter): true
  elif X is (HoldIter | MapIter | InspectIter | EnumerateIter | RevIter | SkipIter | StepIter | PeekIter):
    iterSized(X.I)
  elif X is TakeIter: iterSized(X.I) or iterEndless(X.I)
  elif X is ChainIter: iterSized(X.A) and iterSized(X.B)
  elif X is ZipIter:
    (iterSized(X.A) or iterEndless(X.A)) and (iterSized(X.B) or iterEndless(X.B)) and
      not (iterEndless(X.A) and iterEndless(X.B))
  else: false

template iterReversible*(X: typedesc): bool =
  ## 後ろから取り出せるか（`rev` を使えるか）。
  when X is (ViewIter | RangeIter | ArrayIter | OnceIter | DequeIter | WindowsIter | ChunksIter |
      CursorIter | SizedCursorIter): true
  elif X is (HoldIter | MapIter | FilterIter | FilterMapIter | InspectIter | RevIter): iterReversible(X.I)
  elif X is ChainIter: iterReversible(X.A) and iterReversible(X.B)
  elif X is (EnumerateIter | TakeIter | SkipIter | StepIter): iterReversible(X.I) and iterSized(X.I)
  elif X is ZipIter:
    iterReversible(X.A) and iterSized(X.A) and iterReversible(X.B) and iterSized(X.B)
  else: false

template competitionSlot*(name, X: untyped) =
  ## 取り出した要素を受ける変数を宣言する。
  when iterLends(X):
    var name {.cursor, noinit.}: IterItem(X)
  else:
    var name: IterItem(X)

template competitionAt*(x: typed): untyped =
  ## 複製せずに参照する。
  (unsafeAddr x)[]

proc competitionLend*[T](o: var T; x: T) {.inline.} =
  ## 所有しない変数 `o` に `x` を写す。
  when supportsCopyMem(T): o = x
  else: copyMem(addr o, unsafeAddr x, sizeof(T))

template competitionPullTo(lend: bool; it, o: untyped): bool =
  when lend or not iterLends(typeof(it)): it.iterPull(o)
  else:
    block:
      competitionSlot(t, typeof(it))
      let ok = it.iterPull(t)
      if ok: o = t
      ok

template competitionPullBackTo(lend: bool; it, o: untyped): bool =
  when lend or not iterLends(typeof(it)): it.iterPullBack(o)
  else:
    block:
      competitionSlot(t, typeof(it))
      let ok = it.iterPullBack(t)
      if ok: o = t
      ok

proc competitionFill(i, e: uint64): int {.inline.} =
  if e - i >= uint64(high(int)): high(int) else: int(e - i) + 1

proc competitionPlus(a, b: int): int {.inline.} =
  if a > high(int) - b: high(int) else: a + b

proc iterLen*[X: BuiltinIter](s: X): int {.inline.} =
  ## 残りの個数。`iterSized` のときだけ使える。`int` に収まらない範囲では、実際より少なくなる。
  mixin iterLen
  when X is ViewIter: s.n
  elif X is RangeIter: (if s.i > s.e: 0 else: competitionFill(cast[uint64](s.i), cast[uint64](s.e)))
  elif X is ArrayIter: s.e - s.i
  elif X is OnceIter: ord(s.has)
  elif X is (TableIter | SetIter | SizedCursorIter): s.n
  elif X is DequeIter: int(s.e - s.i)
  elif X is WindowsIter: max(s.a.n - s.k + 1, 0)
  elif X is ChunksIter: (if s.a.n == 0: 0 else: (s.a.n - 1) div s.k + 1)
  elif X is SkipIter: max(iterLen(s.it) - s.n, 0)
  elif X is StepIter:
    let n = iterLen(s.it)
    if s.started or n == 0: n div s.k
    else: (n - 1) div s.k + 1
  elif X is TakeIter:
    when iterEndless(X.I): max(s.n, 0)
    else: max(min(iterLen(s.it), s.n), 0)
  elif X is PeekIter:
    if s.got: (if s.has: competitionPlus(iterLen(s.it), 1) else: 0)
    else: iterLen(s.it)
  elif X is ChainIter:
    competitionPlus(if s.aDone: 0 else: iterLen(s.a), if s.bDone: 0 else: iterLen(s.b))
  elif X is ZipIter:
    when iterEndless(X.A): iterLen(s.b)
    elif iterEndless(X.B): iterLen(s.a)
    else: min(iterLen(s.a), iterLen(s.b))
  else: iterLen(s.it)

proc competitionLong[X: BuiltinIter](s: X): bool {.inline.} =
  when X is RangeIter: iterLen(s) == high(int)
  elif X is TakeIter:
    when iterEndless(X.I): false
    else: competitionLong(s.it) and iterLen(s.it) < s.n
  elif X is ChainIter:
    (not s.aDone and competitionLong(s.a)) or (not s.bDone and competitionLong(s.b)) or
      iterLen(s) == high(int)
  elif X is ZipIter:
    when iterEndless(X.A): competitionLong(s.b)
    elif iterEndless(X.B): competitionLong(s.a)
    else:
      let (a, b) = (competitionLong(s.a), competitionLong(s.b))
      if a and b: true
      elif a: iterLen(s.a) < iterLen(s.b)
      elif b: iterLen(s.b) < iterLen(s.a)
      else: false
  elif X is (HoldIter | MapIter | InspectIter | EnumerateIter | RevIter | SkipIter | StepIter | PeekIter):
    competitionLong(s.it)
  else: false

proc competitionExact[X: BuiltinIter](s: X): int {.inline.} =
  doAssert not competitionLong(s), "長すぎる範囲は後ろから取り出せない"
  iterLen(s)

template competitionLoop(first, pullNext: untyped): untyped =
  var c {.inject.} = first
  competitionSlot(o, typeof(c))
  while c.pullNext(o): yield competitionAt(o)

proc iterPull*[T](s: var ViewIter[T]; o: var T): bool {.inline.} =
  ## 次の要素を `o` に入れる。なければ `false`。`iterLends` のとき `o` は要素を所有しない。
  if s.n > 0:
    o.competitionLend(s.p[0])
    s.p = cast[ptr UncheckedArray[T]](addr s.p[1])
    dec s.n
    result = true

proc iterPullBack*[T](s: var ViewIter[T]; o: var T): bool {.inline.} =
  ## 最後の要素を `o` に入れる。
  if s.n > 0:
    dec s.n
    o.competitionLend(s.p[s.n])
    result = true

proc iterSkip*[X: Iter](s: var X; k: int): bool {.inline.} =
  ## `k` 個進める。足りなければ使い切って `false`。
  mixin iterPull
  when X is ViewIter:
    let m = min(k, s.n)
    if m > 0:
      s.p = cast[ptr UncheckedArray[X.T]](addr s.p[m])
      s.n -= m
    result = m == k or k <= 0
  elif X is RangeIter:
    if k <= 0: return true
    if s.i > s.e: return false
    let left = cast[uint64](s.e) - cast[uint64](s.i)
    if uint64(k) <= left:
      s.i = cast[typeof(s.i)](cast[uint64](s.i) + uint64(k))
      return true
    s.i = 1
    s.e = 0
    result = uint64(k) - 1 == left
  elif X is CountIter:
    if k > 0:
      when X.T is SomeUnsignedInt: s.i += cast[X.T](k)
      else: s.i += X.T(k)
    result = true
  elif X is RevIter: result = s.it.iterSkipBack(k)
  elif X is HoldIter: result = s.it.iterSkip(k)
  elif X is EnumerateIter:
    result = s.it.iterSkip(k)
    if result and k > 0: s.i += k
  elif X is SkipIter:
    let n = s.n
    s.n = 0
    result = s.it.iterSkip(n) and s.it.iterSkip(k)
  elif X is TakeIter:
    let m = min(k, s.n)
    s.n -= m
    result = s.it.iterSkip(m) and m == k
  elif X is StepIter:
    if k <= 0: return true
    if not s.started:
      s.started = true
      if not s.it.iterSkip(1): return false
      if k == 1: return true
      return s.iterSkip(k - 1)
    let most = high(int) div s.k
    var rest = k
    while rest > most:
      if not s.it.iterSkip(most * s.k): return false
      rest -= most
    result = s.it.iterSkip(rest * s.k)
  else:
    competitionSlot(o, X)
    for _ in 0 ..< k:
      if not s.iterPull(o): return false
    result = true

proc iterSkipBack*[X: BuiltinIter](s: var X; k: int): bool {.inline.} =
  ## 後ろから `k` 個捨てる。足りなければ使い切って `false`。
  mixin iterPullBack
  when X is ViewIter:
    let m = min(k, s.n)
    if m > 0: s.n -= m
    result = m == k or k <= 0
  elif X is RangeIter:
    if k <= 0: return true
    if s.i > s.e: return false
    let left = cast[uint64](s.e) - cast[uint64](s.i)
    if uint64(k) <= left:
      s.e = cast[typeof(s.e)](cast[uint64](s.e) - uint64(k))
      return true
    s.i = 1
    s.e = 0
    result = uint64(k) - 1 == left
  elif X is RevIter: result = s.it.iterSkip(k)
  elif X is (HoldIter | EnumerateIter): result = s.it.iterSkipBack(k)
  elif X is SkipIter:
    if s.n == 0: return s.it.iterSkipBack(k)
    let m = min(k, competitionExact(s))
    result = s.it.iterSkipBack(m) and m == k
  elif X is TakeIter:
    if k <= 0: return true
    let n = iterLen(s)
    let m = min(k, n)
    if m > 0:
      if not s.it.iterSkipBack(competitionExact(s.it) - n + m): return false
      s.n = n - m
    result = m == k
  elif X is StepIter:
    if k <= 0: return true
    let n = competitionExact(s.it)
    let len = iterLen(s)
    let m = min(k, len)
    if m > 0:
      let left = if s.started: (len - m) * s.k elif len == m: 0 else: (len - m - 1) * s.k + 1
      if not s.it.iterSkipBack(n - left): return false
    result = m == k
  else:
    competitionSlot(o, X)
    for _ in 0 ..< k:
      if not s.iterPullBack(o): return false
    result = true

iterator iterEach*[T](s: ViewIter[T]): lent T {.inline.} =
  ## 残りの要素を順に渡す。`for x in it` と終端操作が使う。
  for i in 0 ..< s.n: yield s.p[i]

proc len*[T](s: ViewIter[T]): int {.inline.} =
  ## 区間の要素の個数を返す。`O(1)`。
  s.n

proc `[]`*[T](s: ViewIter[T]; i: int): lent T {.inline.} =
  ## 区間の先頭から `i` 番目（0 始まり）の要素を返す。範囲外なら `IndexDefect`。`O(1)`。
  if i < 0 or i >= s.n: raise newException(IndexDefect, "index " & $i & " not in 0 ..< " & $s.n)
  s.p[i]

proc `[]`*[T](s: ViewIter[T]; i: BackwardsIndex): lent T {.inline.} =
  ## 区間の後ろから `i` 番目の要素を返す。`w[^1]` が最後の要素。範囲外なら `IndexDefect`。`O(1)`。
  s[s.n - int(i)]

proc `==`*[T](a, b: ViewIter[T]): bool =
  ## 2 つの区間の長さと要素がすべて等しいかを返す。
  mixin `==`
  if a.n != b.n: return false
  for i in 0 ..< a.n:
    if not (a.p[i] == b.p[i]): return false
  true

proc `==`*[T](a: ViewIter[T]; b: openArray[T]): bool =
  ## 区間と列 `b` の長さと要素がすべて等しいかを返す。
  mixin `==`
  if a.n != b.len: return false
  for i in 0 ..< a.n:
    if not (a.p[i] == b[i]): return false
  true

proc hash*[T](s: ViewIter[T]): Hash =
  ## 要素の列のハッシュ値。
  mixin hash
  for i in 0 ..< s.n: result = result !& hash(s.p[i])
  result = !$result

proc `$`*[T](s: ViewIter[T]): string =
  ## 要素を `[a, b]` の形にする。
  mixin `$`
  result = "["
  for i in 0 ..< s.n:
    if i > 0: result.add ", "
    result.addQuoted s.p[i]
  result.add "]"

proc iterPull*[T, S](s: var RangeIter[T, S]; o: var T): bool {.inline.} =
  if s.i > s.e: return false
  o = cast[T](s.i)
  if s.i == s.e:
    s.i = 1
    s.e = 0
  else: s.i = cast[S](cast[uint64](s.i) + 1)
  true

proc iterPullBack*[T, S](s: var RangeIter[T, S]; o: var T): bool {.inline.} =
  if s.i > s.e: return false
  o = cast[T](s.e)
  if s.i == s.e:
    s.i = 1
    s.e = 0
  else: s.e = cast[S](cast[uint64](s.e) - 1)
  true

iterator iterEach*[T, S](s: RangeIter[T, S]): T {.inline.} =
  if s.i <= s.e:
    let e = s.e
    var i = s.i
    while true:
      yield cast[T](i)
      if i == e: break
      i = cast[S](cast[uint64](i) + 1)

proc iterPull*[T](s: var CountIter[T]; o: var T): bool {.inline.} =
  o = s.i
  s.i += T(1)
  true

iterator iterEach*[T](s: CountIter[T]): T {.inline.} =
  var i = s.i
  while true:
    yield i
    i += T(1)

proc iterPull*[A, T](s: var ArrayIter[A, T]; o: var T): bool {.inline.} =
  if s.i < s.e:
    o = move(cast[ptr UncheckedArray[T]](addr s.a)[s.i])
    inc s.i
    result = true

proc iterPullBack*[A, T](s: var ArrayIter[A, T]; o: var T): bool {.inline.} =
  if s.i < s.e:
    dec s.e
    o = move(cast[ptr UncheckedArray[T]](addr s.a)[s.e])
    result = true

iterator iterEach*[A, T](s: ArrayIter[A, T]): lent T {.inline.} =
  let c = s
  for i in c.i ..< c.e: yield cast[ptr UncheckedArray[T]](unsafeAddr c.a)[i]

proc iterPull*[T](s: var OnceIter[T]; o: var T): bool {.inline.} =
  if s.has:
    o = move(s.v)
    s.has = false
    result = true

proc iterPullBack*[T](s: var OnceIter[T]; o: var T): bool {.inline.} = s.iterPull(o)

iterator iterEach*[T](s: OnceIter[T]): lent T {.inline.} =
  if s.has: yield competitionAt(s.v)

proc iterPull*[T](s: var RepeatIter[T]; o: var T): bool {.inline.} =
  o = s.v
  true

iterator iterEach*[T](s: RepeatIter[T]): lent T {.inline.} =
  while true: yield competitionAt(s.v)

proc iterPull*[K, V, T](s: var TableIter[K, V, T]; o: var T): bool {.inline.} =
  if s.n > 0:
    while s.p[s.i].hcode == 0: inc s.i
    o[0].competitionLend(s.p[s.i].key)
    o[1].competitionLend(s.p[s.i].val)
    inc s.i
    dec s.n
    result = true

iterator iterEach*[K, V, T](s: TableIter[K, V, T]): lent T {.inline.} =
  competitionLoop(s, iterPull)

proc iterPull*[T](s: var SetIter[T]; o: var T): bool {.inline.} =
  if s.n > 0:
    while s.p[s.i].hcode == 0: inc s.i
    o.competitionLend(s.p[s.i].key)
    inc s.i
    dec s.n
    result = true

iterator iterEach*[T](s: SetIter[T]): lent T {.inline.} =
  var i = s.i
  for _ in 0 ..< s.n:
    while s.p[i].hcode == 0: inc i
    yield s.p[i].key
    inc i

proc iterPull*[T](s: var DequeIter[T]; o: var T): bool {.inline.} =
  if s.i != s.e:
    o.competitionLend(s.p[s.i and s.mask])
    inc s.i
    result = true

proc iterPullBack*[T](s: var DequeIter[T]; o: var T): bool {.inline.} =
  if s.i != s.e:
    dec s.e
    o.competitionLend(s.p[s.e and s.mask])
    result = true

iterator iterEach*[T](s: DequeIter[T]): lent T {.inline.} =
  for i in 0'u ..< s.e - s.i: yield s.p[(s.i + i) and s.mask]

proc iterPull*[C, T](s: var CursorIter[C, T]; o: var T): bool {.inline.} =
  mixin iterPull
  s.c.iterPull(o)

proc iterPullBack*[C, T](s: var CursorIter[C, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  s.c.iterPullBack(o)

iterator iterEach*[C, T](s: CursorIter[C, T]): lent T {.inline.} =
  mixin iterEach
  for x in s.c.iterEach: yield competitionAt(x)

proc iterPull*[C, T](s: var SizedCursorIter[C, T]; o: var T): bool {.inline.} =
  mixin iterPull
  result = s.c.iterPull(o)
  if result: dec s.n

proc iterPullBack*[C, T](s: var SizedCursorIter[C, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  result = s.c.iterPullBack(o)
  if result: dec s.n

iterator iterEach*[C, T](s: SizedCursorIter[C, T]): lent T {.inline.} =
  mixin iterEach
  for x in s.c.iterEach: yield competitionAt(x)

proc iterPull*[O, I, T](s: var HoldIter[O, I, T]; o: var T): bool {.inline.} =
  mixin iterPull
  s.it.iterPull(o)

proc iterPullBack*[O, I, T](s: var HoldIter[O, I, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  s.it.iterPullBack(o)

iterator iterEach*[O, I, T](s: HoldIter[O, I, T]): lent T {.inline.} =
  mixin iterEach
  let owner {.used.} = s.owner
  for x in s.it.iterEach: yield competitionAt(x)

proc iterPull*[E, T](s: var WindowsIter[E, T]; o: var T): bool {.inline.} =
  if s.a.n >= s.k:
    o = ViewIter[E](p: s.a.p, n: s.k)
    result = s.a.iterSkip(1)

proc iterPullBack*[E, T](s: var WindowsIter[E, T]; o: var T): bool {.inline.} =
  if s.a.n >= s.k:
    o = ViewIter[E](p: cast[ptr UncheckedArray[E]](addr s.a.p[s.a.n - s.k]), n: s.k)
    dec s.a.n
    result = true

iterator iterEach*[E, T](s: WindowsIter[E, T]): T {.inline.} =
  for i in 0 .. s.a.n - s.k:
    yield ViewIter[E](p: cast[ptr UncheckedArray[E]](addr s.a.p[i]), n: s.k)

proc iterPull*[E, T](s: var ChunksIter[E, T]; o: var T): bool {.inline.} =
  if s.a.n > 0:
    o = ViewIter[E](p: s.a.p, n: min(s.k, s.a.n))
    result = s.a.iterSkip(o.n)

proc iterPullBack*[E, T](s: var ChunksIter[E, T]; o: var T): bool {.inline.} =
  if s.a.n > 0:
    let m = (s.a.n - 1) mod s.k + 1
    s.a.n -= m
    o = ViewIter[E](p: cast[ptr UncheckedArray[E]](addr s.a.p[s.a.n]), n: m)
    result = true

iterator iterEach*[E, T](s: ChunksIter[E, T]): T {.inline.} =
  var a = s.a
  while a.n > 0:
    let c = ViewIter[E](p: a.p, n: min(s.k, a.n))
    yield c
    discard a.iterSkip(c.n)

proc iterPull*[F, T](s: var CallIter[F, T]; o: var T): bool {.inline.} =
  o = s.f.callNoArg
  true

iterator iterEach*[F, T](s: CallIter[F, T]): T {.inline.} =
  while true: yield s.f.callNoArg

template competitionTakeOption(r, o: untyped): bool =
  block:
    var t = r
    if t.isSome:
      o = move(t.get)
      true
    else: false

proc iterPull*[F, T](s: var FromFnIter[F, T]; o: var T): bool {.inline.} =
  competitionTakeOption(s.f.callNoArg, o)

iterator iterEach*[F, T](s: FromFnIter[F, T]): lent T {.inline.} =
  competitionLoop(s, iterPull)

proc iterPull*[F, T](s: var SuccessorsIter[F, T]; o: var T): bool {.inline.} =
  if s.has:
    var r = s.f.call(s.v)
    o = move(s.v)
    s.has = r.isSome
    if s.has: s.v = move(r.get)
    result = true

iterator iterEach*[F, T](s: SuccessorsIter[F, T]): lent T {.inline.} =
  competitionLoop(s, iterPull)

proc iterPull*[I, F, T](s: var MapIter[I, F, T]; o: var T): bool {.inline.} =
  mixin iterPull
  competitionSlot(x, I)
  if s.it.iterPull(x):
    o = s.f.call(x)
    result = true

proc iterPullBack*[I, F, T](s: var MapIter[I, F, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  competitionSlot(x, I)
  if s.it.iterPullBack(x):
    o = s.f.call(x)
    result = true

iterator iterEach*[I, F, T](s: MapIter[I, F, T]): T {.inline.} =
  mixin iterEach
  for x in s.it.iterEach: yield s.f.call(x)

proc iterPull*[I, F, T](s: var FilterIter[I, F, T]; o: var T): bool {.inline.} =
  mixin iterPull
  while s.it.iterPull(o):
    if s.f.call(o): return true

proc iterPullBack*[I, F, T](s: var FilterIter[I, F, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  while s.it.iterPullBack(o):
    if s.f.call(o): return true

iterator iterEach*[I, F, T](s: FilterIter[I, F, T]): lent T {.inline.} =
  mixin iterEach
  for x in s.it.iterEach:
    if s.f.call(x): yield competitionAt(x)

proc iterPull*[I, F, T](s: var FilterMapIter[I, F, T]; o: var T): bool {.inline.} =
  mixin iterPull
  competitionSlot(x, I)
  while s.it.iterPull(x):
    if competitionTakeOption(s.f.call(x), o): return true

proc iterPullBack*[I, F, T](s: var FilterMapIter[I, F, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  competitionSlot(x, I)
  while s.it.iterPullBack(x):
    if competitionTakeOption(s.f.call(x), o): return true

iterator iterEach*[I, F, T](s: FilterMapIter[I, F, T]): lent T {.inline.} =
  mixin iterEach
  for x in s.it.iterEach:
    let r = s.f.call(x)
    if r.isSome: yield competitionAt(r.unsafeGet)

proc iterPull*[I, F, T](s: var MapWhileIter[I, F, T]; o: var T): bool {.inline.} =
  mixin iterPull
  competitionSlot(x, I)
  s.it.iterPull(x) and competitionTakeOption(s.f.call(x), o)

iterator iterEach*[I, F, T](s: MapWhileIter[I, F, T]): lent T {.inline.} =
  mixin iterEach
  for x in s.it.iterEach:
    let r = s.f.call(x)
    if r.isNone: break
    yield competitionAt(r.unsafeGet)

proc iterPull*[I, F, T](s: var TakeWhileIter[I, F, T]; o: var T): bool {.inline.} =
  mixin iterPull
  if s.done or not s.it.iterPull(o): return false
  result = s.f.call(o)
  if not result: s.done = true

iterator iterEach*[I, F, T](s: TakeWhileIter[I, F, T]): lent T {.inline.} =
  mixin iterEach
  if not s.done:
    for x in s.it.iterEach:
      if not s.f.call(x): break
      yield competitionAt(x)

proc iterPull*[I, F, T](s: var SkipWhileIter[I, F, T]; o: var T): bool {.inline.} =
  mixin iterPull
  while s.it.iterPull(o):
    if s.done or not s.f.call(o):
      s.done = true
      return true

iterator iterEach*[I, F, T](s: SkipWhileIter[I, F, T]): lent T {.inline.} =
  mixin iterEach
  var done = s.done
  for x in s.it.iterEach:
    if not done: done = not s.f.call(x)
    if done: yield competitionAt(x)

proc iterPull*[I, F, T](s: var InspectIter[I, F, T]; o: var T): bool {.inline.} =
  mixin iterPull
  result = s.it.iterPull(o)
  if result: s.f.call(o)

proc iterPullBack*[I, F, T](s: var InspectIter[I, F, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  result = s.it.iterPullBack(o)
  if result: s.f.call(o)

iterator iterEach*[I, F, T](s: InspectIter[I, F, T]): lent T {.inline.} =
  mixin iterEach
  for x in s.it.iterEach:
    s.f.call(x)
    yield competitionAt(x)

proc iterPull*[I, S, F, T](s: var ScanIter[I, S, F, T]; o: var T): bool {.inline.} =
  mixin iterPull
  competitionSlot(x, I)
  s.it.iterPull(x) and competitionTakeOption(s.f.call(s.st, x), o)

iterator iterEach*[I, S, F, T](s: ScanIter[I, S, F, T]): lent T {.inline.} =
  mixin iterEach
  var st = s.st
  for x in s.it.iterEach:
    let r = s.f.call(st, x)
    if r.isNone: break
    yield competitionAt(r.unsafeGet)

template competitionOpen(f, x, X: untyped): untyped =
  mixin iter, intoIter
  when f is FlattenFn:
    when iterLends(X): iter(x)
    else: intoIter(move(x))
  else: intoIter(f.call(x))

proc iterPull*[I, F, J, B, T](s: var FlatIter[I, F, J, B, T]; o: var T): bool {.inline.} =
  mixin iterPull
  while true:
    if s.has:
      if s.cur.iterPull(o): return true
      s.has = false
    if s.done: return false
    when B is tuple[]:
      competitionSlot(x, I)
      if not s.it.iterPull(x):
        s.done = true
        return false
      s.cur = competitionOpen(s.f, x, I)
    else:
      let box = new B
      if not s.it.iterPull(box.v):
        s.done = true
        return false
      s.cur = competitionOpen(s.f, box.v, I)
      s.box = box
    s.has = true

iterator iterEach*[I, F, J, B, T](s: FlatIter[I, F, J, B, T]): lent T {.inline.} =
  mixin iterPull, iterEach
  let box {.used.} = s.box
  var it = s.it
  var has = s.has
  competitionSlot(x, I)
  while true:
    var cur: J
    if has:
      cur = s.cur
      has = false
    else:
      if s.done or not it.iterPull(x): break
      cur = competitionOpen(s.f, x, I)
    for y in cur.iterEach: yield competitionAt(y)

proc iterPull*[I, T](s: var EnumerateIter[I, T]; o: var T): bool {.inline.} =
  mixin iterPull
  if s.it.iterPull(o[1]):
    o[0] = s.i
    inc s.i
    result = true

proc iterPullBack*[I, T](s: var EnumerateIter[I, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  if s.it.iterPullBack(o[1]):
    o[0] = s.i + competitionExact(s.it)
    result = true

iterator iterEach*[I, T](s: EnumerateIter[I, T]): lent T {.inline.} =
  mixin iterEach
  var i = s.i
  var t {.cursor, noinit.}: T
  for x in s.it.iterEach:
    t[0] = i
    t[1].competitionLend(x)
    yield competitionAt(t)
    inc i

proc iterPull*[A, B, T](s: var ZipIter[A, B, T]; o: var T): bool {.inline.} =
  mixin iterPull
  const lend = iterLends(ZipIter[A, B, T])
  competitionPullTo(lend, s.a, o[0]) and competitionPullTo(lend, s.b, o[1])

proc iterPullBack*[A, B, T](s: var ZipIter[A, B, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  const lend = iterLends(ZipIter[A, B, T])
  let (n, m) = (competitionExact(s.a), competitionExact(s.b))
  if n > m: discard s.a.iterSkipBack(n - m)
  elif m > n: discard s.b.iterSkipBack(m - n)
  competitionPullBackTo(lend, s.a, o[0]) and competitionPullBackTo(lend, s.b, o[1])

iterator iterEach*[A, B, T](s: ZipIter[A, B, T]): lent T {.inline.} =
  mixin iterPull, iterEach
  var b = s.b
  competitionSlot(y, B)
  var t {.cursor, noinit.}: T
  for x in s.a.iterEach:
    if not b.iterPull(y): break
    t[0].competitionLend(x)
    t[1].competitionLend(y)
    yield competitionAt(t)

proc iterPull*[A, B, T](s: var ChainIter[A, B, T]; o: var T): bool {.inline.} =
  mixin iterPull
  const lend = iterLends(ChainIter[A, B, T])
  if not s.aDone:
    if competitionPullTo(lend, s.a, o): return true
    s.aDone = true
  not s.bDone and competitionPullTo(lend, s.b, o)

proc iterPullBack*[A, B, T](s: var ChainIter[A, B, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  const lend = iterLends(ChainIter[A, B, T])
  if not s.bDone:
    if competitionPullBackTo(lend, s.b, o): return true
    s.bDone = true
  not s.aDone and competitionPullBackTo(lend, s.a, o)

iterator iterEach*[A, B, T](s: ChainIter[A, B, T]): lent T {.inline.} =
  mixin iterEach
  if not s.aDone:
    for x in s.a.iterEach: yield competitionAt(x)
  if not s.bDone:
    for x in s.b.iterEach: yield competitionAt(x)

proc iterPull*[I, T](s: var RevIter[I, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  s.it.iterPullBack(o)

proc iterPullBack*[I, T](s: var RevIter[I, T]; o: var T): bool {.inline.} =
  mixin iterPull
  s.it.iterPull(o)

iterator iterEach*[I, T](s: RevIter[I, T]): lent T {.inline.} =
  mixin iterPullBack
  competitionLoop(s.it, iterPullBack)

proc iterPull*[I, T](s: var TakeIter[I, T]; o: var T): bool {.inline.} =
  mixin iterPull
  if s.n > 0:
    dec s.n
    result = s.it.iterPull(o)

proc iterPullBack*[I, T](s: var TakeIter[I, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  if s.n <= 0: return false
  let extra = competitionExact(s.it) - s.n
  if extra > 0 and not s.it.iterSkipBack(extra): return false
  result = s.it.iterPullBack(o)
  if result: s.n = iterLen(s.it)

iterator iterEach*[I, T](s: TakeIter[I, T]): lent T {.inline.} =
  mixin iterEach
  var n = s.n
  if n > 0:
    for x in s.it.iterEach:
      yield competitionAt(x)
      dec n
      if n == 0: break

proc iterPull*[I, T](s: var SkipIter[I, T]; o: var T): bool {.inline.} =
  mixin iterPull
  if s.n > 0:
    let n = s.n
    s.n = 0
    if not s.it.iterSkip(n): return false
  s.it.iterPull(o)

proc iterPullBack*[I, T](s: var SkipIter[I, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  (s.n == 0 or competitionExact(s) > 0) and s.it.iterPullBack(o)

iterator iterEach*[I, T](s: SkipIter[I, T]): lent T {.inline.} =
  mixin iterEach
  var it = s.it
  if it.iterSkip(s.n):
    for x in it.iterEach: yield competitionAt(x)

proc iterPull*[I, T](s: var StepIter[I, T]; o: var T): bool {.inline.} =
  mixin iterPull
  if s.started and not s.it.iterSkip(s.k - 1): return false
  s.started = true
  s.it.iterPull(o)

proc iterPullBack*[I, T](s: var StepIter[I, T]; o: var T): bool {.inline.} =
  mixin iterPullBack
  let n = competitionExact(s.it)
  let m = iterLen(s)
  if m == 0: return false
  let last = if s.started: m * s.k - 1 else: (m - 1) * s.k
  discard s.it.iterSkipBack(n - 1 - last)
  s.it.iterPullBack(o)

iterator iterEach*[I, T](s: StepIter[I, T]): lent T {.inline.} =
  competitionLoop(s, iterPull)

proc competitionPeek[I, V, T](s: var PeekIter[I, V, T]) {.inline.} =
  mixin iterPull
  if not s.got:
    s.has = s.it.iterPull(s.v.v)
    s.got = true

proc iterPull*[I, V, T](s: var PeekIter[I, V, T]; o: var T): bool {.inline.} =
  mixin iterPull
  if s.got:
    s.got = false
    if s.has:
      when iterLends(I): o.competitionLend(s.v.v)
      else: o = move(s.v.v)
    result = s.has
  else: result = s.it.iterPull(o)

iterator iterEach*[I, V, T](s: PeekIter[I, V, T]): lent T {.inline.} =
  competitionLoop(s, iterPull)

proc iterPull*[I, T](s: var CycleIter[I, T]; o: var T): bool {.inline.} =
  mixin iterPull
  if s.it.iterPull(o):
    s.got = true
    return true
  if not s.got: return false
  s.it = s.orig
  s.got = s.it.iterPull(o)
  s.got

iterator iterEach*[I, T](s: CycleIter[I, T]): lent T {.inline.} =
  mixin iterEach
  var it = s.it
  var got = s.got
  while true:
    for x in it.iterEach:
      got = true
      yield competitionAt(x)
    if not got: break
    got = false
    it = s.orig

proc iterPull*[X: CustomIter; T](s: var X; o: var T): bool {.inline.} =
  mixin next
  competitionTakeOption(next(s), o)

iterator iterEach*[X: CustomIter](s: X): lent IterItem(X) {.inline.} =
  competitionLoop(s, iterPull)

template competitionItem(X: typedesc): typedesc =
  ## `items` が返す型。組は、`for (a, b) in it` と分解できるように値で返す。
  when IterItem(X) is tuple: IterItem(X)
  else: lent IterItem(X)

iterator items*[X: Iter](it: X): competitionItem(X) {.inline.} =
  ## 残りの要素を順に渡す。元の変数は進まない。
  mixin iterEach
  for x in it.iterEach:
    when IterItem(X) is tuple:
      var t {.cursor, noinit.}: IterItem(X)
      t.competitionLend(x)
      yield t
    else: yield competitionAt(x)

macro competitionIsStatic(x: typed): bool =
  newLit(x.kind == nnkSym and x.symKind == nskConst or x.kind in {nnkStrLit .. nnkTripleStrLit})

template iterFrom*(x: typed; view: untyped): untyped =
  ## 変数なら参照し、一時的な値なら所有して、`view(x)` のイテレータを返す。
  ##
  ## 自作のコレクションに `iter` を定義するときに使う。`view` は変数を受け取り、それを参照するイテレータを返す。
  when competitionIsStatic(x) or compiles(addr x): view(x)
  else:
    block:
      let owner = competitionHold(x)
      competitionHeld(owner, view(owner[]))

proc competitionHold*[O](x: sink O): ref O {.inline.} =
  ## 値を所有する。
  new result
  result[] = x

proc competitionHeld*[O, I](owner: ref O; it: sink I): auto {.inline.} =
  ## 所有者とイテレータを組にする。
  HoldIter[O, I, IterItem(I)](owner: owner, it: it)

proc competitionViewOf[T](a: openArray[T]): ViewIter[T] {.inline.} =
  ## 列を参照するビュー。
  ViewIter[T](p: cast[ptr UncheckedArray[T]](if a.len > 0: a[0].unsafeAddr else: nil), n: a.len)

proc competitionArrayOf[N, T](a: sink array[N, T]): ArrayIter[array[N, T], T] {.inline.} =
  ## 配列を値で持つイテレータ。
  ArrayIter[array[N, T], T](a: a, e: a.len)

proc competitionOnceOf[T](a: sink Option[T]): OnceIter[T] {.inline.} =
  ## `Option` を値で持つイテレータ。
  if a.isSome: OnceIter[T](v: a.get, has: true) else: OnceIter[T]()

proc competitionOptionOf[T](a: Option[T]): ViewIter[T] {.inline.} =
  ## `Option` を参照するビュー。
  if a.isSome: ViewIter[T](p: cast[ptr UncheckedArray[T]](a.unsafeGet.unsafeAddr), n: 1) else: ViewIter[T]()

proc competitionTableOf[K, V](t: Table[K, V]): TableIter[K, V, (K, V)] {.inline.} =
  ## `Table` を参照するイテレータ。
  privateAccess(Table[K, V])
  result.n = t.counter
  if t.counter > 0: result.p = cast[typeof(result.p)](t.data[0].unsafeAddr)

proc competitionSetOf[K](t: HashSet[K]): SetIter[K] {.inline.} =
  ## `HashSet` を参照するイテレータ。
  privateAccess(HashSet[K])
  result.n = t.counter
  if t.counter > 0: result.p = cast[typeof(result.p)](t.data[0].unsafeAddr)

proc competitionDequeOf[T](a: Deque[T]): DequeIter[T] {.inline.} =
  ## `Deque` を参照するイテレータ。
  privateAccess(Deque[T])
  if a.len > 0:
    DequeIter[T](p: cast[ptr UncheckedArray[T]](a.data[0].unsafeAddr), mask: uint(a.data.len) - 1,
      i: a.head, e: a.tail)
  else: DequeIter[T]()

template iter*(it: Iter): untyped =
  ## イテレータ自身を返す。
  it

template iter*[T](a: seq[T]): untyped =
  ## `a` の要素を先頭から順に返すイテレータを作る。`O(1)`。
  ##
  ## `a` が変数なら参照するので、`a` より長く使わず、使っている間は `a` の長さを変えない。一時的な値なら所有する。
  iterFrom(a, competitionViewOf)

template iter*(a: string): untyped =
  ## 文字（1 バイトずつ）を先頭から順に返すイテレータを作る。`O(1)`。
  iterFrom(a, competitionViewOf)

template iter*[N, T](a: array[N, T]): untyped =
  ## `a` の要素を先頭から順に返すイテレータを作る。`O(1)`。24 バイト以下の配列は値で持ち、それより大きければ `seq` と同じ。
  when competitionIsSmall(array[N, T]): competitionArrayOf(a)
  elif competitionIsStatic(a) or compiles(addr a): competitionViewOf(a)
  else: intoIter(a)

template iter*[T](a: openArray[T]): untyped =
  ## `a` の要素を先頭から順に返すイテレータを作る。`a` を参照する。`O(1)`。
  competitionViewOf(a)

template competitionBound(T: typedesc): typedesc =
  when T is range: rangeBase(T)
  else: T

proc iter*[A, B: Ordinal](a: HSlice[A, B]): auto {.inline.} =
  ## 範囲の値を小さい順に返すイテレータを作る。`(0 ..< n).iter` のように書く。始端が終端より大きければ空。`O(1)`。
  ##
  ## `Natural` などは元の型として扱う。両端の型は、`int` と `int64` の組み合わせだけ違ってよい（`int` になる）。
  type
    L = competitionBound(A)
    R = competitionBound(B)
  when L is R:
    when L is (uint | uint64): RangeIter[L, uint64](i: uint64(a.a), e: uint64(a.b))
    else: RangeIter[L, int](i: int(ord(a.a)), e: int(ord(a.b)))
  elif L is (int | int64) and R is (int | int64): RangeIter[int, int](i: int(a.a), e: int(a.b))
  else: {.error: "範囲の両端の型をそろえる".}

template iter*[K, V](t: Table[K, V]): untyped =
  ## 組 `(キー, 値)` を返すイテレータを作る。順序は決まっていない。
  ## 使い終えるまで、表に追加・削除・`clear` をしない。
  iterFrom(t, competitionTableOf)

template iter*[K](t: HashSet[K]): untyped =
  ## 要素を返すイテレータを作る。順序は決まっていない。使い終えるまで、集合に追加・削除・`clear` をしない。
  iterFrom(t, competitionSetOf)

template iter*[T](a: Deque[T]): untyped =
  ## 要素を先頭から順に返すイテレータを作る。使い終えるまで、`a` に追加・削除・`clear` をしない。
  iterFrom(a, competitionDequeOf)

template iter*[T](a: Option[T]): untyped =
  ## 値があればその 1 個、なければ 0 個の要素を返すイテレータを作る。24 バイト以下なら値で持つ。
  when not competitionIsSmall(Option[T]) and compiles(addr a): competitionOptionOf(a)
  else: competitionOnceOf(a)

proc intoIter*[X](x: sink X): auto {.inline.} =
  ## 値を所有するイテレータを作る。`flatMap` と `flatten` が内側の列に使う。
  mixin iter
  when X is Iter: x
  elif X is HSlice: iter(x)
  elif X is Option: competitionOnceOf(x)
  elif X is array and (supportsCopyMem(X) and sizeof(X) <= 256 or competitionIsSmall(X)): competitionArrayOf(x)
  else:
    let owner = competitionHold(x)
    competitionHeld(owner, iter(owner[]))

proc countFrom*[T: SomeInteger](a: T): CountIter[T] {.inline.} =
  ## `a, a + 1, a + 2, …` と終わらずに続く列を返す。`take`・`takeWhile`・`zip` などと組み合わせる。
  CountIter[T](i: a)

proc once*[T](x: sink T): OnceIter[T] {.inline.} =
  ## `x` の 1 個だけの列を返す。
  OnceIter[T](v: x, has: true)

proc empty*[T](t: typedesc[T]): OnceIter[T] {.inline.} =
  ## 要素の型が `T` の、空の列を返す。`empty(int)` のように書く。
  OnceIter[T]()

proc repeat*[T](x: sink T): RepeatIter[T] {.inline.} =
  ## `x` が終わらずに続く列を返す。
  RepeatIter[T](v: x)

proc competitionCallIter[F](f: sink F): CallIter[F, F.U] {.inline.} =
  ## `repeatWith` の本体。
  CallIter[F, F.U](f: f)

template repeatWith*(f: untyped): untyped =
  ## `f()` を毎回呼んだ結果が、終わらずに続く列を返す。`repeatWith(() => sc.nextInt)` のように書く。
  competitionCallIter(lam(f))

proc competitionFromFn[F](f: sink F): auto {.inline.} =
  ## `fromFn` の本体。
  FromFnIter[F, typeof(competitionArgOf(F.U).get)](f: f)

template fromFn*(f: untyped): untyped =
  ## `f()` をくり返し呼び、`some(x)` の間は `x` を並べる列を返す。`none` が返ったら終わる。
  competitionFromFn(lam(f))

proc competitionSuccessors[T, F](first: sink Option[T]; f: sink F): SuccessorsIter[F, T] {.inline.} =
  ## `successors` の本体。
  SuccessorsIter[F, T](has: first.isSome, v: if first.isSome: first.get else: default(T), f: f)

template successors*[T](first: Option[T]; f: untyped): untyped =
  ## `first` が `some(x0)` のとき、`x0, x1, …` と続く列を返す。`f(x)` が `some` なら次の値になり、`none` なら終わる。
  ##
  ## ```nim
  ## let powers = successors(some(1), x => (if x < 8: some(x * 2) else: none(int)))
  ## doAssert powers.collect == @[1, 2, 4, 8]
  ## ```
  competitionSuccessors(first, lam(f, T))

proc competitionWindows[E](a: ViewIter[E]; k: int): WindowsIter[E, ViewIter[E]] {.inline.} =
  ## `windows` の本体。
  doAssert k > 0, "windows の長さは 1 以上"
  WindowsIter[E, ViewIter[E]](a: a, k: k)

proc competitionChunks[E](a: ViewIter[E]; k: int): ChunksIter[E, ViewIter[E]] {.inline.} =
  ## `chunks` の本体。
  doAssert k > 0, "chunks の長さは 1 以上"
  ChunksIter[E, ViewIter[E]](a: a, k: k)

template competitionSlices(a, k, make: untyped): untyped =
  when competitionIsOpenArray(a) or competitionIsStatic(a) or compiles(addr a): make(competitionViewOf(a), k)
  else:
    block:
      let owner = competitionHold(a)
      competitionHeld(owner, make(competitionViewOf(owner[]), k))

template windows*[E](a: openArray[E]; k: int): untyped =
  ## 長さ `k` の連続する区間 `a[i ..< i + k]` を、`i = 0, 1, …` の順に返す。`k` が `a` の長さを超えるなら空。`k <= 0` は `Defect`。
  ##
  ## 区間 `w` は読み取り専用のビューで、`w[i]`・`w.len`・`w.sum` などを使える。`a` が一時的な値のときは、イテレータがある間だけ使える。
  ##
  ## ```nim
  ## doAssert @[3, 1, 4].windows(2).map(w => w[1] - w[0]).collect == @[-2, 3]
  ## ```
  competitionSlices(a, k, competitionWindows)

template windows*[E](a: ViewIter[E]; k: int): untyped =
  ## 区間の中の、長さ `k` の連続する区間を順に返す。`k <= 0` は `Defect`。
  competitionWindows(a, k)

template chunks*[E](a: openArray[E]; k: int): untyped =
  ## `a` を先頭から長さ `k` ごとに区切った区間を順に返す。最後の区間は短いことがある。`k <= 0` は `Defect`。
  ##
  ## 区間は読み取り専用のビュー。`a` が一時的な値のときは、イテレータがある間だけ使える。
  ##
  ## ```nim
  ## doAssert @[3, 1, 4].chunks(2).map(w => w.sum).collect == @[4, 4]
  ## ```
  competitionSlices(a, k, competitionChunks)

template chunks*[E](a: ViewIter[E]; k: int): untyped =
  ## 区間を、さらに先頭から長さ `k` ごとに区切って返す。`k <= 0` は `Defect`。
  competitionChunks(a, k)

template competitionMake(it: Iter; f: untyped; make: untyped): untyped =
  block:
    let i = it
    make(i, lam(f, IterItem(typeof(i))))

proc competitionCopy[T](x: T): T {.inline.} =
  ## 複製する。
  x

template competitionInit(x: typed): untyped =
  when not supportsCopyMem(typeof(x)) and compiles(addr x): competitionCopy(x)
  else: x

proc competitionMap[I, F](it: sink I; f: sink F): MapIter[I, F, F.U] {.inline.} =
  ## `map` の本体。
  MapIter[I, F, F.U](it: it, f: f)

template map*(it: Iter; f: untyped): untyped =
  ## 各要素を `f` で変えた列 `f(x0), f(x1), …` を返す。
  competitionMake(it, f, competitionMap)

proc competitionFilter[I, F](it: sink I; f: sink F): auto {.inline.} =
  ## `filter` の本体。
  FilterIter[I, F, IterItem(I)](it: it, f: f)

template filter*(it: Iter; f: untyped): untyped =
  ## `f(x)` が真の要素だけを、元の順に並べた列を返す。
  competitionMake(it, f, competitionFilter)

proc competitionFilterMap[I, F](it: sink I; f: sink F): auto {.inline.} =
  ## `filterMap` の本体。
  FilterMapIter[I, F, typeof(competitionArgOf(F.U).get)](it: it, f: f)

template filterMap*(it: Iter; f: untyped): untyped =
  ## `f(x)` が `some(y)` のときの `y` だけを、元の順に並べた列を返す。
  competitionMake(it, f, competitionFilterMap)

proc competitionMapWhile[I, F](it: sink I; f: sink F): auto {.inline.} =
  ## `mapWhile` の本体。
  MapWhileIter[I, F, typeof(competitionArgOf(F.U).get)](it: it, f: f)

template mapWhile*(it: Iter; f: untyped): untyped =
  ## `f(x)` が `some(y)` の間の `y` を並べた列を返す。初めて `none` になったら終わる。
  competitionMake(it, f, competitionMapWhile)

proc competitionTakeWhile[I, F](it: sink I; f: sink F): auto {.inline.} =
  ## `takeWhile` の本体。
  TakeWhileIter[I, F, IterItem(I)](it: it, f: f)

template takeWhile*(it: Iter; f: untyped): untyped =
  ## 先頭から、`f(x)` が初めて偽になる直前までの列を返す。
  competitionMake(it, f, competitionTakeWhile)

proc competitionSkipWhile[I, F](it: sink I; f: sink F): auto {.inline.} =
  ## `skipWhile` の本体。
  SkipWhileIter[I, F, IterItem(I)](it: it, f: f)

template skipWhile*(it: Iter; f: untyped): untyped =
  ## `f(x)` が初めて偽になる要素から最後までの列を返す。その後の要素は、`f` が真でも残る。
  competitionMake(it, f, competitionSkipWhile)

proc competitionInspect[I, F](it: sink I; f: sink F): auto {.inline.} =
  ## `inspect` の本体。
  InspectIter[I, F, IterItem(I)](it: it, f: f)

template inspect*(it: Iter; f: untyped): untyped =
  ## 元と同じ列を返す。要素を取り出すたびに `f(x)` を呼ぶ。途中の値を調べるのに使う。
  block:
    let i = it
    competitionInspect(i, lamVoid(f, IterItem(typeof(i))))

proc competitionScan[I, S, F](it: sink I; st: sink S; f: sink F): auto {.inline.} =
  ## `scan` の本体。
  ScanIter[I, S, F, typeof(competitionArgOf(F.U).get)](it: it, st: st, f: f)

template scan*(it: Iter; init: typed; f: untyped): untyped =
  ## 状態 `st` を `init` で始め、要素ごとに `f(st, x)` を呼び、`some(y)` の間の `y` を並べた列を返す。`none` になったら終わる。`f` は `st` を書き換えられる。
  ##
  ## ```nim
  ## let sums = @[1, 2, 3].iter.scan(0, (st, x) => (st += x; some(st)))
  ## doAssert sums.collect == @[1, 3, 6]
  ## ```
  block:
    let i = it
    let st = competitionInit(init)
    competitionScan(i, st, lam(f, var typeof(st), IterItem(typeof(i))))

template competitionFlatBox(I: typedesc): typedesc =
  when competitionIsSmall(IterItem(I)) and iterLends(I): tuple[]
  elif iterLends(I): ref CompetitionByVal[IterItem(I)]
  else: ref CompetitionByOwn[IterItem(I)]

proc competitionFlat[I, F](it: sink I; f: sink F): auto {.inline.} =
  ## `flatMap`・`flatten` の本体。
  type J = typeof(competitionOpen(f, competitionArgOf(IterItem(I)), I))
  FlatIter[I, F, J, competitionFlatBox(I), IterItem(J)](it: it, f: f)

template flatMap*(it: Iter; f: untyped): untyped =
  ## 列 `f(x0), f(x1), …` をすべてつなげた列を返す。`f` は、`seq` や範囲など `iter` を呼べる値を返す。
  ##
  ## ```nim
  ## doAssert (1 .. 3).iter.flatMap(x => (0 ..< x)).collect == @[0, 0, 1, 0, 1, 2]
  ## ```
  competitionMake(it, f, competitionFlat)

template flatten*(it: Iter): untyped =
  ## 要素である列をすべてつなげた列を返す。`@[@[1], @[2, 3]].iter.flatten` は `1, 2, 3`。
  competitionFlat(it, FlattenFn())

proc enumerate*[I: Iter](it: sink I): auto {.inline.} =
  ## 各要素に 0 始まりの番号を付けた組 `(0, x0), (1, x1), …` の列を返す。`for (i, x) in it.enumerate` と使える。
  EnumerateIter[I, (int, IterItem(I))](it: it)

proc competitionZip[A, B](a: sink A; b: sink B): auto {.inline.} =
  ## `zip` の本体。
  ZipIter[A, B, (IterItem(A), IterItem(B))](a: a, b: b)

template zip*(a: Iter; b: untyped): untyped =
  ## 同じ位置の要素を組にした列 `(a0, b0), (a1, b1), …` を返す。短いほうで終わる。`b` は `iter` を呼べる値。
  mixin iter
  competitionZip(a, iter(b))

proc competitionChain[A, B](a: sink A; b: sink B): auto {.inline.} =
  ## `chain` の本体。
  when IterItem(A) isnot IterItem(B): {.error: "chain は、要素の型が同じ列だけをつなげる".}
  ChainIter[A, B, IterItem(A)](a: a, b: b)

template chain*(a: Iter; b: untyped): untyped =
  ## `a` の要素をすべて並べた後に、`b` の要素を並べた列を返す。`b` は `iter` を呼べる値で、要素の型は `a` と同じ。
  mixin iter
  competitionChain(a, iter(b))

proc rev*[I: Iter](it: sink I): auto {.inline.} =
  ## 逆順の列を返す。範囲や `seq` と、それに `map`・`filter` などをつなげたもので使える。後ろから取り出せない列ではコンパイルエラーになる。
  when iterReversible(I): RevIter[I, IterItem(I)](it: it)
  else: {.error: "rev は、後ろから取り出せるイテレータにだけ使える".}

proc take*[I: Iter](it: sink I; n: int): auto {.inline.} =
  ## 先頭の `n` 個までの列を返す。足りなければ、あるだけ返す。`n < 0` は `Defect`。
  doAssert n >= 0, "take の個数は 0 以上"
  when I is RangeIter:
    if n > 0 and it.i <= it.e and cast[uint64](it.e) - cast[uint64](it.i) >= uint64(n):
      var short = it
      short.e = cast[typeof(it.e)](cast[uint64](it.i) + uint64(n) - 1)
      return TakeIter[I, IterItem(I)](it: short, n: n)
  TakeIter[I, IterItem(I)](it: it, n: n)

proc skip*[I: Iter](it: sink I; n: int): auto {.inline.} =
  ## 先頭の `n` 個を除いた列を返す。足りなければ空。`n < 0` は `Defect`。範囲や `seq` では `O(1)` で飛ばす。
  doAssert n >= 0, "skip の個数は 0 以上"
  when I is RangeIter:
    var rest = it
    discard rest.iterSkip(n)
    rest
  else: SkipIter[I, IterItem(I)](it: it, n: n)

proc stepBy*[I: Iter](it: sink I; k: int): auto {.inline.} =
  ## `k` 個ごとの要素 `x[0], x[k], x[2k], …` の列を返す。`k <= 0` は `Defect`。
  doAssert k > 0, "stepBy の幅は 1 以上"
  StepIter[I, IterItem(I)](it: it, k: k)

proc peekable*[I: Iter](it: sink I): auto {.inline.} =
  ## 元と同じ列を返す。`peek`（進めずに次を見る）と `nextIf`（条件を満たすときだけ進む）を使えるようになる。`var` で受ける。
  when iterLends(I): PeekIter[I, CompetitionByVal[IterItem(I)], IterItem(I)](it: it)
  else: PeekIter[I, CompetitionByOwn[IterItem(I)], IterItem(I)](it: it)

proc cycle*[I: Iter](it: sink I): auto {.inline.} =
  ## 列を終わらずにくり返す列を返す。元の列が空なら空。
  CycleIter[I, IterItem(I)](orig: it, it: it)

template competitionGive*(X: typedesc; x: untyped): untyped =
  ## `X` から取り出した要素を渡す。貸したものは複製し、そうでなければ移動する。
  when iterLends(X): x
  else: move(x)

template competitionDrain*(it, x, body: untyped): untyped =
  ## 残りの要素を順に `x` として `body` を実行する。
  mixin iterPull, iterEach
  when iterLends(typeof(it)):
    for x in it.iterEach: body
  else:
    block:
      var c = it
      var x: IterItem(typeof(it))
      while c.iterPull(x): body

proc next*[X: BuiltinIter](it: var X): Option[IterItem(X)] {.inline.} =
  ## 次の要素を `some` で返し、変数 `it` を 1 つ進める。残っていなければ `none`。`it` は `var` の変数。
  mixin iterPull
  competitionSlot(o, X)
  if it.iterPull(o): result = some(competitionGive(X, o))

proc first*[X: Iter](it: X): Option[IterItem(X)] {.inline.} =
  ## 最初の要素を `some` で返す。空なら `none`。`it` は進まない。
  mixin next
  var c = it
  next(c)

proc peek*[I, V, T](it: var PeekIter[I, V, T]): Option[T] {.inline.} =
  ## 次の要素を、`it` を進めずに `some` で返す。残っていなければ `none`。
  it.competitionPeek
  if it.has: result = some(it.v.v)

proc competitionNextIf[I, V, T, F](it: var PeekIter[I, V, T]; f: F): Option[T] {.inline.} =
  ## `nextIf` の本体。
  it.competitionPeek
  if it.has and f.call(it.v.v): result = next(it)

template nextIf*[I, V, T](it: var PeekIter[I, V, T]; f: untyped): untyped =
  ## 次の要素 `x` があり `f(x)` が真なら、`some(x)` を返して `it` を 1 つ進める。そうでなければ `none` を返し、進めない。
  competitionNextIf(it, lam(f, T))

proc collect*[X: Iter](it: X): seq[IterItem(X)] {.inline.} =
  ## 要素を順に並べた `seq` を返す。
  when iterSized(X): result = newSeqOfCap[IterItem(X)](iterLen(it))
  competitionDrain(it, x): result.add competitionGive(X, x)

proc collect*[X: Iter](it: X; C: typedesc[seq]): seq[IterItem(X)] {.inline.} =
  ## 要素を順に並べた `seq` を返す。`it.collect` と同じ。
  collect(it)

proc collect*[X: Iter](it: X; C: typedesc[string]): string {.inline.} =
  ## 文字か文字列の要素を、順につなげた文字列を返す。
  when iterSized(X) and IterItem(X) is char: result = newStringOfCap(iterLen(it))
  competitionDrain(it, x): result.add x

proc collect*[X: Iter](it: X; C: typedesc[HashSet]): HashSet[IterItem(X)] {.inline.} =
  ## 要素の集合を `HashSet` で返す。`import std/sets` が要る。
  mixin hash
  result = initHashSet[IterItem(X)](when iterSized(X): iterLen(it) else: 64)
  competitionDrain(it, x): result.incl competitionGive(X, x)

proc collect*[X: Iter](it: X; C: typedesc[Table]): auto {.inline.} =
  ## 組 `(キー, 値)` を集めた `Table` を返す。同じキーでは後の値が残る。`import std/tables` が要る。
  mixin hash
  type T = IterItem(X)
  var t = initTable[typeof(competitionArgOf(T)[0]), typeof(competitionArgOf(T)[1])](
    when iterSized(X): iterLen(it) else: 32)
  competitionDrain(it, x): t[competitionGive(X, x[0])] = competitionGive(X, x[1])
  t

proc collect*[X: Iter](it: X; C: typedesc[Deque]): Deque[IterItem(X)] {.inline.} =
  ## 要素を順に並べた `Deque` を返す。`import std/deques` が要る。
  result = initDeque[IterItem(X)](when iterSized(X): iterLen(it) else: 4)
  competitionDrain(it, x): result.addLast competitionGive(X, x)

proc sum*[X: Iter](it: X): IterItem(X) {.inline.} =
  ## 要素の総和を返す。空なら `zero(T)`（数では 0）。
  mixin zero, iterEach, `+`
  result = zero(IterItem(X))
  for x in it.iterEach: result = result + x

proc product*[X: Iter](it: X): IterItem(X) {.inline.} =
  ## 要素の総積を返す。空なら `one(T)`（数では 1）。
  mixin one, iterEach, `*`
  result = one(IterItem(X))
  for x in it.iterEach: result = result * x

proc count*[X: Iter](it: X): int {.inline.} =
  ## 要素の個数を返す。最後まで回して数える。
  mixin iterEach
  for x in it.iterEach: inc result

template competitionBest(name, X: untyped) =
  when competitionStays(X):
    var name {.cursor, noinit.}: IterItem(X)
  else:
    var name: IterItem(X)

template competitionKeep(X, y, x: untyped) =
  when competitionStays(X): y.competitionLend(x)
  else: y = competitionGive(X, x)

template competitionKept(X, y: untyped): untyped =
  when competitionStays(X): y
  else: move(y)

template competitionPick(it, x, y, better: untyped): untyped =
  block:
    type X = typeof(it)
    competitionBest(y, X)
    var has = false
    competitionDrain(it, x):
      if not has or better:
        competitionKeep(X, y, x)
        has = true
    if has: some(competitionKept(X, y)) else: none(IterItem(X))

proc min*[X: Iter](it: X): Option[IterItem(X)] {.inline.} =
  ## 最小の要素を `some` で返す。同じ値なら最初のもの。空なら `none`。
  mixin `<`
  competitionPick(it, x, y, x < y)

proc max*[X: Iter](it: X): Option[IterItem(X)] {.inline.} =
  ## 最大の要素を `some` で返す。同じ値なら最後のもの。空なら `none`。
  mixin `<`
  competitionPick(it, x, y, not (x < y))

proc competitionMinBy[X, F](it: X; f: F): Option[IterItem(X)] {.inline.} =
  ## `minBy` の本体。
  competitionPick(it, x, y, f.call(y, x) > 0)

template minBy*(it: Iter; f: untyped): untyped =
  ## 比較関数 `f` で最小の要素を `some` で返す。`it.minBy((a, b) => cmp(a[1], b[1]))` のように書く。同じなら最初のもの。空なら `none`。
  block:
    let i = it
    competitionMinBy(i, lam(f, IterItem(typeof(i)), IterItem(typeof(i))))

proc competitionMaxBy[X, F](it: X; f: F): Option[IterItem(X)] {.inline.} =
  ## `maxBy` の本体。
  competitionPick(it, x, y, f.call(y, x) <= 0)

template maxBy*(it: Iter; f: untyped): untyped =
  ## 比較関数 `f` で最大の要素を `some` で返す。`it.maxBy((a, b) => cmp(a[1], b[1]))` のように書く。同じなら最後のもの。空なら `none`。
  block:
    let i = it
    competitionMaxBy(i, lam(f, IterItem(typeof(i)), IterItem(typeof(i))))

template competitionPickKey(it, f, k, best, better: untyped): untyped =
  block:
    type X = typeof(it)
    competitionBest(y, X)
    var best: typeof(f).U
    var has = false
    competitionDrain(it, x):
      var k = f.call(x)
      if not has or better:
        competitionKeep(X, y, x)
        best = move(k)
        has = true
    if has: some(competitionKept(X, y)) else: none(IterItem(X))

proc competitionMinByKey[X, F](it: X; f: F): Option[IterItem(X)] {.inline.} =
  ## `minByKey` の本体。
  mixin `<`
  competitionPickKey(it, f, k, best, k < best)

template minByKey*(it: Iter; f: untyped): untyped =
  ## `f(x)` が最小になる要素 `x` を `some` で返す。同じなら最初のもの。空なら `none`。`f` は要素ごとに 1 回呼ぶ。
  competitionMake(it, f, competitionMinByKey)

proc competitionMaxByKey[X, F](it: X; f: F): Option[IterItem(X)] {.inline.} =
  ## `maxByKey` の本体。
  mixin `<`
  competitionPickKey(it, f, k, best, not (k < best))

template maxByKey*(it: Iter; f: untyped): untyped =
  ## `f(x)` が最大になる要素 `x` を `some` で返す。同じなら最後のもの。空なら `none`。`f` は要素ごとに 1 回呼ぶ。
  competitionMake(it, f, competitionMaxByKey)

proc competitionFold[X, A, F](it: X; init: sink A; f: F): A {.inline.} =
  ## `fold` の本体。
  mixin iterEach
  result = init
  for x in it.iterEach:
    when supportsCopyMem(A): result = f.call(result, x)
    else:
      var next = f.call(move(result), x)
      result = move(next)

template fold*(it: Iter; init: typed; f: untyped): untyped =
  ## `acc = init` から始め、各要素について順に `acc = f(acc, x)` とした、最後の `acc` を返す。空なら `init`。
  ##
  ## ```nim
  ## doAssert @[1, 2, 3].iter.fold(0, (acc, x) => acc * 10 + x) == 123
  ## ```
  block:
    let i = it
    let a = competitionInit(init)
    competitionFold(i, a, lam(f, sink typeof(a), IterItem(typeof(i))))

proc competitionTryFold[X, A, F](it: X; init: sink A; f: F): Option[A] {.inline.} =
  ## `tryFold` の本体。
  mixin iterEach
  var acc = init
  for x in it.iterEach:
    var r = when supportsCopyMem(A): f.call(acc, x) else: f.call(move(acc), x)
    if r.isNone: return none(A)
    acc = move(r.get)
  some(move(acc))

template tryFold*(it: Iter; init: typed; f: untyped): untyped =
  ## `fold` と同じだが、`f(acc, x)` は `Option` を返す。`none` が返ったら打ち切って `none` を返し、最後まで進めば `some(acc)` を返す。空なら `some(init)`。
  block:
    let i = it
    let a = competitionInit(init)
    competitionTryFold(i, a, lam(f, sink typeof(a), IterItem(typeof(i))))

proc competitionReduce[X, F](it: X; f: F): Option[IterItem(X)] {.inline.} =
  ## `reduce` の本体。
  mixin iterPull
  type T = IterItem(X)
  var c = it
  var acc: T
  if not competitionPullTo(false, c, acc): return none(T)
  some(competitionFold(c, acc, f))

template reduce*(it: Iter; f: untyped): untyped =
  ## 最初の要素を `acc` として、残りの各要素について順に `acc = f(acc, x)` とした、最後の `acc` を `some` で返す。空なら `none`。
  block:
    let i = it
    competitionReduce(i, lam(f, sink IterItem(typeof(i)), IterItem(typeof(i))))

proc competitionForEach[X, F](it: X; f: F) {.inline.} =
  ## `forEach` の本体。
  mixin iterEach
  for x in it.iterEach: f.call(x)

template forEach*(it: Iter; f: untyped): untyped =
  ## 各要素について、順に `f(x)` を実行する。戻り値はない。
  block:
    let i = it
    competitionForEach(i, lamVoid(f, IterItem(typeof(i))))

proc competitionAll[X, F](it: X; f: F): bool {.inline.} =
  ## `all` の本体。
  mixin iterEach
  for x in it.iterEach:
    if not f.call(x): return false
  true

template all*(it: Iter; f: untyped): untyped =
  ## すべての要素で `f(x)` が真かを返す。空なら `true`。偽の要素が見つかれば、残りは調べない。
  competitionMake(it, f, competitionAll)

proc competitionAny[X, F](it: X; f: F): bool {.inline.} =
  ## `any` の本体。
  mixin iterEach
  for x in it.iterEach:
    if f.call(x): return true
  false

template any*(it: Iter; f: untyped): untyped =
  ## `f(x)` が真になる要素があるかを返す。空なら `false`。見つかれば、残りは調べない。
  competitionMake(it, f, competitionAny)

proc competitionFind[X, F](it: X; f: F): Option[IterItem(X)] {.inline.} =
  ## `find` の本体。
  competitionDrain(it, x):
    if f.call(x): return some(competitionGive(X, x))

template find*(it: Iter; f: untyped): untyped =
  ## `f(x)` が真になる最初の要素を `some` で返す。なければ `none`。見つかれば、残りは調べない。
  competitionMake(it, f, competitionFind)

proc competitionFindMap[X, F](it: X; f: F): F.U {.inline.} =
  ## `findMap` の本体。
  mixin iterEach
  for x in it.iterEach:
    var r = f.call(x)
    if r.isSome: return r

template findMap*(it: Iter; f: untyped): untyped =
  ## `f(x)` が初めて `some` になったとき、その結果を返す。なければ `none`。見つかれば、残りは調べない。
  competitionMake(it, f, competitionFindMap)

proc competitionPosition[X, F](it: X; f: F): Option[int] {.inline.} =
  ## `position` の本体。
  mixin iterEach
  var i = 0
  for x in it.iterEach:
    if f.call(x): return some(i)
    inc i

template position*(it: Iter; f: untyped): untyped =
  ## `f(x)` が真になる最初の要素の番号（0 始まり）を `some` で返す。なければ `none`。見つかれば、残りは調べない。
  competitionMake(it, f, competitionPosition)

proc last*[X: Iter](it: X): Option[IterItem(X)] {.inline.} =
  ## 最後の要素を `some` で返す。空なら `none`。
  competitionPick(it, x, y, true)

proc nth*[X: Iter](it: X; n: int): Option[IterItem(X)] {.inline.} =
  ## 0 から数えて `n` 番目の要素を `some` で返す。なければ `none`。`n < 0` は `Defect`。`it` は進まない。
  ##
  ## 範囲や `seq` に直接使えば `O(1)`。`filter` などの後では、元の列から調べた要素の個数に比例する。
  doAssert n >= 0, "nth の番号は 0 以上"
  mixin next
  var c = it
  if c.iterSkip(n): result = next(c)

proc competitionPartition[X, F](it: X; f: F): (seq[IterItem(X)], seq[IterItem(X)]) {.inline.} =
  ## `partition` の本体。
  competitionDrain(it, x):
    if f.call(x): result[0].add competitionGive(X, x)
    else: result[1].add competitionGive(X, x)

template partition*(it: Iter; f: untyped): untyped =
  ## `f(x)` が真の要素の `seq` と、偽の要素の `seq` の組を返す。どちらも元の順に並ぶ。
  competitionMake(it, f, competitionPartition)

proc unzip*[X: Iter](it: X): auto {.inline.} =
  ## 組 `(y, z)` の列から、`y` を並べた `seq` と `z` を並べた `seq` の組を返す。
  type T = IterItem(X)
  var a: seq[typeof(competitionArgOf(T)[0])]
  var b: seq[typeof(competitionArgOf(T)[1])]
  competitionDrain(it, x):
    a.add competitionGive(X, x[0])
    b.add competitionGive(X, x[1])
  (a, b)
