# グラフ表現（隣接リスト）

辺のリストから隣接リストを作り、頂点ごとに出ていく辺を走査できるようにする。BFS・0-1 BFS（#41）や Dijkstra 法（#42）など、グラフのアルゴリズムが共通で受け取る入力の型とする。

| 項目 | 決めたこと |
|---|---|
| 型 | `Graph<W = ()>`。`W` は辺の重みで、重みなしは `()` |
| 内部表現 | CSR（頂点ごとの辺を一つの配列に連続して並べる）。構築後に辺は追加できない |
| 有向・無向 | 構築関数で選ぶ（`Graph::directed`・`Graph::undirected`）。型では区別しない |
| 頂点 | `0..n` の `usize` |
| 辺の添字 | 入力の順に `0, 1, …`。無向辺は両方向の要素が同じ添字を持つ |
| 走査順 | 頂点ごとに、辺の添字の昇順 |

## 擬似 `solve`

```rust
// 例 1: 重みなし無向グラフで、頂点 0 からの距離（BFS は #41 で部品にする予定）
let g = Graph::undirected(n, (0..m).map(|_| {
    let (u, v): (usize, usize) = read();
    (u - 1, v - 1)
}));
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

// 例 2: 重み付き有向グラフで最短距離（Dijkstra 法は #42 で部品にする予定）
let g = Graph::directed(n, (0..m).map(|_| {
    let (a, b, c): (usize, usize, u64) = read();
    (a, b, c)
}));
let mut dist = vec![u64::MAX; n];
let mut heap = BinaryHeap::from([Reverse((0, s))]);
dist[s] = 0;
while let Some(Reverse((d, u))) = heap.pop() {
    if d > dist[u] {
        continue;
    }
    for &Edge { to, weight, .. } in g.edges(u) {
        if chmin(&mut dist[to], d + weight) {
            heap.push(Reverse((dist[to], to)));
        }
    }
}

// 例 3: 木の辺ごとに答えを持つ（辺の添字を使う）
// AtCoder ABC146 D https://atcoder.jp/contests/abc146/tasks/abc146_d
let edges: Vec<(usize, usize)> = (0..n - 1).map(|_| {
    let (a, b): (usize, usize) = read();
    (a - 1, b - 1)
}).collect();
let g = Graph::undirected(n, &edges);
let mut color = vec![0; n - 1];
let mut stack = vec![(0, usize::MAX, 0)]; // (頂点, 親, 親との辺の色)
while let Some((u, parent, parent_color)) = stack.pop() {
    let mut c = 1;
    for e in g.edges(u).iter().filter(|e| e.to != parent) {
        if c == parent_color {
            c += 1;
        }
        color[e.id] = c;
        stack.push((e.to, u, c));
        c += 1;
    }
}
let k = (0..n).map(|u| g.degree(u)).max().unwrap();
```

例 3 では、子に向かう辺だけを見るために `e.to != parent` で親への辺を除いている。木には並行辺がないので、これで正しい。並行辺があるグラフで「来た辺」だけを除くときは、`e.id` を比べる。

## 抽象版のインターフェース

