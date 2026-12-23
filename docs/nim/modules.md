# モジュールの対応

> 未実装。段階 3（#150）で実装する。

共通の変更（`usize` → `int`、拡張トレイトの廃止、構築の名前など）は[規約](conventions.md)に従う。契約・計算量・同値な答えの選び方は、リンク先の Rust 版の文書に従う。

`values` は `iter` を呼べる値、`m` はモノイドを表す。

## 対応表

### 代数

| Rust 版 | Nim |
|---|---|
| [`Monoid`・`Group`](../monoid.md) | `identity(m)`・`op(m, a, b)`・`inv(m, a)` を定義した型。値の型は `Value(M)` で得る。[`Commutative`](../algebra.md) は `isCommutative(M)` |
| `Zero::zero`・`One::one` | `zero(T)`・`one(T)` |
| `Bounded::MIN`・`MAX` | `low(T)`・`high(T)`（標準）。独自の型では多重定義する |
| `Additive`・`Multiplicative`・`Min`・`Max` | 同名の `object`。`Additive[int]()` と書く |
| [`BinaryPower::new`・`new_mul`・`pow`](../binary-power.md) | `initBinaryPower(base, m)`・`initBinaryPowerMul(base)`・`pow(e)` |
| `binary_pow`・`binary_pow_mul` | `binaryPow(base, e, m)`・`binaryPowMul(base, e)`。負の指数は `Defect` |

### 数

| Rust 版 | Nim |
|---|---|
| [`gcd`・`floor_div`](../integer.md) | `math.gcd`・`math.floorDiv` を再公開する |
| `lcm`・`ceil_div` | `lcm`・`ceilDiv` を定義する。標準の `lcm(0, 0)` はゼロ除算になり、`ceilDiv` は負の値を扱えないため |
| `gcd_all`・`lcm_all` | `values.gcdAll`・`values.lcmAll` |
| [`Fp<P>`](../prime-field.md) | `Fp[P: static int]`。`type Mint = Fp[998244353]`、`Mint.init(x)`、`value`・`inv`・`checkedInv`・`invFermat`・四則・`$`。`FromStr` は `parse(T, s)` |
| [`Rational`・`LazyRational`](../rational.md) | `initRational(a, b)`・`initLazyRational(a, b)`。`checked_new` は `checkedRational`・`checkedLazyRational`、`from_integer` は `toRational`・`toLazyRational`、`numer`・`denom` などは同名。成分の型は 64 ビット以下の符号付き整数 |
| [`primes_up_to`・`BitSieve`・`SpfSieve`](../prime-factorization.md) | `primesUpTo(n)`・`initBitSieve(n)`・`initSpfSieve(n)`。`isPrime`・`smallestPrimeFactor`・`factorize`・`divisors` は同名 |
| `is_prime`・`factorize`・`divisors` | 同名。`factorize` は `seq[(T, int)]` |

`std/rationals` にも `Rational` と `toRational` がある。同時に `import` した場合は `competition.Rational` と書き分ける。

### 探索・列

