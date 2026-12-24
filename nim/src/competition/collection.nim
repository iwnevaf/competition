import std/options
import std/sets
import std/tables
import competition/lambda
import competition/lazy_iterator

proc isEmpty*[T](a: openArray[T]): bool {.inline.} =
  ## 要素がないかを返す。`O(1)`。
  a.len == 0

proc isEmpty*[K, V](t: Table[K, V]): bool {.inline.} =
  ## 登録したキーがないかを返す。`O(1)`。
  t.len == 0

proc isEmpty*[K](s: HashSet[K]): bool {.inline.} =
  ## 要素がないかを返す。`O(1)`。
  s.len == 0

proc hasKey*[T](a: openArray[T]; i: int): bool {.inline.} =
  ## 添字 `i` が範囲内かを返す。要素の値を探す `contains` とは違う。`O(1)`。
  i >= 0 and i < a.len

proc hasKey*[K](s: HashSet[K]; key: K): bool {.inline.} =
  ## `key` が含まれるかを返す。期待 `O(1)`。
  mixin hash, `==`
  s.contains(key)

proc lookup*[T](a: openArray[T]; i: int): Option[T] {.inline.} =
  ## `a[i]` の複製を `some` で返す。範囲外なら `none`。`O(1)`。
  if i >= 0 and i < a.len: result = some(a[i])

proc lookup*[K, V](t: Table[K, V]; key: K): Option[V] {.inline.} =
  ## `key` の値の複製を `some` で返す。なければ `none`。期待 `O(1)`。
  mixin hash, `==`
  if t.hasKey(key): result = some(t[key])

proc lookup*[K](s: HashSet[K]; key: K): Option[bool] {.inline.} =
  ## 含まれるなら `some(true)`、なければ `none`。期待 `O(1)`。
  mixin hash, `==`
  if s.contains(key): result = some(true)

template entries*[T](a: seq[T]): untyped =
  ## `(添字, 要素)` を添字の昇順に返す。全体で `O(n)`。走査し終えるまで、長さを変えない。
  iter(a).enumerate

template entries*[N, T](a: array[N, T]): untyped =
  ## `(0 からの番号, 要素)` を順に返す。全体で `O(n)`。
  iter(a).enumerate

template entries*[T](a: openArray[T]): untyped =
  ## `(添字, 要素)` を添字の昇順に返す。全体で `O(n)`。走査し終えるまで、長さを変えない。
  iter(a).enumerate

template entries*[K, V](t: Table[K, V]): untyped =
  ## `(キー, 値)` を順不同で返す。全体で、確保している容量に比例する時間がかかる。走査し終えるまで、追加・削除・`clear` をしない。
  iter(t)

template entries*[K](s: HashSet[K]): untyped =
  ## `(要素, true)` を順不同で返す。全体で、確保している容量に比例する時間がかかる。走査し終えるまで、追加・削除・`clear` をしない。
  iter(s).map(x => (x, true))

proc set*[T](a: var openArray[T]; i: int; val: sink T) {.inline.} =
  ## `a[i]` を `val` にする。範囲外なら `Defect`。`O(1)`。
  a[i] = val

proc set*[K, V](t: var Table[K, V]; key: sink K; val: sink V) {.inline.} =
  ## `key` の値を `val` にする。登録済みのキー本体は残す。期待償却 `O(1)`。
  mixin hash, `==`
  t[key] = val

proc set*[K](s: var HashSet[K]; key: sink K; val: bool) {.inline.} =
  ## `val` が真なら `key` を加え、偽なら消す。期待償却 `O(1)`。
  mixin hash, `==`
  if val: s.incl key
  else: s.excl key

proc addAt*[T](a: var openArray[T]; i: int; delta: sink T) {.inline.} =
  ## `a[i]` に `+=` で `delta` を足す。範囲外なら `Defect`。`O(1)`。
  mixin `+=`
  a[i] += delta

