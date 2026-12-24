# Dijkstra 法

[実装](../../../src/dijkstra.rs)・[契約テスト](../../../tests/dijkstra.rs)・[時間比較](../../../tests/dijkstra_compare.rs)

[Graph](../graph/README.md) の非負重み付きグラフで、最も近い始点からの距離を求める。単一始点は [BFS](../bfs/README.md) と同じく `[s]` で渡す。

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

`dijkstra` モジュールに次を置き、クレート直下で公開する。宣言中の `Zero` は [algebra](../algebra/README.md) のもの。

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

自作 2 問は 0 始まり、1 ≤ n ≤ 200000、0 ≤ m ≤ 500000、0 ≤ k ≤ n、0 ≤ w ≤ 10⁹。頂点は範囲内。次は Bellman–Ford 法でも確認した入出力で、改行を `/` で表す。空の病院列は読み取りを省く。出力は完全一致で検査する。

| 問題 | 名前 | 入力 | 出力 | 確認点 |
|---|---|---|---|---|
| dijkstra_distances | `multiple` | `6 5 2 / 0 4 / 0 1 5 / 1 2 2 / 2 3 1 / 3 4 3 / 2 5 4` | `0 / 5 / 4 / 3 / 0 / 8` | 複数始点 |
| dijkstra_distances | `empty` | `2 0 0` | `-1 / -1` | 始点なし |
| dijkstra_distance | `improve` | `3 3 0 2 / 0 2 10 / 0 1 2 / 1 2 3` | `5` | 初回発見後に改善 |
| dijkstra_distance | `unreachable` | `2 1 1 0 / 0 1 0` | `-1` | 逆向き |
| dijkstra_distance | `same` | `1 0 0 0` | `0` | 始点と終点が同じ |
| dijkstra_distances | `mark_trap` | `3 3 1 / 0 / 0 2 10 / 0 1 2 / 1 2 3` | `0 / 2 / 5` | 入れた時点で確定する誤りを検出する |
| dijkstra_distances | `zero_weight` | `3 2 1 / 0 / 0 1 0 / 1 2 0` | `0 / 0 / 0` | 重み 0 の辺 |
| dijkstra_distances | `above_u32` | `6 5 1 / 0 / 0 1 1000000000 / 1 2 1000000000 / 2 3 1000000000 / 3 4 1000000000 / 4 5 1000000000` | `0 / 1000000000 / 2000000000 / 3000000000 / 4000000000 / 5000000000` | 距離が u32 を超える |
| dijkstra_distances | `unreachable_parallel` | `4 4 1 / 0 / 0 1 7 / 0 1 3 / 1 1 0 / 2 3 1` | `0 / 3 / -1 / -1` | 並行辺・自己ループ・辺のある未到達の成分 |
| dijkstra_distances | `duplicate` | `2 1 2 / 1 1 / 0 1 4` | `4 / 0` | 重複した始点 |
| dijkstra_distance | `greedy_trap` | `4 4 0 3 / 0 1 1 / 1 3 100 / 0 2 2 / 2 3 2` | `4` | 貪欲法の誤りを検出する |
| dijkstra_distance | `zero_weight` | `3 2 0 2 / 0 1 0 / 1 2 0` | `0` | 重み 0 の辺 |
| dijkstra_distance | `above_u32` | `6 5 0 5 / 0 1 1000000000 / 1 2 1000000000 / 2 3 1000000000 / 3 4 1000000000 / 4 5 1000000000` | `5000000000` | 距離が u32 を超える |
| dijkstra_distance | `zero_cycle` | `4 4 0 3 / 0 1 0 / 1 2 0 / 2 0 0 / 2 3 5` | `5` | 重み 0 の閉路 |
| dijkstra_distance | `parallel_self_loop` | `2 3 0 1 / 0 0 0 / 0 1 7 / 0 1 3` | `3` | 自己ループと、重みの違う並行辺 |
| dijkstra_distance | `target_out_only` | `3 2 0 2 / 0 1 1 / 2 0 1` | `-1` | ゴールから出る辺しかない |