| Rust 版 | Nim |
|---|---|
| [`first_true`・`last_true`](../binary-search.md) | `firstTrue(l ..< r, x => …)`・`lastTrue(…)`（`Option`）。整数型なら何でもよい |
| [`chmin`・`chmax`](../chmin-chmax.md)（関数・メソッド・マクロ） | `chmin(a[i], x)` の 1 つ。`var` 引数で受け、更新したら `true`。戻り値は捨ててよい（`{.discardable.}`） |
| [`min`・`max`](../min-max.md) | 標準のものを使う。同値のときに返す側が Rust 版と違いうるので、`Min`・`Max` の `op` では自前で選ぶ |
| [`compress`・`CoordinateCompression`](../coordinate-compression.md) | `values.compress` は `(ranks, cc)`。`initCoordinateCompression(values)`、`len`・`value`・`values`・`rank`・`lowerBound`・`upperBound` は同名 |
| [`count_table`・`count_table_dense`](../count-table.md) | `values.countTable`・`values.countTableDense(size)`。型は `SortedCountTable[K]`。`add`・`addMany`・`remove`・`count`・`total`・`distinct`・`mode` は同名 |
| [`prefix_sums(values, zero)`](../prefix-sums.md) | `values.prefixSums`（`seq` を返す）。`zero` は `zero(T)` を既定値とする |
| `PrefixSums::new(values, m)` | `initPrefixSums(values, m)` |
| [`segment_tree`](../segment-tree.md)・`with_len` | `values.segmentTree(m)`・`initSegmentTree(n, m)` |
| [`fenwick_tree`](../fenwick-tree.md)・`with_len` | `values.fenwickTree(m)`・`initFenwickTree(n, m)` |
| `set`・`op_at`・`fold`・`fold_all`・`prefix_fold`・`as_slice` | `set`・`opAt`・`fold(l ..< r)`・`foldAll`・`prefixFold`・`toOpenArray` 相当のビュー `values`。全体の `fold(..)` は引数なしの `fold` |

`tree.fold(l ..< r)` とイテレータの `it.fold(init, f)` は引数の数で区別される。

### コレクションの共通操作

[Rust 版の操作別トレイト](../collection.md)は、同名の手続きの多重定義にする。対象の型と操作の組は Rust 版の対応表に従う。

| Rust 版 | Nim |
|---|---|
| `len`・`has_key`・`clear` | 標準にあるものを使い、ない型にだけ定義する |
| `is_empty`・`lookup`・`entries`・`set`・`add_at`・`chmin_at`・`chmax_at`・`insert_if_absent`・`erase`・`insert_at`・`remove_at` | 同名。`lookup` は値を複製した `Option`、`entries` は遅延イテレータを返す |
| `swap(i, j)` | `swap(a, i, j)`。標準の `swap(x, y)` とは引数の数で区別される |
| `push`・`pop` | `push` は `add` を呼ぶ薄い手続き。`pop` は標準の `seq` の `pop` と引数が同じで定義できないため、標準のもの（空なら `Defect`）を使う |

### 標準にないコレクション

Rust 版が標準の `BTreeMap`・`BTreeSet` に頼っている箇所のために、キーの昇順に並ぶ `SortedTable[K, V]` と `SortedSet[K]` を追加する。`std/tables` の `OrderedTable` は挿入順なので代わりにならない。

- 構築: `initSortedTable[K, V]()`・`initSortedSet[K]()`、イテレータの `collect(SortedTable)`・`collect(SortedSet)`。
- 上の共通操作のうち Map・Set のものと、`iter`、`range(l ..< r)`（`l .. r` も可）、`first`・`last`・`popFirst`・`popLast`（空なら `none`）。
- 語は `BTreeMap` に合わせる。`x` 以上の最小は `range` を片側だけ指定できる `rangeFrom(x).next`、`x` 未満の最大は `rangeUntil(x).rev.next` とする。
- 検索・挿入・削除は `O(log n)`（償却や期待値でもよい）、走査は 1 要素あたり償却 `O(1)`。データ構造は計測して決める。
- `SortedCountTable` はこの上に作る。`HashMap` に当たるものは標準の `Table`、`BinaryHeap` に当たるものは標準の `HeapQueue`（最小が先頭）を使う。

### グラフ・グリッド

