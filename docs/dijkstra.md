# Dijkstra 法

> #42 の仕様。ここで追加する API は未実装。

[Graph](graph.md) の非負重み付きグラフで、最も近い始点からの距離を求める。単一始点は [BFS](bfs.md) と同じく `[s]` で渡す。

## 提出例と使い分け

以下は入力と出力の変換を略した擬似 `solve`。`edges` は入力順の `(usize, usize, u64)` の列、`print_distances` は頂点順に距離を 1 行ずつ出力し、`None` を -1 とする。

### 全町から最寄りの病院まで（自作 dijkstra_distances）

双方向の道路を使う。入力は `n m k`、病院の頂点番号 k 個、道路 `u v w` が m 行。病院から逆向きにたどっても距離は同じなので一度の多始点探索で済む。

```rust
let g = Graph::undirected(n, edges);
// 全情報を得る場合は g.dijkstra(hospitals).dist
print_distances(g.dijkstra_distances(hospitals));
```

### 有向道路で目的地までの運賃（自作 dijkstra_distance）

入力は `n m s t` と有向辺 `u v w` が m 行。s から t までの最小運賃を 1 行で出力し、到達不能なら -1 とする。

```rust
let g = Graph::directed(n, edges);
// 経路も必要なら g.dijkstra_to([s], t).map(|r| r.dist)
match g.dijkstra_distance([s], t) {
    Some(d) => println!("{d}"),
    None => println!("-1"),
}
```

### 経路も出力する（[Library Checker shortest_path](https://judge.yosupo.jp/problem/shortest_path)）

```rust
let g = Graph::directed(n, edges);
let Some(r) = g.dijkstra_to([s], t) else {
    println!("-1");
    return;
};
let path = r.path();
println!("{} {}", r.dist, path.len() - 1);
for e in path.windows(2) {
    println!("{} {}", e[0], e[1]);
}
```

同じ始点から多数の目的地を調べる場合は `let r = g.dijkstra([s]);` を一度実行し、`r.dist[t]` と `r.path_to(t)` を使う。距離専用版では親・親辺・確定順を記録しない。4 形態で探索処理を共有し、単一始点専用のヘルパーは設けない。

## 公開 API

`dijkstra` モジュールに次を置き、クレート直下で公開する。宣言中の `Zero` は [algebra](algebra.md) のもの。

```rust
pub trait DijkstraWeight: Copy + Ord + Zero {
    fn checked_add(self, rhs: Self) -> Option<Self>;
}

pub struct Dijkstra<W> {
    pub dist: Vec<Option<W>>,
    pub parent: Vec<Option<usize>>,
    pub parent_edge: Vec<Option<usize>>,
    pub order: Vec<usize>,
}
impl<W> Dijkstra<W> {
    pub fn path_to(&self, v: usize) -> Option<Vec<usize>>;
}
pub struct DijkstraGoal<W> {
    pub dist: W,
    // 経路復元用の非公開フィールド
}
impl<W> DijkstraGoal<W> {
    pub fn path(&self) -> Vec<usize>;
}

pub fn dijkstra<W: DijkstraWeight>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Dijkstra<W>;
pub fn dijkstra_distances<W: DijkstraWeight>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>) -> Vec<Option<W>>;
pub fn dijkstra_to<W: DijkstraWeight>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<DijkstraGoal<W>>;
pub fn dijkstra_distance<W: DijkstraWeight>(g: &Graph<W>, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<W>;

impl<W: DijkstraWeight> Graph<W> {
    pub fn dijkstra(&self, sources: impl IntoIterator<Item = usize>) -> Dijkstra<W>;
    pub fn dijkstra_distances(&self, sources: impl IntoIterator<Item = usize>) -> Vec<Option<W>>;
    pub fn dijkstra_to(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<DijkstraGoal<W>>;
    pub fn dijkstra_distance(&self, sources: impl IntoIterator<Item = usize>, t: usize) -> Option<W>;
}
```

## 契約

