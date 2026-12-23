type UnionFind* = object
  ## `0 ..< n` の要素を併合し、同じ集合に属するかを判定する。メモリ使用量は `O(n)`。
  parent: seq[int]
  size: seq[int]

proc initUnionFind*(n: int): UnionFind =
  ## `n` 個の要素をそれぞれ単独の集合として初期化する。`O(n)`。
  ##
  ## `n = 0` なら要素を持たない。負なら `Defect`。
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
  ## `a` と `b` の集合を併合する。同じ集合なら連結関係は変わらない。償却 `O(α(n))`。
  ##
  ## `a` か `b` が `0 ..< n` の範囲外なら `Defect`。
  var a = uf.competitionRoot(a)
  var b = uf.competitionRoot(b)
  if a == b: return
  if uf.size[a] < uf.size[b]: swap(a, b)
  uf.parent[b] = a
  uf.size[a] += uf.size[b]

proc same*(uf: var UnionFind; a, b: int): bool =
  ## `a` と `b` が同じ集合に属するかを返す。経路圧縮のために `var` で受ける。償却 `O(α(n))`。
  ##
  ## `a` か `b` が `0 ..< n` の範囲外なら `Defect`。
  uf.competitionRoot(a) == uf.competitionRoot(b)
