import competition
import std/[importutils, monotimes, random, times]

proc unitesComponents() =
  var uf = initUnionFind(5)
  doAssert uf.same(0, 0)
  doAssert not uf.same(0, 1)
  uf.unite(0, 1)
  uf.unite(2, 3)
  uf.unite(1, 3)
  uf.unite(2, 0)
  uf.unite(4, 4)
  doAssert uf.same(0, 2)
  doAssert uf.same(1, 3)
  doAssert not uf.same(3, 4)
  doAssert uf.same(4, 4)

proc rejectsOutOfRange() =
  var empty = initUnionFind(0)
  doAssertRaises(Defect): discard empty.same(0, 0)
  doAssertRaises(Defect): empty.unite(0, 0)
  doAssertRaises(Defect): discard initUnionFind(-1)
  var uf = initUnionFind(2)
  for i in [-1, 2, high(int), low(int)]:
    doAssertRaises(Defect): discard uf.same(i, 0)
    doAssertRaises(Defect): discard uf.same(0, i)
    doAssertRaises(Defect): uf.unite(i, 0)
    doAssertRaises(Defect): uf.unite(0, i)
    doAssert not uf.same(0, 1)

proc copiesAreIndependent() =
  var a = initUnionFind(3)
  a.unite(0, 1)
  var b = a
  b.unite(1, 2)
  doAssert b.same(0, 2)
  doAssert not a.same(0, 2)
  doAssert a.same(0, 1)

proc relabel(labels: var seq[int]; a, b: int) =
  let (old, now) = (labels[b], labels[a])
  for label in labels.mitems:
    if label == old: label = now

proc matchesLabels(uf: var UnionFind; labels: seq[int]; context: string) =
  for a in 0 ..< labels.len:
    for b in 0 ..< labels.len:
      doAssert uf.same(a, b) == (labels[a] == labels[b]), context & " a=" & $a & " b=" & $b

proc allGraphsUpToFourVertices() =
  for n in 0 .. 4:
    var edges: seq[(int, int)]
    for a in 0 ..< n:
      for b in a + 1 ..< n: edges.add (a, b)
    for mask in 0 ..< 1 shl edges.len:
      var uf = initUnionFind(n)
      var labels = (0 ..< n).iter.collect
      for i, (a, b) in edges:
        if (mask shr i and 1) == 1:
          uf.unite(a, b)
          labels.relabel(a, b)
      uf.matchesLabels(labels, "n=" & $n & " mask=" & $mask)

proc randomUnions() =
  const seed = 150
  var rng = initRand(seed)
  for round in 0 ..< 200:
    let n = rng.rand(1 .. 20)
    var uf = initUnionFind(n)
    var labels = (0 ..< n).iter.collect
    var history: seq[(int, int)]
    for _ in 0 ..< n:
      let (a, b) = (rng.rand(n - 1), rng.rand(n - 1))
      history.add (a, b)
      uf.unite(a, b)
      labels.relabel(a, b)
      uf.matchesLabels(labels, "seed=" & $seed & " n=" & $n & " unions=" & $history)

proc longestChain(uf: UnionFind): int =
  ## 最も深い要素から代表元までの辺の数。木は変えない。
  privateAccess(UnionFind)
  for i in 0 ..< uf.parent.len:
    var (vertex, depth) = (i, 0)
    while uf.parent[vertex] != vertex:
      vertex = uf.parent[vertex]
      inc depth
    result = max(result, depth)

proc unionBySize() =
  ## 小さい木を大きい木に付けるので、どの順に併合しても深さは `log2(n)` 以下になる。
  ## 向きを入れ替えないか、大きさを更新しなければ、1 つ目か 2 つ目の順で深さが `n - 1` になる。
  const n = 1024
  var uf = initUnionFind(n)
  for i in 1 ..< n: uf.unite(i, i - 1)
  doAssert uf.longestChain == 1, $uf.longestChain
  uf = initUnionFind(n)
  for i in 1 ..< n: uf.unite(i - 1, i)
  doAssert uf.longestChain == 1, $uf.longestChain
  uf = initUnionFind(n)
  for i in countdown(n - 2, 0): uf.unite(i, i + 1)
  doAssert uf.longestChain == 1, $uf.longestChain
  var rng = initRand(153)
  for round in 0 ..< 100:
    uf = initUnionFind(n)
    var heads = (0 ..< n).iter.collect
    while heads.len > 1:
      ## 代表元どうしを併合し、経路圧縮が効かない木を作る。
      let i = rng.rand(heads.high)
      let a = heads[i]
      heads.del i
      let j = rng.rand(heads.high)
      uf.unite(a, heads[j])
      privateAccess(UnionFind)
      if uf.parent[heads[j]] != heads[j]: heads[j] = a
    doAssert uf.longestChain <= 10, $(round, uf.longestChain)
  uf = initUnionFind(n)
  for width in [1, 2, 4, 8, 16, 32, 64, 128, 256, 512]:
    for i in countup(0, n - 1, 2 * width): uf.unite(i, i + width)
  doAssert uf.longestChain <= 10, $uf.longestChain

proc pathCompression() =
  ## 深さ 10 の木を作り、調べた経路が短くなることを確かめる。
  const n = 1024
  privateAccess(UnionFind)
  var uf = initUnionFind(n)
  for width in [1, 2, 4, 8, 16, 32, 64, 128, 256, 512]:
    for i in countup(0, n - 1, 2 * width): uf.unite(i, i + width)
  doAssert uf.longestChain == 10, $uf.longestChain
  for _ in 0 ..< 5:
    for i in 0 ..< n: doAssert uf.same(i, 0)
  doAssert uf.longestChain == 1, $uf.longestChain

proc largeInput() =
  ## `run.nim` の release ビルドで 0.03 秒ほど。上限は、並行する処理の負荷を見込んで release で 5 秒、ASan 付きのデバッグビルドで 10 秒。
  const n = 1_000_000
  let start = getMonoTime()
  var uf = initUnionFind(n)
  for width in [1, 2, 4, 8, 16, 32, 64, 128, 256, 512]:
    for i in countup(0, n - width - 1, 2 * width): uf.unite(i, i + width)
  for i in countup(0, n - 1025, 1024): uf.unite(i + 1023, i + 1024)
  for i in 0 ..< n: doAssert uf.same(i, n - 1 - i)
  let elapsed = getMonoTime() - start
  let limit = initDuration(seconds = when defined(release): 5 else: 10)
  doAssert elapsed < limit, $elapsed

unitesComponents()
rejectsOutOfRange()
copiesAreIndependent()
allGraphsUpToFourVertices()
randomUnions()
unionBySize()
pathCompression()
largeInput()
