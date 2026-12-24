# Dijkstra 法

重みが非負の[グラフ](../graph/README.md)で、始点から各頂点への重みの和の最小値と、最短路を求める。

**使い分け:** 重みがなければ `bfs`、0 か 1 だけなら `zero_one_bfs` のほうが速い（[BFS](../bfs/README.md)）。負の重みがあるグラフには使えない。

- ソース: [Rust](../../../src/dijkstra.rs) · [Nim](../../../nim/src/competition/dijkstra.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [最も近い病院までの距離](../../examples/dijkstra_distances.md) | `dijkstra_distances`（複数の始点） |
| [1 点への最小の運賃](../../examples/dijkstra_distance.md) | `dijkstra_distance` |
| [最短路の復元（重み付き）](../../examples/library_checker_shortest_path.md) | `dijkstra_to`・`path` |

```rust
use competition::Graph;

let g = Graph::directed(4, [(0, 1, 5_u64), (0, 2, 1), (2, 1, 2)]);
let r = g.dijkstra([0]);
assert_eq!(r.dist, [Some(0), Some(3), Some(1), None]);
assert_eq!(r.path_to(1), Some(vec![0, 2, 1]));
assert_eq!(g.dijkstra_distance([0], 1), Some(3));
```

```nim
import competition

let g = Graph.directed(4, [(0, 1, 5), (0, 2, 1), (2, 1, 2)])
let r = g.dijkstra([0])
doAssert r.dist == @[some(0), some(3), some(1), none(int)]
doAssert r.pathTo(1) == some(@[0, 2, 1])
doAssert g.dijkstraDistance([0], 1) == some(3)
```

## 入力

グラフ `g` の頂点数を $n$ 、辺の数を $m$ とし、辺 $e$ の重みを $w(e) \ge 0$ 、始点の列 `sources` を $S = (s_0, \dots, s_{k-1})$ とする。頂点 $v$ の**距離** $d(v)$ を、 $S$ のいずれかの頂点から $v$ への経路の、重みの和の最小値とする。有向グラフでは辺の向きに従う。

$$
d(v) = \min_{s \in S} \; \min_{s \to v \text{ の経路 } p} \; \sum_{e \in p} w(e)
$$

どの始点からも到達できないか、最小値が重みの型の上限を超えるとき、 $d(v)$ は**ない**とする。この 2 つは区別できないので、上限を超えうるなら広い型を使う。

- 単一の始点は `[s]` と書く。複数の始点は、すべて距離 $0$ から同時に始める。
- 始点の列は重複してもよい。空なら、すべての頂点に距離がない。Nim で空の列を渡すには `newSeq[int]()` と書く。
- **前提:** 重みは非負とする。探索で調べた辺の重みが負なら、Rust ではパニックし、Nim では `Defect` になる（調べなかった辺は検査しない）。
- **前提:** 始点とゴール $t$ は $0$ 以上 $n$ 未満。範囲外なら、Rust ではパニックし、Nim では `Defect` になる。

距離は重みと同じ型になる。使える型は次のとおり。

- **Rust:** 組み込みの整数型。浮動小数は `Ord` がないので使えない。独自の型には `DijkstraWeight` を実装する（[重みの型の追加](#重みの型の追加)）。
- **Nim:** 組み込みの整数型と浮動小数。`NaN` の重みは負の重みと同じく `Defect` になる。`Inf` の重みの辺は通ることができ、距離が `Inf` になる。通れない辺は、`Inf` で表さずにグラフから除く。

## 探索

| 求めるもの | Rust | Nim | 返す値 |
|---|---|---|---|
| 全頂点の距離と最短路 | `g.dijkstra(sources)` | `g.dijkstra(sources)` | [`Dijkstra`](#全頂点の結果dijkstra) |
| 全頂点の距離だけ | `g.dijkstra_distances(sources)` | `g.dijkstraDistances(sources)` | 長さ $n$ の列。 $v$ 番目は $d(v)$ か `None`・`none` |
| 1 点への距離と最短路 | `g.dijkstra_to(sources, t)` | `g.dijkstraTo(sources, t)` | [`DijkstraGoal`](#1-点への結果dijkstragoal)。距離がなければ `None`・`none` |
| 1 点への距離だけ | `g.dijkstra_distance(sources, t)` | `g.dijkstraDistance(sources, t)` | $d(t)$ 。距離がなければ `None`・`none` |

- どれも時間は $O(k + (n + m) \log (n + m + 2))$ 、追加のメモリは $O(n + m)$ 。
- 1 点を指定した形は、 $t$ の距離が決まった時点で探索を終える。
- 同じ長さの最短路が複数あるとき、どれが選ばれるかは決めていない。
- Rust では、同じ名前の自由関数 `dijkstra(&g, sources)`・`dijkstra_to(&g, sources, t)` なども使える。

```rust
// どれも W: DijkstraWeight
pub fn dijkstra(&self, sources: impl IntoIterator<Item = usize>) -> Dijkstra<W>;
pub fn dijkstra_distances(&self, sources: impl IntoIterator<Item = usize>) -> Vec<Option<W>>;
pub fn dijkstra_to(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<DijkstraGoal<W>>;
pub fn dijkstra_distance(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<W>;

// 自由関数。ほかの 3 つも、第 1 引数が g: &Graph<W> になるだけで同じ形
pub fn dijkstra<W: DijkstraWeight>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Dijkstra<W>;
```

```nim
proc dijkstra*[W, S](g: Graph[W]; sources: S): Dijkstra[W]
proc dijkstraDistances*[W, S](g: Graph[W]; sources: S): seq[Option[W]]
proc dijkstraTo*[W, S](g: Graph[W]; sources: S; t: int): Option[DijkstraGoal[W]]
proc dijkstraDistance*[W, S](g: Graph[W]; sources: S; t: int): Option[W]
```

## 全頂点の結果（Dijkstra）

各頂点への最短路を 1 本ずつ選び、**最短路木**として持つ。木での $v$ の親は、選んだ最短路で $v$ の直前に通る頂点である。

| フィールド（Rust ／ Nim） | 値 |
|---|---|
| `dist` | 長さ $n$ の列。`dist[v]` は $d(v)$ 。距離がなければ `None`・`none` |
| `parent` | 長さ $n$ の列。`parent[v]` は $v$ の親。始点と、距離のない頂点では `None`・`none` |
| `parent_edge` ／ `parentEdge` | 長さ $n$ の列。`parent[v]` から $v$ への、最短路で使う辺の添字。親がなければ `None`・`none` |
| `order` | 距離のある頂点を、距離の昇順に並べた列。親は子より先に来る。同じ距離の頂点の順は決めていない |

| Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|
| `r.path_to(v)` | `r.pathTo(v)` | 始点から $v$ までの最短路の頂点の列（両端を含む）。 $v$ が始点なら $(v)$ 、距離がなければ `None`・`none`。 $v$ が範囲外なら、Rust ではパニックし、Nim では `Defect` になる | $O(1 + \text{経路の頂点数})$ |

```rust
pub struct Dijkstra<W> {
    pub dist: Vec<Option<W>>,
    pub parent: Vec<Option<usize>>,
    pub parent_edge: Vec<Option<usize>>,
    pub order: Vec<usize>,
}

pub fn path_to(&self, v: usize) -> Option<Vec<usize>>;
```

```nim
type Dijkstra*[W] = object
  dist*: seq[Option[W]]
  parent*: seq[Option[int]]
  parentEdge*: seq[Option[int]]
  order*: seq[int]

proc pathTo*[W](d: Dijkstra[W]; v: int): Option[seq[int]]
```

## 1 点への結果（DijkstraGoal）

| Rust | Nim | 値 | 計算量 |
|---|---|---|---|
| `r.dist` | `r.dist` | $d(t)$ | $O(1)$ |
| `r.path()` | `r.path` | 始点から $t$ までの最短路の頂点の列（両端を含む）。 $t$ が始点なら $(t)$ | 経路の頂点数に比例 |

```rust
pub struct DijkstraGoal<W> {
    pub dist: W,
    /* ほかは非公開 */
}

pub fn path(&self) -> Vec<usize>;
```

```nim
type DijkstraGoal*[W] = object
  dist*: W

proc path*[W](d: DijkstraGoal[W]): seq[int]
```

## 重みの型の追加

独自の型を重みに使うには、次のものを用意する。

| 必要なもの | Rust | Nim | 満たすべき法則 |
|---|---|---|---|
| 0 | [`Zero`](../algebra/README.md) を実装する | `zero(W)` を定義する | $0$ は加算の単位元 |
| 大小の比較 | `Ord` を実装する | `<` を定義する | 全順序 |
| 上限を調べる加算 | `DijkstraWeight` の `checked_add` | `checkedAdd(a, b): Option[W]` | $a, b \ge 0$ について $a + b$ を返す。型の上限を超えるときだけ `None`・`none`。 $a \le b$ なら $a + c \le b + c$ |

Rust では、ほかに `Copy` も要る。

```rust
pub trait DijkstraWeight: Copy + Ord + Zero {
    fn checked_add(self, rhs: Self) -> Option<Self>;
}
```

```nim
proc checkedAdd*[T: SomeInteger](a, b: T): Option[T]
proc checkedAdd*[T: SomeFloat](a, b: T): Option[T]
```

例として、費用、時間の順に小さい経路を求める重み `Cost(費用, 時間)` を示す。

```rust
use competition::{DijkstraWeight, Graph, Zero};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Cost(u32, u32);

impl Zero for Cost {
    fn zero() -> Self {
        Cost(0, 0)
    }
}

impl DijkstraWeight for Cost {
    fn checked_add(self, rhs: Self) -> Option<Self> {
        Some(Cost(self.0.checked_add(rhs.0)?, self.1.checked_add(rhs.1)?))
    }
}

let edges = [(0, 1, Cost(1, 5)), (1, 2, Cost(1, 5)), (0, 2, Cost(2, 3))];
let g = Graph::directed(3, edges);
assert_eq!(g.dijkstra_distance([0], 2), Some(Cost(2, 3)));
```

```nim
import competition

type Cost = object
  fee, time: int

proc zero(_: typedesc[Cost]): Cost = Cost(fee: 0, time: 0)
proc `<`(a, b: Cost): bool = (a.fee, a.time) < (b.fee, b.time)
proc checkedAdd(a, b: Cost): Option[Cost] =
  let (fee, time) = (checkedAdd(a.fee, b.fee), checkedAdd(a.time, b.time))
  if fee.isSome and time.isSome: some(Cost(fee: fee.get, time: time.get))
  else: none(Cost)

let edges = @[
  (0, 1, Cost(fee: 1, time: 5)), (1, 2, Cost(fee: 1, time: 5)), (0, 2, Cost(fee: 2, time: 3))]
let g = Graph.directed(3, edges)
doAssert g.dijkstraDistance([0], 2) == some(Cost(fee: 2, time: 3))
```
