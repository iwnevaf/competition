# 深さ優先探索（DFS）

> **未実装の API。** このページは #77 の仕様で、ここに挙げる型・関数はまだ実装していない。実装 PR でこの表記を外す。

[グラフ表現](graph.md)の `Graph<W>` と根の列を受け取り、深さ優先探索の行きがけ順・帰りがけ順・親・深さを返す。部分木の集約・木 DP・連結成分の列挙を、再帰を書かずに `solve` 側のループで組み立てられるようにする。

| 項目 | 決めたこと |
|---|---|
| 入力 | `&Graph<W>` と根の列 `impl IntoIterator<Item = usize>`（森の走査） |
| 戻り値 | 構造体 `Dfs`。`preorder`・`postorder`・`parent`・`parent_edge`・`depth` を公開フィールドで持つ |
| 訪問順 | 再帰で書いた DFS と完全に一致する（子は `Graph::edges(u)` の順） |
| 実装 | 自前のスタックによる反復。再帰の深さに依存しない |
| 親の型 | `Option<usize>`。根と到達しない頂点は `None`（[BFS](bfs.md) と同じ） |
| 親へ戻る辺 | 特別扱いしない（訪問済みの判定だけで除かれる） |
| 経路復元 | `Dfs::path_to(v)` |
| 提供形 | 自由関数 `dfs(&g, roots)` とメソッド `g.dfs(roots)` の両方 |
| ヘルパー | 設けない |

## 擬似 `solve`

```rust
// 例 1: 頂点 0 を根とする木の部分木の大きさ（帰りがけ順で子から親へ集約）
let g = Graph::undirected(n, (0..n - 1).map(|_| {
    let (a, b): (usize, usize) = read();
    (a - 1, b - 1)
}));
let t = dfs(&g, [0]);
let mut size = vec![1usize; n];
for &v in &t.postorder {
    if let Some(p) = t.parent[v] {
        size[p] += size[v];
    }
}

// 例 2: 木 DP。頂点の重みの和が最大の独立集合
let mut dp: Vec<(u64, u64)> = w.iter().map(|&w| (0, w)).collect(); // (v を選ばない, 選ぶ)
for &v in &t.postorder {
    if let Some(p) = t.parent[v] {
        let (skip, take) = dp[v];
        dp[p].0 += skip.max(take);
        dp[p].1 += skip;
    }
}
let (skip, take) = dp[0];
println!("{}", skip.max(take));

// 例 3: 一般のグラフの連結成分を列挙する（全頂点を根の候補にした森）
let t = g.dfs(0..n);
let mut components: Vec<Vec<usize>> = vec![];
for &v in &t.preorder {
    if t.parent[v].is_none() {
        components.push(vec![]);
    }
    components.last_mut().unwrap().push(v);
}

// 例 4: 二部グラフ判定（深さの偶奇で塗り分け、全辺を確かめる）
let t = g.dfs(0..n);
let color: Vec<usize> = t.depth.iter().map(|d| d.unwrap() % 2).collect();
let bipartite = (0..n).all(|u| g.neighbors(u).all(|v| color[u] != color[v]));

// 例 5: 木の直径（Library Checker tree_diameter）
// https://judge.yosupo.jp/problem/tree_diameter
let edges: Vec<(usize, usize, u64)> = (0..n - 1).map(|_| read()).collect();
let g = Graph::undirected(n, &edges);
let farthest = |root: usize| {
    let t = g.dfs([root]);
    let mut d = vec![0u64; n];
    for &v in &t.preorder[1..] {
        d[v] = d[t.parent[v].unwrap()] + edges[t.parent_edge[v].unwrap()].2;
    }
    let x = (0..n).max_by_key(|&v| d[v]).unwrap();
    (d[x], x, t)
};
let (_, x, _) = farthest(0);
let (len, y, t) = farthest(x);
let path = t.path_to(y).unwrap(); // x から y への頂点の列
```

## 抽象版のインターフェース

