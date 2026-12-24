# グラフ（Graph）

辺の列から、頂点ごとに「出ていく辺」を引ける隣接リストを作る。有向・無向、重みの有無、並行辺、自己ループを扱う。

**使い分け:** 探索はこの `Graph` を受け取る。最短距離は、辺の本数なら [BFS](../bfs/README.md)、重みが 0 か 1 なら [0-1 BFS](../bfs/README.md)、非負の重みなら [Dijkstra 法](../dijkstra/README.md)を使う。木や連結成分をたどるなら [DFS](../dfs/README.md) を使う。辺を加えながら連結かどうかだけを調べるなら、`Graph` は要らず [Union Find](../union-find/README.md) で足りる。盤面からは [`Grid`](../grid/README.md) で `Graph` を作れる。

- ソース: [Rust](../../../src/graph.rs) · [Nim](../../../nim/src/competition/graph.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [隣接リストで BFS を手書きする](../../examples/graph_bfs.md) | `undirected`・`neighbors` |

[幅優先探索](../bfs/README.md)・[深さ優先探索](../dfs/README.md)・[Dijkstra 法](../dijkstra/README.md)の例題でも、グラフの構築に使う。

```rust
use competition::{Edge, Graph};

// 重みなしの無向グラフ
let g = Graph::undirected(4, [(0, 1), (1, 2), (1, 3)]);
assert_eq!(g.neighbors(1).collect::<Vec<_>>(), [0, 2, 3]);
assert_eq!(g.degree(1), 3);

// 重み付きの有向グラフ
let g = Graph::directed(3, [(0, 1, 5_u64), (0, 2, 7)]);
let mut sum = 0;
for &Edge { to, weight, id } in g.edges(0) {
    assert_eq!(to, id + 1);
    sum += weight;
}
assert_eq!(sum, 12);
```

```nim
import competition

# 重みなしの無向グラフ
let g = Graph.undirected(4, [(0, 1), (1, 2), (1, 3)])
doAssert g.neighbors(1).collect == @[0, 2, 3]
doAssert g.degree(1) == 3

# 重み付きの有向グラフ
let h = Graph.directed(3, [(0, 1, 5), (0, 2, 7)])
var sum = 0
for e in h.edges(0):
  doAssert e.to == e.id + 1
  sum += e.weight
doAssert sum == 12
```

## 状態

グラフ `g` は、頂点の集合 $\{0, 1, \dots, n - 1\}$ と、 $m$ 本の辺の列 $(e_0, \dots, e_{m-1})$ を表す。

- 辺 $e_i = (u_i, v_i, w_i)$ は、頂点 $u_i$ と $v_i$ を結び、重み $w_i$ を持つ。 $i$ を**辺の添字**と呼び、入力した順に $0$ から付ける。
- 頂点 $u$ から**出ていく辺**の列を $E(u)$ と書く。辺 $e_i$ は次のように現れ、 $E(u)$ は添字 $i$ の昇順に並ぶ。
  - **有向:** $E(u_i)$ に、行き先が $v_i$ の辺として 1 回現れる。
  - **無向:** $E(u_i)$ に行き先が $v_i$ の辺として、 $E(v_i)$ に行き先が $u_i$ の辺として現れる。どちらも同じ添字 $i$ と重み $w_i$ を持つ。
- 並行辺（同じ 2 頂点を結ぶ複数の辺）は、別の辺として残る。
- 自己ループ（ $u_i = v_i$ ）は、有向では $E(u_i)$ に 1 回、無向では同じ添字で 2 回続けて現れる。
- 構築した後に、頂点や辺を加えたり消したりはできない。

型は、Rust では重みなしが `Graph`（`Graph<()>` の略）、重みの型が `u64` なら `Graph<u64>`。Nim では重みなしが `Graph[Unit]`、重みの型が `int` なら `Graph[int]` と書く。

## 構築

頂点数 `n` と辺の列 `edges` を受け取り、グラフを返す。時間は $O(n + m)$ 。

| Rust | Nim | 返すグラフ |
|---|---|---|
| `Graph::directed(n, edges)` | `Graph.directed(n, edges)` | 有向グラフ |
| `Graph::undirected(n, edges)` | `Graph.undirected(n, edges)` | 無向グラフ |

- 辺は、重みなしなら `(u, v)`、重み付きなら `(u, v, w)` の組で渡す。重みの型は辺の型から決まる。
- `edges` は 1 回だけ先頭から読むので、入力を読みながら渡せる。Rust では組への参照の列（`&edges`）も渡せる。
- **前提:** 端点は $0$ 以上 $n$ 未満。それ以外があれば、Rust ではパニックし、Nim では `Defect` になる。入力が 1 始まりなら、1 を引いてから渡す。Rust では `sc.usize1()`、Nim では `sc.nextInt1` で読むと 1 を引ける。
- **頂点数:** Rust で `n` が `usize::MAX` のときはパニックする。Nim で `n` が負か `high(int)` のときは `Defect` になる。
- 辺が 1 本もないときは、要素の型を書く。Rust では `Vec::<(usize, usize)>::new()`、Nim では `newSeq[(int, int)]()` とする。`[]` は型が決まらず、コンパイルエラーになる。
- **Rust:** 重みを整数リテラルだけで書くと `i32` になる。`(0, 1, 5_u64)` のように型を付ける。`undirected` は重みを両方向に複製するので、重みに `Clone` が要る。

```rust
pub struct Graph<W = ()> { /* 非公開 */ }

pub fn directed(n: usize, edges: impl IntoIterator<Item = impl IntoEdge<W>>) -> Self;
pub fn undirected(n: usize, edges: impl IntoIterator<Item = impl IntoEdge<W>>) -> Self
where
    W: Clone;
```

```nim
type Unit* = tuple[]
type Graph*[W] = object
proc directed*[E](G: typedesc[Graph]; n: int; edges: E): auto
proc undirected*[E](G: typedesc[Graph]; n: int; edges: E): auto
```

`IntoEdge` は、上の組と参照に実装してあるトレイトである。利用者が実装する必要はない。

## 辺

`edges(u)` で得る 1 本の辺は、次のフィールドを持つ。始点は持たない。

| フィールド | 値 |
|---|---|
| `to` | 行き先の頂点 |
| `weight` | 重み。重みなしのグラフでは `()` |
| `id` | 辺の添字 $i$ 。辺ごとの配列（使ったかどうか、答えなど）を引ける |

来た辺を引き返さずに調べるとき、木なら `e.to` と親を比べればよい。並行辺があるグラフでは、来た辺だけを除くために `e.id` を比べる。

添字から端点を取り出す操作はない。必要なら、渡す前の辺の列を残しておく。

```rust
pub struct Edge<W> {
    pub to: usize,
    pub weight: W,
    pub id: usize,
}
```

```nim
type Edge*[W] = object
  to*: int
  id*: int
  weight*: W  # W が Unit のときはフィールドでなく、同名の手続き
```

## 照会

| 操作 | Rust | Nim | 返す値 | 計算量 |
|---|---|---|---|---|
| 出ていく辺 | `g.edges(u)` | `g.edges(u)` | $E(u)$ 。添字の昇順 | $O(1)$ |
| 隣の頂点 | `g.neighbors(u)` | `g.neighbors(u)` | $E(u)$ の行き先を、同じ順に並べた列。重複は残る | 全体の走査に $O(\lvert E(u) \rvert)$ |
| 出次数 | `g.degree(u)` | `g.degree(u)` | $\lvert E(u) \rvert$ 。無向の自己ループは 2 と数える | $O(1)$ |
| 頂点数 | `g.vertex_count()` | `g.vertexCount` | $n$ | $O(1)$ |
| 辺の数 | `g.edge_count()` | `g.edgeCount` | $m$ 。無向辺も 1 本と数える | $O(1)$ |

- **前提:** $0 \le u < n$ 。範囲外なら、Rust ではパニックし、Nim では `Defect` になる。
- `edges` は、Rust ではスライスを返す。Nim では遅延イテレータを返し、`for` で回すほか、`g` が変数なら `len` と `[]` も使える。
- `neighbors` は、Rust では長さの分かる、両端から読めるイテレータを、Nim では遅延イテレータを返す。
- Nim で `g` が変数なら、`edges` と `neighbors` が返すものは `g` を参照する。`g` より長く使えない。

```rust
pub fn edges(&self, u: usize) -> &[Edge<W>];
pub fn neighbors(&self, u: usize) -> impl ExactSizeIterator<Item = usize> + DoubleEndedIterator + '_;
pub fn degree(&self, u: usize) -> usize;
pub fn vertex_count(&self) -> usize;
pub fn edge_count(&self) -> usize;
```

```nim
template edges*[W](g: Graph[W]; u: int): untyped
template neighbors*[W](g: Graph[W]; u: int): untyped
proc degree*[W](g: Graph[W]; u: int): int
proc vertexCount*[W](g: Graph[W]): int
proc edgeCount*[W](g: Graph[W]): int
```

探索の `bfs`・`dfs`・`dijkstra` などもグラフのメソッドとして呼べる。定義は、それぞれのモジュールの文書にある。
