# セグメント木の内部

[`SegmentTree`](README.md) を使うだけなら読まなくてよい。自作の型と組み合わせるとき、実装を変えるとき、正しさを確かめるときに読む。

## Rust のトレイト

操作の一部は、データ構造を差し替えても同じ書き方ができるように、[コレクションの操作別トレイト](../../collection.md)と[区間集約トレイト `FoldExt`](../../fold.md) のメソッドとして提供する。

| 条件 | 実装するトレイト | 備考 |
|---|---|---|
| `M: Monoid` | `CollectionTypes`（`Key = usize`、`Value = M::Value`）・`LenExt`・`IsEmptyExt`・`HasKeyExt`・`LookupExt`・`EntriesExt`（`KeyRef = usize`）・`SetExt`・`SwapExt`・`FoldExt` | |
| `M: Monoid` | `Index<usize>` | `a[i]` |
| `M = Additive<T>` | `AddAtExt` | `op_at` に委譲する |
| `M = Min<T>`、`T: PartialOrd` | `ChminAtExt` | |
| `M = Max<T>`、`T: PartialOrd` | `ChmaxAtExt` | |
| `M: Clone`、`M::Value: Clone` | `Clone` | |
| `M: Debug`、`M::Value: Debug` | `Debug` | |

- 固有メソッドと同名のトレイトのメソッドは、実装を共有する。固有メソッドは `use` なしで呼べる。
- 各トレイトのメソッドには、`collection::fold(&a, l..r)` のように呼べる自由関数もある。
- 値の型に `Clone`・`Copy`・可換性・逆元を要求しない（`Additive`・`Min`・`Max` が要求する境界は除く）。
- `segment_tree` モジュールに置き、`SegmentTree`・`segment_tree`・`SegmentTreeExt` をクレート直下で再公開する。

構築をイテレータのメソッドとして書くためのトレイトは次のとおり。

```rust
pub trait SegmentTreeExt: Iterator {
    fn segment_tree<M>(self, monoid: M) -> SegmentTree<M>
    where
        Self: Sized,
        M: Monoid<Value = Self::Item>;
}
impl<I: Iterator> SegmentTreeExt for I {}
```

## Nim での対応

