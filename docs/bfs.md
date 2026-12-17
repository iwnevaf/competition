# 幅優先探索（BFS）・0-1 BFS

> **未実装の API。** このページは #41 の仕様で、ここに挙げる型・関数はまだ実装していない。実装 PR でこの表記を外す。

[グラフ表現](graph.md)の `Graph<W>` と始点の集合を受け取り、各頂点への最短距離と最短路木を返す。重みを無視して辺の本数を数える `bfs` と、重みが 0 か 1 の辺で重みの和を数える `zero_one_bfs` を同じ戻り値の型で提供する。

| 項目 | 決めたこと |
|---|---|
| 入力 | `&Graph<W>` と始点の列 `impl IntoIterator<Item = usize>`（複数始点） |
| 戻り値 | 構造体 `Bfs`。`dist`・`parent`・`parent_edge`・`order` を公開フィールドで持つ |
| 距離の型 | `Option<usize>`。到達しない頂点は `None` |
| 親の型 | `Option<usize>`。始点と到達しない頂点は `None` |
| 同じ距離の候補 | `bfs` は始点の順と `Graph::edges(u)` の順で一意に決まる。`zero_one_bfs` は最短路木であることだけを保証する |
| 経路復元 | `Bfs::path_to(v)` |
| 提供形 | 自由関数 `bfs(&g, s)` とメソッド `g.bfs(s)` の両方 |
| ヘルパー | 設けない |

## 擬似 `solve`

```rust
// 例 1: 頂点 0 から各頂点への辺の本数。到達しなければ -1 を出力する
let g = Graph::undirected(n, (0..m).map(|_| {
    let (u, v): (usize, usize) = read();
    (u - 1, v - 1)
}));
let dist = bfs(&g, [0]).dist;
for d in dist {
    println!("{}", d.map_or(-1, |d| d as i64));
}

// 例 2: 複数始点。各頂点から、最も近い「特別な頂点」までの距離
let special: Vec<usize> = read_vec().into_iter().map(|v: usize| v - 1).collect();
let dist = g.bfs(special.iter().copied()).dist;

// 例 3: s から t への最短路を 1 本出力する（なければ -1）
let tree = bfs(&g, [s]);
match tree.path_to(t) {
    Some(path) => println!("{}", path.iter().map(|v| v + 1).join(" ")),
    None => println!("-1"),
}

// 例 4: 0-1 BFS。辺 (u, v, c) の c は 0 か 1
let g = Graph::directed(n, (0..m).map(|_| {
    let (u, v, c): (usize, usize, u8) = read();
    (u, v, c)
}));
let dist = zero_one_bfs(&g, [0]).dist;
```

## 抽象版のインターフェース

```rust
/// BFS・0-1 BFS の結果。n はグラフの頂点数で、Vec はどれも長さ n（order を除く）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bfs {
    /// 最も近い始点からの距離。到達しない頂点は None。
    pub dist: Vec<Option<usize>>,
    /// 最短路木での親。始点と到達しない頂点は None。
    pub parent: Vec<Option<usize>>,
    /// parent[v] から v への辺の添字（Edge::id）。parent[v] が None なら None。
    pub parent_edge: Vec<Option<usize>>,
    /// 到達した頂点を、距離が確定した順に並べたもの。dist は広義単調増加。
    pub order: Vec<usize>,
}

impl Bfs {
    /// 最短路木をたどった、始点から v までの頂点の列（両端を含む）。
    /// v に到達していなければ None。v が始点なら [v]。v >= n なら panic。O(経路の長さ)。
    pub fn path_to(&self, v: usize) -> Option<Vec<usize>>;
}

/// 辺の重みを無視し、sources のどれかから各頂点への辺の本数の最小値を求める。
/// sources は空でも重複してもよい。n 以上の頂点があれば panic。O(n + m)。
pub fn bfs<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Bfs;

/// 重みが 0 か 1 の辺で、sources のどれかから各頂点への重みの和の最小値を求める。
/// 到達した頂点から出る辺の重みが 0・1 以外なら panic。n 以上の頂点があれば panic。O(n + m)。
pub fn zero_one_bfs<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Bfs
where
    W: Copy + PartialEq + Zero + One;

impl<W> Graph<W> {
    /// bfs(self, sources) と同じ。
    pub fn bfs(&self, sources: impl IntoIterator<Item = usize>) -> Bfs;
    /// zero_one_bfs(self, sources) と同じ。
    pub fn zero_one_bfs(&self, sources: impl IntoIterator<Item = usize>) -> Bfs
    where
        W: Copy + PartialEq + Zero + One;
}
```

