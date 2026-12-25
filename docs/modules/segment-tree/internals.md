# セグメント木の内部

[`SegmentTree`](README.md) を使うだけなら読まなくてよい。自作の型と組み合わせるとき、実装を変えるとき、正しさを確かめるときに読む。

## Rust のトレイト

操作の一部は、データ構造を差し替えても同じ書き方ができるように、[コレクションの操作別トレイト](../collection/README.md)と[区間集約トレイト `FoldExt`](../fold/README.md) のメソッドとして提供する。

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

値の複製は、必要がない限り避ける。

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
let a = SegmentTree::new((0..n).map(|_| sc.i64()), Additive::new());

// イテレーターメソッド: 書き始めたチェーンの末尾で木にする
let a = (0..n).map(|_| sc.i64()).segment_tree(Additive::new());

// 自由関数
let a = segment_tree([3_i64, 1, 4], Additive::new());
```

ヘルパーで書く量はほとんど減らない。チェーンを書き進めた後に先頭へ戻って包まなくて済むようにするために両方を提供する（#43 の検討で決定）。[`FenwickTree`](../fenwick-tree/README.md) にも同じ形を用意する。Nim では統一呼出構文でどちらの順でも書けるので、`segmentTree` の 1 つだけを置く。

### 用意していない操作

- **`IntoIterator`:** Rust では、所有値・共有参照のどちらにも実装しない。走査は `a.as_slice().iter()` か `entries()` を使う。
- **`modify`:** 追加しない。`a.set(i, f(&a[i]))` と書けば、値を複製せずに現在値から更新できる。
- **`push`・`pop`:** 長さは構築後に変えない。
- **別の用途:** 木上の二分探索・遅延伝播・動的木・永続化・二次元化は、必要になった時点で別の Issue で扱う。

## 検証条件

両方の言語で、次を確かめる。操作は Rust の名前で書き、失敗は Rust ではパニック、Nim では `Defect` を表す。

- **固定ケースの長さ:** 0、1、2、3、4、5、7、8、9。2 のべきとその前後を含める。
- **愚直解との比較:** 固定例と乱択（長さ 0〜20、シード固定、失敗時に再現できる情報を出力）で、`set`・`op_at`・`swap`・`add_at`・`chmin_at`・`chmax_at` を試し、各操作の後に全要素と全区間を、列を左から畳み込んだ結果と比べる。
- **区間集約の契約:** すべての区間を、その言語で書ける範囲の各形で照会する。加法と、非可換な一次関数の合成に適用し、更新を挟んだ後にも適用する。検査には、集約できる他の構造と共通の関数（[Rust](../../../tests/support/fold.rs)・[Nim](../../../nim/tests/fold_contract.nim)、[内容](../fold/internals.md#検証条件)）を使う。
- **空の列:** 長さが 0、全体と空区間の集約が単位元、一点の参照と更新が失敗、`lookup` が「なし」。
- **境界:** 両端の更新、同じ添字の反復更新。範囲外の `i == n` と `i == s - 1`（余分な葉）で更新が失敗し、内容が変わらない。
- **型:** 複製できない値で構築・`set`・`op_at`・`swap`・`fold` ができる。`a[i] = x` がコンパイルエラーになる。
- **構築:** どの書き方でも同じ結果になり、`with_len` が単位元で埋まる。
- **差し替え:** 列（`Vec`・`seq`）と同じジェネリックな関数に渡し、同じ結果になる。
- **演算の回数:** 呼び出しを数えるモノイドで、[表の上限](#正しさと計算量)を超えない。
- **提出形:** `point_add_range_sum`・`point_set_range_composite` の公式ケースと、`segment_tree_range_min` のサンプル・乱択入力。
- **実行時間:** 長さと操作の数がどちらも $5 \times 10^5$ の入力を、release ビルドで 5 秒以内に処理する。

言語に固有の条件は次のとおり。

| 観点 | Rust | Nim |
|---|---|---|
| 添字の境界 | `usize::MAX` | 負の添字、`int` の最小値・最大値 |
| 範囲の境界 | `..=usize::MAX`、始点が `Excluded(usize::MAX)` | `l .. ^1` などの末尾から数えた範囲 |
| 長さの境界 | なし | `initSegmentTree` に負の長さを渡すと失敗 |
| 型 | `a[i] += x` も `compile_fail` の doctest（`src/lib.rs`）で確かめる。各トレイトを境界にした関数と、自由関数 `collection::*` も使う | 演算に合わない更新（`Min` の木の `addAt` など）がコンパイルできない |
| 提出形のコンパイル | `rustc --edition=2024 -O` | `nim c` と `nim cpp` の `-d:release` |
| 提出形の乱択 | 愚直解と比べる | Rust 版の提出形と比べる |
| 実行時間 | 提出形で測る。debug での停止検知は 15 秒 | 単体テストで測る。ASan 付きのデバッグビルドでは 60 秒 |

Rust の提出形では、[展開処理](../../../tests/support/expand.rs)が依存先（`collection`・`algebra` など）を補う。

## 検証の方法と結果

公式ケースの用意は [Library Checker で検証する](../../tools/library-checker.md#segmenttree-と-fenwicktree-を検証する)に従う。

```bash
# Rust
cargo test --test segment_tree                     # 単体テスト
cargo test --doc segment_tree                      # 使用例と、型で拒否する操作
cargo test --release --test problems segment_tree  # 自作例題
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact point_add_range_sum point_set_range_composite

# Nim
nim r --hints:off nim/tests/run.nim test_segment_tree                # 単体テスト
nim r --hints:off nim/tests/submission.nim segment_tree_range_min    # 自作例題のサンプル
nim r --hints:off nim/tests/compare_rust.nim segment_tree_range_min library_checker_point_add_range_sum library_checker_point_set_range_composite  # Rust 版との比較
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems nim r --hints:off nim/tests/library_checker.nim point_add_range_sum point_set_range_composite
```

### ライブラリの処理時間

長さと照会の数がどちらも 50 万の、一次関数の合成（法 998244353）。2026-12-23 に Linux、Intel Core Ultra 7 155H で、他の処理と並行して測った。Nim は 2.2.4、GCC 15、`-d:release`。

| 処理 | Rust | Nim |
|---|---:|---:|
| 構築 | 9 ms | 10 ms |
| 照会 | 170 ms | 190 ms |

### 提出形の実行時間

提出形の時間は、入力の読み取りを `Scanner` に書き換える前（[#160](https://github.com/iwnevaf/competition/issues/160)）の値である。

環境は Ubuntu 26.04.1 LTS、Intel Core Ultra 7 155H（22 スレッド）、メモリ 30 GiB、rustc 1.99.1。ケースを直列に実行し、起動から終了の確認（約 5 ms 間隔）までの経過時間を測った。どの入力も $N, Q$ の上限は 500,000。

| 対象 | 上限時間 | Rust の最長 |
|---|---|---:|
| `point_add_range_sum`（公式 21 ケース） | 5 秒 | 132 ms |
| `point_set_range_composite`（公式 16 ケース） | 5 秒 | 198 ms |
| `segment_tree_range_min`（生成した上限ケース） | release 5 秒、debug 15 秒 | 97 ms |

Nim の提出形は、個別の最長時間を記録していない。提出例全体の CPU 時間は Rust 版の 1.3〜2.2 倍で、差の大半は入出力である（2026-12-23、Linux、GCC 15、`-d:release`、他の処理と並行）。