トレイトの代わりに、同名の手続きを `SegmentTree[M]` に対して多重定義する。`addAt`・`chminAt`・`chmaxAt` は、それぞれ `SegmentTree[Additive[T]]`・`SegmentTree[Min[T]]`・`SegmentTree[Max[T]]` だけを受け取る。`M` には、`identity(m)` と `op(m, a, b)` を最上位で定義した型を使える（[規約](../../nim/conventions.md#トレイトの代わり)）。

値の複製は、必要がない限り避ける。`SegmentTree` は値型なので、木を別の変数に代入すると全体が複製される。

## 補足の契約

- 演算では、左にある要素を必ず左の引数に渡す。`op_at(i, x)` では現在の値が左、`x` が右になる。
- `with_len` は、要素ごとに単位元を生成する。
- `as_slice`・`values` は、内部で埋めた余分な葉を含まない。
- 演算のオーバーフローの挙動は、値の型の演算に従う。
- `op` がパニックした（Nim では例外や `Defect` を送出した）後の木の状態は定めない。

## 正しさと計算量

葉数 $s$ を $\max(1, n)$ 以上で最小の 2 のべきとし、完全二分木を配列で持つ。葉は要素を左から順に並べ、余りは単位元で埋める。内部の節点は左の子と右の子をこの順に演算した値を持つ。結合則により、区間を $O(\log n)$ 個の節点に分けて左から順に演算すれば、区間の値になる。更新では葉から根までの祖先を作り直す。非可換な演算のため、区間の左側と右側の集約値を別々に作り、最後に左・右の順で演算する。

$h = \log_2 s$ とする。演算の回数の上限は両方の言語に共通で、どちらもテストで確かめている。

| 操作（Rust の名前） | `op` の回数の上限 | 時間 |
|---|---|---|
| `new`・`with_len` | $s - 1$ | $O(n)$ |
| `set`・`chmin_at`・`chmax_at` | $h$ | $O(\log(n + 2))$ |
| `op_at`・`add_at` | $h + 1$ | $O(\log(n + 2))$ |
| `swap` | $2h$ | $O(\log(n + 2))$ |
| `fold` | $2h + 2$ | $O(\log(n + 2))$ |
| `fold_all`・`a[i]`・`lookup`・`as_slice`・`len` | 0 | $O(1)$ |

時間は単位元の生成・演算・値の扱いを定数時間とした場合。`chmin_at`・`chmax_at` は `false` を返すとき `op` を呼ばない。保持する値は $2s$ 個以下で $O(n)$。Rust 版は葉と内部の節点を 1 本の配列に置く。Nim 版は要素の列と内部の節点を別の `seq` に持つ。

## 設計の判断

### `add_at` を加法に限る理由

`add_at` を `Additive<T>` に限るのは、`Vec` の `add_at` が `+=` であるため。`Max` の木で `add_at` が max を意味すると、`Vec` と差し替えたときに結果が変わる。任意のモノイドで現在値に値を演算するには、固有メソッド `op_at` を使う。

`IndexMut`・可変スライス・`Deref` は実装しない。要素を直接書き換えられると、祖先の集約値を更新できないため。

### 構築の書き方を複数用意する理由

Rust の抽象版は `SegmentTree::new(values, m)`。自由関数とイテレーターメソッドはこれに委譲するだけのヘルパーで、独自のロジックを持たない。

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

ヘルパーで書く量はほとんど減らない。チェーンを書き進めた後に先頭へ戻って包まなくて済むようにするために両方を提供する（#43 の検討で決定）。[`FenwickTree`](../../fenwick-tree.md) にも同じ形を用意する。Nim では統一呼出構文でどちらの順でも書けるので、`segmentTree` の 1 つだけを置く。

### 用意していない操作

- **`IntoIterator`:** Rust では、所有値・共有参照のどちらにも実装しない。走査は `a.as_slice().iter()` か `entries()` を使う。
- **`modify`:** 追加しない。`a.set(i, f(&a[i]))` と書けば、値を複製せずに現在値から更新できる。
- **`push`・`pop`:** 長さは構築後に変えない。
- **別の用途:** 木上の二分探索・遅延伝播・動的木・永続化・二次元化は、必要になった時点で別の Issue で扱う。

## 検証条件

Rust 版の名前で書く。「（Rust）」と付けたもの以外は、Nim 版でも同じ観点を確かめる。パニックは `Defect` に読み替える。

- **固定ケースの長さ:** 0、1、2、3、4、5、7、8、9。2 のべきとその前後を含める。
- **愚直解との比較:** 固定例と乱択（長さ 0〜20、シード固定、失敗時にシードと操作列を出力）で、`set`・`op_at`・`swap`・`add_at`・`chmin_at`・`chmax_at` を混ぜ、各操作の後に全要素と全区間を `Vec` と比べる。
- **`FoldExt` の契約テスト:** [fold.md の検査関数](../../fold.md#契約テスト)を、`Additive<i64>` と非可換な一次関数の合成に適用する。更新を挟んだ後にも適用する。
- **空の列:** `len() == 0`、`fold(..)`・`fold(0..0)`・`fold_all()` が単位元、`a[0]` と `set(0, x)` がパニック、`lookup(&0)` が `None`。
- **境界:** 両端の更新、同じ添字の反復更新、`i == n`、`i == s - 1`（余分な葉）、`usize::MAX` のパニック。パニック後も内容が変わらないこと。
- **型:** 複製できない値で構築・`set`・`op_at`・`swap`・`fold` ができる。`a[i] = x` がコンパイルエラーになる。Rust では `a[i] += x` も `compile_fail` の doctest（`src/lib.rs`）で確かめる。
- **構築:** `new`・`segment_tree`・`.segment_tree(m)` が同じ結果になり、`with_len` が単位元で埋まる。
- **差し替え:** 列（`Vec`・`seq`）と同じジェネリックな関数に渡し、同じ結果になる。Rust では各トレイトを境界にし、自由関数 `collection::*` も確かめる。
- **演算の回数:** 呼び出しを数えるモノイドで、[表の上限](#正しさと計算量)を超えないことを確かめる。
- **展開の依存先（Rust）:** `segment_tree` を指定した提出形が単体でコンパイルできるように、依存先（`collection`・`chmin_chmax`・`algebra`・`monoid`・`prime_field` など）を[展開処理](../../../tests/support/expand.rs)が補うか、テストの指定に明示する。
- **提出形（Rust）:** `point_add_range_sum` と `point_set_range_composite` の全公式ケース、`segment_tree_range_min` の全サンプルと愚直解との乱択比較。上限の入力（ $N = Q = 5 \times 10^5$ ）を release ビルドで 1 ケース 5 秒以内（debug の停止検知は 15 秒）。`rustc --edition=2024 -O` でコンパイルし、入力条件・ビルド設定・実行環境・実測値を記録する。
- **提出形（Nim）:** 自作例題のサンプル、公式ケース、Rust 版との乱択入力での比較。長さ・操作とも 50 万の時間は、単体テストで確かめる（release で 5 秒、ASan 付きのデバッグビルドで 60 秒以内）。

## 検証の方法と結果

Rust 版の[単体テスト](../../../tests/segment_tree.rs)は `cargo test --test segment_tree`、型で拒否する操作は `cargo test --doc` で確認する。提出形は[公式ケース](../../../tests/library_checker.rs)（[手順](../../library-checker.md#segmenttree-と-fenwicktree-を検証する)）と[自作例題](../../../tests/problems/segment_tree.rs)で検証する。

環境は Ubuntu 26.04.1 LTS、Intel Core Ultra 7 155H（22 スレッド）、メモリ 30 GiB、rustc 1.99.1。提出形はすべて `rustc --edition=2024 -O` でコンパイルし、ケースを直列に実行した。表は起動から終了の確認（約 5 ms 間隔）までの経過時間。

| 対象 | 入力の上限 | 上限時間 | 最長の実測値 |
|---|---|---|---:|
| `point_add_range_sum`（公式 21 ケース） | N, Q = 500,000 | 5 秒 | 132 ms |
| `point_set_range_composite`（公式 16 ケース） | N, Q = 500,000 | 5 秒 | 198 ms |
| `segment_tree_range_min`（生成した上限ケース） | N, Q = 500,000 | release 5 秒、debug 15 秒 | 97 ms |

Nim 版は次のコマンドで検証する。実測値は [Nim 版のモジュールの対応](../../nim/modules.md#探索列)にある。

```bash
nim r --hints:off nim/tests/run.nim test_segment_tree              # 単体テスト
nim r --hints:off nim/tests/submission.nim segment_tree_range_min  # サンプル
nim r --hints:off nim/tests/compare_rust.nim segment_tree_range_min  # Rust 版との比較
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems nim r --hints:off nim/tests/library_checker.nim point_add_range_sum point_set_range_composite  # 公式ケース
```