```rust
/// DFS の結果。n はグラフの頂点数で、parent・parent_edge・depth は長さ n。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dfs {
    /// 到達した頂点を、初めて訪れた順（行きがけ順）に並べたもの。
    pub preorder: Vec<usize>,
    /// 到達した頂点を、すべての子を訪れ終えた順（帰りがけ順）に並べたもの。
    pub postorder: Vec<usize>,
    /// DFS 木での親。根と到達しない頂点は None。
    pub parent: Vec<Option<usize>>,
    /// parent[v] から v への辺の添字（Edge::id）。parent[v] が None なら None。
    pub parent_edge: Vec<Option<usize>>,
    /// DFS 木での根からの辺の本数。到達しない頂点は None。
    pub depth: Vec<Option<usize>>,
}

impl Dfs {
    /// DFS 木をたどった、根から v までの頂点の列（両端を含む）。
    /// v に到達していなければ None。v が根なら [v]。v >= n なら panic。O(depth[v] + 1)。
    pub fn path_to(&self, v: usize) -> Option<Vec<usize>>;
}

/// roots を順に見て、未訪問の頂点を根として深さ優先探索する。
/// roots は空でも重複してもよい。n 以上の頂点があれば panic。O(n + m)。
pub fn dfs<W>(g: &Graph<W>, roots: impl IntoIterator<Item = usize>) -> Dfs;

impl<W> Graph<W> {
    /// dfs(self, roots) と同じ。
    pub fn dfs(&self, roots: impl IntoIterator<Item = usize>) -> Dfs;
}
```

モジュール名は `depth_first_search` とする。

## 契約

- **訪問順:** 次の再帰による DFS と、`preorder`・`postorder`・`parent`・`parent_edge`・`depth` がすべて一致する。訪問済みかどうかは辺を見た時点で判定する。

  ```rust
  fn visit(g, u, d, out) {
      out.depth[u] = Some(d);
      out.preorder.push(u);
      for e in g.edges(u) {               // 辺の添字の昇順
          if out.depth[e.to].is_none() {
              (out.parent[e.to], out.parent_edge[e.to]) = (Some(u), Some(e.id));
              visit(g, e.to, d + 1, out);
          }
      }
      out.postorder.push(u);
  }
  for r in roots { if out.depth[r].is_none() { visit(g, r, 0, out); } }
  ```

- **根:** `roots` を与えた順に見て、未訪問なら新しい木の根にする。訪問済みの根と重複は無視する。`dfs(&g, 0..n)` で全頂点を覆う森になる。根に `n` 以上の頂点があれば release ビルドでも panic する。
- **[BFS](bfs.md) との違い:** BFS の複数始点は同時に始めるが、DFS の複数の根は順に一つずつ始める。
- **行きがけ順の性質:** 各木の頂点は `preorder` で連続して並び、根が先頭に来る。木の中では、各頂点の部分木も `preorder` で連続した区間になり、その頂点が区間の先頭に来る。`postorder` でも各部分木は連続し、その頂点が区間の末尾に来る。どちらの順でも、根付き木で「子より親が先」の集約は `preorder` を、「親より子が先」の集約は `postorder`（または `preorder` の逆順）を使える。
- **有向グラフ:** `edges(u)` の向きだけをたどる。有向グラフでは、木の辺以外に後退辺・前進辺・交差辺が残る。DAG では `postorder` の逆順がトポロジカル順になる。
- **無向グラフで親へ戻る辺:** 親は訪問済みなので、訪問済みの判定だけで除かれる。辺の添字で「来た辺」を除く処理はしない（後退辺の検出・橋・関節点が必要になったら別の仕様で扱う）。
- **自己ループ:** 辺の先が自分自身で訪問済みなので、無視される。
- **並行辺:** 同じ子への辺のうち、`edges(u)` で最初の辺（添字が最小の辺）が `parent_edge` になる。
- **`path_to`:** `parent` を `v` から根までたどって反転した列。木では根から `v` への唯一の路。

## 実装と計算量

スタックに `(頂点, 次に見る辺の位置)` を積む反復で書く。

1. 根 `r` が未訪問なら、`r` を訪問済みにして `preorder` に入れ、`(r, 0)` を積む。
2. スタックの先頭 `(u, i)` について、`i < degree(u)` なら `i` を 1 進め、辺 `edges(u)[i]` の先 `v` が未訪問なら、`v` を訪問済みにして `preorder` に入れ、`(v, 0)` を積む。
3. `i == degree(u)` なら `u` を `postorder` に入れて取り除く。

先頭の頂点の辺を一つずつ進めるので、再帰と同じ順になる。隣接頂点をまとめてスタックに積む書き方は、訪問済みの判定が積んだ時点になるため再帰と順が変わり（一般のグラフでは DFS 木にもならない）、採らない。

