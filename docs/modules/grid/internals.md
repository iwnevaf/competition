# グリッド

長方形の盤面を `Grid<T>`、マスの座標を 0 始まりの `(行, 列)` で表す。迷路の最短距離のように探索が必要なときは、盤面を [グラフ表現](../graph/README.md) の `Graph<W>` に変換し、既存の [BFS・0-1 BFS](../bfs/README.md)・[DFS](../dfs/README.md)・[Dijkstra 法](../dijkstra/README.md) にそのまま渡す。近傍の値を調べるだけなら、盤面を直接走査する。

| 項目 | 決めたこと |
|---|---|
| 盤面の表現 | 高さ・幅と行優先の 1 本の `Vec<T>` を持つ `Grid<T>`。`0 × w`・`h × 0` も形を保つ |
| 座標の型 | `Pos = (usize, usize)`。符号付きの移動量は内部だけで使う |
| 範囲外 | 近傍列挙では盤外のマスを除く。添字アクセス・`id`・`pos`・近傍の基準マスが範囲外なら panic |
| 方向の順 | 4 方向は上・右・下・左、8 方向は上から時計回り |
| 回転 | 時計回り 90 度の `rotate_cw` と転置 `transpose` だけを設ける |
| グラフとの関係 | `to_graph_by`（抽象版）・`to_graph`（ヘルパー）で `Graph<W>` に変換する。隣接の走査のトレイトは設けない |
| 提供形 | メソッドと、`grid` モジュールの同名の自由関数。自由関数はトップレベルに再公開しない |
| ヘルパー | `to_graph` だけを設ける |

## 擬似 `solve`

`sc` は [`Scanner`](../scanner/README.md)。例 1 以外では、1 行目の `h`・`w`（例 3 は `k` も）を読み済みとする。

```rust
// 例 1: 4 方向の迷路で、S から G までの最短手数（到達できなければ -1）
let (h, w) = (sc.usize(), sc.usize());
let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
let s = board.positions().find(|&p| board[p] == b'S').unwrap();
let t = board.positions().find(|&p| board[p] == b'G').unwrap();
let graph = board.to_graph(Dirs::Four, |&c| c != b'#');
let distance = graph.bfs_distance([board.id(s)], board.id(t));
println!("{}", distance.map_or(-1, |d| d as i64));

// 例 2: 地雷でないマスを、8 近傍の地雷の数に書き換えて出力する
let mut board = Grid::from_rows(sc.vec(h, Scanner::bytes));
for p in board.positions() {
    if board[p] == b'.' {
        let count = board.neighbors(p, Dirs::Eight).filter(|&q| board[q] == b'*').count();
        board[p] = b'0' + count as u8;
    }
}
for row in board.rows() {
    println!("{}", std::str::from_utf8(row).unwrap());
}

// 例 3: 盤面を K 回右に回して出力する
let mut board = Grid::from_rows(sc.vec(h, Scanner::chars));
for _ in 0..k {
    board = board.rotate_cw();
}
for row in board.rows() {
    println!("{}", row.iter().collect::<String>());
}

// 例 4: 壁を壊す回数の最小値（壁のマスに入るとコスト 1）を 0-1 BFS で求める
let graph = board.to_graph_by(Dirs::Four, |_, q| Some(u8::from(board[q] == b'#')));
let cost = graph.zero_one_bfs_distance([board.id((0, 0))], board.id((h - 1, w - 1)));

// 例 5: 外周に番兵を置き、外から 4 方向にたどれない空きマスを数える
let board = Grid::from_rows(sc.vec(h, Scanner::bytes)).padded(b'.');
let dist = board.to_graph(Dirs::Four, |&c| c == b'.').bfs_distances([0]);
let enclosed = board.positions().filter(|&p| board[p] == b'.' && dist[board.id(p)].is_none()).count();
```

例 2 では `positions()` と `neighbors()` のイテレータが盤面を借用しないので、ループの中で `board[p]` に書き込める。

## 抽象版のインターフェース