```rust
/// 頂点 u から出ていく辺。u は Graph::edges の引数で分かるので持たない。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge<W> {
    /// 行き先の頂点。
    pub to: usize,
    /// 重み。重みなしのグラフでは ()。
    pub weight: W,
    /// 入力での辺の添字。無向辺は両方向で同じ値。
    pub id: usize,
}

/// 頂点が 0..n の、重み W を持つグラフ。構築後は変更できない。
#[derive(Clone, Debug)]
pub struct Graph<W = ()> { /* start: Vec<usize>, adj: Vec<Edge<W>>, edge_count: usize */ }

/// Graph の構築関数が受け取る辺。(u, v) は重み () の辺、(u, v, w) は重み w の辺になる。
pub trait IntoEdge<W> {
    /// (始点, 終点, 重み) に変換する。
    fn into_edge(self) -> (usize, usize, W);
}
impl IntoEdge<()> for (usize, usize) { /* ... */ }
impl<W> IntoEdge<W> for (usize, usize, W) { /* ... */ }
impl IntoEdge<()> for &(usize, usize) { /* ... */ }
impl<W: Clone> IntoEdge<W> for &(usize, usize, W) { /* ... */ }

impl<W> Graph<W> {
    /// 有向グラフを作る。i 番目の辺 (u, v) は u から v への辺で、添字は i。
    /// 端点が n 以上なら panic。O(n + m)。
    pub fn directed(n: usize, edges: impl IntoIterator<Item = impl IntoEdge<W>>) -> Self;
    /// 無向グラフを作る。i 番目の辺 (u, v) は u から v と v から u の両方の要素になり、
    /// どちらも添字 i を持つ。重みは複製する。端点が n 以上なら panic。O(n + m)。
    pub fn undirected(n: usize, edges: impl IntoIterator<Item = impl IntoEdge<W>>) -> Self
    where
        W: Clone;
    /// 頂点数 n。
    pub fn vertex_count(&self) -> usize;
    /// 入力した辺の数 m。無向辺も 1 本と数える。
    pub fn edge_count(&self) -> usize;
    /// u から出ていく辺を、添字の昇順に並べたスライス。u >= n なら panic。O(1)。
    pub fn edges(&self, u: usize) -> &[Edge<W>];
    /// u から出ていく辺の行き先を、edges(u) と同じ順に返す。u >= n なら panic。
    pub fn neighbors(&self, u: usize) -> impl ExactSizeIterator<Item = usize> + DoubleEndedIterator + '_;
    /// u から出ていく辺の数（edges(u).len()）。u >= n なら panic。O(1)。
    pub fn degree(&self, u: usize) -> usize;
}
```

型は重みの型を引数に取る `Graph<W>` で、重みなしなら `Graph`（`Graph<()>`）、重み付きなら `Graph<u64>` のように書く。構築関数の型引数は辺の型から推論されるので、例 1・2 のように型注釈は要らない。

## 契約

- **頂点番号:** `0..n`。入力が 1 始まりなら、呼び出し側で 1 を引いてから渡す。端点が `n` 以上の辺があれば、release ビルドでも panic する。`n = 0` のグラフは辺を持てない。
- **辺の型:** `(usize, usize)` は重み `()` の辺、`(usize, usize, W)` は重み `W` の辺。それぞれの参照も受け取るので、辺のリストを後でも使うときは `&edges` を渡せる（重みは `Clone` する）。重みの型は辺の型から決まるので、重みを整数リテラルだけで書くと `i32` になる。`(0, 1, 5u64)` のように型を付けるか、入力から読んだ値を使う。
- **辺の添字:** 入力の順に `0..m`。`edge_count()` は `m`。添字を使うと、辺ごとの配列（使用済みの印、答えなど）を `e.id` で引ける。グラフから添字で辺の端点を取り出す操作は設けない。必要なら呼び出し側で辺のリストを残しておく。
- **無向辺の持ち方:** 辺 `i = (u, v, w)` は、`edges(u)` に `Edge { to: v, weight: w, id: i }`、`edges(v)` に `Edge { to: u, weight: w, id: i }` として現れる。重みは複製して二つの要素に持つので、`undirected` だけが `W: Clone` を求める。`directed` は重みを移動するので、`Clone` でない重みでも使える。片方の要素から逆向きの要素の位置を引く操作は設けない（最大流など逆辺の位置が必要な構造は、別の仕様で扱う）。
- **並行辺:** そのまま別の辺として残す。同じ行き先の要素が複数現れ、添字で区別できる。
- **自己ループ:** 有向なら `edges(u)` に 1 回現れ、`degree(u)` で 1 と数える。無向なら `edges(u)` に同じ添字で 2 回、続けて現れる。このため無向グラフの `degree(u)` では、自己ループを 2 と数える（次数の通常の定義と同じ）。
- **走査順:** `edges(u)` は添字の昇順に並ぶ。無向グラフの自己ループの 2 要素は隣り合う。`neighbors(u)` も同じ順。この順は契約に含め、BFS などで同じ距離の頂点を訪ねる順を入力から決められるようにする。
- **変更:** 構築後に辺の追加・削除はできない。辺を少しずつ加えながら連結性を調べる問題は [Union Find](../union-find/README.md) を使う。

