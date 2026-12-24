# DFS の内部

[`dfs`](README.md) を使うだけなら読まなくてよい。

## 正しさと計算量

### 訪問順

次の再帰による DFS と、`preorder`・`postorder`・`parent`・`parent_edge`・`depth` がすべて一致する。訪問済みかどうかは辺を見た時点で判定する。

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

- **[BFS](../bfs/README.md) との違い:** BFS の複数始点は同時に始めるが、DFS の複数の根は順に一つずつ始める。
- **有向グラフ:** 木の辺以外に、後退辺・前進辺・交差辺が残る。
- **無向グラフで親へ戻る辺:** 親は訪問済みなので、訪問済みの判定だけで除かれる。辺の添字で「来た辺」を除く処理はしない（後退辺の検出・橋・関節点が必要になったら別の仕様で扱う）。

### 実装

[実装](../../../src/depth_first_search.rs)ではスタックに `(頂点, 次に見る辺の位置)` を積む。

1. 根 `r` が未訪問なら、`r` を訪問済みにして `preorder` に入れ、`(r, 0)` を積む。
2. スタックの先頭 `(u, i)` について、`i < degree(u)` なら、辺 `edges(u)[i]` の先を `v` とし、`i` を 1 進める。`v` が未訪問なら、`v` を訪問済みにして `preorder` に入れ、`(v, 0)` を積む。
3. `i == degree(u)` なら `u` を `postorder` に入れて取り除く。

スタックには根から現在の頂点までの経路が残る。子を積む直前のスタックの長さが子の深さになる。子に進む前に親の位置を進めておくので、子の探索を終えると再帰と同じ辺から再開できる。例えば三角形の辺を 0–1、0–2、1–2 の順に与えた場合、0 から 1 に進んだ時点では 2 は未訪問で、2 の親は 1 になる。隣接頂点をまとめて積んで同時に訪問済みにすると、2 の親も 0 になってしまう。

各頂点を積むのは高々 1 回で、戻ったときに辺を見直さない。したがって隣接リストの要素を調べる回数は有向で `m` 以下、無向で `2m` 以下。根の候補は重複も含めて `k` 個すべて読む。重複がない場合は `k ≤ n` なので全体で `O(n + m)` になる。

| 操作 | 時間 | 追加のメモリ |
|---|---|---|
| `dfs` | `O(n + m + k)` | スタック `O(n)`（深さぶん） |
| `path_to(v)` | `O(depth[v] + 1)` | 戻り値の `Vec` |

64 ビット環境での戻り値の要素数に基づく見積もりは `Option<usize>` の配列 3 本（各 16 バイト × `n`）と順の配列 2 本（各 8 バイト × 到達頂点数）。`n = 5·10^5` で約 32 MB。これとは別に、探索中のスタックに最大で（深さ + 1）× 16 バイトの要素が必要になる（パス状の木で約 8 MB）。スタックはヒープ上の `Vec` なので、パス状の木（深さ `n - 1`）でもスタックオーバーフローしない。

## 設計の判断

### 結果を配列で返し、閉包を受け取らない理由

部分木の集約・木 DP は「子を処理してから親」の順に回せばよく、`postorder` を `for` で回すと `solve` のループとして書ける。閉包で行きがけ・帰りがけの処理を差し込む形（`dfs_with(g, r, |u| …, |u| …)`）は、DP の配列を両方の閉包から可変で借用できず、`RefCell` や引数での受け渡しが要る。配列を返す形は `O(n)` のメモリが増えるだけで、BFS と同じ使い方になる。

「頂点に入る・子から戻る」を交互に出力する問題（例: AtCoder ABC213 D https://atcoder.jp/contests/abc213/tasks/abc213_d）は、配列だけでは書きにくい。そうした例題が出てきたら、入る・出るの事象列を返す API を別の仕様 Issue で検討する。

### 返すものを `preorder`・`postorder`・`parent`・`parent_edge`・`depth` にする理由

- `postorder`・`parent`: 部分木の集約（[部分木の大きさ](../../examples/dfs_subtree_size.md)）と[木 DP](../../examples/dfs_independent_set.md)。
- `preorder`: 根からの累積（[木の直径](../../examples/library_checker_tree_diameter.md)）と[連結成分の列挙](../../examples/dfs_connected_components.md)。
- `parent_edge`: 辺の重みや辺ごとの答えを引く（[木の直径](../../examples/library_checker_tree_diameter.md)）。
- `depth`: [二部グラフの判定](../../examples/dfs_bipartite.md)と訪問済みの判定。

どれも探索の途中で `O(n)` の追加だけで得られる。オイラーツアーの入る時刻・出る時刻（`tin`・`tout`）は、`preorder` で部分木が連続することから `tin[preorder[i]] = i`、`tout[v] = tin[v] + size[v]` で作れるので、フィールドにしない。Fenwick 木（#43）などと組み合わせる例題で必要になったら、ヘルパーとして検討する。

