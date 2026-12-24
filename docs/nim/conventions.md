# Nim 版の規約

## 命名

- 表記は Nim の慣習に合わせる。型は `UnionFind`、手続き・変数・フィールドは `firstTrue`、モジュールのファイル名は `union_find.nim`。
- **語の選択は Rust 版とそろえる。** 移植では Rust 版の語を使い、新しいモジュールでは両方の言語で使う語を仕様で決める（`lowerBound` や `minTrue` ではなく `firstTrue`、`union` ではなく `unite`）。イテレータの操作名は Rust 標準ライブラリに合わせる（`foldl` ではなく `fold`、`anyIt` ではなく `any`）。
- Nim は先頭の 1 文字を除いて大文字小文字と `_` を区別しないので、`first_true` と書いても `firstTrue` を呼べる。
- Nim の予約語や組み込みの型名と重なる場合だけ、語を変え、モジュールの文書に書く。

## 自由関数とメソッド

統一呼出構文により `gcd(a, b)` と `a.gcd(b)` は同じ手続きを指す。**1 つの操作には 1 つの手続きだけを定義する。** Rust 版で両方を用意するために作った `〜Ext` トレイトは移植しない。最初の引数には、メソッドとして呼ぶときのレシーバーになる値を置く。

Rust 版が `collection::` や `grid::` の下に置いた名前も、Nim では引数の型で多重定義が解決されるので、入口からそのまま公開する。

## 型の対応

| Rust | Nim | 補足 |
|---|---|---|
| `usize`・`isize`・`i64` | `int` | 添字・個数・頂点番号・指数はすべて `int`。負の値は契約の範囲外とし、検査する箇所は Rust 版のパニックに準じる |
| `i32`・`u64` など | `int32`・`uint64` など | 値の型としてはジェネリックに受け取る |
| `i128`・`u128` | 標準にない | 公開 API では扱わない。内部で必要なら C の `__int128` を使う |
| `Vec<T>`・`&[T]` | `seq[T]`・`openArray[T]` | 読むだけの引数は `openArray[T]` |
| `Option<T>` | `Option[T]` | `std/options` を入口から再公開する |
| `Option<&T>` | `Option[T]` | 複製を返す。Nim の `Option` は借用を持てない |
| `(A, B)` | `(A, B)` | |
| `String`・`Vec<char>`・`Vec<u8>` | `string`・`seq[char]` | Nim の `char` は 1 バイト |
| `l..r`（半開） | `l ..< r` | どちらも `HSlice` で受け、`l .. r` は両端を含む |
| `..`・`l..`・`..r` | 引数なし・`l .. ^1`・`0 ..< r` | |
| `impl IntoIterator` | `iter` を呼べる値 | [遅延イテレータ](../modules/lazy-iterator/README.md) |
| `BTreeMap`・`BTreeSet` | `SortedTable`・`SortedSet` | 標準にないので[自作する](../modules/sorted-table/README.md) |

`usize` と符号付き整数を相互に変換するためだけの機能（`UnsignedToSigned`、`PrefixSums::from_unsigned`）は移植しない。

### 範囲

`a .. b` は `a..=b` を表す。空の範囲は `b == a - 1` とし、`b < a - 1` は Rust 版の「始端が終端より大きい範囲」と同じ扱いにする。`firstTrue(l ..< r, …)` は、該当する値がなければ `r` を返す。

`l ..< r` は `l .. pred(r)` に置き換わるので、`r` がその型の最小値のときは使えない。特に `0'u64 ..< 0'u64` は空ではなく全体の範囲になる。符号なし整数で空になりうる範囲は、`int` で書く。

## 構築

| Rust | Nim |
|---|---|
| `T::new(...)`・`T::with_len(n, …)` | `initT(...)` |
| `segment_tree(values, m)` のような構築の自由関数 | `values.segmentTree(m)` |
| 構築方法に名前があるもの（`Graph::directed`） | `Graph.directed(...)`（型を第 1 引数に取る） |
| 別名で使う型（`type Mint = Fp<P>` の `Mint::new(x)`） | `Mint.init(x)` |