| 操作 | 時間 | 追加のメモリ |
|---|---|---|
| `dfs` | `O(n + m)` | スタック `O(n)`（深さぶん） |
| `path_to(v)` | `O(depth[v] + 1)` | 戻り値の `Vec` |

戻り値は `Option<usize>` の配列 3 本（各 16 バイト × `n`）と順の配列 2 本（各 8 バイト × 到達頂点数）。`n = 5·10^5` で約 32 MB。スタックはヒープ上の `Vec` なので、パス状の木（深さ `n - 1`）でもスタックオーバーフローしない。

## 設計の判断

### 結果を配列で返し、閉包を受け取らない理由

部分木の集約・木 DP は「子を処理してから親」の順に回せばよく、`postorder` を `for` で回すと `solve` のループとして書ける。閉包で行きがけ・帰りがけの処理を差し込む形（`dfs_with(g, r, |u| …, |u| …)`）は、DP の配列を両方の閉包から可変で借用できず、`RefCell` や引数での受け渡しが要る。配列を返す形は `O(n)` のメモリが増えるだけで、BFS と同じ使い方になる。

「頂点に入る・子から戻る」を交互に出力する問題（例: AtCoder ABC213 D https://atcoder.jp/contests/abc213/tasks/abc213_d）は、配列だけでは書きにくい。そうした例題が出てきたら、入る・出るの事象列を返す API を別の仕様 Issue で検討する。

### 返すものを `preorder`・`postorder`・`parent`・`parent_edge`・`depth` にする理由

- `postorder`・`parent`: 部分木の集約と木 DP（例 1・2）。
- `preorder`: 根からの累積（例 5）と連結成分の列挙（例 3）。
- `parent_edge`: 辺の重みや辺ごとの答えを引く（例 5、[グラフ表現](graph.md)の例 3）。
- `depth`: 二部グラフ判定（例 4）と訪問済みの判定。

どれも探索の途中で `O(n)` の追加だけで得られる。オイラーツアーの入る時刻・出る時刻（`tin`・`tout`）は、`preorder` で部分木が連続することから `tin[preorder[i]] = i`、`tout[v] = tin[v] + size[v]` で作れるので、フィールドにしない。Fenwick 木（#43）などと組み合わせる例題で必要になったら、ヘルパーとして検討する。

### 根を列で受け取る理由

単一の根は `[r]`、全頂点の森は `0..n` と同じ関数で書ける。BFS の始点と同じ受け取り方になる。

### 自由関数とメソッドの両方を設ける理由

[BFS](bfs.md) と同じ。実装は自由関数に置き、メソッドは `depth_first_search` モジュール内の `impl<W> Graph<W>` で定義する。

## 提出例の比較

ヘルパーを足すかどうかを、手で再帰を書く場合とライブラリを使う場合で比べる。

```rust
// 例 1: 部分木の大きさ
// 手で書く場合（再帰。n = 5·10^5 のパスではスタックが足りず、スレッドのスタックを広げる定型が要る）
fn subtree(g: &Graph, u: usize, p: usize, size: &mut [usize]) {
    size[u] = 1;
    for v in g.neighbors(u) {
        if v != p {
            subtree(g, v, u, size);
            size[u] += size[v];
        }
    }
}
let mut size = vec![0; n];
subtree(&g, 0, usize::MAX, &mut size);
// ライブラリ
let t = dfs(&g, [0]);
let mut size = vec![1usize; n];
for &v in &t.postorder {
    if let Some(p) = t.parent[v] {
        size[p] += size[v];
    }
}

// 例 3: 連結成分の列挙
// 手で書く場合（反復）
let mut seen = vec![false; n];
let mut components = vec![];
for r in 0..n {
    if seen[r] { continue; }
    seen[r] = true;
    let mut stack = vec![r];
    let mut comp = vec![];
    while let Some(u) = stack.pop() {
        comp.push(u);
        for v in g.neighbors(u) {
            if !seen[v] { seen[v] = true; stack.push(v); }
        }
    }
    components.push(comp);
}
// ライブラリ（擬似 solve の例 3）
```

- 手で書く再帰は短いが、深い木でスタックがあふれる。ライブラリは反復なので、その心配と定型が要らない。
- 木 DP は `postorder` と `parent` のループで書け、再帰の引数で親を渡す定型が要らない。

