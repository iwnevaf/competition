# Fenwick 木（FenwickTree）

[`FenwickTree`](../../../src/fenwick_tree.rs) は、可換モノイドの列を更新しながら、接頭辞の集約を O(log n) で返す。可換群なら任意の半開区間も返せる。呼び方は [`SegmentTree`](../segment-tree/README.md) にそろえ、[`FoldExt`](../fold/README.md) と [コレクションの操作別トレイト](../collection/README.md) を使う。

[提出例](#提出コードで何が変わるか) · [公開 API](#公開-api) · [契約](#契約) · [計算量](#正しさと計算量) · [自作の例題](#自作の例題) · [検証条件](#実装-pr-での検証条件)

## 提出コードで何が変わるか

以下は入力の読み取りを省いた擬似 `solve`。

**一点加算・区間和**（[Library Checker](https://judge.yosupo.jp/problem/point_add_range_sum)、`point_add_range_sum`）。[セグメント木の例](../../examples/library_checker_point_add_range_sum.md)と、構築の行の型名だけが異なる。

```rust
// `add_at` はトレイトのメソッドなので `AddAtExt` の `use` が要る。
use competition::{AddAtExt, Additive, FenwickTree};

let mut a = FenwickTree::new(values, Additive::<i64>::new());
for query in queries {
    match query {
        Add(p, x) => a.add_at(p, x),
        Sum(l, r) => println!("{}", a.fold(l..r)),
    }
}
```

**転倒数**（`fenwick_inversion`、重複値あり）。`Additive<usize>` は逆元がないので、`fold` ではなく `prefix_fold` を使う。`SegmentTree` で書く場合は `fold(..x + 1)` になる。

```rust
let (ranks, comp) = compress(values);
let mut seen = FenwickTree::with_len(comp.len(), Additive::<usize>::new());
let mut answer = 0;
for (i, &x) in ranks.iter().enumerate() {
    answer += i - seen.prefix_fold(x + 1); // 先に現れた x より大きい値の個数
    seen.add_at(x, 1);
}
println!("{answer}");
```

転倒数は $n(n-1)/2$ 以下で、$n = 5 \times 10^5$ では 64 ビットの `usize` に収まる。

**重み最大の増加部分列**（`fenwick_max_increasing_sum`）。逆元のない `Max` の木を、接頭辞の照会と `chmax_at` で使う。

```rust
let (ranks, comp) = compress(heights);
let mut best = FenwickTree::with_len(comp.len(), Max::<i64>::new());
for (&x, &w) in ranks.iter().zip(&weights) {
    let sum = best.prefix_fold(x).max(0) + w;
    best.chmax_at(x, sum);
}
println!("{}", best.prefix_fold(comp.len()).max(0));
```

### 構築の書き方

抽象版は `FenwickTree::new(values, m)`。自由関数 `fenwick_tree(values, m)` とイテレーターメソッド `.fenwick_tree(m)` は、これに委譲するだけのヘルパー。[`SegmentTree` と同じ理由](../segment-tree/internals.md#構築の書き方を複数用意する理由)で、チェーンの末尾でも木を作れるようにする。

```rust
// 抽象版
let a = FenwickTree::new(
    tokens.by_ref().take(n).map(|t| t.parse::<i64>().unwrap()),
    Additive::new(),
);

// ヘルパー
let a = tokens
    .by_ref()
    .take(n)
    .map(|t| t.parse::<i64>().unwrap())
    .fenwick_tree(Additive::new());
```

`Additive::new()` を省く短縮形や、`PrefixSums` の `from_unsigned` に相当するヘルパーは追加しない。同じ書き方が繰り返される提出例がまだないため。

## 公開 API

```rust
pub struct FenwickTree<M: Commutative> { /* 元の値・節点の値・演算 */ }

impl<M: Commutative> FenwickTree<M> {
    pub fn new(values: impl IntoIterator<Item = M::Value>, monoid: M) -> Self;
    pub fn with_len(n: usize, monoid: M) -> Self;
    pub fn op_at(&mut self, i: usize, x: M::Value);
    pub fn prefix_fold(&self, r: usize) -> M::Value;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn as_slice(&self) -> &[M::Value];
}

impl<M: Commutative + Group> FenwickTree<M> {
    pub fn set(&mut self, i: usize, x: M::Value);
    pub fn swap(&mut self, i: usize, j: usize);
    pub fn fold(&self, range: impl RangeBounds<usize>) -> M::Value;
}

pub fn fenwick_tree<M: Commutative>(
    values: impl IntoIterator<Item = M::Value>,
    monoid: M,
) -> FenwickTree<M>;

pub trait FenwickTreeExt: Iterator {
    fn fenwick_tree<M>(self, monoid: M) -> FenwickTree<M>
    where
        Self: Sized,
        M: Commutative<Value = Self::Item>;
}
impl<I: Iterator> FenwickTreeExt for I {}

impl<M: Commutative> Index<usize> for FenwickTree<M> {
    type Output = M::Value;
}
```

- `fenwick_tree` モジュールに置き、`FenwickTree`・`fenwick_tree`・`FenwickTreeExt` をクレート直下で再公開する。
- `#[derive(Clone, Debug)]` を付ける。`M` と `M::Value` がともにその性質を持つときに使える。

### トレイト

| 条件 | 実装するトレイト | 備考 |
|---|---|---|
| `M: Commutative` | `CollectionTypes`（`Key = usize`、`Value = M::Value`）・`LenExt`・`IsEmptyExt`・`HasKeyExt`・`LookupExt`・`EntriesExt`（`KeyRef = usize`） | |
| `M: Commutative + Group` | `SetExt`・`SwapExt`・`FoldExt` | |
| `M = Additive<T>` | `AddAtExt` | `a[i] ← a[i] + delta` |
| `M = Min<T>` | `ChminAtExt` | 現在値より小さいときだけ置き換えて `true` |
| `M = Max<T>` | `ChmaxAtExt` | 現在値より大きいときだけ置き換えて `true` |

トレイトと同名の固有メソッドは実装を共有する。`add_at`・`chmin_at`・`chmax_at` と `lookup` はトレイトを `use` して呼ぶ。`add_at` を `Additive<T>` に限る理由は [`SegmentTree`](../segment-tree/internals.md#add_at-を加法に限る理由) と同じ。任意の可換モノイドの更新には `op_at` を使う。

`IndexMut`・可変スライス・`Deref` は実装しない。

### SegmentTree との違い

| | `SegmentTree` | `FenwickTree` |
|---|---|---|
| 演算の条件 | `Monoid` | `Commutative` |
| `set`・`swap`・`fold` | 常に使える | `Group` が必要 |
| 接頭辞の照会 | `fold(..r)` | `prefix_fold(r)`（`Group` なら `fold(..r)` も可） |
| 全体の集約 | `fold_all()` が O(1) | `prefix_fold(len())`（`Group` なら `fold(..)` も可）。O(log n) |

`FoldExt` は任意の区間に答える必要があるので、逆元のない Fenwick 木には実装しない。接頭辞用のトレイトは、実装する構造が 1 つだけなので作らない。

## 契約

`m` を渡した可換モノイド、`n` を要素数、`v_0, …, v_{n-1}` を現在の要素の値とする。添字は 0 始まり。

- **`new(values, m)`・`with_len(n, m)`:** [`SegmentTree` の契約](../segment-tree/README.md#構築)と同じ。長さは構築後に変わらない。
- **`op_at(i, x)`:** `v_i` を `m.op(&v_i, &x)` にする。
- **`add_at(i, delta)`:** `v_i` を `m.op(&v_i, &delta)` にする。
- **`set(i, x)`:** `v_i` を `x` にする。
- **`swap(i, j)`:** `v_i` と `v_j` を交換する。`i == j` なら何も変えない。
- **`chmin_at(i, x)`・`chmax_at(i, x)`:** [コレクションの契約](../collection/internals.md#値の更新)に従う。
- **`prefix_fold(r)`:** `r <= n` のとき $v_0 \cdots v_{r-1}$ を返す。`prefix_fold(0)` は単位元。`r > n` ならパニックする。
- **`fold(range)`:** [`FoldExt` の契約](../fold/internals.md#契約)に従う。
- **読み取り:** `a[i]` は `v_i` への参照で、`i >= n` ならパニックする。`lookup(&i)` は範囲外なら `None`。`as_slice()` は元の値を添字の順に返す。
- **範囲外の更新:** `i >= n`（`swap` では `j >= n` も）なら、何も変更せずにパニックする。
- **値の型:** `Clone` を要求しない（`Additive`・`Min`・`Max` が要求する境界は除く）。
- **オーバーフロー:** どの連続する区間の値も表現できることを前提とする。節点の値、接頭辞の値、構築の途中の値はこれに含まれる。可換群では、`fold`・`set`・`swap` で使う逆元と、`set`・`swap` で節点に加える差分も表現できること。符号付き整数の和では、差分 `x - v_i` があふれる `set` と、`v_j - v_i` があふれる `swap` は、`Vec` の操作と違って範囲外になる。
- `m.op` がパニックした後の木の状態は定めない。

## 正しさと計算量

1 始まりの節点 `k` は、末尾が `k` で長さが `k` の最下位ビット（`k & k.wrapping_neg()`）の区間の値を持つ。接頭辞 `[0, r)` は、このような区間を高々 `h` 個合わせたものになる。一点の更新は、その点を含む節点だけに値を演算する。可換なので、後から加えた値を区間の末尾に演算しても結果は変わらない。

- **区間:** `fold(l..r)` は `m.op(&m.inv(&P_l), &P_r)`。`P_k` は先頭 `k` 個の値。
- **代入:** `set(i, x)` は各節点に差分 `inv(v_i) · x` を演算し、元の値を `x` にする。
- **`Min`・`Max`:** 値が小さく（大きく）なるときだけ更新するので、節点には新しい値を演算するだけでよい。任意の代入はできない。

`h` を `n` の 2 進表記の桁数（`n = 0` なら 0）とする。

| 操作 | `op` の回数の上限 | `inv` | 時間 |
|---|---|---|---|
| `new`・`with_len` | `2n` | 0 | O(n) |
| `op_at`・`add_at`・`set` | `h + 1` | `set` は 1 | O(log(n + 2)) |
| `chmin_at`・`chmax_at` | `h` | 0 | O(log(n + 2)) |
| `swap` | `2h + 2` | 2 | O(log(n + 2)) |
| `prefix_fold` | `h` | 0 | O(log(n + 2)) |
| `fold` | `2h + 1` | 1 | O(log(n + 2)) |
| `a[i]`・`lookup`・`as_slice`・`len` | 0 | 0 | O(1) |

時間は単位元の生成・演算・値の扱いを定数時間とした場合。元の値 `n` 個と節点の値 `n` 個を保持する。元の値を持つのは、`a[i]` を O(1) にして `SegmentTree` や `Vec` と差し替えやすくし、`set`・`chmax_at` で現在値をすぐ使えるようにするため。

累積値の二分探索（k 番目の要素を探すなど）は、この仕様の対象外とする。

## 自作の例題

[自作の例題の手順](../../tools/self-made-problems.md)に従う。表の `/` は改行を表し、空行は空欄で示す。一点加算・区間和は Library Checker で確かめる。転倒数だけを問う問題は Library Checker に見当たらないため（区間ごとの転倒数を問う `static_range_inversions_query` はある）、自作する。3 問とも答えは一意で、出力をそのまま比べる。実行時間は 1 ケース 5 秒以内。

### 転倒数（`fenwick_inversion`）

- **問題:** 長さ `N` の整数列で、`i < j` かつ `a_i > a_j` となる組の個数を求める。
- **入力:** 1 行目に `N`、2 行目に `a_0 … a_{N-1}`。
- **出力:** 個数を 1 行で出力する。
- **制約:** $0 \le N \le 5 \times 10^5$、$|a_i| \le 10^9$。

| 名前 | 確かめること | 入力 | 期待出力 |
|---|---|---|---|
| `duplicates` | 重複値 | `5` / `3 1 4 1 5` | `3` |
| `all_equal` | 同じ値は数えない | `3` / `2 2 2` | `0` |
| `sorted` | 昇順 | `4` / `1 2 3 4` | `0` |
| `reversed` | 降順 | `4` / `4 3 2 1` | `6` |
| `empty` | 空配列 | `0` /（空行） | `0` |
| `single` | 1 要素 | `1` / `7` | `0` |
| `negative` | 負の値と値の端 | `3` / `-1000000000 1000000000 -1000000000` | `1` |

### 一点の更新と区間和（`fenwick_point_updates`）

- **問題:** 整数列に対し、加算、代入、一点の照会、区間和の照会を順に処理する。
- **入力:** 1 行目に `N Q`。2 行目に `a_0 … a_{N-1}`（`N = 0` なら空行）。続く `Q` 行は `0 p x`（加算）、`1 p x`（代入）、`2 p`（`a_p` を出力）、`3 l r`（`[l, r)` の和を出力）。
- **出力:** 種類 2・3 の照会ごとに 1 行。
- **制約:** $0 \le N \le 5 \times 10^5$、$1 \le Q \le 5 \times 10^5$、$a_i$ と $x$ の絶対値は $10^9$ 以下、$0 \le p < N$、$0 \le l \le r \le N$。途中の値と和は `i64` に収まる。

```rust
let mut a = FenwickTree::new(values, Additive::<i64>::new());
for query in queries {
    match query {
        Add(p, x) => a.add_at(p, x),
        Set(p, x) => a.set(p, x),
        Get(p) => println!("{}", a[p]),
        Sum(l, r) => println!("{}", a.fold(l..r)),
    }
}
```

| 名前 | 確かめること | 入力 | 期待出力 |
|---|---|---|---|
| `basic` | 負の加算、更新後の一点と区間 | `3 6` / `1 2 3` / `3 0 3` / `0 1 -5` / `3 0 3` / `2 1` / `1 1 10` / `3 1 3` | `6` / `1` / `-3` / `13` |
| `negative` | 同じ添字の反復更新、`i32` を超える和 | `1 5` / `0` / `0 0 -1000000000` / `0 0 -1000000000` / `2 0` / `1 0 7` / `3 0 1` | `-2000000000` / `7` |
| `ranges` | 2 のべきでない長さ、端の要素、空区間 | `5 6` / `1 1 1 1 1` / `0 0 2` / `0 4 3` / `3 0 5` / `3 4 5` / `3 2 2` / `3 0 0` | `10` / `4` / `0` / `0` |
| `empty` | `N = 0` | `0 1` /（空行）/ `3 0 0` | `0` |

### 重み最大の増加部分列（`fenwick_max_increasing_sum`）

- **問題:** 高さ `h_i` と重み `w_i` を持つ要素の列から、高さが狭義単調増加になる部分列を選び、重みの和の最大値を求める。何も選ばなくてもよい。
- **入力:** 1 行目に `N`、2 行目に `h_0 … h_{N-1}`、3 行目に `w_0 … w_{N-1}`。
- **出力:** 最大値を 1 行で出力する。
- **制約:** $0 \le N \le 5 \times 10^5$、$|h_i| \le 10^9$、$1 \le w_i \le 10^9$。

| 名前 | 確かめること | 入力 | 期待出力 |
|---|---|---|---|
| `basic` | 長い列より重い列を選ぶ | `4` / `1 3 2 4` / `10 20 30 5` | `45` |
| `equal` | 同じ高さは続けて選ばない | `3` / `5 5 5` / `3 7 2` | `7` |
| `decreasing` | 1 要素だけを選ぶ | `3` / `3 2 1` / `1 2 3` | `3` |
| `empty` | `N = 0` | `0` /（空行）/（空行） | `0` |
| `large` | `i32` を超える和 | `3` / `1 2 3` / `1000000000 1000000000 1000000000` | `3000000000` |
| `negative_height` | 負の高さ | `3` / `10 -10 0` / `5 4 4` | `8` |

## 実装 PR での検証条件

- **固定ケースの長さ:** 0、1、2、3、4、5、7、8、9。2 のべきとその前後を含める。
- **愚直解との比較:** 固定例と乱択（長さ 0〜20、シード固定、失敗時にシードと操作列を出力）で、各更新の後に全要素・全接頭辞（群なら全区間も）を `Vec` と比べる。`Additive<i64>`（負の加算を含む）、`Additive<usize>`、`Min`、`Max`、`Group` を持たない自作の可換モノイド（GCD など）を使う。
- **`FoldExt` の契約テスト:** [fold.md の検査関数](../fold/internals.md#契約テスト)を `Additive<i64>` と `Additive<Fp<998244353>>` に適用する。更新を挟んだ後にも適用する。非可換な演算は型境界で渡せないので、この構造には適用しない。
- **空の列:** `len() == 0`、`prefix_fold(0)` が単位元、群では `fold(..)` も単位元、`a[0]` と更新がパニック、`lookup(&0)` が `None`。
- **境界:** 両端、同じ添字の反復更新、`i == n`、`r == n + 1`、`usize::MAX` のパニック。パニック後も内容が変わらないこと。
- **型:** `Clone` のない値で構築・`op_at`・`set`・`swap`・`prefix_fold`・`fold` ができる。非可換な演算を渡すこと、逆元のないモノイドで `set`・`fold` を呼ぶこと、`a[i] = x` と `a[i] += x` が `compile_fail` になる（通る通常例と対にする）。
- **構築と差し替え:** `new`・`fenwick_tree`・`.fenwick_tree(m)` が同じ結果になる。同じトレイト境界の関数に `SegmentTree` と `FenwickTree` を渡して結果が一致する（`SegmentTree` の実装が先にある場合）。
- **演算の回数:** 呼び出しを数える演算で、[表の上限](#正しさと計算量)を超えないことを確かめる。
- **展開の依存先:** `fenwick_tree` を指定した提出形が単体でコンパイルできるように、依存先（`collection`・`chmin_chmax`・`algebra`・`monoid`・`prime_field` など）を[展開処理](../../../tests/support/expand.rs)が補うか、テストの指定に明示する。
- **提出形:** `point_add_range_sum` の全公式ケース、自作 3 問の全サンプルと愚直解との乱択比較。上限の入力（$N = Q = 5 \times 10^5$、転倒数と部分列は $N = 5 \times 10^5$）を release ビルドで 1 ケース 5 秒以内（debug の停止検知は 15 秒）。`rustc --edition=2024 -O` でコンパイルし、入力条件・ビルド設定・実行環境・実測値を記録する。

## 提出形の検証結果

[単体テスト](../../../tests/fenwick_tree.rs)は `cargo test --test fenwick_tree`、型で拒否する操作は `cargo test --doc` で確認する。提出形は[公式ケース](../../../tests/library_checker.rs)（[手順](../../tools/library-checker.md#segmenttree-と-fenwicktree-を検証する)）と[自作例題](../../../tests/problems/fenwick_tree.rs)で検証する。

環境は Ubuntu 26.04.1 LTS、Intel Core Ultra 7 155H（22 スレッド）、メモリ 30 GiB、rustc 1.99.1。提出形はすべて `rustc --edition=2024 -O` でコンパイルし、ケースを直列に実行した。表は起動から終了の確認（約 5 ms 間隔）までの経過時間。

| 対象 | 入力の上限 | 上限時間 | 最長の実測値 |
|---|---|---|---:|
| `point_add_range_sum`（公式 21 ケース） | N, Q = 500,000 | 5 秒 | 127 ms |
| `fenwick_inversion`（生成した上限ケース） | N = 500,000 | release 5 秒、debug 15 秒 | 86 ms |
| `fenwick_point_updates`（生成した上限ケース） | N, Q = 500,000 | release 5 秒、debug 15 秒 | 51 ms |
| `fenwick_max_increasing_sum`（生成した上限ケース） | N = 500,000 | release 5 秒、debug 15 秒 | 102 ms |
