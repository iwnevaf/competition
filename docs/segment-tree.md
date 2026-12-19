# セグメント木（SegmentTree）

[`SegmentTree`](../src/segment_tree.rs) は、列の要素を更新しながら、半開区間をモノイドの演算で左から順にまとめた値を O(log n) で返す。非可換な演算も使える。型は `SegmentTree<M>`、照会は [`FoldExt`](fold.md) の `a.fold(l..r)`、読み書きは [コレクションの操作別トレイト](collection.md) にそろえる。

[提出例](#提出コードで何が変わるか) · [公開 API](#公開-api) · [契約](#契約) · [計算量](#正しさと計算量) · [自作の例題](#自作の例題) · [検証条件](#実装-pr-での検証条件)

## 提出コードで何が変わるか

以下は入力の読み取りを省いた擬似 `solve`。

**一点加算・区間和**（[Library Checker](https://judge.yosupo.jp/problem/point_add_range_sum)、`point_add_range_sum`）。

```rust
// `add_at` はトレイトのメソッドなので `AddAtExt` の `use` が要る。
use competition::{AddAtExt, Additive, SegmentTree};

let mut a = SegmentTree::new(values, Additive::<i64>::new());
for query in queries {
    match query {
        Add(p, x) => a.add_at(p, x),
        Sum(l, r) => println!("{}", a.fold(l..r)),
    }
}
```

**一点代入・区間の一次関数合成**（[Library Checker](https://judge.yosupo.jp/problem/point_set_range_composite)、`point_set_range_composite`）。非可換な演算の例。演算は提出側で定義する。

```rust
type Mint = Fp<998_244_353>;

/// x ↦ a·x + b の合成。`op(f, g)` は f を先に適用する。
struct Compose;

impl Monoid for Compose {
    type Value = (Mint, Mint);
    fn identity(&self) -> (Mint, Mint) {
        (Mint::ONE, Mint::ZERO)
    }
    fn op(&self, f: &(Mint, Mint), g: &(Mint, Mint)) -> (Mint, Mint) {
        (f.0 * g.0, g.0 * f.1 + g.1)
    }
}

let mut a = SegmentTree::new(functions, Compose);
for query in queries {
    match query {
        Set(p, c, d) => a.set(p, (c, d)),
        Apply(l, r, x) => {
            let (s, t) = a.fold(l..r);
            println!("{}", s * x + t);
        }
    }
}
```

### 構築の書き方

抽象版は `SegmentTree::new(values, m)`。自由関数とイテレーターメソッドはこれに委譲するだけのヘルパーで、独自のロジックを持たない。

```rust
// 抽象版: チェーンの全体を引数に包む
let a = SegmentTree::new(
    tokens.by_ref().take(n).map(|t| t.parse::<i64>().unwrap()),
    Additive::new(),
);

// イテレーターメソッド: 書き始めたチェーンの末尾で木にする
let a = tokens
    .by_ref()
    .take(n)
    .map(|t| t.parse::<i64>().unwrap())
    .segment_tree(Additive::new());

// 自由関数
let a = segment_tree([3_i64, 1, 4], Additive::new());
```

ヘルパーで書く量はほとんど減らない。チェーンを書き進めた後に先頭へ戻って包まなくて済むようにするために両方を提供する（#43 の検討で決定）。[`FenwickTree`](fenwick-tree.md) にも同じ形を用意する。

## 公開 API

```rust
pub struct SegmentTree<M: Monoid> { /* 要素数・節点の値・演算 */ }

impl<M: Monoid> SegmentTree<M> {
    pub fn new(values: impl IntoIterator<Item = M::Value>, monoid: M) -> Self;
    pub fn with_len(n: usize, monoid: M) -> Self;
    pub fn set(&mut self, i: usize, x: M::Value);
    pub fn op_at(&mut self, i: usize, x: M::Value);
    pub fn swap(&mut self, i: usize, j: usize);
    pub fn fold(&self, range: impl RangeBounds<usize>) -> M::Value;
    pub fn fold_all(&self) -> &M::Value;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn as_slice(&self) -> &[M::Value];
}

pub fn segment_tree<M: Monoid>(
    values: impl IntoIterator<Item = M::Value>,
    monoid: M,
) -> SegmentTree<M>;

pub trait SegmentTreeExt: Iterator {
    fn segment_tree<M>(self, monoid: M) -> SegmentTree<M>
    where
        Self: Sized,
        M: Monoid<Value = Self::Item>;
}
impl<I: Iterator> SegmentTreeExt for I {}

impl<M: Monoid> Index<usize> for SegmentTree<M> {
    type Output = M::Value;
}
```

- `segment_tree` モジュールに置き、`SegmentTree`・`segment_tree`・`SegmentTreeExt` をクレート直下で再公開する。
- `#[derive(Clone, Debug)]` を付ける。`M` と `M::Value` がともにその性質を持つときに使える。

### トレイト

| 条件 | 実装するトレイト | 備考 |
|---|---|---|
| `M: Monoid` | `CollectionTypes`（`Key = usize`、`Value = M::Value`）・`LenExt`・`IsEmptyExt`・`HasKeyExt`・`LookupExt`・`EntriesExt`（`KeyRef = usize`）・`SetExt`・`SwapExt`・`FoldExt` | |
| `M = Additive<T>` | `AddAtExt` | `a[i] ← a[i] + delta` |
| `M = Min<T>` | `ChminAtExt` | 現在値より小さいときだけ置き換えて `true` |
| `M = Max<T>` | `ChmaxAtExt` | 現在値より大きいときだけ置き換えて `true` |

トレイトと同名の固有メソッドは実装を共有する。`add_at`・`chmin_at`・`chmax_at` と `lookup` はトレイトを `use` して呼ぶ。

`add_at` を `Additive<T>` に限るのは、`Vec` の `add_at` が `+=` であるため。`Max` の木で `add_at` が max を意味すると、`Vec` と差し替えたときに結果が変わる。任意のモノイドで現在値に値を演算するには、固有メソッド `op_at` を使う。

`IndexMut`・可変スライス・`Deref` は実装しない。要素を直接書き換えられると、祖先の集約値を更新できないため。

### 初版に含めないもの

- **`IntoIterator`:** 所有値・共有参照のどちらにも実装しない。走査は `a.as_slice().iter()` か `entries()` を使う。
- **`modify`:** 追加しない。`a.set(i, f(&a[i]))` と書けば、値を複製せずに現在値から更新できる。
- **`push`・`pop`:** 長さは構築後に変えない。
- **別の用途:** 木上の二分探索・遅延伝播・動的木・永続化・二次元化は、必要になった時点で別の Issue で扱う。

## 契約

`m` を渡したモノイド、`n` を要素数、`v_0, …, v_{n-1}` を現在の要素の値とする。添字は 0 始まり。

- **`new(values, m)`:** 有限の `values` を 1 回だけ読み、その順に要素とする。
- **`with_len(n, m)`:** 長さ `n` で、全要素が `m.identity()`。
- **長さ:** 構築後は変わらない。
- **`set(i, x)`:** `v_i` を `x` にする。
- **`op_at(i, x)`:** `v_i` を `m.op(&v_i, &x)` にする。現在値が左、`x` が右。
- **`swap(i, j)`:** `v_i` と `v_j` を交換する。`i == j` なら何も変えない。
- **`add_at(i, delta)`:** `v_i` を `m.op(&v_i, &delta)` にする。
- **`chmin_at(i, x)`・`chmax_at(i, x)`:** [コレクションの契約](collection.md#値の更新)に従う。
- **更新の反映:** どの更新も、戻った時点で `a[i]`・`as_slice`・`fold`・`fold_all` のすべてに反映されている。
- **`fold(range)`:** [`FoldExt` の契約](fold.md#契約)に従う。順序は左から右で、空区間は単位元。
- **`fold_all()`:** `fold(..)` と等しい値への参照。空の列では単位元。
- **読み取り:** `a[i]` は `v_i` への参照で、`i >= n` ならパニックする。`lookup(&i)` は範囲外なら `None`。`as_slice()` は長さ `n` で、内部の余分な葉を含まない。
- **範囲外の更新:** `i >= n`（`swap` では `j >= n` も）なら、何も変更せずにパニックする。自動では拡張しない。
- **値の型:** `Clone`・`Copy`・可換性・逆元を要求しない（`Additive`・`Min`・`Max` が要求する境界は除く）。
- **オーバーフロー:** 演算の挙動に従う。節点に保持する区間の値と、`fold` の途中で作る値が表現できることを前提とする。
- `m.op` がパニックした後の木の状態は定めない。

## 正しさと計算量

葉数を `s = max(1, n).next_power_of_two()` とする完全二分木を配列で持つ。葉は要素を左から順に並べ、余りは単位元で埋める。内部の節点は左の子と右の子をこの順に演算した値を持つ。結合則により、区間を O(log n) 個の節点に分けて左から順に演算すれば、区間の値になる。更新では葉から根までの祖先を作り直す。非可換な演算のため、区間の左側と右側の集約値を別々に作り、最後に左・右の順で演算する。

`h = log₂ s` とする。

| 操作 | `op` の回数の上限 | 時間 |
|---|---|---|
| `new`・`with_len` | `s - 1` | O(n) |
| `set`・`chmin_at`・`chmax_at` | `h` | O(log(n + 2)) |
| `op_at`・`add_at` | `h + 1` | O(log(n + 2)) |
| `swap` | `2h` | O(log(n + 2)) |
| `fold` | `2h + 2` | O(log(n + 2)) |
| `fold_all`・`a[i]`・`lookup`・`as_slice`・`len` | 0 | O(1) |

時間は単位元の生成・演算・値の扱いを定数時間とした場合。`chmin_at`・`chmax_at` は `false` を返すとき `op` を呼ばない。保持する値は `2s` 個以下で O(n)。

## 自作の例題

[自作の例題の手順](self-made-problems.md)に従う。表の `/` は改行を表す。一点加算・区間和と区間の合成は Library Checker で確かめる。

### 区間の最小値（`segment_tree_range_min`）

- **問題:** 長さ `N` の整数列に対し、値を下げる更新、代入、区間の最小値の照会、一点の照会を順に処理する。
- **入力:** 1 行目に `N Q`。2 行目に `a_0 … a_{N-1}`。続く `Q` 行は `0 p x`（`a_p` を `min(a_p, x)` にする）、`1 p x`（代入）、`2 l r`（`[l, r)` の最小値を出力）、`3 p`（`a_p` を出力）。
- **出力:** 種類 2・3 の照会ごとに 1 行。
- **制約:** $1 \le N, Q \le 5 \times 10^5$、値の絶対値は $10^9$ 以下、$0 \le p < N$、$0 \le l < r \le N$。実行時間は 1 ケース 5 秒以内。
- **答えが複数ある場合:** 答えは一意なので、出力をそのまま比べる。

```rust
let mut a = SegmentTree::new(values, Min::<i64>::new());
for query in queries {
    match query {
        Chmin(p, x) => {
            a.chmin_at(p, x);
        }
        Set(p, x) => a.set(p, x),
        Query(l, r) => println!("{}", a.fold(l..r)),
        Get(p) => println!("{}", a[p]),
    }
}
```

| 名前 | 確かめること | 入力 | 期待出力 |
|---|---|---|---|
| `basic` | 上げる候補は無視し、下げる候補を反映する | `5 6` / `5 3 8 6 2` / `2 0 5` / `0 2 9` / `2 0 4` / `0 2 1` / `2 0 4` / `3 2` | `2` / `3` / `1` / `1` |
| `single` | `N = 1`、負の値、代入で値を上げる | `1 4` / `0` / `0 0 -1000000000` / `3 0` / `1 0 1000000000` / `2 0 1` | `-1000000000` / `1000000000` |
| `non_power` | 長さが 2 のべきでない、同じ最小値が複数 | `3 3` / `4 4 4` / `1 0 9` / `2 0 3` / `2 0 1` | `4` / `9` |

## 実装 PR での検証条件

- **固定ケースの長さ:** 0、1、2、3、4、5、7、8、9。2 のべきとその前後を含める。
- **愚直解との比較:** 固定例と乱択（長さ 0〜20、シード固定、失敗時にシードと操作列を出力）で、`set`・`op_at`・`swap`・`add_at`・`chmin_at`・`chmax_at` を混ぜ、各操作の後に全要素と全区間を `Vec` と比べる。
- **`FoldExt` の契約テスト:** [fold.md の検査関数](fold.md#契約テスト)を、`Additive<i64>` と非可換な一次関数の合成に適用する。更新を挟んだ後にも適用する。
- **空の列:** `len() == 0`、`fold(..)`・`fold(0..0)`・`fold_all()` が単位元、`a[0]` と `set(0, x)` がパニック、`lookup(&0)` が `None`。
- **境界:** 両端の更新、同じ添字の反復更新、`i == n`、`i == s - 1`（余分な葉）、`usize::MAX` のパニック。パニック後も内容が変わらないこと。
- **型:** `Clone` のない値で構築・`set`・`op_at`・`swap`・`fold` ができる。`a[i] = x` と `a[i] += x` が `compile_fail` になる（通る通常例と対にする）。
- **構築:** `new`・`segment_tree`・`.segment_tree(m)` が同じ結果になり、`with_len` が単位元で埋まる。
- **トレイト:** 各トレイトを境界にしたジェネリックな関数に渡し、`Vec` と同じ結果になる。自由関数 `collection::*` も確かめる。
- **演算の回数:** 呼び出しを数えるモノイドで、[表の上限](#正しさと計算量)を超えないことを確かめる。
- **展開の依存先:** `segment_tree` を指定した提出形が単体でコンパイルできるように、依存先（`collection`・`chmin_chmax`・`algebra`・`monoid`・`prime_field` など）を[展開処理](../tests/support/expand.rs)が補うか、テストの指定に明示する。
- **提出形:** `point_add_range_sum` と `point_set_range_composite` の全公式ケース、`segment_tree_range_min` の全サンプルと愚直解との乱択比較。上限の入力（$N = Q = 5 \times 10^5$）を release ビルドで 1 ケース 5 秒以内（debug の停止検知は 15 秒）。`rustc --edition=2024 -O` でコンパイルし、入力条件・ビルド設定・実行環境・実測値を記録する。

## 提出形の検証結果

[単体テスト](../tests/segment_tree.rs)は `cargo test --test segment_tree`、型で拒否する操作は `cargo test --doc` で確認する。提出形は[公式ケース](../tests/library_checker.rs)（[手順](library-checker.md#segmenttree-と-fenwicktree-を検証する)）と[自作例題](../tests/problems/segment_tree.rs)で検証する。

環境は Ubuntu 26.04.1 LTS、Intel Core Ultra 7 155H（22 スレッド）、メモリ 30 GiB、rustc 1.99.1。提出形はすべて `rustc --edition=2024 -O` でコンパイルし、ケースを直列に実行した。表は起動から終了の確認（約 5 ms 間隔）までの経過時間。

| 対象 | 入力の上限 | 上限時間 | 最長の実測値 |
|---|---|---|---:|
| `point_add_range_sum`（公式 21 ケース） | N, Q = 500,000 | 5 秒 | 132 ms |
| `point_set_range_composite`（公式 16 ケース） | N, Q = 500,000 | 5 秒 | 198 ms |
| `segment_tree_range_min`（生成した上限ケース） | N, Q = 500,000 | release 5 秒、debug 15 秒 | 97 ms |