モジュール名は `breadth_first_search` とする。`Zero`・`One` は既存の [`algebra`](algebra.md)・[`monoid`](monoid.md) のトレイトで、`u8`〜`u64`・`usize`・符号付き整数に実装済み。

## 契約

- **始点:** 複数の始点は同時に距離 0 から始める（多始点 BFS）。重複した始点は無視する。空なら全頂点が `None` になる。始点に `n` 以上の頂点があれば、release ビルドでも panic する。
- **距離:** `bfs` では辺の本数、`zero_one_bfs` では重みの和（＝重み 1 の辺の本数）。どちらも `usize` で数え、`n - 1` を超えない。
- **有向・無向:** `Graph::edges(u)` の辺だけをたどる。有向グラフでは辺の向きに従う。
- **自己ループ・並行辺:** 自己ループは距離を変えない。並行辺のうち木の辺になるのは、`bfs` では `edges(u)` の順で最初の辺。
- **`bfs` の同値な答えの選び方:** キューに入れた順に頂点を取り出し、`edges(u)` の順（辺の添字の昇順）に辺を見て、未到達の頂点を見つけたときに `parent` を決める。始点は与えた順にキューへ入れる。したがって `order`・`parent`・`parent_edge` は入力だけで一意に決まり、次の愚直な手続きと一致する。

  ```rust
  for s in sources { if dist[s].is_none() { dist[s] = Some(0); queue.push_back(s); } }
  while let Some(u) = queue.pop_front() {
      order.push(u);
      for e in g.edges(u) {
          if dist[e.to].is_none() {
              dist[e.to] = Some(dist[u].unwrap() + 1);
              (parent[e.to], parent_edge[e.to]) = (Some(u), Some(e.id));
              queue.push_back(e.to);
          }
      }
  }
  ```

- **`zero_one_bfs` の同値な答えの選び方:** `dist` は一意。`parent` は「`dist[parent[v]] + 重み == dist[v]` を満たし、親をたどると始点に着く」ことだけを保証し、どの候補を選ぶかは契約に含めない。`order` は距離の広義単調増加順で、同じ距離の頂点の並びは契約に含めない。
- **`zero_one_bfs` の重み:** `W::zero()`・`W::one()` と `==` で比べる。到達した頂点から出る辺を見たときに、どちらでもなければ release ビルドでも panic する。到達しない頂点から出る辺は確かめない。
- **`path_to`:** `parent` を `v` から始点までたどって反転した列。`bfs` では、最も近い始点からの最短路の一つになる。

## 実装と計算量

- `bfs` は上の手続きそのもの。`VecDeque` を使い、各頂点を高々 1 回入れる。
- `zero_one_bfs` は両端キューに `(頂点, 距離)` を入れ、重み 0 の辺の先は先頭へ、重み 1 の辺の先は末尾へ入れる。取り出した距離が `dist` より大きければ捨てる（Dijkstra 法と同じ遅延削除）。各辺で高々 1 回入れるので、キューの長さは `O(n + m)`。頂点が初めて取り出されたときに距離が確定し、そのときに `order` へ入れる。

| 操作 | 時間 | 追加のメモリ |
|---|---|---|
| `bfs` | `O(n + m)` | キュー `O(n)` |
| `zero_one_bfs` | `O(n + m)` | キュー `O(n + m)` |
| `path_to(v)` | `O(dist[v] + 1)` | 戻り値の `Vec` |

戻り値は `Option<usize>` の配列 3 本（各 16 バイト × `n`）と `order`（8 バイト × 到達頂点数）。`n = 5·10^5` で約 28 MB。

## 設計の判断

### 距離を `Option<usize>` にする理由

番兵（`usize::MAX`）にすると、到達判定を忘れて `dist[v] + 1` を計算したときにオーバーフローする。`Option` なら到達しない場合の扱いが型で強制され、`-1` を出力する問題でも `d.map_or(-1, |d| d as i64)` の 1 か所で済む。メモリは倍になるが、`n = 5·10^5` でも問題にならない。

### 距離以外も返す理由

