type UnionFind* = object
  ## `0 ..< n` の要素をグループに分け、グループの併合と、同じグループかの判定を行う。
  ##
  ## `initUnionFind` で作り、`unite` で併合し、`same` で判定する。
  ##
  ## ```nim
  ## var uf = initUnionFind(4)
  ## uf.unite(0, 1)
  ## uf.unite(1, 2)
  ## doAssert uf.same(0, 2)
  ## doAssert not uf.same(0, 3)
  ## ```
  parent: seq[int]
  size: seq[int]

proc initUnionFind*(n: int): UnionFind =
  ## `0 ..< n` の `n` 個の要素が、それぞれ 1 個だけのグループをなす状態で作る。負の `n` は `Defect`。`O(n)`。
  doAssert n >= 0, "要素数が負です"
  result.parent = newSeq[int](n)
  result.size = newSeq[int](n)
  for i in 0 ..< n:
    result.parent[i] = i
    result.size[i] = 1

proc competitionRoot(uf: var UnionFind; vertex: int): int =
  result = vertex
  while uf.parent[result] != result:
    let parent = uf.parent[result]
    uf.parent[result] = uf.parent[parent]
    result = uf.parent[result]

proc unite*(uf: var UnionFind; a, b: int) =
  ## `a` のグループと `b` のグループを 1 つにする。すでに同じなら何も変わらない。償却 `O(α(n))`。
  ##
  ## `a` か `b` が `0 ..< n` の外なら `Defect`。
  var a = uf.competitionRoot(a)
  var b = uf.competitionRoot(b)
  if a == b: return
  if uf.size[a] < uf.size[b]: swap(a, b)
  uf.parent[b] = a
  uf.size[a] += uf.size[b]

proc same*(uf: var UnionFind; a, b: int): bool =
  ## `a` と `b` が同じグループに属するかを返す。償却 `O(α(n))`。
  ##
  ## 内部の木を組み替えるので、`var` で受ける。`a` か `b` が `0 ..< n` の外なら `Defect`。
  uf.competitionRoot(a) == uf.competitionRoot(b)
