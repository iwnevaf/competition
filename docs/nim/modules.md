# モジュールの対応

共通の変更（`usize` → `int`、拡張トレイトの廃止、構築の名前など）は[規約](conventions.md)に従う。契約・計算量・同値な答えの選び方は、リンク先のモジュールの文書に従う。新しい構成に移していないモジュールの文書は Rust 版について書いてあるので、この文書に書いた違いと合わせて読む。

`values` は `iter` を呼べる値、`m` はモノイドを表す。

## 提出例の比較

Rust 版の提出例と、同じ問題の Nim の `solve` を示す。

一点加算・区間和（[Rust 版](../../examples/library_checker_point_add_range_sum.rs)）:

```nim
proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var a = sc.ints(n).segmentTree(Additive[int]())
  for _ in 0 ..< q:
    let (kind, x, y) = (sc.nextInt, sc.nextInt, sc.nextInt)
    if kind == 0: a.addAt(x, y)
    else: stdout.writeLine a.fold(x ..< y)
```

最短距離（[Rust 版](../../examples/dijkstra_distance.rs)）:

```nim
proc solve(sc: Scanner) =
  let (n, m, s, t) = (sc.nextInt, sc.nextInt, sc.nextInt, sc.nextInt)
  let g = Graph.directed(n, (0 ..< m).iter.map(_ => (sc.nextInt, sc.nextInt, sc.nextInt)))
  echo g.dijkstraDistance([s], t).orMinusOne
```

迷路（[Rust 版](../../examples/grid_maze.rs)）:

```nim
proc solve(sc: Scanner) =
  let (h, _) = (sc.nextInt, sc.nextInt)
  let board = sc.readSeq(h, s => s.nextString).toGrid
  let s = board.positions.find(p => board[p] == 'S').get
  let t = board.positions.find(p => board[p] == 'G').get
  let g = board.toGraph(Dirs.Four, c => c != '#')
  echo g.bfsDistance([board.id(s)], board.id(t)).orMinusOne
```

## 対応表

### 代数

| Rust 版 | Nim |
|---|---|
| [`Monoid`・`Group`](../modules/monoid/README.md) | `identity(m)`・`op(m, a, b)`・`inv(m, a)` を定義した型。値の型は `Value(M)`（`identity(m)` の返り値の型）で得る。`Monoid`・`Group` は `concept`。[`Commutative`](../modules/algebra/README.md) は `isCommutative(M)` で、既定は `false` |
| `Zero::zero`・`One::one` | `zero(T)`・`one(T)` |
| `Bounded::MIN`・`MAX` | `low(T)`・`high(T)`（標準）。独自の型では多重定義する |
| `Additive`・`Multiplicative`・`Min`・`Max` | 同名の `object`。`Additive[int]()` と書く |
| [`BinaryPower::new`・`new_mul`・`pow`](../modules/binary-power/README.md) | `initBinaryPower(base, m)`・`initBinaryPowerMul(base)`・`pow(e)` |
| `binary_pow`・`binary_pow_mul` | `binaryPow(base, e, m)`・`binaryPowMul(base, e)`。負の指数は `Defect` |

### 数

| Rust 版 | Nim |
|---|---|
| [`gcd`](../modules/integer/README.md) | `math.gcd` を再公開する。符号なし整数には、`gcd(x, 2)` のように整数リテラルも渡せる版を足す（標準のものはコンパイルできない） |
| `lcm`・`floor_div`・`ceil_div` | 組み込みの整数型すべてに `lcm`・`floorDiv`・`ceilDiv` を定義する。標準の `lcm` は `lcm(0, 0)` がゼロ除算になり、負の値で負を返す。標準の `ceilDiv` は負の値を扱えない。標準の `floorDiv` は実行時検査が切られていて、ゼロ除算とオーバーフローが `Defect` にならない |
| `gcd_all`・`lcm_all` | `values.gcdAll`・`values.lcmAll` |
| [`Fp<P>`](../modules/prime-field/README.md) | `Fp[P: static int]`。`type Mint = Fp[998244353]`、`Mint.init(x)`、`value`・`inv`・`checkedInv`・`invFermat`・四則・`$`。`MODULUS`・`ZERO`・`ONE` は `Mint.modulus`・`zero(Mint)`・`one(Mint)`。`P` が素数で `2^31` 未満であることは、Rust 版と同じくコンパイル時に検査する。整数との混合演算は Rust 版と同じ範囲で `int` に対して用意する。`FromStr` は `parse(T, s)` |
| [`Rational`・`LazyRational`](../modules/rational/README.md) | `initRational(a, b)`・`initLazyRational(a, b)`。`checked_new` は `checkedRational`・`checkedLazyRational`、`from_integer` は `toRational`・`toLazyRational`、`numer`・`denom` などは同名。成分の型は 64 ビット以下の符号付き整数。`var` で宣言しただけの値も 0/1 になるように、分母は 1 を引いて持つ。`LazyRational` の `hash` は `{.error.}` で使えなくする |
| [`primes_up_to`・`BitSieve`・`SpfSieve`](../modules/prime-factorization/README.md) | `primesUpTo(n)`・`initBitSieve(n)`・`initSpfSieve(n)`。`isPrime`・`smallestPrimeFactor`・`factorize`・`divisors` は同名 |
| `is_prime`・`factorize`・`divisors` | 同名。`factorize` は `seq[(T, int)]` |

