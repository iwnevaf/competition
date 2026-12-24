# Union Find

要素をグループに分け、2 つのグループの併合と、2 つの要素が同じグループに属するかの判定を行う。辺が増えていく無向グラフの連結性を、辺を足すたびに判定できる。

**使い分け:** グラフ全体が先に分かっていて、連結成分ごとの処理をするなら [DFS](../dfs/README.md) や [BFS](../bfs/README.md) も使える。グループを分割する操作はない。

- ソース: [Rust](../../../src/union_find.rs) · [Nim](../../../nim/src/competition/union_find.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [連結性の判定](../../examples/library_checker_unionfind.md) | `unite`・`same` |

```rust
use competition::UnionFind;

let mut uf = UnionFind::new(4);
uf.unite(0, 1);
uf.unite(1, 2);
assert!(uf.same(0, 2));
assert!(!uf.same(0, 3));
```

```nim
import competition

var uf = initUnionFind(4)
uf.unite(0, 1)
uf.unite(1, 2)
doAssert uf.same(0, 2)
doAssert not uf.same(0, 3)
```

## 状態

`uf` は、集合 $\lbrace 0, 1, \dots, n - 1 \rbrace$ の分割（互いに共通の要素を持たないグループへの分け方）を表す。要素 $a$ が属するグループを $G(a)$ と書く。 $n$ は構築後に変わらない。

## 操作

| 操作 | Rust | Nim | 内容 | 計算量 |
|---|---|---|---|---|
| 構築 | `UnionFind::new(n)` | `initUnionFind(n)` | すべての $a$ で $G(a) = \lbrace a \rbrace$ とした `uf` を返す | $O(n)$ |
| 併合 | `uf.unite(a, b)` | `uf.unite(a, b)` | $G(a)$ と $G(b)$ を 1 つのグループにする。すでに同じなら何も変わらない。返す値はない | 償却 $O(\alpha(n))$ |
| 判定 | `uf.same(a, b)` | `uf.same(a, b)` | $G(a) = G(b)$ かを返す | 償却 $O(\alpha(n))$ |

- $\alpha$ は逆アッカーマン関数で、実用上は 4 以下の定数とみなせる。
- $a, b$ が $0$ 以上 $n$ 未満でなければ、Rust ではパニックし、Nim では `Defect` になる。Nim の `initUnionFind` は、負の $n$ も `Defect` になる。
- `same` も内部の木を組み替えるので、`uf` は変更できる変数（Rust では `let mut`、Nim では `var`）に置く。
- グループの大きさや個数を返す操作は、まだない。

```rust
pub struct UnionFind { /* 非公開 */ }
pub fn new(n: usize) -> Self;
pub fn unite(&mut self, a: usize, b: usize);
pub fn same(&mut self, a: usize, b: usize) -> bool;
```

```nim
type UnionFind* = object
proc initUnionFind*(n: int): UnionFind
proc unite*(uf: var UnionFind; a, b: int)
proc same*(uf: var UnionFind; a, b: int): bool
```