`parent`・`parent_edge`・`order` は、距離を求める途中で `O(n)` の追加だけで得られる。戻り値を構造体にして公開フィールドで持てば、距離だけ欲しいときは `bfs(&g, [s]).dist` と書け、経路復元や木の集約が必要になったときに関数を呼び直さずに済む。距離だけを返す関数を別に設けると、同じ処理の版が増える。

### 始点を列で受け取る理由

単一始点は `[s]` と書けば済み、多始点 BFS（例 2）も同じ関数で書ける。単一始点専用の関数（`bfs_from(g, s)`）は、`[s]` の 2 文字を省くだけなので設けない。

### 0-1 BFS を同じ戻り値にする理由

0-1 BFS の距離も非負整数で `n - 1` を超えないので、`Bfs` をそのまま使える。重みの型 `W` は入力の読み方に合わせて `u8`・`usize`・`u64` などになるため、`Zero`・`One` で 0 と 1 を表す。重みが 0・1 以外のグラフは Dijkstra 法（#42）を使う。

### 自由関数とメソッドの両方を設ける理由

AGENTS.md §2 の方針に従う。実装は自由関数に置き、メソッドはそれを呼ぶだけにする。メソッドは `breadth_first_search` モジュール内で `impl<W> Graph<W>` として定義するので、`graph` モジュールはこのモジュールに依存しない。

### グリッドとの関係

グリッド（#56）を BFS で解く方法は #56 で決める。グリッドから `Graph` を作る形なら、この仕様をそのまま使える。隣接を閉包やトレイトで与える必要が出たら、そのときに隣接の走査をトレイトにすることを検討する（[グラフ表現](graph.md)の「後続の仕様への引き継ぎ」）。このページでは `&Graph<W>` だけを受け取る。

## 提出例の比較

ヘルパーを足すかどうかを、手で BFS を書く場合とライブラリを使う場合で比べる。グラフは `Graph` で作ったものとする。

```rust
// 例 1: 単一始点の距離
// 手で書く場合
let mut dist = vec![usize::MAX; n];
let mut queue = VecDeque::from([0]);
dist[0] = 0;
while let Some(u) = queue.pop_front() {
    for v in g.neighbors(u) {
        if dist[v] == usize::MAX {
            dist[v] = dist[u] + 1;
            queue.push_back(v);
        }
    }
}
// ライブラリ
let dist = bfs(&g, [0]).dist;

// 例 3: 経路復元
// 手で書く場合（上のループで parent も記録した上で）
let mut path = vec![t];
while let Some(p) = parent[*path.last().unwrap()] {
    path.push(p);
}
path.reverse();
// ライブラリ
let path = bfs(&g, [s]).path_to(t);

// 例 4: 0-1 BFS
// 手で書く場合
let mut dist = vec![usize::MAX; n];
let mut deque = VecDeque::from([(0, 0)]);
dist[0] = 0;
while let Some((d, u)) = deque.pop_front() {
    if d > dist[u] {
        continue;
    }
    for &Edge { to, weight, .. } in g.edges(u) {
        let nd = d + weight as usize;
        if nd < dist[to] {
            dist[to] = nd;
            if weight == 0 { deque.push_front((nd, to)) } else { deque.push_back((nd, to)) }
        }
    }
}
// ライブラリ
let dist = zero_one_bfs(&g, [0]).dist;
```

抽象版の呼び出しが 1 行で済むので、**ヘルパーは設けない**。検討して見送った候補は次のとおり。

- `bfs_dist(&g, s) -> Vec<Option<usize>>`: `bfs(&g, [s]).dist` との差は数文字で、§2 の基準を満たさない。
- 到達しない頂点を `-1` にした `Vec<i64>` を返す関数: 出力の形式は問題ごとに違い、変換は `map_or` の 1 か所で済む。

## 自作の例題

Library Checker に対応する問題がないので、代表的な使い方ごとに例題を作り、[自作の例題で検証する](self-made-problems.md)の手順で確かめる。頂点は 0 始まり。グラフの種類 `t` は 0 が無向、1 が有向。共通の制約は $1 \le N \le 5\cdot 10^5$、$0 \le M \le 5\cdot 10^5$、頂点番号は $0$ 以上 $N$ 未満。自己ループと並行辺を含んでよい。期待出力はライブラリと独立に書いた愚直解で求めた。表の入力・出力の `/` は改行を表し、辺は 1 本ずつ別の行に書く。`solve` の `join(" ")` は、要素を文字列にして空白でつなぐ処理の略記（`Iterator` には標準にない）。