`std/rationals` にも `Rational` と `toRational` がある。提出用に展開すると `competition.Rational` のような修飾は使えないので、`std/rationals` は同時に `import` しない。

- `Fp` の `value`・`modulus` は `int` を返す。`parse` は、書式の誤りに `ValueError` を送出する。
- `Fp` の法は型を使った時点で検査するので、`nim check` でも、`var x: Fp[4]` のような宣言だけでもエラーになる。整数リテラルとの演算は `x * 2` と書ける。
- 篩の `limit` と `n` は、負の値でも `Defect` になる。篩と試し割りの指数は `int` で返す。
- `Rational`・`LazyRational` の四則は途中を 128 ビットで計算するので、結果（`LazyRational` は公式どおりの分子・分母）が型に収まれば正しい。収まらなければ `-d:danger` でも `Defect` になる。Rust 版が対象外とする「途中の値だけがあふれる入力」も使える。
- 大小比較は、どちらの型も 128 ビットの交差積で `O(1)` とし、桁あふれしない。`LazyRational` の成分が `10^9` を超えても比較できる。
- 有理数の分子・分母に型の最小値を渡すと `Defect` になる。`Natural` などの範囲型はコンパイルエラーになるので、`int` に変換してから渡す。
- Rust 版の `LazyRational` は途中も成分の型で計算し、release ビルドでは桁あふれを検出しない。Nim 版で通った解法を Rust 版に移すときは、途中の値が成分の型に収まるかを確かめる。
- `rational_fraction_sum`・`lazy_rational_ratio_sort` のサンプルの期待出力は、Python の `fractions` で求めた。

1 コアに固定した計測（Core Ultra 7 155H、`nim cpp -d:release`、rustc は `--release`、他の処理と並行）での、Rust 版に対する時間の比は次のとおり。

| 処理 | 比 | 補足 |
|---|---|---|
| `5×10^7` までの列挙・`10^7` の篩の構築 | 1.3〜1.4 | |
| `10^7` 付近の `2×10^5` 個の分解 | `BitSieve` 1.5、`SpfSieve` 2.0 | 差は主に結果の `seq` の確保とみられる |
| 行列積（`Fp`、200 次）・`inv`・`invFermat` | 1.1・1.3・0.5 | |
| `Rational` の和・積・生成（分母 40 以下） | 2.4・1.8・2.0 | 標準の `gcd` は 2 進法で、小さい値や偏った値では互除法に負ける。60 ビットの乱数の生成では、互除法に替えると 2 倍遅くなったので、標準のものを使う |
| `LazyRational` の和 | 4.4 | 1 回 4 ナノ秒。Rust 版は桁あふれを検査しない |
| `2×10^5` 個のソート | `Rational` 0.4、`LazyRational` 6 | 標準の `sort` が遅い。`int` の列でも 9 倍（6 ミリ秒と 56 ミリ秒）で、比較の追加分は小さい |

### 探索・列

