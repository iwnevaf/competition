# グリッドの内部

[`Grid`](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

`Index<Pos>`・`IndexMut<Pos>` を実装する。ほかに `Clone`・`Debug`・`PartialEq`・`Eq`・`Hash` を導出する。

列挙・変換・変形は、`grid` モジュールの自由関数に実装を置き、同名のメソッドから呼ぶ。大きさと座標の変換（`height`・`width`・`len`・`is_empty`・`id`・`pos`）はメソッドだけとする。どれも $O(1)$ の取得で、自由関数にしても呼び出しは短くならない。`Vec::len` などの標準の型と同じ扱いである。

## Nim での対応

- `rows` は `h × 0` でも空のビューを `h` 個返す。[`chunks`](../lazy-iterator/README.md) は幅 0 を受け付けないので使わない。
- `toGraphBy` は、辺が始点の昇順に得られるので、並べ替えずに隣接リストを作る。辺の領域は、壁の数によらず 1 マスあたり 4 本（8 方向では 8 本）分を先に確保する。Rust 版のメモリは実際の辺数に比例する。 $1000 \times 1000$ の 8 方向では、重みなしで約 122 MiB、`int` の重みで約 183 MiB になる。

## 正しさと計算量

[実装](../../../src/grid.rs)では、高さ・幅と行優先の `Vec<T>` を持つ。

| 操作 | 時間 | 追加のメモリ |
|---|---|---|
| `from_vec` | `O(1)`（受け取った `Vec` をそのまま持つ） | なし |
| `from_rows` | `O(n + height)` | 要素の `Vec` |
| `height`・`width`・`len`・`is_empty`・`id`・`pos`・添字アクセス | `O(1)` | なし |
| `positions`・`rows` を最後まで回す | `O(n)`・`O(height)` | なし |
| `neighbors` を最後まで回す | `O(1)` | なし |
| `to_graph_by`・`to_graph` | `O(n)`（`edge`・`passable` が `O(1)` のとき） | 辺の数 `m ≤ 4n`（8 方向は `8n`）に対して `O(n + m)` |
| `transpose`・`rotate_cw` | `O(n)`（要素の複製を `O(1)` として） | 出力の `n` 要素 |
| `padded`・`unpadded` | 出力の要素数 `n'` に対して `O(n' + 1)` | 出力の `n'` 要素 |

`padded` では元の盤面が空でも出力は空にならない（`0 × w` に枠を付けると `2 × (w + 2)`）。そのため、出力の大きさで計算量を表す。

`positions`・`transpose`・`rotate_cw`・`padded`・`unpadded` は、出力の添字範囲（`0..n` や `0..n'`）を回して座標を `(i / width, i % width)` で求める。行ごとの `flat_map` で書くと、`10^6 × 0` の `positions` や `0 × 10^6` の `transpose` で `O(n + height)`・`O(n + width)` になり、上の表から外れる。

`neighbors` は移動量の表を `checked_add_signed` で加え、`None`（負になった）と高さ・幅以上を除く。イテレータは高さ・幅・基準マスだけを値で持ち、盤面への参照を持たない（`+ use<T>`）。`positions` も同じ。

`to_graph_by` は辺の列をイテレータのまま `Graph::directed` に渡す。辺は始点の `id` の昇順に並ぶので、`Graph` の並べ替えは要素を動かさない。

### メモリ量の見積もり

`Graph<()>` は辺 1 本につき `Edge<()>` の 16 バイトを持ち、構築中は位置の一時配列にさらに 8 バイトを使う。 $H = W = 1000$（ $n = 10^6$）で通行可能なマスが多いと、4 方向は辺が約 $4\cdot 10^6$ 本でピーク約 100 MB、8 方向は約 $8\cdot 10^6$ 本でピーク約 200 MB になる。辺のイテレータの `size_hint` が 0 なら、`Vec` の容量が 2 の冪に丸められ（8 方向で $2^{23}$ 本分）、環境によっては再確保の間も古い領域が残って一時的に増える。`to_graph_by` で重みを付けると辺の大きさが変わる。たとえば `Edge<u8>` はパディング込みで 24 バイトになり、構築中は 1 本あたり 32 バイトになるので、4 方向でもピーク約 130 MB になる。AtCoder（1024 MB）では問題にならないが、256 MB の問題では 8 方向が厳しい。不足する問題が出てきたら、隣接の走査をトレイトにして盤面を直接探索する形を新しい仕様 Issue で検討する。

$H = W = 1000$ の全マス通行可能な盤面（`Grid<u8>`）を独立なプロセスで変換し、Linux の `/proc/self/status` の `VmHWM`（ピーク RSS）と変換後の `VmRSS` を測った結果を示す（Linux x86_64、Intel(R) Xeon(R) CPU @ 2.00GHz、rustc 1.100.0、`rustc --edition=2024 -O`）。

| 操作 | 辺数 | 変換後の `VmRSS` | ピーク `VmHWM` |
|---|---:|---:|---:|
| `to_graph(Dirs::Four, …)`（`Graph<()>`） | 3,996,000 | 72,440 KiB（約 71 MiB） | 103,516 KiB（約 101 MiB） |
| `to_graph(Dirs::Eight, …)`（`Graph<()>`） | 7,988,004 | 134,816 KiB（約 132 MiB） | 197,048 KiB（約 192 MiB） |
| `to_graph_by(Dirs::Four, …)`（`Graph<u8>`） | 3,996,000 | 103,660 KiB（約 101 MiB） | 134,748 KiB（約 132 MiB） |
| `to_graph(Dirs::Eight, …)` + `bfs_distances([0])` | 7,988,004 | 150,444 KiB（約 147 MiB） | 197,080 KiB（約 192 MiB） |

いずれも上の見積もりと一致した。8 方向のピークは約 192 MiB で、256 MiB 制限でも変換と `bfs_distances` 自体は収まるが余裕は小さい。

## 設計の判断

### 座標を `usize` の組にする理由

座標は `Vec` の添字と `Graph` の頂点番号に直接使うので、`usize` にそろえる。符号付きの座標にすると、添字にするたびに変換が要る。負の方向への移動は `neighbors` の中で `checked_add_signed` を使って扱い、提出側では移動量の表を書かない。

### 1 本の `Vec` で持つ理由

`Vec<Vec<T>>` では `0 × w` の幅を表せず、行の長さがそろっていることも型で保証できない。1 本の `Vec` なら `id` がそのまま添字になり、確保も 1 回で済む。入力の行の列は `from_rows` で受け取り、行ごとの長さを検査する。

### `from_vec` と `from_rows` を両方設ける理由

`from_rows` は高さと幅を行の列から決めて行の長さを検査するので、入力から盤面を作るときに向く。ただし行の列からは `0 × w` の形を決められず、計算で作った要素列には行の区切りがない。そのため、形を明示する `from_vec` も残す。どちらも独自の検査を持つので、ヘルパーではなく抽象版の構築として扱う。

```rust
let board = Grid::from_vec(h, w, (0..h).flat_map(|_| sc.bytes()).collect());
let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
```

### 近傍のイテレータが盤面を借用しない理由

戻り値が `+ '_` だと、イテレータが生きている間 `board` を不変借用するため、[地雷の数](../../examples/grid_mine_count.md)や塗りつぶしの `board[q] = …` がコンパイルできない。近傍と座標の列挙に必要なのは高さと幅だけなので、`+ use<T>` で参照を持たないことを戻り値の型に表す。`rows` は要素を返すので借用する。

### 方向の順

4 方向は上から時計回り、8 方向も上から時計回りとし、4 方向は 8 方向の 1 つおきに一致させる。BFS の同じ距離の候補の選び方（[最短路の選び方](../bfs/internals.md#最短路の選び方)）は辺の入力順で決まるので、経路復元の結果もこの順で一意に決まる。

### 回転を `rotate_cw` だけにする理由

左回りは `rotate_cw` の 3 回、180 度は 2 回で書ける。どれも `O(n)` なので、回数の差は競技では問題にならない。`transpose` と組み合わせれば左右・上下の反転も作れる。必要になる例題が出てきたら、そのときに追加を検討する。

### 自由関数をトップレベルに再公開しない理由

提出コードは `use competition::*;` で使う。`transpose`・`neighbors`・`padded`・`Pos` は一般的な名前なので、行列など今後のモジュールと衝突しやすい。[`collection`](../collection/README.md) と同じく `pub mod grid` に置き、自由関数は `grid::transpose(&board)` で呼ぶ。メソッド呼び出しは衝突しないので、`Grid`・`Dirs` だけをトップレベルに再公開する。

### グラフに変換する理由

グリッドを `Graph` に変換するか、隣接を閉包やトレイトで探索に与えるかを比べた（#56）。`Graph` に変換すれば、BFS・0-1 BFS・DFS・Dijkstra 法の既存の仕様と実装を変えずに使える。トレイトにすると、それらのシグネチャを変える公開 API の変更になる。メモリが不足する例が出るまでは変換の形にとどめる（[メモリ量の見積もり](#メモリ量の見積もり)）。

### 重み付きの変換を抽象版にする理由

[壁を壊すコスト](../../examples/grid_wall_break.md)やマスごとの移動コストは、変換の段階でしか辺の重みを付けられない。`to_graph_by` が `(p, q)` から `Option<W>` を返す閉包を受け取れば、通行判定と重みを一か所で表せる。0-1 BFS には `u8` などの重みを、Dijkstra 法にはそのまま非負の重みを渡せる。重みなしの通行判定だけなら、ヘルパーの `to_graph` を使う。

### ヘルパーを `to_graph` だけにする理由

ヘルパーを設けるかどうかを、手で書く場合・抽象版だけの場合・ヘルパーを使う場合で比べる。入力の読み取りは共通の部分を除く。

```rust
// 例 1: 4 方向の迷路
// 手で書く場合
let grid = sc.vec(h, Scanner::bytes);
let (mut s, mut t) = ((0, 0), (0, 0));
for i in 0..h {
    for j in 0..w {
        if grid[i][j] == b'S' { s = (i, j); }
        if grid[i][j] == b'G' { t = (i, j); }
    }
}
let mut dist = vec![vec![usize::MAX; w]; h];
dist[s.0][s.1] = 0;
let mut queue = VecDeque::from([s]);
while let Some((i, j)) = queue.pop_front() {
    for (di, dj) in [(-1, 0), (0, 1), (1, 0), (0, -1)] {
        let (Some(ni), Some(nj)) = (i.checked_add_signed(di), j.checked_add_signed(dj)) else {
            continue;
        };
        if ni < h && nj < w && grid[ni][nj] != b'#' && dist[ni][nj] == usize::MAX {
            dist[ni][nj] = dist[i][j] + 1;
            queue.push_back((ni, nj));
        }
    }
}
// 抽象版だけ
let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
let s = board.positions().find(|&p| board[p] == b'S').unwrap();
let t = board.positions().find(|&p| board[p] == b'G').unwrap();
let graph = board.to_graph_by(Dirs::Four, |p, q| (board[p] != b'#' && board[q] != b'#').then_some(()));
let distance = graph.bfs_distance([board.id(s)], board.id(t));
// ヘルパー
let graph = board.to_graph(Dirs::Four, |&c| c != b'#');

// 例 2: 8 方向で連結な # の塊の数
// 抽象版だけ
let graph = board.to_graph_by(Dirs::Eight, |p, q| (board[p] == b'#' && board[q] == b'#').then_some(()));
// ヘルパー
let graph = board.to_graph(Dirs::Eight, |&c| c == b'#');
// 共通: # のマスだけを根の候補にし、根の数を数える
let tree = graph.dfs(board.positions().filter(|&p| board[p] == b'#').map(|p| board.id(p)));
let count = tree.depth.iter().filter(|&&d| d == Some(0)).count();
// UnionFind で数える場合（to_graph を使わない）
let mut uf = UnionFind::new(board.len());
for p in board.positions().filter(|&p| board[p] == b'#') {
    for q in board.neighbors(p, Dirs::Eight).filter(|&q| board[q] == b'#') {
        uf.unite(board.id(p), board.id(q));
    }
}

// 例 3: 番兵を置いて囲まれた空きマスを数える
// 抽象版だけ
let graph = board.to_graph_by(Dirs::Four, |p, q| (board[p] == b'.' && board[q] == b'.').then_some(()));
// ヘルパー
let graph = board.to_graph(Dirs::Four, |&c| c == b'.');
```

- 手で書く場合に比べ、範囲外の判定・移動量の表・距離の初期値を書かずに済む。
- `to_graph` は例 1〜3 の 3 問で同じ形が繰り返され、抽象版だけでは `(board[p] … && board[q] …).then_some(())` を毎回書く。終点 `q` の判定を書き忘れると、壁に入る辺ができても距離が変わるだけでコンパイルは通るため、気づきにくい。§2 の「複数の例題で繰り返される」「書き間違えやすい箇所をなくせる」を満たすので、**`to_graph` をヘルパーとして設ける**。
- 例 2 の `UnionFind` の形は `neighbors` だけで書け、ヘルパーは要らない。
- 文字を探す `board.position(|&c| c == b'S')`（`positions().find(…)` の略記）も検討した。しかし使うのは例 1 だけで、減るのも 1 回あたり十数文字である。§2 のどの基準も満たさないので**設けない**。S と G を探す例題が増えたら、改めて検討する。

### 提出形への展開

提出形のテストの[展開処理](../../../tests/support/expand.rs)では、`grid` → `graph` の依存を補い、`collection` と同じく `pub mod grid` と `src/lib.rs` の `pub use grid::{Dirs, Grid};` だけを再公開して展開する。これにより提出形でも `transpose`・`neighbors`・`Pos` がトップレベルに出ない。

## 検証条件

次の条件は、断りのない限り両方の言語で確かめる。Rust で「panic」と書いた条件は、Nim では `Defect` になることを確かめる。

### 固定ケース

- **構築:** `from_vec` の `0 × 0`・`0 × 3`・`3 × 0` が高さ・幅を保つ。`0 × 0`・`0 × 3`・`3 × 0`・`2 × 3` で `height`・`width`・`len`・`is_empty` の値を確かめる（空の 3 つは `len() == 0` かつ `is_empty()`）。要素数が合わないと panic。`from_vec(usize::MAX, 2, vec![])` は面積のオーバーフローで panic。`from_rows` は行なしで `0 × 0`、空の行 3 つで `3 × 0`、2 行目が短い・長いと panic。
- **`rows`:** `2 × 3` の内容、`3 × 0` で空のスライス 3 個、`0 × 3` で 0 個。
- **`positions`:** `2 × 3` で行優先の 6 個、`0 × 3`・`3 × 0` で 0 個。ループの中で `board[p]` に書き込むコードがコンパイルできる。
- **`id`・`pos`:** 全マスで往復が一致する。`r = height`・`c = width`・`id = n` で panic。列の超過は、高さ 2 以上の盤面の `(0, width)` で確かめる（`2 × 3` の `(0, 3)` は `r * width + c = 3 < n` になり、`Vec` の境界検査だけでは panic しない）。`3 × 0` の `pos(0)` は（0 除算ではなく範囲外として）panic。添字アクセス（読み・書き）も、`(height, 0)` と `(0, width)` で panic。
- **`neighbors`:** `3 × 3` の四隅・各辺の中央・中央で、4 方向・8 方向の順を列挙して確かめる。`1 × 1` は空。一行・一列の盤面。基準マスが `(height, 0)`・`(0, width)` なら panic（後者は高さ 2 以上の盤面で）。ループの中で `board[q]` に書き込むコードがコンパイルできる。
- **`to_graph_by`:** 閉包で呼ばれた `(p, q)` を記録し、`positions` × `neighbors` の順にちょうど 1 回ずつであること。辺の添字が加えた順であること。頂点数が `n` であること（`0 × 3` では 0）。向きごとに異なる重みを付けられること。
- **`to_graph`:** 壁が孤立頂点（出る辺も入る辺もない）になる。8 方向で、斜めの 2 マスの間にある縦横の 2 マスがどちらも壁でも辺を張る。同じ閉包を書いた `to_graph_by` と、`vertex_count` と全頂点の `edges(u)` が一致する（`Graph` は `PartialEq` を持たない）。始点と終点が同じマスなら `bfs_distance([id(s)], id(s))` が `Some(0)`（通行可能なマス・壁のマスの両方）。
- **`transpose`・`rotate_cw`:** `2 × 3` の配置。`0 × 3` → `3 × 0`、`3 × 0` → `0 × 3`。`1 × 1`。右回転 4 回と転置 2 回で、高さ・幅とすべての要素が元に戻る。右回転 2 回が要素列の反転に等しい。
- **`padded`・`unpadded`:** `0 × 0` → `2 × 2`（すべて枠）、`0 × 3` → `2 × 5`、`3 × 0` → `5 × 2`。`padded` の後に `unpadded` で元に戻る。`2 × 2` の `unpadded` は `0 × 0`。高さか幅が 1 なら panic。`from_vec(usize::MAX, 0, vec![])` の `padded` は高さのオーバーフローで panic。`from_vec(usize::MAX - 2, 0, vec![])` の `padded` は面積のオーバーフローで panic。

### 乱択

高さ・幅 0〜5 の盤面（要素は小さな整数か `.`・`#`）で、シードを固定し、失敗した入力を出力する。

- **近傍:** 符号付きの座標で盤内を判定する独立な近傍列挙と、順序込みで比べる。
- **グラフ変換:** 近傍列挙の愚直解から作った辺の列と、`to_graph` の各頂点の `edges` を順序込みで比べる。
- **盤面変換:** `transpose`・`rotate_cw`・`padded`・`unpadded` を、契約の座標の式で 1 マスずつ作った盤面と比べる。
- **探索:** 盤面の座標の上で BFS した全マスへの距離と、`to_graph` の結果の `bfs_distances` を比べる。

### 実行時間とメモリ

release ビルドで、 $H = W = 1000$ の全マス通行可能な盤面に対し、4 方向・8 方向それぞれの `to_graph` と `bfs_distances` が合わせて 1 秒以内に終わること（ライブラリの関数だけの時間）。debug ビルドでは既存のテストと同じく緩い上限（15 秒）を使う。8 方向の変換のピークメモリは[メモリ量の見積もり](#メモリ量の見積もり)に記録した。

### 提出形の乱択と実行時間

- **乱択:** 各例題で高さ・幅 1〜6 の盤面を作り、Python で求めたのと同じ手順の愚直解（座標の BFS・DFS、Bellman–Ford 法、回転の座標の式）をテスト内に書いて比べる。シードを固定し、失敗した入力を出力する。
- **実行時間:** `grid_maze`・`grid_components`・`grid_wall_break`・`grid_enclosed` で $H = W = 1000$ の乱択の盤面と、全マスが通行可能な盤面を、入出力を含めて 2 秒以内に処理すること（提出形全体の時間）。`grid_maze` では 1 本道の蛇行する迷路（最短手数が約 $5\cdot 10^5$）も加える。`grid_rotate` は $H = 1, W = 10^6$ と $H = W = 1000$ で `K = 3`。

### Rust に固有の条件

- **自由関数:** 各自由関数が同名のメソッドと同じ結果を返す（委譲と引数の変換の確認）。`lib.rs` の `pub mod collection` と同じく、`use competition::*; transpose(&board)` が通らず `grid::transpose(&board)` が通ることを、`compile_fail` と通常の doctest で確かめる。

### Nim に固有の条件

- **不正な大きさ:** `initGrid` の高さか幅が負のときと、積が `int` に収まらないときに `Defect` になること。
- **不正な座標:** `id` と添字アクセスが、負の座標や `high(int)`・`low(int)` でも `Defect` になること。
- **行の型:** `toGrid` に、文字列・`seq`・配列の列と、遅延イテレータを渡せること。遅延イテレータの要素は 1 回ずつ計算すること。
- **空で大きな盤面:** `high(int) × 0` と `0 × high(int)` の盤面で、`positions`・`transpose`・`rotateCw`・`toGraph` が使えること。
- **寿命:** 一時的な盤面から作った `rows`・`positions`・`neighbors` を、後から回しても正しい値になること。
- **大きな入力:** $1000 \times 1000$ の盤面の `toGraph` と `bfsDistances` を合わせた時間の上限は 3 秒とする。

## 検証の方法と結果

Library Checker に対応する問題はない。提出形は[例題](README.md)で確かめる。期待出力は、ライブラリと独立に書いた Python の愚直解（座標の BFS、Bellman–Ford 法など）で求めた。契約テストは [Rust 版](../../../tests/grid.rs)と [Nim 版](../../../nim/tests/test_grid.nim)にある。

```bash
# Rust
cargo test --release --test grid
cargo test --release --test problems grid:: -- --test-threads=1

# Nim
nim r --hints:off nim/tests/run.nim test_grid
```

### Rust 版の時間

単体テスト（[`tests/grid.rs`](../../../tests/grid.rs)）と提出形テスト（[`tests/problems/grid.rs`](../../../tests/problems/grid.rs)、`--test-threads=1`）の実測（Linux x86_64、Intel(R) Xeon(R) CPU @ 2.00GHz、rustc 1.100.0、`cargo test --release`、提出形は `rustc --edition=2024 -O`）:

- ライブラリ単体（上限 1 秒、 $H = W = 1000$ 全マス通行可能、`to_graph` + `bfs_distances`）: 4 方向 0.37 秒、8 方向 0.45 秒。
- 提出形（上限 2 秒、入出力込み）:
  - `grid_maze`（ $H = W = 1000$）: 乱択 0.21 秒、全マス通行可能 0.38 秒、蛇行 1 本道（最短 500,498 手）0.10 秒。
  - `grid_rotate`（ $K = 3$）: $1 \times 10^6$ で 0.05 秒、 $1000 \times 1000$ で 0.05 秒。
  - `grid_components`（ $H = W = 1000$）: 乱択 0.34 秒、全マス `#` 0.59 秒。
  - `grid_wall_break`（ $H = W = 1000$）: 乱択 0.31 秒、全マス `.` 0.19 秒。
  - `grid_enclosed`（ $H = W = 1000$）: 乱択 0.13 秒、全マス `.` 0.38 秒。

### Nim 版の時間とメモリ

Rust 版との時間の比（`nim cpp`、1 回目の実行の最小値を 5 プロセスで比べた）は次のとおりで、2 倍を超えるものはない。

| 処理 | Nim 版 ÷ Rust 版 |
|---|---|
| `Graph` の構築 | 1.1 |
| BFS・0-1 BFS | 0.8〜1.7 |
| DFS | 1.3〜1.4 |
| Dijkstra 法 | 1.4〜1.5 |
| `toGraph` | 0.6〜0.7 |
| 盤面の変形 | 1.2〜1.9 |

頂点と辺は 50 万（Dijkstra 法の一部は 20 万と 50 万）、盤面は $1000 \times 1000$ 。全マスを通れる盤面の `toGraph` のピークメモリは、4 方向で約 73 MiB、8 方向で約 134 MiB。環境は Linux x86_64、Intel Core Ultra 7 155H、Nim 2.2.4、GCC 15 で、ほかの処理が動いていたため 2〜3 割は揺れる。