```rust
/// マスの座標 `(行, 列)`。0 始まり。
pub type Pos = (usize, usize);

/// 近傍の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dirs {
    /// 上・右・下・左。
    Four,
    /// 上・右上・右・右下・下・左下・左・左上。
    Eight,
}

/// 高さ `height`・幅 `width` の長方形の盤面。要素を行優先の 1 本の列で持つ。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Grid<T> { /* height, width, cells: Vec<T> */ }

impl<T> Grid<T> {
    pub fn from_vec(height: usize, width: usize, cells: Vec<T>) -> Self;
    pub fn from_rows<R: IntoIterator<Item = T>>(rows: impl IntoIterator<Item = R>) -> Self;

    pub fn height(&self) -> usize;
    pub fn width(&self) -> usize;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn id(&self, p: Pos) -> usize;
    pub fn pos(&self, id: usize) -> Pos;

    pub fn positions(&self) -> impl Iterator<Item = Pos> + use<T>;
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &[T]> + '_;
    pub fn neighbors(&self, p: Pos, dirs: Dirs) -> impl Iterator<Item = Pos> + use<T>;
    pub fn to_graph_by<W>(&self, dirs: Dirs, edge: impl FnMut(Pos, Pos) -> Option<W>) -> Graph<W>;

    pub fn transpose(&self) -> Self where T: Clone;
    pub fn rotate_cw(&self) -> Self where T: Clone;
    pub fn padded(&self, border: T) -> Self where T: Clone;
    pub fn unpadded(&self) -> Self where T: Clone;
}

impl<T> Index<Pos> for Grid<T> { type Output = T; /* … */ }
impl<T> IndexMut<Pos> for Grid<T> { /* … */ }
```

`positions`・`rows`・`neighbors`・`to_graph_by`・`transpose`・`rotate_cw`・`padded`・`unpadded` には、`&self` を第 1 引数 `board: &Grid<T>` に置き換えた同名の自由関数を `grid` モジュールに置く（例: `grid::neighbors(&board, p, Dirs::Four)`）。実装は自由関数に置き、メソッドはそれを呼ぶだけにする。大きさと座標変換の取得（`height`・`width`・`len`・`is_empty`・`id`・`pos`）はメソッドだけとする。どれも盤面の大きさを読むだけの `O(1)` の取得で、自由関数にしても呼び出しは短くならない（`board.id(p)` に対して `grid::id(&board, p)`）。`Vec::len` などの標準の型も取得はメソッドだけで提供している。

`lib.rs` からは `Grid`・`Dirs` と `grid` モジュールを公開し、`Pos` と自由関数は `grid::` で参照する。

## ヘルパーのシグネチャ

```rust
impl<T> Grid<T> {
    /// 両端が通行可能な隣接にだけ重みなしの有向辺を張る。
    /// self.to_graph_by(dirs, |p, q| (passable(&self[p]) && passable(&self[q])).then_some(()))
    pub fn to_graph(&self, dirs: Dirs, passable: impl Fn(&T) -> bool) -> Graph<()>;
}
```

自由関数 `grid::to_graph(board, dirs, passable)` も設ける。

## 契約

`n = height × width` とする。

| 操作 | 挙動 |
|---|---|
| `from_vec` | 行優先の要素列を受け取る。`height × width` が `usize` に収まらないか、`cells.len()` と一致しなければ panic。`0 × w`・`h × 0` は与えた高さ・幅を保つ。 |
| `from_rows` | 各行を左から並べる。高さは行の数、幅は最初の行の要素数。行が 1 つもなければ `0 × 0`。要素数が最初の行と異なる行があれば panic。要素数 0 の行が `h` 個なら `h × 0`。 |
| `id`・`pos` | `id((r, c)) = r * width + c`。`pos` はその逆。`r ≥ height`・`c ≥ width`・`id ≥ n` なら panic（`h × 0` や `0 × w` ではどの入力も範囲外になる）。 |
| 添字アクセス | `board[p]` と `board[p] = x`。`p` が範囲外なら panic。 |
| `positions` | 全マスを行優先（`id` の昇順）に `n` 個返す。盤面を借用しない。 |
| `rows` | 各行を長さ `width` のスライスとして上から `height` 個返す。`h × 0` では空のスライスを `h` 個返す。 |
| `neighbors` | 4 方向は上・右・下・左、8 方向は上・右上・右・右下・下・左下・左・左上の順に移動先を調べ、盤外を除いて残りの順を保つ。斜め移動では、間にある縦横のマスを調べない。基準マス `p` が範囲外なら panic。盤面を借用しない。 |
| `to_graph_by` | 頂点数 `n` の有向グラフを返す。マス `p` の頂点番号は `id(p)`。`positions()` の順に `p` を、各 `p` について `neighbors(p, dirs)` の順に `q` を見て、`edge(p, q)` をこの順にちょうど 1 回ずつ呼ぶ。`Some(w)` なら `id(p)` から `id(q)` への重み `w` の辺を加える。辺の添字（`Edge::id`）は加えた順に 0 から振る。隣接する 2 マスの間の 2 つの向きは別々に判定するので、向きごとに異なる重みを付けられる。 |
| `to_graph` | `passable(&self[p]) && passable(&self[q])` のときだけ `p` から `q` へ重み `()` の辺を張る。通行できないマスは孤立頂点になる。`passable` は同じマスに対して常に同じ結果を返すことを前提とし、呼ぶ回数と順は契約に含めない。 |
| `transpose` | 出力は `width × height`。元の `(r, c)` を `(c, r)` に置く。 |
| `rotate_cw` | 時計回りに 90 度回す。出力は `width × height`。元の `(r, c)` を `(c, height - 1 - r)` に置く。 |
| `padded(x)` | 全周に厚さ 1 の枠を加えた `(height + 2) × (width + 2)` を返す。元の `(r, c)` を `(r + 1, c + 1)` に置き、枠は `x` の複製で埋める。出力の高さ・幅・面積が `usize` に収まらなければ panic。 |
| `unpadded` | 値を検査せずに全周を 1 マスずつ除いた `(height - 2) × (width - 2)` を返す。高さか幅が 2 未満なら panic。 |

