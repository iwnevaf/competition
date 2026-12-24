# 深さ優先探索（DFS）

[グラフ](../graph/README.md)を深さ優先でたどり、行きがけ順・帰りがけ順・親・深さを返す。部分木の集約、木 DP、連結成分の列挙、二部グラフの判定を、`for` ループで書ける。再帰しないので、深い木でもスタックがあふれない。

**使い分け:** 最短距離が必要なら [BFS](../bfs/README.md) か [Dijkstra 法](../dijkstra/README.md)を使う。連結かどうかの判定や成分の大きさだけなら [Union Find](../union-find/README.md) が簡単で、辺を加えながらでも使える。

- ソース: [Rust](../../../src/depth_first_search.rs) · [Nim](../../../nim/src/competition/depth_first_search.nim)
- 内部: [正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [DFS の訪問順](../../examples/dfs_order.md) | `dfs` のすべてのフィールド |
| [部分木の大きさ](../../examples/dfs_subtree_size.md) | `postorder`・`parent` |
| [木の最大重み独立集合](../../examples/dfs_independent_set.md) | `postorder`・`parent` |
| [連結成分の列挙](../../examples/dfs_connected_components.md) | `preorder`・`parent` |
| [二部グラフの判定](../../examples/dfs_bipartite.md) | `depth` |
| [木の直径](../../examples/library_checker_tree_diameter.md) | `preorder`・`parent_edge`・`path_to` |
| [8 方向で連結な塊の数](../../examples/grid_components.md) | 盤面での `dfs` |

```rust
use competition::Graph;

// 根 0 の木で、部分木の大きさを求める
let g = Graph::undirected(4, [(0, 1), (1, 2), (0, 3)]);
let t = g.dfs([0]);
assert_eq!(t.preorder, [0, 1, 2, 3]);
assert_eq!(t.postorder, [2, 1, 3, 0]);

let mut size = vec![1; 4];
for &v in &t.postorder {
    if let Some(p) = t.parent[v] {
        size[p] += size[v]; // v の部分木は計算し終えている
    }
}
assert_eq!(size, [4, 2, 1, 1]);
```

```nim
import competition

# 根 0 の木で、部分木の大きさを求める
let g = Graph.undirected(4, [(0, 1), (1, 2), (0, 3)])
let t = g.dfs([0])
doAssert t.preorder == @[0, 1, 2, 3]
doAssert t.postorder == @[2, 1, 3, 0]

var size = @[1, 1, 1, 1]
for v in t.postorder:
  if t.parent[v].isSome:
    size[t.parent[v].get] += size[v] # v の部分木は計算し終えている
doAssert size == @[4, 2, 1, 1]
```

## 入力

グラフ `g` の頂点数を $n$ 、辺の数を $m$ とし、根の候補の列 `roots` を $(r_0, \dots, r_{k-1})$ とする。次の手続きで頂点を訪れる。

1. $r_0, r_1, \dots$ を順に見て、まだ訪れていなければ、それを根として訪れる。
2. 頂点 $u$ を訪れたら、 $u$ から出ていく辺を添字の順に見る。行き先 $v$ をまだ訪れていなければ、 $u$ を $v$ の**親**として、すぐに $v$ を訪れる。 $v$ から戻ったら、 $u$ の次の辺に進む。

親をたどってできる木を **DFS 木**と呼ぶ。根が複数あれば、木も複数できる。

- 単一の根は `[r]`、全頂点を覆うなら、Rust では `0..n`、Nim では `0 ..< n` を渡す。
- `roots` は重複してもよく、空でもよい。Nim で空の列を渡すには `newSeq[int]()` と書く。
- **前提:** 根の候補は $0$ 以上 $n$ 未満。範囲外なら、Rust ではパニックし、Nim では `Defect` になる。

## 探索

| Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|
| `g.dfs(roots)`・`dfs(&g, roots)` | `g.dfs(roots)` | 上の手続きの結果 [`Dfs`](#結果dfs) | 時間 $O(n + m + k)$ 、追加のメモリ $O(n)$ |

- 結果は入力だけで一意に決まる。辺の重みは使わない。
- 自己ループと、訪問済みの頂点への辺は無視する。並行辺では、添字が最も小さい辺を使う。
- 有向グラフでは、辺の向きだけにたどる。

```rust
pub fn dfs(&self, roots: impl IntoIterator<Item = usize>) -> Dfs;
pub fn dfs<W>(g: &Graph<W>, roots: impl IntoIterator<Item = usize>) -> Dfs;  // 自由関数
```

```nim
proc dfs*[W, R](g: Graph[W]; roots: R): Dfs
```

## 結果（Dfs）

| フィールド（Rust ／ Nim） | 値 |
|---|---|
| `preorder` | 訪れた頂点を、訪れた順（行きがけ順）に並べた列 |
| `postorder` | 訪れた頂点を、辺をすべて見終えた順（帰りがけ順）に並べた列 |
| `parent` | 長さ $n$ の列。`parent[v]` は $v$ の親。根と、訪れていない頂点では `None`・`none` |
| `parent_edge` ／ `parentEdge` | 長さ $n$ の列。親から $v$ へ進んだ辺の添字。親がなければ `None`・`none` |
| `depth` | 長さ $n$ の列。`depth[v]` は、DFS 木の根から $v$ までの辺の本数。訪れていなければ `None`・`none` |

| Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|
| `t.path_to(v)` | `t.pathTo(v)` | DFS 木の根から $v$ までの頂点の列（両端を含む）。 $v$ が根なら $(v)$ 、訪れていなければ `None`・`none`。 $v$ が範囲外なら、Rust ではパニックし、Nim では `Defect` になる | $O(\mathrm{depth}[v] + 1)$ |

一般のグラフでは、`depth` と `path_to` は最短とは限らない。木では、根から $v$ への唯一の経路になる。

```rust
pub struct Dfs {
    pub preorder: Vec<usize>,
    pub postorder: Vec<usize>,
    pub parent: Vec<Option<usize>>,
    pub parent_edge: Vec<Option<usize>>,
    pub depth: Vec<Option<usize>>,
}

pub fn path_to(&self, v: usize) -> Option<Vec<usize>>;
```

```nim
type Dfs* = object
  preorder*: seq[int]
  postorder*: seq[int]
  parent*: seq[Option[int]]
  parentEdge*: seq[Option[int]]
  depth*: seq[Option[int]]

proc pathTo*(d: Dfs; v: int): Option[seq[int]]
```

## 順序の使い方

| したいこと | 回し方 |
|---|---|
| 子の結果を親に集める（部分木の大きさ、木 DP） | `postorder` の順に、 $v$ の値を `parent[v]` に加える |
| 親の結果を子に配る（根からの距離など） | `preorder` の順に、`parent[v]` の値から $v$ の値を作る |
| 連結成分に分ける（無向グラフ） | 全頂点を候補にし、`preorder` を `parent` が `None`・`none` の頂点の直前で区切る |
| 部分木を区間として扱う | $v$ の部分木は、`preorder` で $v$ から始まる連続した区間、`postorder` で $v$ で終わる連続した区間になる |
| 有向グラフのトポロジカル順（閉路がないとき） | 全頂点を候補にし、`postorder` を逆順に読む |