| Rust 版 | Nim |
|---|---|
| [`first_true`・`last_true`](../modules/binary-search/README.md) | `firstTrue(l ..< r, x => …)`・`lastTrue(…)`（`Option`）。組み込みの整数型で使える。範囲の書き方の制限は[規約](conventions.md#範囲)に従う。`lastTrue(l .. high(T), …)` は正しく動く。`firstTrue(l .. high(T), …)` は、該当する値があればそれを返す。該当がないときだけ、返す値 `high(T) + 1` を表せないので `Defect` とする |
| [`chmin`・`chmax`](../modules/chmin-chmax/README.md)（関数・メソッド・マクロ） | `chmin(a[i], x)` の 1 つ。`var` 引数で受け、更新したら `true`。戻り値は捨ててよい（`{.discardable.}`） |
| [`min`・`max`](../modules/min-max/README.md) | 標準のものを使う（モジュールは作らない）。同値のときは `max` も左の引数を返し、Rust 版と違うので、`Min`・`Max` の `op` では自前で選ぶ |
| [`compress`・`CoordinateCompression`](../modules/coordinate-compression/README.md) | `values.compress` は `(ranks, cc)`。`initCoordinateCompression(values)`、`len`・`value`・`values`・`rank`・`lowerBound`・`upperBound` は同名 |
| [`count_table`・`count_table_dense`](../modules/count-table/README.md) | `values.countTable`・`values.countTableDense(size)`。型は `SortedCountTable[K]`。`add`・`addMany`・`remove`・`count`・`total`・`distinct`・`mode` は同名。空の表は `initSortedCountTable[K]()`。回数に負の値を渡すと `Defect` |
| [`prefix_sums(values, zero)`](../modules/prefix-sums/README.md) | `values.prefixSums`（`seq` を返す）。`zero` は `zero(T)` を既定値とする |
| `PrefixSums::new(values, m)` | `initPrefixSums(values, m)` |
| [`segment_tree`](../modules/segment-tree/README.md)・`with_len` | `values.segmentTree(m)`・`initSegmentTree(n, m)` |
| [`fenwick_tree`](../modules/fenwick-tree/README.md)・`with_len` | `values.fenwickTree(m)`・`initFenwickTree(n, m)` |
| `set`・`op_at`・`fold`・`fold_all`・`prefix_fold`・`as_slice` | `set`・`opAt`・`fold(l ..< r)`・`foldAll`・`prefixFold`・`values`（`lent seq[…]` を返す）。全体の `fold(..)` は引数なしの `fold` |

`tree.fold(l ..< r)` とイテレータの `it.fold(init, f)` は引数の数で区別される。

- `prefixSums` に `zero` を渡すときは `values.prefixSums(zero)` と書く。
- `PrefixSums`・`SegmentTree`・`FenwickTree` の `fold` は、`l .. ^1` や `^k .. ^1` のように末尾から数えた範囲も受ける。範囲が不正なら、`-d:danger` でも `Defect` になる。
- `PrefixSums` の構築と、`FenwickTree` の `set`・`swap`・`fold` は、`inv` のないモノイドではコンパイルエラーになる。
- 長さと照会数が 50 万の一次関数の合成では、`PrefixSums` は構築 7 ミリ秒・照会 150 ミリ秒前後（Rust 版は 8・130）だった（`SegmentTree` の結果は[セグメント木の内部](../modules/segment-tree/internals.md#ライブラリの処理時間)にある。2026-12-23、Linux、GCC 15、`-d:release`、他の処理と並行）。提出例全体の CPU 時間は Rust 版の 1.3〜2.2 倍で、差の大半は入出力である。

### コレクションの共通操作

[Rust 版の操作別トレイト](../modules/collection/README.md)は、同名の手続きの多重定義にする。対象の型と操作の組は Rust 版の対応表に従う。

| Rust 版 | Nim |
|---|---|
| `len`・`has_key`・`clear` | 標準にあるものを使い、ない型にだけ定義する |
| `is_empty`・`lookup`・`entries`・`set`・`add_at`・`chmin_at`・`chmax_at`・`insert_if_absent`・`erase`・`insert_at`・`remove_at` | 同名。`lookup` は値を複製した `Option`、`entries` は遅延イテレータを返す |
| `swap(i, j)` | `swap(a, i, j)`。標準の `swap(x, y)` とは引数の数で区別される |
| `push`・`pop` | 標準の `add`・`pop` を使う。`pop` は空なら `Defect` になる。`Option` を返す版は、標準の `pop` と引数が同じで定義できない |

### 標準にないコレクション

Rust 版が標準の `BTreeMap`・`BTreeSet` に頼っている箇所のために、キーの昇順に並ぶ `SortedTable[K, V]` と `SortedSet[K]` を追加する。`std/tables` の `OrderedTable` は挿入順なので代わりにならない。

```nim
proc initSortedTable[K, V](): SortedTable[K, V]
template iter[K, V](t: SortedTable[K, V]): untyped        # (キー, 値) を昇順に。rev も使える
template range[K, V](t: SortedTable[K, V], l, r: K): untyped       # l 以上 r 未満
template rangeFrom[K, V](t: SortedTable[K, V], l: K): untyped      # l 以上
template rangeUntil[K, V](t: SortedTable[K, V], r: K): untyped     # r 未満
template rangeThrough[K, V](t: SortedTable[K, V], r: K): untyped   # r 以下
proc first[K, V](t: SortedTable[K, V]): Option[(K, V)]
proc last[K, V](t: SortedTable[K, V]): Option[(K, V)]
proc popFirst[K, V](t: var SortedTable[K, V]): Option[(K, V)]
proc popLast[K, V](t: var SortedTable[K, V]): Option[(K, V)]
```

- 遅延イテレータを返すもの（ここの `iter`・`range` 系と、`entries`・`edges`・`neighbors`・`rows` など）はテンプレートにし、`iterFrom` を使う。`proc` にすると、一時的な値から作ったときに参照先が先に消える。
- `SortedSet[K]` も同じ手続きを持ち、要素は `K` になる。どちらも、上の共通操作のうち Map・Set のものと、値としての `==` を持つ。
- イテレータの `collect(SortedTable)`・`collect(SortedSet)` でも作れる。
- `range` は `l ..< r` ではなく値 2 つで受ける。Nim の `..<` は、組・文字列・浮動小数のように前の値がない型では使えないためである。`l > r` は `Defect` とする。
- `x` 以上の最小は `t.rangeFrom(x).first`、`x` 以下の最大は `t.rangeThrough(x).rev.first` と書く。
- 検索・挿入・削除は `O(log n)`（償却や期待値でもよい）、走査は 1 要素あたり償却 `O(1)`。データ構造は計測して B+ 木にした（[SortedTable の実装](../modules/sorted-table/README.md)）。
- `t[key]` は値をその場で読み書きする。キーがなければ `Defect` とする。`lookup` と `set` だけでは、`seq` などを値に持つ表を更新するたびに値の複製が起きるためである。登録は `set` に限り、`t[key] = x` は使えない。`t[key]` は登録済みのキーを前提とし、`set` は新しいキーも登録する、という違いを書き方に残すためである。`t[key] = x` を既存のキーへの代入にすると、標準の `Table` のつもりで書いた登録が `Defect` になり、登録も兼ねさせると、`t[key] += 1` だけが未登録で失敗する。
- `hash`・`$` と、空の集合を作る `initSortedSet[K]()` も定義する。`var t: SortedTable[K, V]` と宣言しただけの値も空の表として使える。
- `import competition` した後は、`range` と `set` を型クラスとして単独で書けない（`T is range` など）。`system.range` と書く。`range[0 .. 5]` と `set[char]` はそのまま使える。
- Rust 版の `CountTable` の `extend` は移植しない。値の列は `for x in values: t.add(x)` で足す（`addMany(key, times)` は 1 つのキーを `times` 回足す）。
- `SortedCountTable` はこの上に作る。`HashMap` に当たるものは標準の `Table`、`BinaryHeap` に当たるものは標準の `HeapQueue`（最小が先頭）を使う。

### グラフ・グリッド

| Rust 版 | Nim |
|---|---|
| [`Graph::directed`・`undirected`](../modules/graph/README.md) | `Graph.directed(n, edges)`・`Graph.undirected(n, edges)`。辺は `(u, v)` か `(u, v, w)`。重みなしは `Graph[Unit]`（`Unit = tuple[]`） |
| `vertex_count`・`edge_count`・`edges`・`neighbors`・`degree` | 同名。`edges`・`neighbors` は遅延イテレータ。辺の列は 1 回だけ回す |
| [`bfs`・`bfs_to`・`bfs_distance`・`bfs_distances`](../modules/bfs/README.md)、`zero_one_bfs` 系 | 同名（`zeroOneBfs` など）。`g.bfs([s])` のように、始点は列で渡す |
| [`dfs`](../modules/dfs/README.md) | `g.dfs(roots)`。再帰しない |
| [`dijkstra`・`dijkstra_to`・`dijkstra_distance`・`dijkstra_distances`](../modules/dijkstra/README.md) | 同名。重みは `zero(W)`・`<`・`checkedAdd` を持つ型 |
| 結果の型 `Bfs`・`BfsGoal`・`Dfs`・`Dijkstra`・`DijkstraGoal` | フィールドと `pathTo`・`path` は同名 |
| [`UnionFind`](../modules/union-find/README.md) | `initUnionFind(n)`・`unite`・`same` |
| [`Grid`](../modules/grid/README.md) | `initGrid(h, w, cells)`（`from_vec`）・`toGrid(rows)`（`from_rows`、`seq[string]` も可）。添字は `g[(r, c)]`。`rows` は `chunks` と同じ読み取り専用のビューを返す。残りは同名 |
| `Dirs::Four`・`Dirs::Eight` | `Dirs.Four`・`Dirs.Eight` |

頂点が到達できるかを表す `Option` は Rust 版のまま使う。

- `Edge[Unit]` は重みのフィールドを持たず、Rust 版と同じ 16 バイトになる（Nim の空の組は 1 バイトを使い、フィールドにすると 24 バイトになる）。`e.weight` は読めるが、`Edge[Unit](…)` には `weight` を書けない。
- 空の列は `newSeq[int]()` や `empty(int)` と書く。`g.bfs([])` や `Graph.directed(n, [])` は、要素の型が決まらないのでコンパイルエラーになる。
- `checkedAdd` は組み込みの整数と浮動小数に定義する。Rust の `checked_add` と同じく、型の範囲に収まらなければ `none` を返す。浮動小数では、有限の値の和が無限大になるときに `none` とする。重み `Inf` の辺は通れて、距離は `Inf` になる。このため、有限の辺だけの経路が上限を超えて捨てられ、`Inf` の辺を通る経路が残ることがある。通れない辺は `Inf` で表さず、グラフに入れない。重みが NaN なら負の重みと同じく `Defect` とする。
- `rows` は `h × 0` でも空のビューを `h` 個返す。`chunks` は幅 0 を受け付けないので使わない。
- BFS は両端キューではなく、距離 `d` の頂点と `d + 1` の頂点を 2 本の列に分けて持つ。訪問順は Rust 版の契約どおりである。
- `toGraphBy` は、辺が始点の昇順に得られるので、並べ替えずに隣接リストを作る。辺の領域は、壁の数によらず 1 マスあたり 4 本（8 方向では 8 本）分を先に確保する。Rust 版のメモリは実際の辺数に比例する。1000 × 1000 の 8 方向では、重みなしで約 122 MiB、`int` の重みで約 183 MiB になる。

Rust 版との比（`nim cpp`、1 回目の実行の最小値を 5 プロセスで比べた）は、グラフの構築 1.1、BFS・0-1 BFS 0.8〜1.7、DFS 1.3〜1.4、Dijkstra 法 1.4〜1.5、`toGraph` 0.6〜0.7、盤面の変換 1.2〜1.9 で、2 倍を超えるものはない。頂点と辺は 50 万（Dijkstra 法の一部は 20 万と 50 万）、盤面は 1000 × 1000。全マス通行可能な盤面の `toGraph` のピークメモリは、4 方向で約 73 MiB、8 方向で約 134 MiB。環境は Linux x86_64、Intel Core Ultra 7 155H、Nim 2.2.4、GCC 15 で、ほかの処理が動いていたため 2〜3 割は揺れる。

### 入出力

| Rust 版 | Nim |
|---|---|
| [`Scanner::new`・`from_reader`・`interactive`](../modules/scanner/README.md) | `initScanner(s)`・`initScanner(file)`・`interactiveScanner()` |
| `next_token`・`read::<T>()` | `nextToken`・`read(T)` |
| `usize`・`i64`、`usize1`、`f64`・`char`・`string` | `nextInt`・`nextInt1`・`nextFloat`・`nextChar`・`nextString`。`sc.int` と書くと型変換と区別できないため、`next` を付ける |
| `usizes(n)`・`i64s(n)`、`vec(n, f)` | `ints(n)`・`readSeq(n, s => …)` |
| `chars`・`bytes` | `chars`（`seq[char]`） |
| [`yes_no`](../modules/output-templates/README.md) | `yesNo(b)` |
| `to_signed_or_minus_one`・`to_string_or_minus_one` | `orMinusOne(opt)`。文字列は `echo` が作る |
| `println_display`・`write_line`・`DisplayLine` | 移植しない。`echo`・`stdout.writeLine` で足りる |

`echo` は 1 行ごとに書き出すため遅い（100 万行をファイルに出力して、`echo` は 254 ミリ秒、`stdout.writeLine` は 43 ミリ秒）。クエリが多い問題の提出例では `stdout.writeLine` か `collect` してからの出力を使う。

- `sc.read(T)` は、トークンを `parse(T, s)` で変換する。組み込みの整数型・`float`・`float32`・`char`・`bool`・`string` に用意した。独自の型では、失敗時に `ValueError` を送出する `parse` を多重定義する。浮動小数の書式も Rust に合わせ、`inf`・`infinity`・`nan`（大文字小文字は問わない）を読み、仮数部に数字のない `.e5` は受け付けない。整数の書式と範囲外の扱いは Rust の `str::parse` に合わせ、`_` の区切りは受け付けない。`Natural`・`range[1 .. 6]` などの整数の範囲型も読め、範囲外の値は変換の失敗になる。浮動小数の範囲型は使えない。
- 入力が UTF-8 として正しいかは調べない。
- `cnt[sc.nextInt1] += sc.nextInt` は、Rust と違って添字を先に読む。
- インタラクティブ問題の出力には、1 行ごとに flush する `echo` を使う。`stdout.writeLine` は flush しない。
- `orMinusOne` は、符号付き整数ではそのままの値を返す。符号なし整数は同じ幅の符号付き整数にし、収まらなければ `Defect` とする。
- 19 桁の `int` を `2×10^6` 個読む時間は 0.12〜0.15 秒で、Rust 版と同程度だった（2026-12-23、Linux、GCC 15、`-d:release`）。

## 移植の順序

依存に沿って次の順に進める。各段の最後に、それまでの全モジュールを連結してコンパイルできることを確かめる。

1. `algebra`・`monoid`・`binary_power`・`integer`・`chmin_chmax`・`binary_search`
2. `sorted_table`・`collection`・`count_table`・`coordinate_compression`
3. `prefix_sums`・`segment_tree`・`fenwick_tree`・`union_find`
4. `prime_field`・`prime_sieve`・`trial_division`・`rational`
5. `scanner`・出力
6. `graph`・`breadth_first_search`・`depth_first_search`・`dijkstra`・`grid`
7. `cpt` の Nim 対応（[解答と提出](../tools/nim-submission.md)）

## 検証条件

- Rust 版の `tests/` の固定ケース・乱択・愚直解・性能テストを移植する。`usize` の境界のように Nim で意味を持たないケースは除き、除いたものを PR に書く。
- Rust 版の `examples/` を Nim で書き、`tests/problems/` のサンプルを共用して出力を比べる。サンプルのファイルは複製しない。Rust 版の文書に例はあるがサンプルのファイルがなかった 7 問（`algebra_additive_min_max`・`chmin_dp`・`graph_bfs`・`integer_gcd_ceil_div`・`lazy_rational_ratio_sort`・`min_max_range`・`rational_fraction_sum`）には、`tests/problems/` にサンプルを加えた。次は除くか、書き換える。

  | 提出例 | 扱い |
  |---|---|
  | `library_checker_many_aplusb_128bit` | 除く。128 ビット整数の入出力は対象外 |
  | `library_checker_static_range_sum_unsigned` | 除く。`from_unsigned` を移植しないため |
  | `display_line_types` | 除く。`DisplayLine` を移植しないため |
  | `scanner_signed_sum` | 総和が 64 ビットを超えるサンプル（`over_i64`・`under_i64`）だけを除く |
  | `library_checker_kth_root_integer` | 128 ビットの代わりに `lastTrue(0'u64 .. a, …)` を使い、冪の比較は除算でオーバーフローを避ける |

- Library Checker の提出例は公式ケースで検証する。
- 乱択の一部では、Rust 版と Nim 版の提出例に同じ入力を与え、出力が一致することを確かめる。
- 独自のモノイドを解答側で定義しても `segmentTree`・`binaryPow` などで使える。
- 性能: Rust 版の性能テストと同じ入力で、制限時間内に終わる。Rust 版の 2 倍を超えて遅いものは原因を調べ、結果を記録する。