### 根を列で受け取る理由

単一の根は `[r]`、全頂点の森は `0..n` と同じ関数で書ける。BFS の始点と同じ受け取り方になる。

### 自由関数とメソッドの両方を設ける理由

[BFS](../bfs/README.md) と同じ。実装は自由関数に置き、メソッドは `depth_first_search` モジュール内の `impl<W> Graph<W>` で定義する。

### ヘルパーを設けない理由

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

// 例 2: 連結成分の列挙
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
// ライブラリ
let t = dfs(&g, 0..n);
let mut components: Vec<Vec<usize>> = vec![];
for &v in &t.preorder {
    if t.parent[v].is_none() {
        components.push(vec![]);
    }
    components.last_mut().unwrap().push(v);
}
```

- 手で書く再帰は短いが、深い木でスタックがあふれる。ライブラリは反復なので、その心配と定型が要らない。
- 木 DP は `postorder` と `parent` のループで書け、再帰の引数で親を渡す定型が要らない。

**ヘルパーは設けない**。検討して見送った候補は次のとおり。

- `subtree_sizes(&g, root) -> Vec<usize>`: 部分木の大きさの 1 問だけで使い、集約のループは 5 行で書ける。木 DP の一般形（`fold_up(&t, init, merge)`）も、DP ごとに状態と結合が違い、閉包の型注釈が増えて書く量が減らない。
- `connected_components(&g) -> Vec<Vec<usize>>`: 連結成分の数や同じ成分かの判定は [Union Find](../union-find/README.md) で足りる。列挙が繰り返し必要になったら、そのときに追加する（AGENTS.md §6 の「ヘルパーだけを足す例外」）。
- `tin`・`tout`: 上に書いたとおり、使う例題が出てから。

## 検証条件

次の条件は、断りのない限り両方の言語で確かめる。Rust で「panic」と書いた条件は、Nim では `Defect` になることを確かめる。

- **愚直解:** [訪問順](#訪問順)に書いた再帰の DFS をテスト内に書き、`Dfs` 全体が一致することを確かめる。
- **乱択:** 頂点数 0〜8、辺の数 0〜20、有向と無向、並行辺と自己ループを含むグラフ、根の列は長さ 0〜3（重複を含む）と `0..n`。加えて乱択の木（頂点数 1〜30）で、部分木が `preorder`・`postorder` で連続することを確かめる。シードを固定し、失敗した入力を出力する。

### 固定ケース

- **頂点 1 個:** `dfs(&g, [0])` で `preorder == postorder == [0]`、`parent[0] == None`、`depth[0] == Some(0)`。
- **頂点 0 個・空の根:** `dfs(&g, [])` で全頂点が `None`、順の配列が空。
- **孤立点:** 根にすると単独の木になる。根にしなければ到達しない。
- **非連結なグラフ:** `dfs(&g, 0..n)` で全頂点を訪れ、木ごとに `preorder` が連続し、木の数が `parent` が `None` の頂点の数と一致する。
- **根の重複と訪問済みの根:** 根の列 `[0, 1, 0]` で、0 から 1 に到達するなら木は 1 つ。
- **パス状の深い木:** `n = 5·10^5` のパス（辺を 0–1, 1–2, … と、逆順の両方）で panic せず、`depth[n - 1] == Some(n - 1)`、`path_to(n - 1)` の長さが `n`。
- **星形の木:** 辺を `(0, 1), (0, 2), …` の順に入力し中心 0 を根にすると `preorder == [0, 1, 2, …]`。葉を根にすると深さが 2 以下。
- **子の訪問順:** 辺の入力順を変えると、子の訪問順が `edges(u)` の順に従って変わること。隣接頂点をまとめて積む実装と順が異なる例（0–1, 0–2, 1–2 の三角形で `preorder == [0, 1, 2]`、`parent[2] == Some(1)`）。
- **有向辺:** `0 → 1` だけのグラフで、根 1 から 0 に到達しない。DAG で `postorder` の逆順がトポロジカル順になる。
- **並行辺:** `(0, 1)` を 2 本入れたとき、`parent_edge[1] == Some(0)`。
- **自己ループ:** 無視され、`parent` が自分自身にならない。
- **根の範囲外:** 根に `n` を含むと release ビルドでも panic。`path_to(n)` も panic。
- **完全グラフ:** $K_4$（辺を `(0,1), (0,2), (0,3), (1,2), (1,3), (2,3)` の順）で、`preorder == [0, 1, 2, 3]`、親が `0 ← 1 ← 2 ← 3` の鎖になる。
- **有向の後退辺・前進辺・交差辺:** 3 種類を含む小さな有向グラフで、木の辺だけが `parent` に現れる。
- **順の配列の長さ:** `preorder` と `postorder` が同じ頂点集合（到達した頂点）をちょうど 1 回ずつ含む。
- **部分木の連続性:** 乱択の木で、各頂点 `v` の部分木が `preorder` で `v` から始まる区間、`postorder` で `v` で終わる区間になる。
- **`depth` と `path_to`:** 到達した頂点で `path_to(v).len() == depth[v] + 1`、経路の先頭が `v` の属する木の根。
- **`parent_edge`:** 無向グラフで、辺 `parent_edge[v]` の両端が `parent[v]` と `v`。有向グラフでは向きが `parent[v]` から `v`。
- **根の受け取り方:** 配列・`Vec`・範囲・`iter().copied()`・`Option` のどれを渡しても同じ結果になること。
- **根が途中の頂点:** パスの中央を根にすると、左右の枝が `edges(c)` の順に続けて訪ねられる。
- **深い完全二分木:** 頂点数 $2^{19} - 1$ の完全二分木で、再帰の愚直解と一致する（深さ 18 なので、愚直解の再帰もあふれない）。
- **深い有向パス:** $n = 5\cdot 10^5$ の有向パスで、根 0 からすべてに到達し、根 $n - 1$ からは自分だけに到達する。
- **ほうき形の木:** 長さ $2.5\cdot 10^5$ のパスの先に $2.5\cdot 10^5$ 個の葉がつく木で、各辺を見る回数が $2(n - 1)$ 以下（中心の頂点の辺を何度も見直さない）。

### 実行時間

release ビルドで、次がそれぞれ 1 秒以内に終わること。入力の条件・ビルド設定・実行環境をテストに記録する。

- `n = 5·10^5` のパス状の木と、`n = m = 5·10^5` の乱択の無向グラフで `dfs(&g, 0..n)`。各辺を見る回数が有向で `m`・無向で `2m` 以下であることも数える。

### 提出形の乱択と実行時間

- 乱択: 各例題で頂点数 1〜8、辺の数 0〜20（木の例題は乱択の木）の入力を作り、再帰の DFS・全探索（独立集合は頂点数 12 以下で部分集合を全列挙、二部判定は塗り分けを全列挙）・Union Find の愚直解と比べる。
- 実行時間: 各例題で $N = 5\cdot 10^5$ のパス状の木（辺を順・逆順・乱択の順で与える）、星形の木、乱択の木、 $N = M = 5\cdot 10^5$ の乱択のグラフ（木でない例題のみ）を、入出力を含めて 2 秒以内に処理すること。根がパスの端・中央のどちらでもスタックがあふれないこと。

[提出形のテスト](../../../tests/problems/dfs.rs)は乱択の木の頂点番号と辺の順をシャッフルする。50 万頂点のケースでも出力全体を照合する。訪問順の比較には訪問候補と退出を区別して積む別の反復版を使い、候補を取り出したときに訪問済みかを判定する。木の集約は幅優先探索の逆順、連結成分と大きなグラフの二部判定は Union Find で検算する。

### Rust に固有の条件

- **メソッド:** `g.dfs(roots)` が自由関数と同じ結果を返す。

### Nim に固有の条件

- **範囲外の値:** 根と `pathTo` の頂点が、負の値や `high(int)`・`low(int)` のときも `Defect` になること。
- **根の列:** 遅延イテレータを渡すと、要素を 1 回ずつ計算すること。`once`・`some`・`empty(int)` も渡せること。
- **大きな入力:** 頂点と辺が 50 万の探索の時間の上限は、それぞれ 3 秒とする。

## 検証の方法と結果

契約テストは [Rust 版](../../../tests/dfs.rs)と [Nim 版](../../../nim/tests/test_depth_first_search.nim)、隣接リストの走査回数のテストは [Rust 版](../../../src/depth_first_search/tests.rs)にある。

```bash
# Rust
cargo test --release --lib --test dfs
cargo test --release --test problems dfs:: -- --nocapture

# Nim
nim r --hints:off nim/tests/run.nim test_depth_first_search
```

提出形は、例題のほかに Library Checker の [Tree Diameter](../../examples/library_checker_tree_diameter.md) でも確かめる（[検証手順](../../tools/library-checker.md#tree-diameter-を検証する)）。頂点が 50 万のパス状の木を含むので、深さに依存しないことも確かめられる。上流の生成スクリプトの解答例は再帰で書かれているため、ケースの生成時は `ulimit -s unlimited` でスタックを広げる（広げないと `line_00` で SIGSEGV になる）。Library Checker の `graph/`・`tree/` には、ほかに DFS だけで解けて出力が結果に直接対応する問題はなかった（`cycle_detection_undirected` は後退辺の検出、`vertex_add_subtree_sum` は Fenwick 木が必要になる）。

Nim 版の時間は、頂点と辺が 50 万のとき Rust 版の 1.3〜1.4 倍だった。条件は[グリッドの計測](../grid/internals.md#nim-版の時間とメモリ)と同じ。