panic は release ビルドでも起こす。

迷路の始点が壁でも、BFS の始点にしたマスの距離は 0 になる（壁は孤立頂点で、BFS は始点を区別しない）。始点と終点が通行可能であることは、例題の制約で保証する。

## 実装と計算量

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

`Graph<()>` は辺 1 本につき `Edge<()>` の 16 バイトを持ち、構築中は位置の一時配列にさらに 8 バイトを使う。$H = W = 1000$（$n = 10^6$）で通行可能なマスが多いと、4 方向は辺が約 $4\cdot 10^6$ 本でピーク約 100 MB、8 方向は約 $8\cdot 10^6$ 本でピーク約 200 MB になる。辺のイテレータの `size_hint` が 0 なら、`Vec` の容量が 2 の冪に丸められ（8 方向で $2^{23}$ 本分）、環境によっては再確保の間も古い領域が残って一時的に増える。`to_graph_by` で重みを付けると辺の大きさが変わる。たとえば `Edge<u8>` はパディング込みで 24 バイトになり、構築中は 1 本あたり 32 バイトになるので、4 方向でもピーク約 130 MB になる。AtCoder（1024 MB）では問題にならないが、256 MB の問題では 8 方向が厳しい。不足する問題が出てきたら、隣接の走査をトレイトにして盤面を直接探索する形を新しい仕様 Issue で検討する。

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

戻り値が `+ '_` だと、イテレータが生きている間 `board` を不変借用するため、例 2 や塗りつぶしの `board[q] = …` がコンパイルできない。近傍と座標の列挙に必要なのは高さと幅だけなので、`+ use<T>` で参照を持たないことを戻り値の型に表す。`rows` は要素を返すので借用する。

### 方向の順

