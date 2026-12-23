## グラフのテストが共用する乱数・愚直解・計時。
import competition
import std/[algorithm, monotimes, times]

type
  Rng* = object
    state*: uint64
  Arc* = (int, int, uint8)
    ## 辺 `(u, v, 重み)`。

template check*(cond: untyped) =
  ## 失敗したら式を表示する `doAssert`。
  doAssert cond, astToStr(cond)

when defined(useMalloc):
  proc lsanDisable() {.importc: "__lsan_disable", cdecl.}
  proc lsanEnable() {.importc: "__lsan_enable", cdecl.}
else:
  proc lsanDisable() = discard
  proc lsanEnable() = discard

template raises*(body: untyped): bool =
  ## `body` が `Defect` を送出するか。
  ##
  ## Nim は、例外で抜けた手続きの `result` を解放しない。`run.nim asan`（`-d:useMalloc`）では、この中の割り当てを漏れの検査から外す。
  block:
    var raised = false
    lsanDisable()
    try: discard body
    except Defect: raised = true
    lsanEnable()
    raised

proc nextWord*(r: var Rng): uint64 =
  ## xorshift。Rust 版のテストと同じ列を返す。
  r.state = r.state xor (r.state shl 13)
  r.state = r.state xor (r.state shr 7)
  r.state = r.state xor (r.state shl 17)
  r.state

proc next*(r: var Rng; bound: int): int =
  ## `0 ..< bound` の値。
  int(r.nextWord mod uint64(bound))

proc arcs*(r: var Rng; n, m, weights: int): seq[Arc] =
  ## 重みが `0 ..< weights` の辺を `m` 本作る。
  for _ in 0 ..< m:
    let u = r.next(n)
    let v = r.next(n)
    result.add (u, v, uint8(r.next(weights)))

proc isSorted*(ds: seq[Option[int]]): bool =
  ## `none` を含まず、広義単調増加か。
  for d in ds:
    if d.isNone: return false
  for i in 1 ..< ds.len:
    if ds[i - 1].get > ds[i].get: return false
  true

proc bellmanFord*(n: int; edges: seq[Arc]; directed: bool; sources: seq[int]; weighted = true): seq[Option[int]] =
  ## 辺のリストを変化がなくなるまで緩和する愚直解。`weighted` でなければ重みを 1 とする。
  result = newSeq[Option[int]](n)
  for s in sources: result[s] = some(0)
  proc relax(d: var seq[Option[int]]; u, v, w: int): bool =
    if d[u].isSome and (d[v].isNone or d[u].get + w < d[v].get):
      d[v] = some(d[u].get + w)
      result = true
  var changed = true
  while changed:
    changed = false
    for (u, v, w) in edges:
      let w = if weighted: int(w) else: 1
      if result.relax(u, v, w): changed = true
      if not directed and result.relax(v, u, w): changed = true

proc graphOf*[E](n: int; edges: seq[E]; directed: bool): auto =
  ## 有向か無向のグラフ。
  if directed: Graph.directed(n, edges)
  else: Graph.undirected(n, edges)

template timed*(label: string; limit: int; body: untyped): untyped =
  ## `body` の時間を表示し、release では `limit` 秒以内、それ以外では 60 秒以内に終わることを確かめる。
  ##
  ## 実行環境は Linux x86_64、Intel Core Ultra 7 155H、Nim 2.2.4、GCC 15 を想定する。
  block:
    let start = getMonoTime()
    let value = body
    let elapsed = getMonoTime() - start
    echo label, ": ", elapsed.inMicroseconds.float / 1000, " ms"
    doAssert elapsed <= initDuration(seconds = when defined(release): limit else: 60), label
    value

proc isSimplePath*[W](g: Graph[W]; path, sources: seq[int]; target: int; cost: int; weighted: bool): bool =
  ## 始点から `target` への、同じ頂点を通らない `cost` の経路か。
  if path.len == 0 or path[0] notin sources or path[^1] != target: return false
  if target in sources and path != @[target]: return false
  let order = path.sorted
  for i in 1 ..< order.len:
    if order[i - 1] == order[i]: return false
  var total = 0
  for i in 1 ..< path.len:
    var best = none(int)
    for e in g.edges(path[i - 1]):
      let w = when W is Unit: 1 else: (if weighted: int(e.weight) else: 1)
      if e.to == path[i] and (best.isNone or w < best.get): best = some(w)
    if best.isNone: return false
    total += best.get
  total == cost