**ヘルパーは設けない**。検討して見送った候補は次のとおり。

- `subtree_sizes(&g, root) -> Vec<usize>`: 例 1 の 1 問だけで使い、集約のループは 5 行で書ける。木 DP の一般形（`fold_up(&t, init, merge)`）も、DP ごとに状態と結合が違い、閉包の型注釈が増えて書く量が減らない。
- `connected_components(&g) -> Vec<Vec<usize>>`: 連結成分の数や同じ成分かの判定は [Union Find](union-find.md) で足りる。列挙が繰り返し必要になったら、そのときに追加する（AGENTS.md §6 の「ヘルパーだけを足す例外」）。
- `tin`・`tout`: 上の「設計の判断」のとおり、使う例題が出てから。

## 実装上の依存

- [グラフ表現](graph.md)（`Graph`・`Edge`）。実装は #75 の後に着手する。

## 検証条件

Library Checker の [Tree Diameter](https://judge.yosupo.jp/problem/tree_diameter)（問題 ID `tree_diameter`）で、提出形の入力から出力までを確かめる（擬似 `solve` の例 5）。`n = 5·10^5` のパス状の木を含むので、反復の実装で深さに依存しないことも確かめられる。ほかに `graph/`・`tree/` の問題を確認したが、DFS だけで解けて出力が DFS の結果に直接対応する問題はなかった（`cycle_detection_undirected` は後退辺の検出、`vertex_add_subtree_sum` は Fenwick 木が必要で、範囲外）。

- **愚直解:** 「契約」に書いた再帰の DFS をテスト内に書き、`Dfs` 全体が一致することを確かめる。
- **乱択:** 頂点数 0〜8、辺の数 0〜20、有向と無向、並行辺と自己ループを含むグラフ、根の列は長さ 0〜3（重複を含む）と `0..n`。加えて乱択の木（頂点数 1〜30）で、部分木が `preorder`・`postorder` で連続することを確かめる。シードを固定し、失敗した入力を出力する。

### 固定ケース

- **頂点 1 個:** `dfs(&g, [0])` で `preorder == postorder == [0]`、`parent[0] == None`、`depth[0] == Some(0)`。
- **頂点 0 個・空の根:** `dfs(&g, [])` で全頂点が `None`、順の配列が空。
- **孤立点:** 根にすると単独の木になる。根にしなければ到達しない。
- **非連結なグラフ:** `dfs(&g, 0..n)` で全頂点を訪れ、木ごとに `preorder` が連続し、木の数が `parent` が `None` の頂点の数と一致する。
- **根の重複と訪問済みの根:** 根の列 `[0, 1, 0]` で、0 から 1 に到達するなら木は 1 つ。
- **パス状の深い木:** `n = 5·10^5` のパス（辺を 0–1, 1–2, … と、逆順の両方）で panic せず、`depth[n - 1] == Some(n - 1)`、`path_to(n - 1)` の長さが `n`。
- **星形の木:** 中心を根にすると `preorder == [0, 1, 2, …]`（辺の添字の順）。葉を根にすると深さが 2 以下。
- **子の訪問順:** 辺の入力順を変えると、子の訪問順が `edges(u)` の順に従って変わること。隣接頂点をまとめて積む実装と順が異なる例（0–1, 0–2, 1–2 の三角形で `preorder == [0, 1, 2]`、`parent[2] == Some(1)`）。
- **有向辺:** `0 → 1` だけのグラフで、根 1 から 0 に到達しない。DAG で `postorder` の逆順がトポロジカル順になる。
- **並行辺:** `(0, 1)` を 2 本入れたとき、`parent_edge[1] == Some(0)`。
- **自己ループ:** 無視され、`parent` が自分自身にならない。
- **根の範囲外:** 根に `n` を含むと release ビルドでも panic。`path_to(n)` も panic。
- **メソッド:** `g.dfs(roots)` が自由関数と同じ結果を返す。

### 実行時間

release ビルドで、次がそれぞれ 1 秒以内に終わること。入力の条件・ビルド設定・実行環境をテストに記録する。

- `n = 5·10^5` のパス状の木と、`n = m = 5·10^5` の乱択の無向グラフで `dfs(&g, 0..n)`。各辺を見る回数が有向で `m`・無向で `2m` 以下であることも数える。