4 方向は上から時計回り、8 方向も上から時計回りとし、4 方向は 8 方向の 1 つおきに一致させる。BFS の同じ距離の候補の選び方（[BFS の契約](../bfs/internals.md#契約)）は辺の入力順で決まるので、経路復元の結果もこの順で一意に決まる。

### 回転を `rotate_cw` だけにする理由

左回りは `rotate_cw` の 3 回、180 度は 2 回で書ける。どれも `O(n)` なので、回数の差は競技では問題にならない。`transpose` と組み合わせれば左右・上下の反転も作れる。必要になる例題が出てきたら、そのときに追加を検討する。

### 自由関数をトップレベルに再公開しない理由

提出コードは `use competition::*;` で使う。`transpose`・`neighbors`・`padded`・`Pos` は一般的な名前なので、行列など今後のモジュールと衝突しやすい。[`collection`](../collection/README.md) と同じく `pub mod grid` に置き、自由関数は `grid::transpose(&board)` で呼ぶ。メソッド呼び出しは衝突しないので、`Grid`・`Dirs` だけをトップレベルに再公開する。

### グラフに変換する理由

[グラフ表現](../graph/internals.md#後続の仕様への引き継ぎ)と[BFS](../bfs/internals.md#グリッドとの関係)は、グリッドを `Graph` に変換するか、隣接を閉包やトレイトで与えるかを #56 に任せていた。`Graph` に変換すれば、BFS・0-1 BFS・DFS・Dijkstra 法の既存の仕様と実装を変えずに使える。トレイトにすると、それらのシグネチャを変える公開 API の変更になる。メモリが不足する例が出るまでは変換の形にとどめる（[メモリ量の見積もり](#メモリ量の見積もり)）。

### 重み付きの変換を抽象版にする理由

壁を壊すコスト（例 4）やマスごとの移動コストは、変換の段階でしか辺の重みを付けられない。`to_graph_by` が `(p, q)` から `Option<W>` を返す閉包を受け取れば、通行判定と重みを一か所で表せる。0-1 BFS には `u8` などの重みを、Dijkstra 法にはそのまま非負の重みを渡せる。重みなしの通行判定だけなら、ヘルパーの `to_graph` を使う。

## 提出例の比較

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

// 例 3: 番兵を置いて囲まれた空きマスを数える（擬似 solve の例 5）
// 抽象版だけ
let graph = board.to_graph_by(Dirs::Four, |p, q| (board[p] == b'.' && board[q] == b'.').then_some(()));
// ヘルパー
let graph = board.to_graph(Dirs::Four, |&c| c == b'.');
```

- 手で書く場合に比べ、範囲外の判定・移動量の表・距離の初期値を書かずに済む。
- `to_graph` は例 1〜3 の 3 問で同じ形が繰り返され、抽象版だけでは `(board[p] … && board[q] …).then_some(())` を毎回書く。終点 `q` の判定を書き忘れると、壁に入る辺ができても距離が変わるだけでコンパイルは通るため、気づきにくい。§2 の「複数の例題で繰り返される」「書き間違えやすい箇所をなくせる」を満たすので、**`to_graph` をヘルパーとして設ける**。
- 例 2 の `UnionFind` の形は `neighbors` だけで書け、ヘルパーは要らない。
- 文字を探す `board.position(|&c| c == b'S')`（`positions().find(…)` の略記）も検討した。しかし使うのは例 1 だけで、減るのも 1 回あたり十数文字である。§2 のどの基準も満たさないので**設けない**。S と G を探す例題が増えたら、改めて検討する。

## 自作の例題

Library Checker に対応する問題がないので、代表的な使い方ごとに例題を作り、[自作の例題で検証する](../../tools/self-made-problems.md)の手順で確かめる。入力の 1 行目は `H W`（例題によっては後ろに値が続く）、続く `H` 行が盤面である。共通の制約は $1 \le H, W$、$H \times W \le 10^6$。行は空白を含まない長さ `W` の文字列なので、`Scanner::bytes`・`Scanner::chars` で 1 行ずつ読める。表の入力・出力の `/` は改行を表す。期待出力は、ライブラリと独立に書いた Python の愚直解（座標の BFS、Bellman–Ford 法など）で求めた。答えはどれも一意なので、出力をそのまま比べる。

### `grid_maze`: 4 方向の迷路の最短手数

**問題:** `S` から `G` まで、`#` 以外のマスを上下左右に移動するときの最小手数を求める。到達できなければ `-1`。

**入力・出力:** `H W` と `H` 行の盤面。盤面は `S`・`G`・`.`・`#` からなり、`S` と `G` はちょうど 1 つずつある。答えを 1 行に出力する。

```rust
let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
let s = board.positions().find(|&p| board[p] == b'S').unwrap();
let t = board.positions().find(|&p| board[p] == b'G').unwrap();
let graph = board.to_graph(Dirs::Four, |&c| c != b'#');
println!("{}", graph.bfs_distance([board.id(s)], board.id(t)).map_or(-1, |d| d as i64));
```

| 名前 | 確かめること | 入力 | 出力 |
|---|---|---|---|
| `basic` | 壁を回り込む | `2 3` / `S#G` / `...` | `4` |
| `adjacent` | 隣のマスが終点 | `1 2` / `SG` | `1` |
| `one_row` | 高さ 1 | `1 5` / `S...G` | `4` |
| `one_column_up` | 幅 1、上向きの移動 | `3 1` / `G` / `.` / `S` | `2` |
| `detour` | 下を回る経路 | `3 4` / `S#..` / `.#.#` / `...G` | `5` |
| `diagonal_only` | 斜めでしか接していない | `2 2` / `S#` / `#G` | `-1` |
| `unreachable` | 始点が囲まれている | `3 3` / `S#.` / `##.` / `..G` | `-1` |
| `column_blocked` | 幅 1 で途中が壁 | `4 1` / `S` / `.` / `#` / `G` | `-1` |
| `tie` | 同じ長さの経路が複数 | `3 3` / `S..` / `...` / `..G` | `4` |
| `spiral` | 4 方向すべてを使う長い経路 | `5 5` / `S....` / `####.` / `...#.` / `.#...` / `G####` | `14` |

### `grid_mine_count`: 8 近傍の地雷の数

**問題:** `.` のマスを、8 近傍にある `*` の数（`0`〜`8`）に書き換えた盤面を出力する。`*` はそのまま。

**入力・出力:** `H W` と `H` 行の盤面（`.` と `*`）。書き換えた盤面を `H` 行で出力する。

```rust
let mut board = Grid::from_rows(sc.vec(h, Scanner::bytes));
for p in board.positions() {
    if board[p] == b'.' {
        let count = board.neighbors(p, Dirs::Eight).filter(|&q| board[q] == b'*').count();
        board[p] = b'0' + count as u8;
    }
}
for row in board.rows() {
    println!("{}", std::str::from_utf8(row).unwrap());
}
```

書き換えた数字は `*` と等しくならないので、同じ盤面の上で書き換えても後のマスの数え方は変わらない。

| 名前 | 確かめること | 入力 | 出力 |
|---|---|---|---|
| `basic` | 長方形、角と辺 | `2 3` / `.*.` / `**.` | `3*2` / `**2` |
| `single_empty` | `1 × 1` の空きマス | `1 1` / `.` | `0` |
| `single_mine` | `1 × 1` の地雷 | `1 1` / `*` | `*` |
| `eight` | 8 近傍がすべて地雷 | `3 3` / `***` / `*.*` / `***` | `***` / `*8*` / `***` |
| `one_row` | 高さ 1 | `1 4` / `*..*` | `*11*` |
| `one_column` | 幅 1 | `3 1` / `*` / `.` / `*` | `*` / `2` / `*` |
| `no_mine` | 地雷なし | `2 2` / `..` / `..` | `00` / `00` |
| `corners` | 四隅だけが地雷 | `3 4` / `*..*` / `....` / `*..*` | `*11*` / `2222` / `*11*` |

### `grid_rotate`: 盤面の回転

**問題:** 盤面を時計回りに 90 度回す操作を `K` 回行った盤面を出力する。

**入力・出力:** `H W K`（$0 \le K \le 3$）と `H` 行の盤面（英小文字）。回した盤面を出力する（行数は `K` が奇数なら `W`、偶数なら `H`）。

```rust
let mut board = Grid::from_rows(sc.vec(h, Scanner::chars));
for _ in 0..k {
    board = board.rotate_cw();
}
for row in board.rows() {
    println!("{}", row.iter().collect::<String>());
}
```

| 名前 | 確かめること | 入力 | 出力 |
|---|---|---|---|
| `once` | 長方形を 1 回 | `2 3 1` / `abc` / `def` | `da` / `eb` / `fc` |
| `zero` | 0 回 | `2 3 0` / `abc` / `def` | `abc` / `def` |
| `twice` | 180 度 | `2 3 2` / `abc` / `def` | `fed` / `cba` |
| `three` | 左に 90 度と同じ | `2 3 3` / `abc` / `def` | `cf` / `be` / `ad` |
| `single` | `1 × 1` | `1 1 3` / `a` | `a` |
| `row_to_column` | 高さ 1 が幅 1 になる | `1 3 1` / `abc` | `a` / `b` / `c` |
| `column_to_row` | 幅 1 が高さ 1 になる | `3 1 1` / `a` / `b` / `c` | `cba` |
| `square` | 正方形 | `3 3 1` / `abc` / `def` / `ghi` | `gda` / `heb` / `ifc` |

### `grid_components`: 8 方向で連結な塊の数

**問題:** `#` のマスを 8 方向の隣接でつないだときの連結成分の数を求める。

**入力・出力:** `H W` と `H` 行の盤面（`.` と `#`）。答えを 1 行に出力する。

```rust
let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
let graph = board.to_graph(Dirs::Eight, |&c| c == b'#');
let tree = graph.dfs(board.positions().filter(|&p| board[p] == b'#').map(|p| board.id(p)));
println!("{}", tree.depth.iter().filter(|&&d| d == Some(0)).count());
```

| 名前 | 確かめること | 入力 | 出力 |
|---|---|---|---|
| `diagonal` | 斜めだけでつながる（4 方向なら 5） | `3 3` / `#.#` / `.#.` / `#.#` | `1` |
| `none` | `#` なし | `2 2` / `..` / `..` | `0` |
| `one_row` | 高さ 1 で離れている | `1 5` / `#.#.#` | `3` |
| `separated` | 1 行空けると離れる | `3 4` / `##..` / `....` / `..##` | `2` |
| `full` | 全マスが `#` | `2 2` / `##` / `##` | `1` |
| `single` | `1 × 1` | `1 1` / `#` | `1` |
| `ring` | 中央が空いた輪 | `3 3` / `###` / `#.#` / `###` | `1` |
| `knight_gap` | 桂馬の位置は隣接しない | `3 3` / `#..` / `...` / `.#.` | `2` |

### `grid_wall_break`: 壁を壊す回数の最小値

**問題:** 左上から右下まで上下左右に移動する。`#` のマスに入るたびにコスト 1 がかかるとき、コストの和の最小値を求める。

**入力・出力:** `H W` と `H` 行の盤面（`.` と `#`）。左上と右下は `.`。答えを 1 行に出力する。

```rust
let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
let graph = board.to_graph_by(Dirs::Four, |_, q| Some(u8::from(board[q] == b'#')));
println!("{}", graph.zero_one_bfs_distance([0], board.id((h - 1, w - 1))).unwrap());
```

| 名前 | 確かめること | 入力 | 出力 |
|---|---|---|---|
| `single` | 始点と終点が同じ | `1 1` / `.` | `0` |
| `cross` | どの経路も壁を 2 回通る | `3 3` / `.#.` / `###` / `.#.` | `2` |
| `no_wall` | 壁を避けられる | `2 3` / `.#.` / `...` | `0` |
| `one_row` | 高さ 1 で避けられない | `1 3` / `.#.` | `1` |
| `cheaper_route` | 遠回りして壁 1 つで済む | `3 5` / `.##..` / `...#.` / `###..` | `1` |
| `thick` | 壁が厚い | `3 3` / `.##` / `###` / `##.` | `3` |

### `grid_enclosed`: 囲まれた空きマスの数

**問題:** 盤面の外はすべて `.` とみなす。外から `.` のマスだけを上下左右にたどって到達できない `.` のマスの数を求める。

**入力・出力:** `H W` と `H` 行の盤面（`.` と `#`）。答えを 1 行に出力する。

```rust
let board = Grid::from_rows(sc.vec(h, Scanner::bytes)).padded(b'.');
let dist = board.to_graph(Dirs::Four, |&c| c == b'.').bfs_distances([0]);
println!("{}", board.positions().filter(|&p| board[p] == b'.' && dist[board.id(p)].is_none()).count());
```

番兵の枠はすべて `.` で互いにつながっているので、枠の左上（頂点 0）から BFS すれば、外から到達できるマスがすべて求まる。

| 名前 | 確かめること | 入力 | 出力 |
|---|---|---|---|
| `single_hole` | 中央の 1 マス | `3 3` / `###` / `#.#` / `###` | `1` |
| `single` | `1 × 1` の空きマス（端は外とつながる） | `1 1` / `.` | `0` |
| `diamond` | 角が空いていても、斜めでは外に出られない | `4 4` / `.##.` / `#..#` / `#..#` / `.##.` | `4` |
| `leak` | 端の空きマスから外へ出られる | `3 4` / `####` / `#..#` / `##.#` | `0` |
| `full` | 空きマスなし | `2 2` / `##` / `##` | `0` |
| `diagonal_leak` | 外と斜めでしか接しない | `3 3` / `##.` / `#.#` / `###` | `1` |
| `two_holes` | 離れた穴が 2 つ | `3 5` / `#####` / `#.#.#` / `#####` | `2` |

### 乱択と実行時間

- **乱択:** 各例題で高さ・幅 1〜6 の盤面を作り、Python で求めたのと同じ手順の愚直解（座標の BFS・DFS、Bellman–Ford 法、回転の座標の式）をテスト内に書いて比べる。シードを固定し、失敗した入力を出力する。
- **実行時間:** `grid_maze`・`grid_components`・`grid_wall_break`・`grid_enclosed` で $H = W = 1000$ の乱択の盤面と、全マスが通行可能な盤面を、入出力を含めて 2 秒以内に処理すること（提出形全体の時間）。`grid_maze` では 1 本道の蛇行する迷路（最短手数が約 $5\cdot 10^5$）も加える。`grid_rotate` は $H = 1, W = 10^6$ と $H = W = 1000$ で `K = 3`。

## 実装上の依存

- [グラフ表現](../graph/README.md)（`Graph`）。実装済み。
- 例題は [Scanner](../scanner/README.md)、[BFS・0-1 BFS](../bfs/README.md)、[DFS](../dfs/README.md) を使う。いずれも実装済み。
- 提出形のテストの[展開処理](../../../tests/support/expand.rs)では、`grid` → `graph` の依存を補い、`collection` と同じく `pub mod grid` と `src/lib.rs` の `pub use grid::{Dirs, Grid};` だけを再公開して展開する。これにより提出形でも `transpose`・`neighbors`・`Pos` がトップレベルに出ない。

## 検証条件

Library Checker に対応する問題はない。そのため問題 ID はなく、上の「自作の例題」で提出形を確かめ、ライブラリの単体テストでは固定ケースと愚直解との乱択比較で検証する。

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
- **自由関数:** 各自由関数が同名のメソッドと同じ結果を返す（委譲と引数の変換の確認）。`lib.rs` の `pub mod collection` と同じく、`use competition::*; transpose(&board)` が通らず `grid::transpose(&board)` が通ることを、`compile_fail` と通常の doctest で確かめる。

### 乱択

高さ・幅 0〜5 の盤面（要素は小さな整数か `.`・`#`）で、シードを固定し、失敗した入力を出力する。

- **近傍:** 符号付きの座標で盤内を判定する独立な近傍列挙と、順序込みで比べる。
- **グラフ変換:** 近傍列挙の愚直解から作った辺の列と、`to_graph` の各頂点の `edges` を順序込みで比べる。
- **盤面変換:** `transpose`・`rotate_cw`・`padded`・`unpadded` を、契約の座標の式で 1 マスずつ作った盤面と比べる。
- **探索:** 盤面の座標の上で BFS した全マスへの距離と、`to_graph` の結果の `bfs_distances` を比べる。

### 実行時間とメモリ

release ビルドで、$H = W = 1000$ の全マス通行可能な盤面に対し、4 方向・8 方向それぞれの `to_graph` と `bfs_distances` が合わせて 1 秒以内に終わること（ライブラリの関数だけの時間）。debug ビルドでは既存のテストと同じく緩い上限（15 秒）を使う。8 方向の変換のピークメモリは[メモリ量の見積もり](#メモリ量の見積もり)に記録した。

単体テスト（[`tests/grid.rs`](../../../tests/grid.rs)）と提出形テスト（[`tests/problems/grid.rs`](../../../tests/problems/grid.rs)、`--test-threads=1`）の実測（Linux x86_64、Intel(R) Xeon(R) CPU @ 2.00GHz、rustc 1.100.0、`cargo test --release`、提出形は `rustc --edition=2024 -O`）:

- ライブラリ単体（上限 1 秒、$H = W = 1000$ 全マス通行可能、`to_graph` + `bfs_distances`）: 4 方向 0.37 秒、8 方向 0.45 秒。
- 提出形（上限 2 秒、入出力込み）:
  - `grid_maze`（$H = W = 1000$）: 乱択 0.21 秒、全マス通行可能 0.38 秒、蛇行 1 本道（最短 500,498 手）0.10 秒。
  - `grid_rotate`（$K = 3$）: $1 \times 10^6$ で 0.05 秒、$1000 \times 1000$ で 0.05 秒。
  - `grid_components`（$H = W = 1000$）: 乱択 0.34 秒、全マス `#` 0.59 秒。
  - `grid_wall_break`（$H = W = 1000$）: 乱択 0.31 秒、全マス `.` 0.19 秒。
  - `grid_enclosed`（$H = W = 1000$）: 乱択 0.13 秒、全マス `.` 0.38 秒。