| Rust 版 | Nim |
|---|---|
| [`Graph::directed`・`undirected`](../graph.md) | `Graph.directed(n, edges)`・`Graph.undirected(n, edges)`。辺は `(u, v)` か `(u, v, w)`。重みなしは `Graph[Unit]`（`Unit = tuple[]`） |
| `vertex_count`・`edge_count`・`edges`・`neighbors`・`degree` | 同名。`edges`・`neighbors` は遅延イテレータ |
| [`bfs`・`bfs_to`・`bfs_distance`・`bfs_distances`](../bfs.md)、`zero_one_bfs` 系 | 同名（`zeroOneBfs` など）。`g.bfs(sources)`。`sources` には頂点 1 つの `int` も渡せる |
| [`dfs`](../dfs.md) | `g.dfs(roots)`。再帰しない |
| [`dijkstra`・`dijkstra_to`・`dijkstra_distance`・`dijkstra_distances`](../dijkstra.md) | 同名。重みは `zero(W)`・`<`・`checkedAdd` を持つ型 |
| 結果の型 `Bfs`・`BfsGoal`・`Dfs`・`Dijkstra`・`DijkstraGoal` | フィールドと `pathTo`・`path` は同名 |
| [`UnionFind`](../union-find.md) | `initUnionFind(n)`・`unite`・`same` |
| [`Grid`](../grid.md) | `initGrid(h, w, cells)`（`from_vec`）・`toGrid(rows)`（`from_rows`、`seq[string]` も可）。`g[(r, c)]` と `g[r, c]`。残りは同名 |
| `Dirs::Four`・`Dirs::Eight` | `Dirs.Four`・`Dirs.Eight` |

頂点が到達できるかを表す `Option` は Rust 版のまま使う。

### 入出力

| Rust 版 | Nim |
|---|---|
| [`Scanner::new`・`from_reader`・`interactive`](../scanner.md) | `initScanner(s)`・`initScanner(file)`・`interactiveScanner()` |
| `next_token`・`read::<T>()` | `nextToken`・`read(T)` |
| `usize`・`i64`、`usize1`、`f64`・`char`・`string` | `nextInt`・`nextInt1`・`nextFloat`・`nextChar`・`nextString`。`sc.int` と書くと型変換と区別できないため、`next` を付ける |
| `usizes(n)`・`i64s(n)`、`vec(n, f)` | `ints(n)`・`readSeq(n, s => …)` |
| `chars`・`bytes` | `chars`（`seq[char]`） |
| [`yes_no`](../output-templates.md) | `yesNo(b)` |
| `to_signed_or_minus_one`・`to_string_or_minus_one` | `orMinusOne(opt)`。文字列は `echo` が作る |
| `println_display`・`write_line`・`DisplayLine` | 移植しない。`echo`・`stdout.writeLine` で足りる |

`echo` は 1 行ごとに書き出すため遅い（100 万行をファイルに出力して、`echo` は 254 ミリ秒、`stdout.writeLine` は 43 ミリ秒）。クエリが多い問題の提出例では `stdout.writeLine` か `collect` してからの出力を使う。

## 移植の順序

依存に沿って次の順に進める。各段の最後に、それまでの全モジュールを連結してコンパイルできることを確かめる。

1. `algebra`・`monoid`・`binary_power`・`integer`・`min_max`・`chmin_chmax`・`binary_search`
2. `sorted_table`・`collection`・`count_table`・`coordinate_compression`
3. `prefix_sums`・`segment_tree`・`fenwick_tree`・`union_find`
4. `prime_field`・`prime_sieve`・`trial_division`・`rational`
5. `scanner`・出力
6. `graph`・`breadth_first_search`・`depth_first_search`・`dijkstra`・`grid`
7. `cpt` の Nim 対応（[解答と提出](submission.md)）

## 検証条件

- Rust 版の `tests/` の固定ケース・乱択・愚直解・性能テストを移植する。`usize` の境界のように Nim で意味を持たないケースは除き、除いたものを PR に書く。
- Rust 版の `examples/` をすべて Nim で書き、`tests/problems/` のサンプルを共用して出力を比べる。サンプルのファイルは複製しない。
- Library Checker の提出例は公式ケースで検証する。
- 乱択の一部では、Rust 版と Nim 版の提出例に同じ入力を与え、出力が一致することを確かめる。
- 独自のモノイドを解答側で定義しても `segmentTree`・`binaryPow` などで使える。
- 性能: Rust 版の性能テストと同じ入力で、制限時間内に終わる。Rust 版の 2 倍を超えて遅いものは原因を調べ、結果を記録する。
