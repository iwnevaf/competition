# 幅優先探索（BFS）・0-1 BFS

[グラフ表現](../graph/README.md)の `Graph<W>` と始点の集合を受け取り、各頂点への最短距離と最短路木を返す。重みを無視して辺の本数を数える `bfs` と、重みが 0 か 1 の辺で重みの和を数える `zero_one_bfs` を同じ戻り値の型で提供する。

距離だけが必要なら `_distances`（全点）か `_distance`（指定点）、指定点への経路も必要なら `_to` を使う。[距離専用とゴール指定](#距離専用とゴール指定) に提出例と計測結果を示す。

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

// 例 3: s から t への最短路を 1 本出力する（なければ -1）。join(" ") は空白区切りで文字列にする略記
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

頂点数を `n`、辺数を `m`、重複を含む始点列の長さを `k` とする。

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
    /// v に到達していなければ None。v が始点なら [v]。v >= n なら panic。経路の頂点数に比例し、未到達なら O(1)。
    pub fn path_to(&self, v: usize) -> Option<Vec<usize>>;
}

/// 辺の重みを無視し、sources のどれかから各頂点への辺の本数の最小値を求める。
/// sources は空でも重複してもよい。n 以上の頂点があれば panic。O(n + m + k)。
pub fn bfs<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Bfs;

/// 重みが 0 か 1 の辺で、sources のどれかから各頂点への重みの和の最小値を求める。
/// 到達した頂点から出る辺の重みが 0・1 以外なら panic。n 以上の頂点があれば panic。O(n + m + k)。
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

モジュール名は `breadth_first_search` とする。`Zero`・`One` は既存の [`algebra`](../algebra/README.md)・[`monoid`](../monoid/README.md) のトレイトで、`u8`〜`u64`・`usize`・符号付き整数に実装済み。

## 契約

- **始点:** 複数の始点は同時に距離 0 から始める（多始点 BFS）。重複した始点は無視する。空なら全頂点が `None` になる。始点に `n` 以上の頂点があれば、release ビルドでも panic する。
- **距離:** `bfs` では辺の本数、`zero_one_bfs` では重みの和（＝重み 1 の辺の本数）。どちらも `usize` で数え、`n - 1` を超えない。
- **有向・無向:** `Graph::edges(u)` の辺だけをたどる。有向グラフでは辺の向きに従う。
- **自己ループ・並行辺:** 自己ループは距離を変えない。`bfs` で `parent[v] == Some(u)` のとき、`u` から `v` への並行辺のうち `edges(u)` の順で最初の辺（添字が最小の辺）が `parent_edge[v]` になる。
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

- **`zero_one_bfs` の同値な答えの選び方:** `dist` は一意。`parent` は「`dist[parent[v]] + (辺 parent_edge[v] の重み) == dist[v]` を満たし、親をたどると始点に着く」ことだけを保証し、どの候補を選ぶかは契約に含めない。`order` は距離の広義単調増加順で、同じ距離の頂点の並びは契約に含めない。
- **`zero_one_bfs` の重み:** `W::zero()`・`W::one()` と `==` で比べる。到達した頂点から出る辺を見たときに、どちらでもなければ release ビルドでも panic する。到達しない頂点から出る辺は確かめない。
- **`path_to`:** `parent` を `v` から始点までたどって反転した列。`bfs` では、最も近い始点からの最短路の一つになる。`zero_one_bfs` では、重みの和が `dist[v]` に等しい経路（重みの和が最小の経路の一つ）になる。

## 実装と計算量

[実装](../../../src/breadth_first_search.rs)では、始点の重複除去、両端キューの操作、親の記録を共通の `search` にまとめた。辺を通ると距離が 1 増えるかどうかを関数で渡す。