### `bfs_distance`: 単一始点の距離

**問題:** 頂点 $s$ から各頂点への辺の本数の最小値を求める。到達しなければ `-1`。

**入力・出力:**

```
N M t s
u_0 v_0
…
u_{M-1} v_{M-1}
```

距離 $d_0, \dots, d_{N-1}$ を空白区切りで 1 行に出力する。答えは一意なので、出力をそのまま比べる。

```rust
let dist = bfs(&g, [s]).dist;
println!("{}", dist.iter().map(|d| d.map_or(-1, |d| d as i64)).join(" "));
```

| 名前 | 確かめること | 入力 | 出力 |
|---|---|---|---|
| `tie` | 同じ距離の経路が複数 | `5 5 0 0` / `0 1` `0 2` `1 3` `2 3` `3 4` | `0 1 1 2 3` |
| `unreachable` | 到達不能・自己ループ・並行辺 | `6 5 0 1` / `1 1` `1 2` `2 1` `2 3` `4 5` | `-1 0 1 2 -1 -1` |
| `single` | 頂点 1 個・辺なし | `1 0 0 0` | `0` |
| `reverse_path` | 辺が逆順のパス、始点が端 | `4 3 0 3` / `2 3` `1 2` `0 1` | `3 2 1 0` |
| `directed_in` | 有向で入る辺だけの始点 | `3 2 1 1` / `0 1` `2 1` | `-1 0 -1` |
| `directed_cycle` | 有向閉路 | `4 4 1 0` / `0 1` `1 2` `2 0` `2 3` | `0 1 2 3` |

### `bfs_multi_source`: 最も近い始点までの距離

**問題:** $K$ 個の始点（重複してよい、$K = 0$ もある）のうち最も近いものから、各頂点への辺の本数の最小値を求める。グラフは無向。到達しなければ `-1`。

**入力・出力:**

```
N M K
s_0 … s_{K-1}      （K = 0 なら空行）
u_0 v_0
…
```

距離を空白区切りで 1 行に出力する。答えは一意。

```rust
let dist = g.bfs(sources).dist;
```

| 名前 | 確かめること | 入力 | 出力 |
|---|---|---|---|
| `two_components` | 始点ごとに別の成分 | `6 4 2` / `0 5` / `0 1` `1 2` `2 3` `4 5` | `0 1 2 3 1 0` |
| `duplicate` | 重複した始点 | `3 1 3` / `2 2 0` / `0 1` | `0 1 0` |
| `empty` | 始点なし | `2 1 0` / （空行） / `0 1` | `-1 -1` |
| `interleaved` | 始点が交互に並ぶパス | `5 4 2` / `1 3` / `0 1` `1 2` `2 3` `3 4` | `1 0 1 0 1` |

### `bfs_shortest_path`: 最短路の復元

**問題:** 無向グラフで、頂点 $s$ から $t$ への最短路を 1 本求める。

**入力・出力:**

```
N M s t
u_0 v_0
…
```

到達しなければ `-1` を出力する。到達するなら、1 行目に辺の本数 $L$、2 行目に経路の頂点 $s = x_0, x_1, \dots, x_L = t$ を空白区切りで出力する。最短路は複数ありうるので、チェッカーで「$x_0 = s$、$x_L = t$、隣り合う頂点の間に辺があり、$L$ が愚直解の距離と等しい」ことを確かめる。下の期待出力は `bfs` の契約どおりの経路で、提出例はこれと完全に一致することも確かめる。

```rust
match bfs(&g, [s]).path_to(t) {
    Some(path) => {
        println!("{}", path.len() - 1);
        println!("{}", path.iter().join(" "));
    }
    None => println!("-1"),
}
```

| 名前 | 確かめること | 入力 | 出力 |
|---|---|---|---|
| `tie` | 同じ長さの経路が複数（`edges(0)` で先の 1 を通る） | `5 5 0 4` / `0 1` `0 2` `1 3` `2 3` `3 4` | `3` / `0 1 3 4` |
| `tie_swapped` | 辺の順を入れ替えると 2 を通る | `5 5 0 4` / `0 2` `0 1` `1 3` `2 3` `3 4` | `3` / `0 2 3 4` |
| `same` | $s = t$ | `2 0 1 1` | `0` / `1` |
| `unreachable` | 到達不能 | `3 1 0 2` / `0 1` | `-1` |