## 実装と計算量

CSR（compressed sparse row）で持つ。`start[u]..start[u + 1]` が頂点 `u` の辺の範囲で、`adj` にすべての頂点の辺を頂点順に並べる。

[実装](../../../src/graph.rs)では、始点をキーにした安定な計数ソートで `adj` を並べ替える。入力を 1 回だけ読み、重みを持つ配列をもう一つ用意せずに済むよう、要素ごとに配置先を決めてから交換する。

1. 入力の辺を添字の順に読み、有向なら 1 要素、無向なら両方向の 2 要素を `adj` に追加する。各要素の始点を `positions` に記録し、始点ごとの要素数を `start` に数える。
2. `start` の累積和を取る。この時点の `start[u]` は、頂点 `u` の区間の**右端（含まない）**である。`start[n]` は全要素数になる。
3. `positions` を後ろから読む。始点が `u` なら `start[u]` を 1 減らし、その値で始点を上書きする。これが要素の配置先になる。後の要素から右詰めに割り当てるので、同じ始点の要素は入力順に並び、無向の自己ループの 2 要素も隣り合う。すべて割り当てると `start[u]` は区間の**左端**になる。
4. `positions[i] = j` が `i` と異なる間、`adj` と `positions` の両方で位置 `i` と `j` を交換する。配置先は重複しないので、交換のたびに位置 `j` が確定し、再び動くことはない。交換回数の合計は要素数以下である。

例えば始点が `[2, 0, 2, 1]` のとき、累積和を取った直後の `start` は `[1, 2, 4, 4]`。後ろから割り当てると、配置先は `[2, 0, 3, 1]`、最終的な `start` は `[0, 1, 2, 4]` になる。頂点 2 から出る辺は位置 2 と 3 に入力順で並ぶ。

| 操作 | 時間 | 備考 |
|---|---|---|
| `directed`・`undirected` | `O(n + m)` | 辺の変換・重みの複製を定数時間とする |
| `edges`・`degree`・`vertex_count`・`edge_count` | `O(1)` | |
| `neighbors(u)` の走査 | `O(degree(u))` | |

メモリは、`start` が `n + 1` 個の `usize`、`adj` が有向で `m` 個・無向で `2m` 個の `Edge<W>`。構築中だけ `adj` と同じ要素数の `usize` を `positions` に持つ。64 ビット環境で `Edge<u64>` が 24 バイトなら、`n = m = 5·10^5` の無向グラフで構築後は約 28 MB、構築中は約 36 MB になる。入力側のメモリと `Vec` の余剰容量は含めていない。

## 設計の判断

### CSR を選び、`Vec<Vec<_>>` を選ばない理由

競プロの入力では、辺をすべて読んでからグラフを使うことがほとんどである。この使い方では、次の理由で CSR が向く。

- 確保の回数が頂点数によらず、各頂点の辺が連続して並ぶので、走査がキャッシュに乗りやすい。`Vec<Vec<_>>` は頂点ごとに確保する。
- 構築関数が辺の列を一度に受け取るので、`solve` で書くのは 1 回の呼び出しになる。

辺をあとから足せない点が欠点だが、その用途は Union Find か、辺のリストを作り直して再構築することで足りる。辺を足しながら探索する用途が出てきたら、別の型として仕様を決める。

### 有向・無向を構築関数で選ぶ理由

型引数（`Graph<W, Directed>` など）で区別すると、提出コードの型注釈が長くなる。構築した後の操作（`edges`・`neighbors`）は有向・無向で同じなので、構築関数で選べば十分である。BFS・Dijkstra 法もどちらのグラフにも同じように使える。有向か無向かを後から問い合わせる操作は、用途がないので設けない。

### 辺の型をトレイト `IntoEdge` で受け取る理由