- `bfs` はどの辺でも距離を 1 増やすため、キューの末尾にだけ追加する。距離の小さい順に探索するので、初めて見つけた距離が最短になる。同じ距離では更新しないため、上の手続きと同じ順に親が決まり、各頂点は高々 1 回キューに入る。
- `zero_one_bfs` は両端キューに `(頂点, 距離)` を入れ、重み 0 の辺の先は先頭へ、重み 1 の辺の先は末尾へ入れる。取り出した距離が `dist` より大きければ捨てる（Dijkstra 法と同じ遅延削除）。キューに入るのは、始点として 1 回と、距離が更新されたときだけである。頂点 `u`（距離 `d`）を取り出して緩和するとき、先の頂点の距離は `d` か `d + 1` になる。取り出す距離は広義単調増加なので、ある頂点の距離が更新されるのは、未到達から値が付くときと、重み 1 の辺で付いた `d + 1` が重み 0 の辺で `d` に下がるときの高々 2 回である。したがって各頂点は高々 2 回入り、入れる回数の合計は $2n$ 以下、キューの長さは `O(n)`。頂点が初めて取り出されたときに距離が確定し、そのときに `order` へ入れる。

親には距離が確定した頂点だけを記録する。距離が等しい場合も、親は子より先に確定しているので、重み 0 の閉路があっても親をたどると必ず始点に着く。

始点の重複を除く前に `k` 個の要素をすべて読むため、時間に `O(k)` を含める。始点に重複がないときは `k ≤ n` なので探索は `O(n + m)`。経路復元では、返す頂点数を `L`（未到達なら 0）とする。通常の BFS なら到達時に `L = dist[v] + 1` だが、0-1 BFS では距離 0 の経路にも最大 `n` 頂点が含まれる。

| 操作 | 時間 | 追加のメモリ |
|---|---|---|
| `bfs` | `O(n + m + k)` | キュー `O(n)` |
| `zero_one_bfs` | `O(n + m + k)` | キュー `O(n)`（$2n$ 要素以下） |
| `path_to(v)` | `O(L + 1)` | 戻り値の `Vec` に `O(L)` |

戻り値は `Option<usize>` の配列 3 本（各 16 バイト × `n`）と `order`（8 バイト × 到達頂点数）。`n = 5·10^5` で約 28 MB。

## 設計の判断

### 距離を `Option<usize>` にする理由

番兵（`usize::MAX`）にすると、到達判定を忘れて `dist[v] + 1` を計算したときにオーバーフローする。`Option` なら到達しない場合の扱いが型で強制され、`-1` を出力する問題でも `d.map_or(-1, |d| d as i64)` の 1 か所で済む。メモリは倍になるが、`n = 5·10^5` でも問題にならない。

### 距離以外も返す理由

`parent`・`parent_edge`・`order` は、距離を求める途中で `O(n)` の追加だけで得られる。戻り値を構造体にして公開フィールドで持てば、距離だけ欲しいときは `bfs(&g, [s]).dist` と書け、経路復元や木の集約が必要になったときに関数を呼び直さずに済む。距離専用版と探索処理を共有すれば、親と確定順の記録を省きながら、探索の実装を一つに保てる。

### 始点を列で受け取る理由

単一始点は `[s]` と書けば済み、多始点 BFS（例 2）も同じ関数で書ける。単一始点専用の関数（`bfs_from(g, s)`）は、`[s]` の 2 文字を省くだけなので設けない。

### 0-1 BFS を同じ戻り値にする理由

0-1 BFS の距離も非負整数で `n - 1` を超えないので、`Bfs` をそのまま使える。重みの型 `W` は入力の読み方に合わせて `u8`・`usize`・`u64` などになるため、`Zero`・`One` で 0 と 1 を表す。重みが 0・1 以外のグラフは Dijkstra 法（#42）を使う。

### 自由関数とメソッドの両方を設ける理由

AGENTS.md §2 の方針に従う。実装は自由関数に置き、メソッドはそれを呼ぶだけにする。メソッドは `breadth_first_search` モジュール内で `impl<W> Graph<W>` として定義するので、`graph` モジュールはこのモジュールに依存しない。

### グリッドとの関係

グリッド（#56）を BFS で解く方法は #56 で決める。グリッドから `Graph` を作る形なら、この仕様をそのまま使える。#56 では `Grid::to_graph_by`・`Grid::to_graph` で `Graph` に変換する形に決めた（[グリッド](../grid/internals.md#グラフに変換する理由)）。隣接を閉包やトレイトで与える必要が出たら、そのときに隣接の走査をトレイトにすることを検討する（[グラフ表現](../graph/README.md)の「後続の仕様への引き継ぎ」）。このページでは `&Graph<W>` だけを受け取る。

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