### `zero_one_bfs_distance`: 重みが 0 か 1 の距離

**問題:** 各辺の重み $c_i$ が 0 か 1 のグラフで、頂点 $s$ から各頂点への重みの和の最小値を求める。到達しなければ `-1`。

**入力・出力:**

```
N M t s
u_0 v_0 c_0
…
```

距離を空白区切りで 1 行に出力する。答えは一意。

```rust
let g = Graph::directed(n, (0..m).map(|_| {
    let (u, v, c): (usize, usize, u8) = read();
    (u, v, c)
}));
let dist = zero_one_bfs(&g, [s]).dist;
```

| 名前 | 確かめること | 入力 | 出力 |
|---|---|---|---|
| `relax_later` | 重み 1 で先に見つけた頂点が、後から重み 0 の経路で短くなる | `4 4 1 0` / `0 3 1` `0 1 1` `0 2 0` `2 3 0` | `0 1 0 0` |
| `zero_cycle` | 重み 0 の閉路 | `4 4 1 0` / `0 1 0` `1 2 0` `2 0 0` `2 3 1` | `0 0 0 1` |
| `unreachable` | 到達不能・自己ループ・同じ向きで重みの違う並行辺 | `4 4 1 1` / `1 1 1` `1 2 1` `1 2 0` `3 0 0` | `-1 0 0 -1` |
| `single` | 頂点 1 個・辺なし | `1 0 1 0` | `0` |
| `long_zero_chain` | 重み 0 の長い鎖が重み 1 の近道に勝つ | `5 5 1 0` / `0 1 0` `1 2 0` `2 3 0` `3 4 0` `0 4 1` | `0 0 0 0 0` |
| `undirected` | 無向で両方向に使う | `3 2 0 2` / `0 1 1` `1 2 0` | `1 0 0` |
| `mixed` | 本数が多くても重みの和が小さい経路 | `6 6 1 0` / `0 1 1` `1 2 1` `2 3 1` `0 4 0` `4 5 1` `5 3 0` | `0 1 2 1 0 1` |

### 乱択と実行時間

- 乱択: 各例題で頂点数 1〜8、辺の数 0〜20 の入力を作り、`bfs` 系は Floyd–Warshall 法、`zero_one_bfs_distance` は Bellman–Ford 法の愚直解と比べる。`bfs_shortest_path` はチェッカーで確かめる。
- 実行時間: 各例題で $N = M = 5\cdot 10^5$ の乱択の入力と、長さ $5\cdot 10^5$ のパス（`zero_one_bfs_distance` は重みの全部が 0・全部が 1・乱択の 3 通り）を、入出力を含めて 2 秒以内に処理すること。

## 実装上の依存

- [グラフ表現](graph.md)（`Graph`・`Edge`）。#75 で実装済み。
- `zero_one_bfs` は [`algebra`](algebra.md) の `Zero` と [`monoid`](monoid.md) の `One`。

## 検証条件

Library Checker に重みなしの最短路や 0-1 BFS の問題はない（`shortest_path` は一般の非負重みで、Dijkstra 法の検証に使う）。そのため問題 ID はなく、上の「自作の例題」で提出形を確かめ、ライブラリの単体テストでは愚直解との乱択比較で検証する。

- **`bfs` の愚直解:** 「契約」に書いた手続きをテスト内に書き、`Bfs` 全体（`order`・`parent` を含む）が一致することを確かめる。距離は Floyd–Warshall 法（辺の重みを 1 とする）とも比べる。
- **`zero_one_bfs` の愚直解:** 距離を Bellman–Ford 法（`n` 回の緩和）と比べる。`parent`・`parent_edge` は、`dist[parent[v]] + 重み == dist[v]`、辺 `parent_edge[v]` が `parent[v]` から `v` への辺であること、親をたどると始点に着くことを確かめる。`order` は `dist` の広義単調増加と、到達した頂点ちょうど 1 回ずつであることを確かめる。
- **乱択:** 頂点数 0〜8、辺の数 0〜20、有向と無向、並行辺と自己ループを含むグラフ、始点の数 0〜3（重複を含む）。シードを固定し、失敗した入力を出力する。

### 固定ケース