proc addAt*[K, V](t: var Table[K, V]; key: sink K; delta: sink V) {.inline.} =
  ## `key` の値に `+=` で `delta` を足す。なければ `delta` を登録する。期待償却 `O(1)`。
  mixin `+=`, hash, `==`
  t.withValue(key, p): p[] += delta
  do: t[key] = delta

proc chminAt*[T](a: var openArray[T]; i: int; val: sink T): bool {.inline, discardable.} =
  ## `val` が `a[i]` より小さければ置き換えて `true`。範囲外なら `Defect`。`O(1)`。
  mixin `<`
  result = val < a[i]
  if result: a[i] = val

proc chmaxAt*[T](a: var openArray[T]; i: int; val: sink T): bool {.inline, discardable.} =
  ## `val` が `a[i]` より大きければ置き換えて `true`。範囲外なら `Defect`。`O(1)`。
  mixin `<`
  result = a[i] < val
  if result: a[i] = val

proc chminAt*[K, V](t: var Table[K, V]; key: sink K; val: sink V): bool {.inline, discardable.} =
  ## `val` が `key` の値より小さいか、`key` がなければ `val` にして `true`。期待償却 `O(1)`。
  mixin `<`, hash, `==`
  t.withValue(key, p):
    result = val < p[]
    if result: p[] = val
  do:
    result = true
    t[key] = val

proc chmaxAt*[K, V](t: var Table[K, V]; key: sink K; val: sink V): bool {.inline, discardable.} =
  ## `val` が `key` の値より大きいか、`key` がなければ `val` にして `true`。期待償却 `O(1)`。
  mixin `<`, hash, `==`
  t.withValue(key, p):
    result = p[] < val
    if result: p[] = val
  do:
    result = true
    t[key] = val

proc swap*[T](a: var openArray[T]; i, j: int) {.inline.} =
  ## `a[i]` と `a[j]` を入れ替える。`i == j` でもよい。範囲外なら `Defect`。`O(1)`。
  swap(a[i], a[j])

proc insertIfAbsent*[K, V](t: var Table[K, V]; key: sink K; val: sink V): bool {.inline, discardable.} =
  ## `key` がなければ登録して `true`。あれば何もせず `false`。期待償却 `O(1)`。
  mixin hash, `==`
  not t.hasKeyOrPut(key, val)

proc insertIfAbsent*[K](s: var HashSet[K]; key: sink K; val: bool): bool {.inline, discardable.} =
  ## `val` が真で `key` がなければ加えて `true`。そうでなければ何もせず `false`。期待償却 `O(1)`。
  mixin hash, `==`
  if val: result = not s.containsOrIncl(key)

proc erase*[K, V](t: var Table[K, V]; key: K): Option[V] {.inline, discardable.} =
  ## `key` を消し、消す前の値を返す。なければ `none`。期待 `O(1)`。
  mixin hash, `==`
  var val: V
  if t.pop(key, val): result = some(move(val))

proc erase*[K](s: var HashSet[K]; key: K): Option[bool] {.inline, discardable.} =
  ## `key` を消し、含まれていたら `some(true)` を返す。なければ `none`。期待 `O(1)`。
  mixin hash, `==`
  if not s.missingOrExcl(key): result = some(true)

proc clear*[T](a: var seq[T]) {.inline.} =
  ## 長さを 0 にする。`O(n)`。
  a.setLen(0)

proc insertAt*[T](a: var seq[T]; i: int; val: sink T) =
  ## 位置 `i` に入れ、以降を右にずらす。`0 <= i <= len` でなければ `Defect`。`O(n)`。
  doAssert i >= 0 and i <= a.len, "insertAt の位置が範囲外"
  a.insert(val, i)

proc removeAt*[T](a: var seq[T]; i: int): T {.discardable.} =
  ## `a[i]` を取り除いて返し、以降を左に詰める。範囲外なら `Defect`。`O(n)`。
  doAssert i >= 0 and i < a.len, "removeAt の位置が範囲外"
  result = move(a[i])
  a.delete(i)