- `shortest_path` の公式サンプルで提出形を検証。距離と辺数、端点、辺の存在、連続性、頂点の重複がないこと、重みの和を検査し、異なる最短路も許す。並行辺の頂点対には最小重みを使う。
- 固定ケースに空グラフ、重複始点、全点始点、範囲外、負辺、自己ループ、並行辺、0 閉路、同距離、上限ちょうど、上限超過だけの経路と迂回路の共存を含める。小さい有向・無向グラフの乱択では u8 の重みを u128 に広げた Bellman-Ford 法と全点・全ゴールを照合し、失敗シードを残す。親辺と確定順も検査する。
- 自作例の上限で一本道と追加辺、孤立したゴールを用意し、各探索が release で 2 秒以内か、追加回数が上限内かを検証する。全点版では最大ヒープの誤用による再処理も検出するため、20 万頂点・50 万辺の無向グラフをシード 42 で生成する。始点は 0、両端点と重み（0〜10⁹）は乱択とし、半数を超える頂点に到達することを確認する。更新が止まるまで緩和する Bellman–Ford 法で全頂点の期待値を求め、提出形の出力と照合する。期待値の計算は時間制限に含めない。
- debug・release で近距離、遠距離、乱択、到達不能を比較する。全点・指定点ごとに構造体から距離だけを取り出す版と距離専用版の出力を毎回照合する。構築と経路復元を除き、配列の確保・解放を含め、順番を交互に替えて 20 回の中央値を記録する。速度差の有無にかかわらず両 API を提供する。

## 検証の実行方法

[最寄りの病院](../../../examples/dijkstra_distances.rs)・[運賃](../../../examples/dijkstra_distance.rs) は [提出形のテスト](../../../tests/problems/dijkstra.rs) でサンプル、各 50 個の乱択、上限の入力を確認する。提出形は両ビルドで `rustc --edition=2024 -O` を使い、上限入力の実行時間制限は debug で 10 秒、release で 2 秒とする。[shortest_path の提出例](../../../examples/library_checker_shortest_path.rs) は [Library Checker の手順](../../tools/library-checker.md#shortest-path-を検証する) で検査する。

```sh
cargo test --lib dijkstra
cargo test --test dijkstra
cargo test --test problems dijkstra
cargo test --release --lib dijkstra
cargo test --release --test dijkstra
cargo test --release --test problems dijkstra
cargo test --test dijkstra_compare -- --ignored --nocapture
cargo test --release --test dijkstra_compare -- --ignored --nocapture
```

### 距離だけを取り出すときの実測例

Linux x86_64、Xeon Platinum 8573C、rustc 1.100.1、Cargo の標準 test・release プロファイルで測定した。単位は μs。各欄は「距離専用 / 構造体から距離を取得」の順で、出力は全回一致した。計測値は負荷などで変わり、距離専用版が常に高速とは限らない。

| 入力 | debug 全点 | debug 指定点 | release 全点 | release 指定点 |
|---|---:|---:|---:|---:|
| 近距離 | 2133.04 / 2407.69 | 7.79 / 14.53 | 187.30 / 227.63 | 6.56 / 13.05 |
| 遠距離 | 1942.30 / 2337.70 | 2450.41 / 2458.82 | 225.36 / 256.23 | 199.18 / 214.23 |
| 乱択 | 33739.16 / 36847.69 | 7419.63 / 7800.02 | 6670.36 / 7161.25 | 1490.66 / 1445.28 |
| 未到達 | 33285.72 / 37393.81 | 32517.75 / 35219.23 | 6765.32 / 6615.46 | 5880.07 / 5774.89 |

始点は 0。近距離と遠距離では 0 から 19999 まで重み 1 の有向パスを作り、孤立点 20000 を加える。指定点は順に 10 と 19999。乱択と未到達では同じパス上の頂点間に乱択の有向辺 80001 本を追加し、指定点は順に 19999 と 20000。全点探索はゴールに依存しないため、同じグラフを 2 回ずつ測っている。各組で最初の 2 回を除き、上記条件の中央値を求めた。