- **孤立した始点:** 辺のない頂点を始点にすると、`dist` は始点だけ `Some(0)`、`order == [s]`。
- **到達不能な頂点:** `dist`・`parent`・`parent_edge` が `None`、`order` に現れない、`path_to` が `None`。
- **有向辺:** `0 → 1` だけのグラフで、始点 1 から 0 に到達しない。
- **自己ループ:** 距離を変えず、`parent[s]` が `None` のまま。
- **同じ距離の候補が複数:** 0–1, 0–2, 1–3, 2–3 で、`parent[3] == Some(1)`（`edges(0)` で先に見つかる 1 が先にキューに入るため）。辺の入力順を変えると `parent[3]` が変わること。
- **並行辺:** `(0, 1)` を 2 本入れたとき、`parent_edge[1]` が小さい添字。
- **複数始点:** 距離が最も近い始点からの値になる。重複した始点と空の始点列。
- **始点の範囲外:** 始点に `n` を含むと release ビルドでも panic。`path_to(n)` も panic。
- **`path_to`:** 始点で `[s]`、パス状のグラフで端から端までの列。
- **0-1 BFS の重み 0 の閉路:** 重み 0 の辺で 0 → 1 → 2 → 0 を作り、すべて距離 0、`parent` が閉路を作らない（親をたどると始点に着く）。
- **0-1 BFS の更新:** 重み 1 の辺で先に見つけた頂点が、後から重み 0 の経路で短くなる例（0 →(1) 3、0 →(1) 1、0 →(0) 2、2 →(0) 3 で `dist[3] == Some(0)`、`parent[3] == Some(2)`）。
- **0-1 BFS の重みの検査:** 到達する辺に重み 2 があると release ビルドでも panic。到達しない頂点から出る重み 2 の辺では panic しない。`u8`・`usize`・`i64` の重みで使えること。
- **メソッド:** `g.bfs(s)`・`g.zero_one_bfs(s)` が自由関数と同じ結果を返す。
- **頂点 0 個:** `bfs(&g, [])` が長さ 0 の `Bfs` を返す。
- **完全グラフ:** $K_5$ で始点以外の距離がすべて 1、親がすべて始点、`order` が `s` に続いて `edges(s)` の順に並ぶ。
- **パス:** 長さ $n - 1$ のパスで端から `dist[n - 1] == Some(n - 1)`。辺を `(i, i + 1)` の順に入力して中央 `c` から始めると、`order` が `c, c - 1, c + 1, c - 2, …` と左右交互に並ぶ。
- **`order`:** 到達した頂点がちょうど 1 回ずつ現れ、`dist` が広義単調増加。複数始点では、重複を除いた始点が与えた順に先頭に並ぶ。
- **始点同士:** ある始点から別の始点に辺があっても、両方とも距離 0 で `parent` が `None`。
- **`parent_edge`:** 無向グラフで、辺 `parent_edge[v]` の両端が `parent[v]` と `v` であること。有向グラフでは向きが `parent[v]` から `v` であること。
- **始点の受け取り方:** 配列・`Vec`・範囲・`iter().copied()`・`Option` のどれを渡しても同じ結果になること（コンパイルが通ることでも確かめる）。
- **`path_to` と複数始点:** 経路の先頭が、最も近い始点（同じ距離なら先にキューに入った始点）であること。
- **0-1 BFS で全部の重みが 1:** `zero_one_bfs` の `dist` が `bfs` の `dist` と一致する。
- **0-1 BFS で全部の重みが 0:** 到達した頂点がすべて距離 0。
- **0-1 BFS の並行辺:** 同じ向きに重み 0 と 1 の辺があるとき、入力の順によらず距離が 0 の側で決まる。
- **0-1 BFS の自己ループ:** 重み 0・1 どちらの自己ループも距離を変えない。
- **0-1 BFS の重み 0 の閉路上の始点:** `parent[s]` が `None` のまま。
- **0-1 BFS の符号付きの重み:** `i32` の重み `-1` が到達する辺にあると panic。
- **0-1 BFS のキューの長さ:** 重み 0 と 1 が混ざった密なグラフで、キューに入れた回数が $n + m$ 以下であること（操作回数を数える）。

### 実行時間

release ビルドで、次がそれぞれ 1 秒以内に終わること。入力の条件・ビルド設定・実行環境をテストに記録する。

- `n = m = 5·10^5` の乱択の無向グラフと、長さ `5·10^5` のパスで `bfs`。
- `n = m = 5·10^5`、重みが乱択の 0・1 の有向グラフで `zero_one_bfs`。キューに入れた回数が `n + m` 以下であることも数える。