Library Checker に対応する問題がないので、代表的な使い方ごとに例題を作り、[自作の例題で検証する](../../tools/self-made-problems.md)の手順で確かめる。頂点は 0 始まり。グラフの種類 `D` は 0 が無向、1 が有向（`D` のない例題は無向）。共通の制約は $1 \le N \le 5\cdot 10^5$、$0 \le M \le 5\cdot 10^5$、頂点番号は $0$ 以上 $N$ 未満。自己ループと並行辺を含んでよい。期待出力はライブラリと独立に書いた愚直解で求めた。表の入力・出力の `/` は改行を表し、辺は 1 本ずつ別の行に書く。`solve` の `join(" ")` は、要素を文字列にして空白でつなぐ処理の略記（`Iterator` には標準にない）。

### `bfs_distance`: 単一始点の距離

[提出例](../../../examples/bfs_distance.rs)・[サンプル](../../../tests/problems/bfs_distance)

**問題:** 頂点 $s$ から各頂点への辺の本数の最小値を求める。到達しなければ `-1`。

**入力・出力:**

```
N M D s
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
| `self_loop_only` | 始点に自己ループだけ | `1 1 0 0` / `0 0` | `0` |
| `directed_parallel` | 有向の並行辺と逆向きの辺 | `3 4 1 0` / `0 1` `0 1` `1 0` `2 1` | `0 1 -1` |
| `lifo_trap` | スタックで 2 から先に進むと、4 への距離を 3 で確定してしまう | `5 5 0 0` / `0 1` `0 2` `2 3` `3 4` `1 4` | `0 1 1 2 2` |
| `directed_lifo_trap` | 有向でも 2 経由より 1 経由の方が短い | `5 5 1 0` / `0 1` `0 2` `2 3` `3 4` `1 4` | `0 1 1 2 2` |
| `isolated_source` | 辺がなく、始点が 0 以外 | `2 0 0 1` | `-1 0` |
| `undirected_back` | 無向辺を入力と逆向きに 2 本たどる | `3 2 0 2` / `0 1` `1 2` | `2 1 0` |

### `bfs_multi_source`: 最も近い始点までの距離

[提出例](../../../examples/bfs_multi_source.rs)・[サンプル](../../../tests/problems/bfs_multi_source)

**問題:** $K$ 個の始点（$0 \le K \le 5\cdot 10^5$、重複してよい）のうち最も近いものから、各頂点への辺の本数の最小値を求める。グラフは無向。到達しなければ `-1`。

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
| `all` | 全頂点が始点 | `3 1 3` / `0 1 2` / `0 1` | `0 0 0` |
| `isolated_source` | 孤立した始点と、始点のない成分 | `5 2 2` / `4 0` / `0 1` `2 3` | `0 1 -1 -1 0` |
| `lifo_trap` | 始点が 1 個でも、スタックで先に見つけた経路が最短とは限らない | `5 5 1` / `0` / `0 1` `0 2` `2 3` `3 4` `1 4` | `0 1 1 2 2` |
| `adjacent_sources` | 隣接する始点はどちらも探索前に距離 0 にする | `3 2 2` / `0 1` / `0 1` `1 2` | `0 0 1` |
| `path_two_ends` | パスの両端が始点。中央で両方からの距離が等しくなる | `7 6 2` / `0 6` / `0 1` `1 2` `2 3` `3 4` `4 5` `5 6` | `0 1 2 3 2 1 0` |

### `bfs_shortest_path`: 最短路の復元

[提出例](../../../examples/bfs_shortest_path.rs)・[サンプル](../../../tests/problems/bfs_shortest_path)

**問題:** 無向グラフで、頂点 $s$ から終点 $t$ への最短路を 1 本求める（グラフの種類の欄はない）。

**入力・出力:**

```
N M s t
u_0 v_0
…
```

到達しなければ `-1` を出力する。到達するなら、1 行目に辺の本数 $L$、2 行目に経路の頂点 $s = x_0, x_1, \dots, x_L = t$ を空白区切りで出力する。最短路は複数ありうるので、チェッカーで「$x_0 = s$、$x_L = t$、隣り合う頂点の間に辺があり、$L$ が愚直解の距離と等しい」ことを確かめる。下の期待出力は `bfs` の契約どおりの経路で、提出例はこれと完全に一致することも確かめる。

```rust
match g.bfs_to([s], t) {
    Some(result) => {
        let path = result.path();
        println!("{}", result.dist);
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
| `long_path` | パスの端から端（辺が逆順） | `4 3 3 0` / `2 3` `1 2` `0 1` | `3` / `3 2 1 0` |
| `self_loop_parallel` | 自己ループと並行辺を通らない | `3 4 0 2` / `0 0` `0 1` `0 1` `1 2` | `2` / `0 1 2` |
| `cycle_shortcut` | 入力順の DFS では長さ 3 の経路が先に見つかるが、終点には 1 辺で届く | `4 4 0 3` / `0 1` `1 2` `2 3` `3 0` | `1` / `0 3` |
| `middle_shortcut` | 始点からの 3 本の分岐のうち中央だけが最短。先頭と末尾のどちらから深く進んでも遠回りになる | `7 8 0 6` / `0 1` `0 2` `0 3` `1 4` `4 6` `2 6` `3 5` `5 6` | `2` / `0 2 6` |
| `lifo_trap` | スタックで 2 から先に進むと、長さ 3 の経路で終点の親が決まってしまう | `5 5 0 4` / `0 1` `0 2` `2 3` `3 4` `1 4` | `2` / `0 1 4` |
| `adjacent` | 始点と終点を結ぶ 1 辺だけ | `2 1 0 1` / `0 1` | `1` / `0 1` |
| `single_vertex` | 頂点 1 個・辺なし | `1 0 0 0` | `0` / `0` |
| `same_self_loop` | 始点と終点が同じときは自己ループを通らない | `2 2 0 0` / `0 0` `0 1` | `0` / `0` |
| `unreachable_component` | 終点に辺があっても、始点と別の連結成分にある | `4 2 0 3` / `0 1` `2 3` | `-1` |
| `deep_tie` | 頂点 5 の隣接順は 3、4 だが、キューから先に取り出す 4 が親になる | `6 6 0 5` / `0 1` `0 2` `2 3` `1 4` `3 5` `4 5` | `3` / `0 1 4 5` |

### `zero_one_bfs_distance`: 重みが 0 か 1 の距離

[提出例](../../../examples/zero_one_bfs_distance.rs)・[サンプル](../../../tests/problems/zero_one_bfs_distance)

**問題:** 各辺の重み $c_i$ が 0 か 1 のグラフで、頂点 $s$ から各頂点への重みの和の最小値を求める。到達しなければ `-1`。

**入力・出力:**

```
N M D s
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
| `zero_self_loop` | 重み 0・1 の自己ループ | `2 3 1 0` / `0 0 0` `0 0 1` `0 1 1` | `0 1` |
| `directed_zero_back` | 重み 0 の逆向きの辺は使えない | `3 2 1 0` / `0 1 1` `2 1 0` | `0 1 -1` |
| `mixed` | 本数が多くても重みの和が小さい経路 | `6 6 1 0` / `0 1 1` `1 2 1` `2 3 1` `0 4 0` `4 5 1` `5 3 0` | `0 1 2 1 0 1` |
| `parallel_zero_first` | 並行辺のうち重み 0 の辺を先に入力する | `2 2 1 0` / `0 1 0` `0 1 1` | `0 0` |
| `isolated_source` | 辺がなく、始点が 0 以外 | `2 0 0 1` | `-1 0` |
| `undirected_back` | 重み 1、0 の無向辺を入力と逆向きにたどる | `3 2 0 0` / `1 0 1` `2 1 0` | `0 1 1` |
| `directed_one_back` | 同じ辺を有向にすると重み 1 の辺を逆向きにたどれない | `3 2 1 0` / `1 0 1` `2 1 0` | `0 -1 -1` |

### 乱択と実行時間

- 乱択: 各例題で頂点数 1〜8、辺の数 0〜20 の入力を作り、`bfs` 系は Floyd–Warshall 法、`zero_one_bfs_distance` は Bellman–Ford 法の愚直解と比べる。`bfs_shortest_path` はチェッカーで確かめる。
- 実行時間: 各例題で $N = M = 5\cdot 10^5$ の乱択の入力と、制約上限の $5\cdot 10^5$ 頂点のパス（`zero_one_bfs_distance` は重みの全部が 0・全部が 1・乱択の 3 通り）を、入出力を含めて 2 秒以内に処理すること（提出形全体の時間。下の検証条件の 1 秒はライブラリの関数だけの時間）。

[提出形のテスト](../../../tests/problems/bfs.rs)では、大きな入力でも出力を検査する。距離は入力の辺から独立に隣接リストを作り、二分ヒープを使う Dijkstra 法で求める。多始点の乱択では始点数も上限の 50 万にする。50 万頂点のパスでは端から端までの辺数が 499999 になるため、距離を `u8` や `u16` で保持する誤りも検出できる。0-1 BFS ではすべての重みが 1 のパスでこの境界を確かめる。答えの検査時間は制限に含めない。

## 実装上の依存

- [グラフ表現](../graph/README.md)（`Graph`・`Edge`）。#75 で実装済み。
- `zero_one_bfs` は [`algebra`](../algebra/README.md) の `Zero` と [`monoid`](../monoid/README.md) の `One`。

## 検証条件

Library Checker に重みなしの最短路や 0-1 BFS の問題はない（`shortest_path` は一般の非負重みで、Dijkstra 法の検証に使う）。そのため問題 ID はなく、上の「自作の例題」で提出形を確かめ、ライブラリの単体テストでは愚直解との乱択比較で検証する。

- **`bfs` の愚直解:** 「契約」に書いた手続きをテスト内に書き、`Bfs` 全体（`order`・`parent` を含む）が一致することを確かめる。距離は Floyd–Warshall 法（辺の重みを 1 とする）とも比べる。
- **`zero_one_bfs` の愚直解:** 距離を Bellman–Ford 法（`n` 回の緩和）と比べる。`parent`・`parent_edge` は、`dist[parent[v]] + (辺 parent_edge[v] の重み) == dist[v]`、辺 `parent_edge[v]` が `parent[v]` から `v` への辺であること、親をたどると始点に着くことを確かめる。`order` は `dist` の広義単調増加と、到達した頂点ちょうど 1 回ずつであることを確かめる。
- **乱択:** 頂点数 0〜8、辺の数 0〜20、有向と無向、並行辺と自己ループを含むグラフ、始点の数 0〜3（重複を含む）。シードを固定し、失敗した入力を出力する。

### 固定ケース

- **孤立した始点:** 辺のない頂点を始点にすると、`dist` は始点だけ `Some(0)`、`order == [s]`。
- **到達不能な頂点:** `dist`・`parent`・`parent_edge` が `None`、`order` に現れない、`path_to` が `None`。
- **有向辺:** `0 → 1` だけのグラフで、始点 1 から 0 に到達しない。
- **自己ループ:** 距離を変えず、`parent[s]` が `None` のまま。
- **同じ距離の候補が複数:** 辺を 0–1, 0–2, 1–3, 2–3 の順に入力し始点 0 で、`parent[3] == Some(1)`（`edges(0)` で先に見つかる 1 が先にキューに入るため）。0–2 を 0–1 より先に入力すると `parent[3] == Some(2)` になること。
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
- **パス:** 長さ $n - 1$ のパスで端から `dist[n - 1] == Some(n - 1)`。$n$ を奇数とし、辺を `(i, i + 1)` の順に入力して中央 `c = (n - 1) / 2` から始めると、`order` が `c, c - 1, c + 1, c - 2, …` と左右交互に並ぶ。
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
- **0-1 BFS の重みの検査（到達済みの先）:** 始点から始点への重み 2 の自己ループや、距離が確定済みの頂点へ向かう重み 2 の辺でも panic すること（緩和するときだけ検査する実装を見逃さない）。
- **0-1 BFS の複数始点:** 始点の間に重み 0 の辺がある場合、重複した始点、空の始点列（全頂点 `None`）、頂点 0 個のグラフ。
- **0-1 BFS の `path_to`:** 隣り合う頂点の間に辺があり、`parent_edge` の重みの和が `dist[v]` に等しいこと。
- **`bfs` は重みを無視する:** `Graph<u64>` に重み 0 や $10^{18}$ の辺を入れても、辺の本数を返すこと。`Clone` でない重みの有向グラフでも `bfs` を呼べること（コンパイルが通ることで確かめる）。
- **全頂点が始点:** `bfs(&g, 0..n)` で全頂点が距離 0、`parent` がすべて `None`、`order == [0, 1, …, n - 1]`。
- **長いパスの `path_to`:** 長さ $5\cdot 10^5$ のパスで、端から端への `path_to` が長さ $n$ の列を返すこと。
- **0-1 BFS のキューの長さ:** 重み 0 と 1 が混ざった密なグラフで、有向と無向のそれぞれで、キューに入れた回数が $2n$ 以下であること（操作回数を数える）。

### 実行時間

[探索のテスト](../../../tests/bfs.rs)と[キューへの追加回数のテスト](../../../src/breadth_first_search/tests.rs)は `cargo test --release --lib --test bfs` で実行する。提出例は `cargo test --release --test problems` で検証する。

release ビルドで、次がそれぞれ 1 秒以内に終わること。入力の条件・ビルド設定・実行環境をテストに記録する。

- `n = m = 5·10^5` の乱択の無向グラフと、長さ `5·10^5` のパスで `bfs`。
- `n = m = 5·10^5`、重みが乱択の 0・1 の有向グラフと無向グラフで `zero_one_bfs`。キューに入れた回数が `2n` 以下であることも数える。

## 距離専用とゴール指定

共通の `search` に、距離を改善したときと頂点を確定したときの処理を渡す。全点の最短路木が必要なら親・親辺・確定順、指定点までの経路が必要なら親だけを記録する。距離専用版はどちらの処理も空にして、これらの配列を確保しない。

### 提出例の比較

上の自作例題で、構造体から距離を取り出す式と距離専用の式を入れ替える。どちらも 1 行で書ける。距離専用版は親・親辺・確定順を確保せずに探索する。単一始点に限定したヘルパーは追加しない。

| 例題 | 構造体から取得 | 距離専用 |
|---|---|---|
| bfs_distance | `g.bfs([s]).dist` | `g.bfs_distances([s])` |
| bfs_multi_source | `g.bfs(sources).dist` | `g.bfs_distances(sources)` |
| zero_one_bfs_distance | `g.zero_one_bfs([s]).dist` | `g.zero_one_bfs_distances([s])` |

`bfs_shortest_path` の経路は `g.bfs([s]).path_to(t)` と `g.bfs_to([s], t).map(|r| r.path())` で同じになる。後者は t が確定すれば残りの探索を省ける。

### シグネチャ

既存の `breadth_first_search` モジュールに置き、クレート直下で公開する。

```rust
pub struct BfsGoal {
    pub dist: usize,
    // 経路復元用の非公開フィールド
}
impl BfsGoal {
    pub fn path(&self) -> Vec<usize>;
}

pub fn bfs_distances<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Vec<Option<usize>>;
pub fn bfs_to<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<BfsGoal>;
pub fn bfs_distance<W>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<usize>;

pub fn zero_one_bfs_distances<W: Copy + PartialEq + Zero + One>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Vec<Option<usize>>;
pub fn zero_one_bfs_to<W: Copy + PartialEq + Zero + One>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<BfsGoal>;
pub fn zero_one_bfs_distance<W: Copy + PartialEq + Zero + One>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<usize>;

impl<W> Graph<W> {
    pub fn bfs_distances(&self, sources: impl IntoIterator<Item = usize>) -> Vec<Option<usize>>;
    pub fn bfs_to(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<BfsGoal>;
    pub fn bfs_distance(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<usize>;
}
impl<W: Copy + PartialEq + Zero + One> Graph<W> {
    pub fn zero_one_bfs_distances(&self, sources: impl IntoIterator<Item = usize>) -> Vec<Option<usize>>;
    pub fn zero_one_bfs_to(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<BfsGoal>;
    pub fn zero_one_bfs_distance(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<usize>;
}
```

### 追加の契約

- 自由関数とメソッドは同じ契約。始点列は最後まで読み、重複と空列を許す。範囲外の始点・ゴールは両ビルドで panic。全点距離は長さ n。空の始点列なら全要素が `None`。
- 有効な同一入力で、各探索を F と書くと `F_distances(S) == F(S).dist`。任意の有効な t で `F_distance(S, t) == F_to(S, t).map(|r| r.dist) == F(S).dist[t]`。未到達なら両ゴール指定版が `None`、始点なら距離 0、経路は `[t]`。
- ゴール指定版は古い候補を捨て、t をキューから取り出して確定した直後、出辺を見る前に終了する。通常の BFS は重みを無視する。0-1 BFS は初回発見後に改善できるため発見時には終了しない。走査した辺の重みが 0・1 以外なら両ビルドで panic。早期終了で未走査の辺は検査しない。
- `path()` は両端を含む最短路の頂点列を返す。BFS は既存の始点順・入力辺順に従い、0-1 BFS は同距離なら任意の最短路を許す。確定前の他頂点の距離は公開しない。
- 全形式とも既存のキューの順序と緩和条件を保つので、確定までの正しさと追加回数の上限は上記と同じ。最悪時間 O(n + m + k)、追加領域 O(n)。早期終了時も距離配列の初期化は O(n)。経路は呼び出したときに復元し、時間・追加領域は頂点列の長さに比例する。

### 自作例題と追加の検証条件

[`bfs_target`](../../../examples/bfs_target.rs) と [`zero_one_bfs_target`](../../../examples/zero_one_bfs_target.rs) では、有向グラフで s から t までの最小辺数と最小重み和をそれぞれ求める。上の自作例題の共通制約を使う。入力は `N M s t` の後に M 行の `u v w`（w は 0 または 1）。出力は距離を 1 行、未到達なら -1。次は Bellman–Ford 法でも確認した期待値で、各列と完全一致させる。

| 名前 | 入力 | bfs_target | zero_one_bfs_target | 確認点 |
|---|---|---|---|---|
| `improvement` | `3 3 0 2 / 0 2 1 / 0 1 0 / 1 2 0` | 1 | 0 | 初回発見後の改善 |
| `unreachable` | `2 1 1 0 / 0 1 0` | -1 | -1 | 未到達 |
| `same` | `1 0 0 0` | 0 | 0 | 始点がゴール |
| `lifo_trap` | `5 5 0 4 / 0 1 1 / 0 2 1 / 2 3 1 / 3 4 1 / 1 4 1` | 2 | 2 | スタックを使う誤りを検出する |
| `zero_edge` | `2 1 0 1 / 0 1 0` | 1 | 0 | 重みを足す誤りを検出する |
| `long_zero_chain` | `5 5 0 4 / 0 4 1 / 0 1 0 / 1 2 0 / 2 3 0 / 3 4 0` | 1 | 0 | 先に重み 1 で見つけたゴールが、後から重み 0 の鎖で短くなる |
| `zero_cycle` | `4 4 0 3 / 0 1 0 / 1 2 0 / 2 0 0 / 2 3 1` | 3 | 1 | 重み 0 の閉路を通ってゴールに着く |
| `parallel_self_loop` | `2 3 0 1 / 0 0 0 / 0 1 1 / 0 1 0` | 1 | 0 | 自己ループと、重みの違う並行辺 |
| `target_zero` | `3 2 2 0 / 2 1 1 / 1 0 0` | 2 | 1 | 始点が 0 以外で、ゴールが 0 |
| `target_out_only` | `3 2 0 2 / 0 1 1 / 2 0 0` | -1 | -1 | ゴールから出る辺しかない |

```rust
let g = Graph::directed(n, edges); // 入力順の (usize, usize, u8)
let d = g.bfs_distance([s], t); // bfs_target
// zero_one_bfs_target では上の行を次に置き換える
// let d = g.zero_one_bfs_distance([s], t);
println!("{}", d.map_or(-1, |x| x as i64));
```

### 重み 0・1 の最短路の復元

[`zero_one_bfs_shortest_path`](../../../examples/zero_one_bfs_shortest_path.rs) は `zero_one_bfs_target` と同じ入力と制約で、最小重み和と最短路を求める。到達不能なら -1、到達時は 1 行目に最小重み和、2 行目に両端を含む頂点列を出力する。

```rust
match g.zero_one_bfs_to([s], t) {
    Some(result) => {
        println!("{}", result.dist);
        println!("{}", result.path().iter().join(" "));
    }
    None => println!("-1"),
}
```

[固定サンプル](../../../tests/problems/zero_one_bfs_shortest_path) は頂点列が一意で、出力例との一致も確認する。乱択では複数の最短路を許し、チェッカーで端点、頂点の重複がないこと、辺の向きと最小重み和を検査する。重み 0 の辺があるため、辺数は距離と一致しなくてもよい。

| 名前 | 入力 | 出力 | 確認点 |
|---|---|---|---|
| `improvement` | `3 3 0 2 / 0 2 1 / 0 1 0 / 1 2 0` | `0 / 0 1 2` | 初回発見後に親を更新 |
| `zero_cycle` | `4 4 0 3 / 0 1 0 / 1 2 0 / 2 0 0 / 2 3 1` | `1 / 0 1 2 3` | 重み 0 の閉路 |
| `parallel_self_loop` | `2 3 0 1 / 0 0 0 / 0 1 1 / 0 1 0` | `0 / 0 1` | 並行辺の最小重み |
| `same` | `1 0 0 0` | `0 / 0` | 始点とゴールが同じ |
| `unreachable` | `2 1 1 0 / 0 1 0` | `-1` | 到達不能 |

### 追加の検証条件

- 既存の固定・乱択ケースで全ゴールの等式を検査する。小規模では辺のコストを各仕様に合わせた愚直解とも照合し、失敗シードを保存する。経路の始点、終点、辺、費用と頂点の重複がないことを検査する。0-1 BFS の並行辺には最小重みを使う。
- 空列、重複、範囲外、0 閉路、同距離、ゴールの出辺だけが不正な場合も含める。最後の例で 0-1 BFS の全点版は panic、ゴール指定版は正常終了する。
- 上記の release での時間上限と追加回数の検査を各形式にも適用する。debug・release の両方で近距離、遠距離、乱択、未到達を比較する。全点・指定点ごとに構造体から距離だけを取り出す版と距離専用版の出力を毎回照合する。構築と経路復元を除き、配列の確保・解放を含め、順番を交互に替えて 20 回の中央値を記録する。速度差の有無にかかわらず両 API を提供する。

### 距離だけを取り出す場合の実測

[比較テスト](../../../tests/bfs.rs) は次のコマンドで個別に実行する。

```sh
cargo test --test bfs compare_bfs_distances -- --ignored --nocapture
cargo test --release --test bfs compare_bfs_distances -- --ignored --nocapture
```

Linux x86_64、Intel Xeon Platinum 8573C、rustc 1.100.1。表の値は **構造体から距離を取得 / 距離専用** の順で、単位は ms。最初の 2 組を除外し、続く 20 組の中央値を各方式で求めた。全試行で出力は一致した。速度差は環境に依存し、release の 0-1 BFS の指定点が未到達の例では距離専用の方がわずかに遅かった。

- 始点は 0。近距離・遠距離は 20,000 頂点の有向パス（重み 1 と 0 が交互）で、ゴールは 10 と 19,999。
- 乱択・未到達は 20,000 頂点に乱択で 80,000 本の有向辺を張り、重み 1 の有向パスと孤立点を追加した。ゴールは 19,999 と孤立点 20,000。全点版はゴールを使わないため各組内で同じ入力を再計測している。

| ビルド | 条件 | BFS 全点 | BFS 指定点 | 0-1 BFS 全点 | 0-1 BFS 指定点 |
|---|---|---:|---:|---:|---:|
| debug | 近距離 | 1.956 / 1.498 | 0.014 / 0.008 | 2.021 / 1.551 | 0.014 / 0.008 |
| debug | 遠距離 | 1.953 / 1.568 | 1.543 / 1.537 | 2.140 / 1.628 | 1.725 / 1.717 |
| debug | 乱択 | 6.364 / 5.903 | 1.999 / 1.716 | 7.140 / 5.877 | 1.594 / 1.395 |
| debug | 未到達 | 20.856 / 15.690 | 9.172 / 7.783 | 9.524 / 6.670 | 6.746 / 6.180 |
| release | 近距離 | 0.291 / 0.149 | 0.013 / 0.007 | 0.193 / 0.153 | 0.013 / 0.007 |
| release | 遠距離 | 0.195 / 0.149 | 0.170 / 0.164 | 0.614 / 0.381 | 0.178 / 0.163 |
| release | 乱択 | 1.373 / 1.076 | 0.569 / 0.523 | 1.986 / 1.763 | 0.577 / 0.435 |
| release | 未到達 | 1.204 / 1.049 | 1.016 / 0.981 | 1.916 / 1.605 | 1.579 / 1.593 |