- 同じ構築を 2 通り用意しない。値の列からの構築に自由関数があるもの（`SegmentTree`・`FenwickTree`・`CountTable`）は、そちらだけを残す。
- 型は値型（`object`）とし、代入すると複製される。例外は `Scanner` で、`ref object` にする（[理由](#var-引数とラムダ)）。

## トレイトの代わり

- 型ごとに異なる処理は手続きの多重定義で表し、必要な操作は `concept` で書く。`Monoid` を例にすると、`identity(m)` と `op(m, a, b)` を定義した型はすべてモノイドとして使える。型の宣言は要らない。型と手続きは最上位で定義する。手続きの中で定義すると、ライブラリから見つけられない。
- ジェネリックな手続きの中で、後のモジュールや利用者が多重定義しうる手続き（`op`・`identity`・`zero`・`iter`・`next` など）を呼ぶ箇所には `mixin` を付ける。
- `Value(M)` を使う引数は、`M` を決める引数より後に置く。前に置く場合は型引数を分ける（`proc binaryPow[V, M](base: V, e: int, m: M): V`）。そうしないと型推論に失敗する。
- `Commutative` のようにメソッドのないトレイトは、`isCommutative(M)` という型を取るテンプレートで表す。定義がない型は可換でないとみなし、`FenwickTree` の構築をコンパイルエラーにする。

## 標準ライブラリとの関係

- **標準ライブラリに同じ契約の手続きがあれば、定義せずに再公開する**（`min`・`max`、`math.gcd` など）。利用者が標準のモジュールを `import` しても曖昧にならないようにするためである。
- 名前が同じで契約が違う場合は、組み込みの整数型ごとに、ジェネリックでない手続きをテンプレートで用意し、標準側より優先して選ばれるようにする（`ceilDiv`・`floorDiv`・`lcm`）。`int` だけでは、`int64` や `int32` で標準側が選ばれる。
- 型名は標準と重ならないものにする（`CountTable` ではなく `SortedCountTable`）。`Rational` だけは Rust 版の名前を優先し、`std/rationals` とは同時に使わないことにする。

## ラムダ

述語や変換を受け取る API は、すべて `x => 式` の形で受け取る。イテレータと同じ仕組み（[ラムダの扱い](../modules/lazy-iterator/README.md#ラムダ)）を使うので、`std/sugar` の `import` は要らない。クロージャの割り当ても、本体で別のクロージャを作る場合を除いて起きない。

```nim
let r = firstTrue(0 ..< n, x => a[x] >= k)
```

### `var` 引数とラムダ

Nim のクロージャは `var` 引数を捕捉できないが、この仕組みでは捕捉できる。ただし利用者が `proc` で書いたクロージャや、標準の手続きに渡すラムダでは制限が残る。`Scanner` はクロージャの中でも使えるように `ref object` にする。

## エラー

- Rust 版がパニックする条件では `doAssert` などで `Defect` を送出する。`-d:danger` でも消えない書き方にする。
- 添字の範囲外と整数のオーバーフローは、`-d:release` で有効な Nim の実行時検査に任せる。Rust の release ビルドと違い、`-d:release` では整数のオーバーフローも `Defect` になる。符号なし整数は検査されず、2 の冪を法として回る。符号なし整数のゼロ除算も検査されず、`Defect` にならずにシグナルで落ちる。`floorDiv`・`ceilDiv` は、ゼロ除算と「最小値 / -1」を自前で検査し、`-d:danger` でも `Defect` にする。
- Rust 版が `Option` を返す操作は `Option` を返す。例外はモジュールの文書に書く。

- Nim の `==` と `hash` は、定義しなくても `object` のフィールドごとに働く。内部表現が違っても等しい値を持つ型（`LazyRational`・`SortedTable`・`SortedSet`・`SortedCountTable`）では、値としての `==` を必ず定義する。`hash` は `==` と矛盾しないように定義するか、`{.error.}` で使えなくする。
- `var x: T` はフィールドをすべて 0 にするので、既定値の指定は効かない。ゼロ初期化された値が正しい値になる内部表現を選ぶ（[`Rational`](../modules/rational/internals.md)）。

## Rust 版と異なる契約

- `lookup`・`first`・`last` などが返す `Option[T]` は値の複製を持つ。`seq` のように重い値では、その長さに比例する時間がかかる。更新や構築で値の複製を要求しない Rust 版の契約も、Nim では「不要な複製をしない」という努力目標に弱める。
- 文字はバイト単位で扱う。`sc.chars` は、ASCII 以外の文字を複数の要素に分ける。
- `chmin(a[i], x)` は、対象の添字を値より先に評価する。Rust 版のマクロは値を先に評価する。

## コンパイル条件

- 対象は Nim 2.2.4 とする。AtCoder の 2025 年 10 月の言語更新に合わせる。
- 開発と計測では、AtCoder の[設定ファイル](https://img.atcoder.jp/file/language-update/2025-10/072-2-2-0_nim.toml)に基づく次のコマンドを使う。検索結果で確認した内容で、原文は未確認である。ファイル名の `2-2-0` が何を表すかも確認できていない。

  ```sh
  nim cpp -d:release --opt:speed --multimethods:on --warning[SmallLshouldNotBeUsed]:off a.nim
  ```

- Library Checker の対応状況は未確認なので、`nim c` でもコンパイルできるようにする。
- 識別子は英語、文書と doc コメント（`##`）は日本語で書く。ソースには doc コメントだけを置く。

`nim-lang.org` に接続できない環境では、conda-forge の `nim-2.2.4-h5888daf_0.conda` を展開しても使える（SHA-256 は `0d042971e6ac9010cccfe2e2f1da24284e7d04c1bd96c9d5cb75500d6b9c8c1c`）。