重みなしと重み付きで構築関数を分ける（`directed_unweighted` など）と、関数が 4 つに増える。`(usize, usize)` と `(usize, usize, W)` を `IntoEdge` で受け取れば、関数は 2 つで、`W` は辺の型から推論される。参照の実装もあるので、`&edges` と `edges.iter().copied()` のどちらでも渡せる。

ただし辺の列が要素の型を決めない場合（空の配列リテラル `[]` など）は推論できないので、`Graph::directed(n, Vec::<(usize, usize)>::new())` のように型を書く。入力から読んだ辺を渡す通常の使い方では問題にならない。

### 自由関数を設けない理由

照会はグラフ自身を対象にする操作なので、`edges(&g, u)` のような自由関数を足しても書く量は減らない。[Union Find](../union-find/README.md) と同じく、メソッドと関連関数だけにする。

### 辺の重みを要素に持つ理由

`Edge<W>` に重みを直接持たせ、`for &Edge { to, weight, .. } in g.edges(u)` と分解できるようにする。重みを添字で別の配列から引く形（`weights[e.id]`）にすると、Dijkstra 法の内側のループで書く量が増える。重みなしのとき `W = ()` は大きさ 0 なので、要素の大きさは増えない。

### petgraph との比較

[petgraph](https://docs.rs/petgraph/) は AtCoder の言語環境にあるが、自前で持つ。理由は次のとおり。

- Codeforces では外部クレートを使えず、ほかのジャッジでも使えるとは限らない。提出用の展開の仕組みにも乗らない。
- 頂点に `NodeIndex` を使うので、`usize` との変換が提出コードに現れる。
- アルゴリズムの戻り値（Dijkstra 法は `HashMap`）が、このライブラリのほかの部品と形が合わない。

一方で、辺を走査するときに添字・行き先・重みをまとめて返す形（petgraph の `EdgeRef`）と、構築後に変更しない CSR の型を用意する点は参考にした。

## 提出例の比較

ヘルパーを足すかどうかを、`Vec<Vec<_>>` を手で書く場合と `Graph` で書く場合で比べる。

```rust
// 例 1: 重みなし無向グラフ
// 手で書く場合
let mut g = vec![vec![]; n];
for _ in 0..m {
    let (u, v): (usize, usize) = read();
    g[u - 1].push(v - 1);
    g[v - 1].push(u - 1);
}
// Graph
let g = Graph::undirected(n, (0..m).map(|_| {
    let (u, v): (usize, usize) = read();
    (u - 1, v - 1)
}));

// 例 2: 重み付き有向グラフ
// 手で書く場合
let mut g = vec![vec![]; n];
for _ in 0..m {
    let (a, b, c): (usize, usize, u64) = read();
    g[a].push((b, c));
}
// Graph
let g = Graph::directed(n, (0..m).map(|_| {
    let (a, b, c): (usize, usize, u64) = read();
    (a, b, c)
}));

// 例 3: 辺の添字が要る無向グラフ
// 手で書く場合（添字を自分で持ち、両方向に同じ値を入れる）
let mut g = vec![vec![]; n];
for (i, &(a, b)) in edges.iter().enumerate() {
    g[a].push((b, i));
    g[b].push((a, i));
}
// Graph
let g = Graph::undirected(n, &edges);
```

- 例 1・2 では、行数はほとんど変わらない。`Graph` は、無向辺の逆向きの追加忘れと、1 始まりの補正を片方の端点だけに書く間違いを起こしにくくする（補正を辺の組を作る 1 か所にまとめられる）。
- 例 3 では、添字の付け方と両方向への追加をライブラリが受け持つ。
- `Graph` を使うと、BFS（#41）・Dijkstra 法（#42）に同じ型を渡せる。

`Graph::directed`・`Graph::undirected` だけで十分短いので、**ヘルパーは設けない**。1 始まりの入力を受け取る構築関数（`directed_one_indexed` など）も検討したが、`(u - 1, v - 1)` は辺を読む閉包の中で書くので、書く量はほとんど減らない。§2 の基準のどれも満たさない。

## 後続の仕様への引き継ぎ

- **BFS・Dijkstra 法（#41・#42）:** まず `&Graph<W>` を受け取るシグネチャで考える。距離の型と重みの型の関係（`W` と距離の型を同じにするか）は、それぞれの仕様で決める。
- **グリッド（#56）:** グリッドの各マスを頂点にする方法は、`Graph` を構築する関数を用意するか、隣接を閉包で与えるかを #56 で決める。複数の入力形を BFS が受け取る必要が出たときに、隣接の走査をトレイトにすることを検討する（AGENTS.md §2 の 4）。このページの `Graph` は、そのトレイトを実装する型の一つになる想定とする。#56 では `Grid::to_graph_by`・`Grid::to_graph` で `Graph` を構築する形に決め、トレイトは設けなかった（[グリッド](../grid/internals.md#グラフに変換する理由)）。
- **逆辺の位置:** 最大流など、逆向きの辺の位置を参照して更新する構造は、`Graph` とは別の型で扱う。

## 実装上の依存

ほかのモジュールに依存しない。

## 検証条件

[契約テスト](../../../tests/graph.rs)は `cargo test --release --test graph` で実行できる。Library Checker に直接対応する問題 ID はない。

[BFS の提出例](../../../examples/graph_bfs.rs)は `cargo run --release --example graph_bfs` で実行できる。頂点数 `n ≥ 1`、辺数 `m`、1 始まりの無向辺 `m` 本を読み、頂点 1 からの距離を頂点順に 1 行ずつ出力する。到達できない頂点には `-1` を出力する。

構築した結果は、愚直解（辺のリストを添字の順に読み、`Vec<Vec<Edge<W>>>` に `push` する）と比べる。乱択では頂点数 0〜8、辺の数 0〜20 で、並行辺と自己ループを含むグラフを作る。シードを固定し、失敗した入力を出力する。

### 固定ケース

- **頂点 0 個:** `Graph::directed(0, 空)`・`Graph::undirected(0, 空)` で `vertex_count() == 0`・`edge_count() == 0`。
- **頂点 1 個:** 辺なしで `edges(0)` が空、`degree(0) == 0`。
- **範囲外の頂点:** 端点が `n` の辺での構築、`edges(n)`・`neighbors(n)`・`degree(n)` が release ビルドでも panic すること。
- **有向と無向:** 同じ辺のリストから作り、有向では `edges(v)` に `u` が現れず、無向では現れること。
- **並行辺:** `(0, 1)` を 2 本入れたとき、`edges(0)` に `to == 1` の要素が添字 0・1 の順に 2 つあること。無向なら `edges(1)` にも 2 つあること。
- **自己ループ:** 有向の `(0, 0)` が `edges(0)` に 1 回、無向の `(0, 0)` が同じ添字で 2 回続けて現れ、`degree(0) == 2` であること。
- **走査順:** 辺の入力順を変えたとき、`edges(u)` が添字の昇順に並ぶこと。無向辺の要素が両端で同じ添字を持つこと。
- **重み:** 重み付きの辺の `weight` が入力どおりで、無向辺では両方向の要素で等しいこと。`Clone` だが `Copy` でない重み（`String` など）で無向グラフを、`Clone` でない重みで有向グラフを構築できること。
- **辺の型:** `(u, v)`・`(u, v, w)`・`&(u, v)`・`&(u, v, w)` のどれを渡しても、同じグラフになること。重みなしの辺から作ったグラフの型が `Graph<()>` に推論されること（コンパイルが通ることで確かめる）。
- **`neighbors`:** `edges(u)` の `to` と同じ列で、`len()` が `degree(u)` と一致し、`rev()` で逆順に走査できること。
- **`edge_count`:** 無向辺を 1 本と数えること。
- **変換・複製回数:** 所有する辺の変換は 1 本につき 1 回、重みの複製は有向で 0 回、無向で 1 本につき 1 回。

### 実行時間

- `n = m = 5·10^5` の重み付き無向グラフ（重みは `u64`）の構築と、全頂点の `edges` の走査が、release ビルドで 1 秒以内に終わること。入力の条件・ビルド設定・実行環境をテストに記録する。
