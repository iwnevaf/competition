# コレクションの共通操作の内部

[`set`・`lookup` など](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

1 操作に 1 トレイトを用意し、呼び出し側は使う操作だけを要求する。どのトレイトも、キー型と値型を 1 度だけ定める `CollectionTypes` を上位に持つ（キーを使わない `LenExt`・`IsEmptyExt`・`ClearExt` を除く）。

```rust
pub trait CollectionTypes {
    type Key;
    type Value;
}

pub trait EntriesExt: CollectionTypes {
    type KeyRef<'a>: std::borrow::Borrow<Self::Key> where Self: 'a;
    fn entries(&self) -> impl Iterator<Item = (Self::KeyRef<'_>, &Self::Value)> + '_;
}
```

- `LookupExt + SetExt` のように複数の境界を組み合わせても、`Key` と `Value` が一意に決まる。読み取り専用の型は更新系を、長さが変わらない型は伸縮操作を実装する必要がない。
- `SwapExt`・`PushExt`・`PopExt`・`InsertAtExt`・`RemoveAtExt`・[`FoldExt`](../fold/README.md) は `CollectionTypes<Key = usize>` を上位に持つ。
- `entries` は登録済みの全組を 1 回ずつ返す。列では `KeyRef<'a> = usize` で添字の昇順、他の型では `&'a K` で木と回数表はキーの昇順、ハッシュ表は順不同。ジェネリックな処理では `Borrow::borrow(&key)` で `&C::Key` を得られる。列の添字は生成し、格納済みのキー・値は複製しない。通常の要素走査には既存の `IntoIterator` も使える。
- `competition::collection` を公開し、クレート直下には `CollectionTypes` と各操作のトレイトだけを、名前を指定して再公開する。自由関数は `collection` の下に置き、`use competition::*;` で `len` や `swap` などの一般名を持ち込まない。各関数は、対応するトレイトの同名メソッドに委譲する。

型ごとの条件は次のとおり。長さの取得や走査には、キーの条件は要らない。

| 対象 | 追加の型境界 | Key | Value | 1 回の時間 |
|---|---|---|---|---|
| `Vec<T>`・`[T]` | なし | `usize` | `T` | O(1) |
| `HashMap<K, V, S>` | `K: Eq + Hash`、`S: BuildHasher` | `K` | `V` | 期待償却 O(1) |
| `BTreeMap<K, V>` | `K: Ord` | `K` | `V` | O(log(d + 2)) |
| `HashSet<K, S>` | `K: Eq + Hash`、`S: BuildHasher` | `K` | `bool` | 期待償却 O(1) |
| `BTreeSet<K>` | `K: Ord` | `K` | `bool` | O(log(d + 2)) |
| `CountTable<K>` | `K: Ord` | `K` | `usize` | O(log(d + 2)) |

- `add_at` は、さらに `T: AddAssign`（表では `V: AddAssign`）、`chmin_at`・`chmax_at` は `PartialOrd` を要求する。代入には、値の比較や複製を要求しない。
- `d` は登録数。比較・ハッシュ計算・値の移動と破棄・値型の演算を定数時間と仮定する。ハッシュ表は、衝突の偏りや再確保で 1 回の処理が線形時間になることがある。
- `Vec` と `[T]` の両方に直接実装し、固定長配列はスライスにして使う。
- [`PrefixSums`](../prefix-sums/internals.md) は読み取りの 5 操作と `FoldExt` を、[`SegmentTree`](../segment-tree/internals.md#rust-のトレイト)・[`FenwickTree`](../fenwick-tree/internals.md) はそれに加えて条件を満たす更新操作を実装する。どれも伸縮はしない。

## Nim での対応

トレイトの代わりに、同名の手続きの多重定義にする。

- `len`・`hasKey`・`clear` は、標準にあるものを使い、ない型にだけ定義する。
- `lookup` は値を複製した `Option`、`entries` は遅延イテレータを返す。
- `swap(a, i, j)` は、標準の `swap(x, y)` と引数の数で区別される。
- `push`・`pop` には標準の `add`・`pop` を使う。`Option` を返す `pop` は、標準の `pop` と引数が同じで定義できない。
- `std/tables` の `withValue` は、変更しない `Table` で内部の配列の先頭にあるキーを見落とす（Nim 2.2.4）ので、`lookup` では使わない。

## 正しさと計算量

[列](../../../src/collection/sequence.rs)の更新は添字で対象に直接アクセスする。[Map](../../../src/collection/map.rs) の加算と比較更新は `entry` で登録状態を一度調べる。未登録なら候補をそのまま格納し、登録済みなら格納値に対して `+=`・`chmin`・`chmax` のいずれかを 1 回行う。これで未登録と値 0 を区別でき、値の複製や初期値の生成も不要になる。

[集合](../../../src/collection/set.rs)の登録値は常に `&true` を返す。要素ごとに真偽値を格納せず、`lookup` と `entries` が返す真偽値の参照先のアドレスが一致する保証はない。

- 値を指定する代入は、同じ指定を繰り返しても結果が変わらない。他のキーの値と登録状態も変わらない。`entries().count() == len()` はどの型でも成り立つ。
- 回数表の代入では、古い回数を先に引いてから新しい回数を足す。総数が型の最大値のときに同じ回数を再設定できる。更新時間は回数の差に依存しない。
- 共通化のための別表やキャッシュを持たない。

## 設計の判断

- **`get` ではなく `lookup`:** `get` は標準の列と Map で引数が異なるため、共通名を分ける。キー引数は `&Key` に統一し、`String` キーを `&str` で引く場合は各型の既存 API を使う。
- **`_at` を付ける:** `CountTable::add(k)`（1 件追加）や値自身の `chmin(x)` と区別する。
- **`CountTable` に `chmin_at`・`chmax_at` を実装しない:** 未登録を 0 件とみなすと、正の候補での最小値更新は表の初回登録と一致しない。また、候補が 0 なら登録状態を維持できない。
- **列の挿入・削除を表の操作と分ける:** 列では、他のキーの意味が変わるためである。
- **固有メソッドとの関係:** `len`・`is_empty`・`clear`・`push`・`pop`・`swap` など同名の操作は、既存の実装に委譲して結果をそろえる。トレイトを指定して呼ぶときは `PushExt::push(&mut a, value)` と書く。

## 検証条件

両方の言語で、上の契約を共通の契約テストにまとめ、使える操作のすべての組に適用する。以下は Rust 版について書く。Nim 版は、トレイトと `usize` の境界に関わるものを除いて、同じ条件を確かめる。

### 操作ごとの契約テスト

- 使える操作の表の全組で、該当トレイトだけを境界にした関数、`Trait::method` による明示呼び出し、`collection::` 配下の自由関数、同等の固有操作を比較する。特に同名の固有メソッドがある全組で、メソッド記法だけの検査にしない。読み取り専用の型、`?Sized` の部分スライスも渡す。
- 通常のクレート利用と単一ファイルへの展開の両方で `std::mem::swap` と `collection::swap` を併用する。[展開処理](../../../tests/support/expand.rs)は `collection` の子モジュールを展開し、[クレート直下](../../../src/lib.rs)と同じ一覧でトレイトだけを再公開する。標準関数の明示 import がなくても `use competition::*;` だけでは自由関数が入らないことも確認する。
- 代入前の登録状態を変え、[登録がないときの動作](README.md#値の更新)のそれぞれについて同じ代入を 2 回行う。各回で `lookup`・`has_key`・`len`・`entries` と、未登録を補った所属・回数を別々に照合する。
- 列と Map では登録状態を `Vec<Option<i64>>` で表す小さな愚直解を用意する。固定シードで代入、加算、最小・最大更新、未登録時のみ挿入、削除、全消去を混ぜ、各回の戻り値、長さ、空判定、全キーの有無・値と全走査の結果を比較する。ハッシュ表は結果を整列して比較し、他は順序も検証する。列は全添字を登録済みとして対応操作だけを生成する。
- 空の両 Map への 0 加算と、未登録キーへの最小・最大更新（初回は 0 でも挿入して `true`、同値の再指定は `false`）を確認する。列と Map で登録済みの最小・最大更新、同値、比較不能な浮動小数点値を試す。集合の `false` と回数表の 0 を確認する。登録済みキーへの `insert_if_absent` は値を保持する。回数 3 のキーを `erase` した結果は `Some(3)`、再削除は `None`。空と非空からの `clear` 後に再登録する。
- 列の同一位置・両端の交換、空の `pop`、先頭・末尾の挿入と削除、末尾追加後の取り出し、範囲外の全更新について直接の `Vec` 操作と比較する。読み取りで参照するキーの寿命が値の借用より短くてもよいことを確認する。
- 加算や比較を計数できる型を使い、登録済みの列・Map で 1 回の `add_at` に 1 回の `+=`、最小・最大更新にそれぞれ 1 回の値比較が行われることを確認する。失敗した乱択はシードと操作列を記録する。

### 非対応の操作を検証する方法

非公開のモジュールの宣言（[`src/collection.rs`](../../../src/collection.rs) の `map`・`sequence`・`set` と、[`src/lib.rs`](../../../src/lib.rs) の `count_table`）の doc コメントに Rust 標準の `compile_fail` 例を置き、`cargo test --doc` で実行する。[使える操作の表](README.md#状態)の「—」は操作ごとに、その型が境界を満たさない例を独立させる。例えば次の例は `CountTable<usize>` が `ChminAtExt` を実装しないことを検査する。

```compile_fail
use competition::{ChminAtExt, CountTable};
fn require_min<C: ChminAtExt + ?Sized>() {}
require_min::<CountTable<usize>>();
```

同じ import と関数で `CountTable::<usize>::new()` と `require_min::<Vec<usize>>()` がコンパイルできる通常の例を対にする。これで import や型名の誤りによる見かけ上の成功を検出する。`ChmaxAtExt` も別の例で検査する。条件付き実装は必要な演算を持たない値型でも検査する。

### 代入と回数表

1. **共通契約**。同じ `SetExt` 境界の関数に異なる型を渡す。メソッドと自由関数で同じ操作列を試し、各更新後に全キーの値を愚直解と比較する。長さの違いや列挙順に依存しない。比較用の列は直接添字で更新し、`set` を使わない。
   - 小さな `usize` キーと符号付き値で `Vec`・部分スライス・両 Map を比較する。未登録は比較時だけ 0 と読み、登録の有無は別に確認する。[`SegmentTree`](../segment-tree/README.md) は型ごとに使える更新が異なるので、[専用のテスト](../../../tests/segment_tree.rs)で `Vec` との一致と区間集約を確認する。
   - 真偽値で両 Set と `Vec<bool>`、回数で `CountTable` と `Vec<usize>` を比較する。所属数、総数、正のキー数は列を毎回走査して求める。乱択はシードを固定し、失敗時にシードと操作列を残す。
2. **固定ケース**。空列、長さ 1、先頭・末尾、`i == len()` と `usize::MAX` のパニック、部分スライスの外側が不変なことを確認する。両 Map の新規・上書き・0 の保持、両 Set の重複・削除・再登録、同値なキー本体の保持も調べる。非 `Clone` のキーと値、独自の `BuildHasher`、比較を実装しない値も使う。
3. **回数表**。`add`・`add_many`・`remove` と混ぜて、`count`・`total`・`distinct`・`iter`・`mode`・空判定・等値性を照合する。単一キーに `usize::MAX → usize::MAX → 1 → 0` を代入し、中間オーバーフローや差分に比例する反復を検出する。

### 提出形と時間制限

両 Map で [Library Checker の検証手順](../../tools/library-checker.md) に従い、`associative_array` の公式サンプルと上限ケースを公式チェッカーで確認する。自作 3 問は全サンプルと小さな乱択を独立な愚直解で検証する。在庫の愚直解は入力に登場するキーだけを列に並べて線形探索する。

自作の上限ケースは各問 20 万操作。全キーが異なる場合と、同じキーを繰り返す場合を用意する。`collection_updates` は `n = 200000` で上限超過と未満を交互に作る。`set_membership` は `n = 200000` で出席と欠席、`set_counts` は 0 と 10000 を交互に指定し、各ケースの全出力を確かめる。

| 対象と入力 | テスト側の実行条件 | 提出形のビルド | 1 ケースの上限 |
|---|---|---|---|
| `associative_array`（両 Map、最大 100 万操作） | `cargo test --release --test library_checker` で対象の ignored テストを指定 | `rustc --edition=2024 -O` | 5 秒 |
| 自作 3 問の上限ケース | `cargo test --release --test problems` | `rustc --edition=2024 -O` | 5 秒 |
| 自作 3 問の上限ケース | `cargo test --test problems` | `rustc --edition=2024 -O` | 15 秒 |

- [公式ケースのテスト](../../../tests/library_checker.rs)は `verify_with_time_limit` に 5 秒を渡す。[自作例のテスト](../../../tests/problems.rs)はテスト側の `cfg!(debug_assertions)` が有効なら 15 秒、無効なら 5 秒を `Submission::run` に渡す。通常のテストで並行実行時の負荷による誤失敗を減らすため、15 秒は停止検知用の余裕を持たせた上限とする。性能判定は release 側の 5 秒で行う。
- [計測範囲](../../../tests/support/run.rs)は各提出プログラムの起動直後から終了を確認するまでの経過時間。入出力を含み、入力生成・コンパイル・出力照合は含めない。実測値は下に記す。

## 検証の方法と結果

```bash
# Rust
cargo test --test collection
cargo test --doc

# Nim
nim r --hints:off nim/tests/run.nim test_collection
nim r --hints:off nim/tests/run.nim asan test_collection
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems nim r --hints:off nim/tests/library_checker.nim associative_array
```

### 提出形の計測結果

以下は Rust 版の結果である。

提出形の時間は、入力の読み取りを `Scanner` に書き換える前（[#160](https://github.com/iwnevaf/competition/issues/160)）の値である。

Debian GNU/Linux 13（x86_64）、AMD EPYC 9V74（3 論理 CPU、割り当て上限 2 コア相当）、メモリ上限 8 GiB、rustc 1.100.1 で計測した。すべての提出形を `rustc --edition=2024 -O` でコンパイルし、ケースを直列に 1 回ずつ実行した。時間は約 5 ms ごとに終了を確認したときの経過時間で、表示は ms 単位に丸めた。

[公式データの生成手順](../../tools/library-checker.md#associative-array-を検証する)の後、次のコマンドを実行した。

```bash
python3 .library-checker/problems/generate.py -p static_range_count_distinct
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact associative_array static_range_count_distinct_count_table --test-threads=1 --nocapture
cargo test --release --test problems collection:: -- --test-threads=1 --nocapture
cargo test --test problems collection:: -- --test-threads=1 --nocapture
```

[Associative Array](../../../examples/library_checker_associative_array.rs) は最大 100 万操作、各ケースの上限は 5 秒。公式チェッカーで両 Map とも全 20 ケースが成功した。最長はどちらも `max_many_updates_00` だった。

| 実装 | 公式サンプル | 全ケースの最長 |
|---|---:|---:|
| HashMap | 5 ms | 358 ms |
| BTreeMap | 5 ms | 346 ms |

自作例は各実装でサンプル 2 件、固定シードの乱択 25 件、上限 2 件の全出力が一致した。表は上限ケース（各 20 万操作）の実測値。各欄は全キーが異なる場合、同一キーを繰り返した場合の順に示す。release は 5 秒以内、debug は 15 秒以内にすべて終了した。

| 提出例 | 実装 | release | debug |
|---|---|---:|---:|
| [collection_updates](../../../examples/collection_updates.rs) | Vec | 20 / 20 ms | 26 / 20 ms |
| [collection_updates](../../../examples/collection_updates.rs) | BTreeMap | 66 / 25 ms | 66 / 25 ms |
| [set_membership](../../../examples/set_membership.rs) | HashSet | 16 / 11 ms | 15 / 10 ms |
| [set_counts](../../../examples/set_counts.rs) | CountTable | 25 / 20 ms | 31 / 20 ms |
