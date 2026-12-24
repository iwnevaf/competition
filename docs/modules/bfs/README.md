# 幅優先探索（BFS）・0-1 BFS

[グラフ](../graph/README.md)の始点から各頂点への最短距離と、最短路を求める。辺の本数を数える `bfs` と、重みが 0 か 1 の辺の重みの和を数える `zero_one_bfs` がある。

**使い分け:** 重みが 0・1 以外なら [Dijkstra 法](../dijkstra/README.md)を使う。最短でなくてよく、到達できるかや木の構造だけを調べるなら [DFS](../dfs/README.md) も使える。盤面の最短路は、[`Grid`](../grid/README.md) から `Graph` を作って渡す。

- ソース: [Rust](../../../src/breadth_first_search.rs) · [Nim](../../../nim/src/competition/breadth_first_search.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [単一始点の距離](../../examples/bfs_distance.md) | `bfs` |
| [最も近い始点までの距離](../../examples/bfs_multi_source.md) | `bfs`（複数の始点） |
| [最短路の復元（辺の本数）](../../examples/bfs_shortest_path.md) | `bfs_to`・`path` |
| [1 点への最小辺数](../../examples/bfs_target.md) | `bfs_distance` |
| [重みが 0 か 1 の距離](../../examples/zero_one_bfs_distance.md) | `zero_one_bfs` |
| [重みが 0 か 1 の最短路](../../examples/zero_one_bfs_shortest_path.md) | `zero_one_bfs_to`・`path` |
| [重みが 0 か 1 の 1 点への距離](../../examples/zero_one_bfs_target.md) | `zero_one_bfs_distance` |
| [囲まれた空きマスの数](../../examples/grid_enclosed.md) | 盤面での `bfs` |
| [迷路の最短手数](../../examples/grid_maze.md) | 盤面での `bfs` |
| [壁を壊す回数の最小値](../../examples/grid_wall_break.md) | 盤面での `zero_one_bfs` |

```rust
use competition::Graph;

let g = Graph::undirected(5, [(0, 1), (0, 2), (1, 3)]);
let r = g.bfs([0]);
assert_eq!(r.dist, [Some(0), Some(1), Some(1), Some(2), None]);
assert_eq!(r.path_to(3), Some(vec![0, 1, 3]));
assert_eq!(g.bfs_distance([0], 3), Some(2));

let g = Graph::directed(3, [(0, 2, 1_u8), (0, 1, 0), (1, 2, 0)]);
assert_eq!(g.zero_one_bfs([0]).dist, [Some(0), Some(0), Some(0)]);
```

```nim
import competition

let g = Graph.undirected(5, [(0, 1), (0, 2), (1, 3)])
let r = g.bfs([0])
doAssert r.dist == @[some(0), some(1), some(1), some(2), none(int)]
doAssert r.pathTo(3) == some(@[0, 1, 3])
doAssert g.bfsDistance([0], 3) == some(2)

let h = Graph.directed(3, [(0, 2, 1), (0, 1, 0), (1, 2, 0)])
doAssert h.zeroOneBfs([0]).dist == @[some(0), some(0), some(0)]
```

## 入力

グラフ `g` の頂点数を $n$ 、辺の数を $m$ とし、始点の列 `sources` を $S = (s_0, \dots, s_{k-1})$ とする。辺 $e$ の**長さ** $\ell(e)$ を次のように決める。

- `bfs` 系: $\ell(e) = 1$ 。辺の重みは無視する。
- `zero_one_bfs` 系: $\ell(e)$ は辺の重みで、 $0$ か $1$ とする。

頂点 $v$ の**距離** $d(v)$ を、 $S$ のいずれかの頂点から $v$ への経路の長さ（辺の長さの和）の最小値とする。有向グラフでは辺の向きに従う。どの始点からも到達できなければ、 $d(v)$ はない。

$$
d(v) = \min_{s \in S} \; \min_{s \to v \text{ の経路 } p} \; \sum_{e \in p} \ell(e)
$$

- 単一の始点は `[s]` と書く。複数の始点は、すべて距離 $0$ から同時に始める。
- 始点の列は重複してもよい。空なら、すべての頂点に距離がない。Nim で空の列を渡すには `newSeq[int]()` と書く。
- **前提:** 始点とゴール $t$ は $0$ 以上 $n$ 未満。範囲外なら、Rust ではパニックし、Nim では `Defect` になる。

## 探索

| 求めるもの | 辺の本数（Rust ／ Nim） | 重み 0・1（Rust ／ Nim） | 返す値 |
|---|---|---|---|
| 全頂点の距離と最短路 | `g.bfs(sources)` ／ 同じ | `g.zero_one_bfs(sources)` ／ `g.zeroOneBfs(sources)` | [`Bfs`](#全頂点の結果bfs) |
| 全頂点の距離だけ | `g.bfs_distances(sources)` ／ `g.bfsDistances(sources)` | `g.zero_one_bfs_distances(sources)` ／ `g.zeroOneBfsDistances(sources)` | 長さ $n$ の列。 $v$ 番目は $d(v)$ か `None`・`none` |
| 1 点への距離と最短路 | `g.bfs_to(sources, t)` ／ `g.bfsTo(sources, t)` | `g.zero_one_bfs_to(sources, t)` ／ `g.zeroOneBfsTo(sources, t)` | [`BfsGoal`](#1-点への結果bfsgoal)。到達しなければ `None`・`none` |
| 1 点への距離だけ | `g.bfs_distance(sources, t)` ／ `g.bfsDistance(sources, t)` | `g.zero_one_bfs_distance(sources, t)` ／ `g.zeroOneBfsDistance(sources, t)` | $d(t)$ 。到達しなければ `None`・`none` |

- どれも時間は $O(n + m + k)$ 、追加のメモリは $O(n)$ 。
- 1 点を指定した形は、 $t$ の距離が決まった時点で探索を終える。
- **重みの前提:** `zero_one_bfs` 系では、探索で調べた辺の重みが 0・1 以外なら、Rust ではパニックし、Nim では `Defect` になる。到達しない頂点から出る辺と、探索を終えた後の辺は調べない。
- Rust では、同じ名前の自由関数 `bfs(&g, sources)`・`bfs_to(&g, sources, t)` なども使える。0・1 の重みの型は、`u8` や `u64` などの組み込みの整数なら何でもよい。

**同じ長さの最短路の選び方:** `bfs` 系では、始点を与えた順に、辺を添字の順に調べ、先に見つけたものを選ぶので、結果は入力だけで決まる。並行辺では、添字が最も小さい辺が選ばれる。`zero_one_bfs` 系では、どの最短路が選ばれるかは決めていない。

```rust
pub fn bfs(&self, sources: impl IntoIterator<Item = usize>) -> Bfs;
pub fn bfs_distances(&self, sources: impl IntoIterator<Item = usize>) -> Vec<Option<usize>>;
pub fn bfs_to(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<BfsGoal>;
pub fn bfs_distance(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<usize>;

// 次の 4 つは W: Copy + PartialEq + Zero + One
pub fn zero_one_bfs(&self, sources: impl IntoIterator<Item = usize>) -> Bfs;
pub fn zero_one_bfs_distances(&self, sources: impl IntoIterator<Item = usize>) -> Vec<Option<usize>>;
pub fn zero_one_bfs_to(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<BfsGoal>;
pub fn zero_one_bfs_distance(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<usize>;

// 自由関数。ほかの 7 つも、第 1 引数が g: &Graph<W> になるだけで同じ形
pub fn bfs<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Bfs;
```

```nim
proc bfs*[W, S](g: Graph[W]; sources: S): Bfs
proc bfsDistances*[W, S](g: Graph[W]; sources: S): seq[Option[int]]
proc bfsTo*[W, S](g: Graph[W]; sources: S; t: int): Option[BfsGoal]
proc bfsDistance*[W, S](g: Graph[W]; sources: S; t: int): Option[int]
proc zeroOneBfs*[W, S](g: Graph[W]; sources: S): Bfs
proc zeroOneBfsDistances*[W, S](g: Graph[W]; sources: S): seq[Option[int]]
proc zeroOneBfsTo*[W, S](g: Graph[W]; sources: S; t: int): Option[BfsGoal]
proc zeroOneBfsDistance*[W, S](g: Graph[W]; sources: S; t: int): Option[int]
```

## 全頂点の結果（Bfs）

各頂点への最短路を 1 本ずつ選び、**最短路木**として持つ。木での $v$ の親は、選んだ最短路で $v$ の直前に通る頂点である。

| フィールド（Rust ／ Nim） | 値 |
|---|---|
| `dist` | 長さ $n$ の列。`dist[v]` は $d(v)$ 。到達しなければ `None`・`none` |
| `parent` | 長さ $n$ の列。`parent[v]` は $v$ の親。始点と、到達しない頂点では `None`・`none` |
| `parent_edge` ／ `parentEdge` | 長さ $n$ の列。`parent[v]` から $v$ への、最短路で使う辺の添字。親がなければ `None`・`none` |
| `order` | 到達した頂点を、距離の昇順に並べた列。各頂点の親は、その頂点より先に来る。`bfs` では、始点が与えた順に先頭に並び、同じ距離の頂点は見つけた順に並ぶ。`zero_one_bfs` では、同じ距離の頂点の順を決めていない。重み 0 の辺があると、始点より先に、ほかの始点の子が来ることもある。 |

| Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|
| `r.path_to(v)` | `r.pathTo(v)` | 始点から $v$ までの最短路の頂点の列（両端を含む）。 $v$ が始点なら $(v)$ 、到達しなければ `None`・`none`。 $v$ が範囲外なら、Rust ではパニックし、Nim では `Defect` になる | $O(1 + \text{経路の頂点数})$ |

```rust
pub struct Bfs {
    pub dist: Vec<Option<usize>>,
    pub parent: Vec<Option<usize>>,
    pub parent_edge: Vec<Option<usize>>,
    pub order: Vec<usize>,
}

pub fn path_to(&self, v: usize) -> Option<Vec<usize>>;
```

```nim
type Bfs* = object
  dist*: seq[Option[int]]
  parent*: seq[Option[int]]
  parentEdge*: seq[Option[int]]
  order*: seq[int]

proc pathTo*(b: Bfs; v: int): Option[seq[int]]
```

## 1 点への結果（BfsGoal）

| Rust | Nim | 値 | 計算量 |
|---|---|---|---|
| `r.dist` | `r.dist` | $d(t)$ | $O(1)$ |
| `r.path()` | `r.path` | 始点から $t$ までの最短路の頂点の列（両端を含む）。 $t$ が始点なら $(t)$ | 経路の頂点数に比例 |

```rust
pub struct BfsGoal {
    pub dist: usize,
    /* ほかは非公開 */
}

pub fn path(&self) -> Vec<usize>;
```

```nim
type BfsGoal* = object
  dist*: int

proc path*(b: BfsGoal): seq[int]
```