- 重みと距離は同じ型。全プリミティブ整数型に固有の `checked_add` で実装する。通常の `Add` ではオーバーフローを判定できないため、この操作を要求する。非負値の加算は順序を保ち、正確な和が上限を超えるときだけ `None` を返すこと。
- 全辺の非負性は呼び出し側の前提。走査した辺が負なら両ビルドで panic。未走査の辺は検査しない。加算が上限を超えた候補は捨てる。非負なのでそこから表現可能な距離には戻らない。上限ちょうどは有効。到達不能または最短距離が上限を超える場合に限り距離は `None`。区別が必要なら十分広い型を使う。
- 始点列をすべて読み、重複を除いて距離 0 で開始する。空なら全点が未到達。頂点数 n 以上の始点・ゴール・`path_to` の引数は両ビルドで panic。空グラフでは始点なしの全点探索だけが有効。
- 全点版の 3 配列は長さ n。始点と距離なしの頂点は親・親辺とも `None`。他は最短路木の親と入力辺の添字。`order` は距離のある各頂点を一度ずつ確定順（距離の昇順、同距離可）に含む。親は子より先に確定する。同距離の順と最短路の選択は任意。
- `path_to(v)` は距離なしなら `None`。それ以外は両端を含む始点からの頂点列を `Some` で返す。ゴール指定の 2 形式は距離なしなら外側が `None`。到達時は `path()` で同じ条件の最短路を復元でき、ゴールが始点なら距離 0、経路は `[t]`。他頂点の暫定距離は公開しない。
- 同じ入力で `dijkstra_distances(S) == dijkstra(S).dist`。任意の有効な t で `dijkstra_distance(S, t) == dijkstra_to(S, t).map(|r| r.dist) == dijkstra(S).dist[t]`。自由関数とメソッドは同じ契約。

## 正しさと計算量

最小ヒープから古い候補を除き、最小距離の頂点を確定する。もっと短い道があれば、その道の最初の未確定頂点に既にもっと小さい候補があるはずなので矛盾する。ゴール指定時は t の確定直後、出辺を見る前に終了する。初回発見では終了しない。厳密に改善した場合だけ親を更新するため、重み 0 の閉路でも親をたどれば始点に着く。

m を隣接リストの辺数、k を重複込みの始点数とする。各出辺を高々 1 回調べ、ヒープへの追加は高々 n + m 回。全形式で最悪時間 O(k + (n + m) log(n + m + 2))、追加領域 O(n + m)。早期終了時も配列初期化に O(n) を要する。復元は返す頂点数 L に対し時間・追加領域 O(1 + L)。

## 検証条件

自作 2 問は 0 始まり、1 ≤ n ≤ 200000、0 ≤ m ≤ 500000、0 ≤ k ≤ n、0 ≤ w ≤ 10⁹。頂点は範囲内。次は手計算した入出力で、改行を `/` で表す。空の病院列は読み取りを省く。出力は完全一致で検査する。

| 問題 | 入力 | 出力 | 確認点 |
|---|---|---|---|
| dijkstra_distances | `6 5 2 / 0 4 / 0 1 5 / 1 2 2 / 2 3 1 / 3 4 3 / 2 5 4` | `0 / 5 / 4 / 3 / 0 / 8` | 複数始点 |
| dijkstra_distances | `2 0 0` | `-1 / -1` | 始点なし |
| dijkstra_distance | `3 3 0 2 / 0 2 10 / 0 1 2 / 1 2 3` | `5` | 初回発見後に改善 |
| dijkstra_distance | `2 1 1 0 / 0 1 0` | `-1` | 逆向き |
| dijkstra_distance | `1 0 0 0` | `0` | 始点と終点が同じ |

- `shortest_path` の公式サンプルで提出形を検証。距離と辺数、端点、辺の存在、連続性、頂点の重複がないこと、重みの和を検査し、異なる最短路も許す。並行辺の頂点対には最小重みを使う。
- 固定ケースに空グラフ、重複始点、全点始点、範囲外、負辺、自己ループ、並行辺、0 閉路、同距離、上限ちょうど、上限超過だけの経路と迂回路の共存を含める。小さい有向・無向グラフの乱択では u8 の重みを u128 に広げた Bellman-Ford 法と全点・全ゴールを照合し、失敗シードを残す。親辺と確定順も検査する。
- 自作例の上限で一本道と追加辺、孤立したゴールを用意し、各探索が release で 2 秒以内か、追加回数が上限内かを検証する。環境と条件を記録する。
- debug・release で近距離、遠距離、乱択、到達不能を比較する。全点・指定点ごとに構造体から距離だけを取り出す版と距離専用版の出力を毎回照合する。構築と経路復元を除き、配列の確保・解放を含め、順番を交互に替えて 20 回の中央値を記録する。速度差の有無にかかわらず両 API を提供する。
