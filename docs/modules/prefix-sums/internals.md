# 累積和

先頭からの和を 1 回計算しておくと、同じ列に対する区間和を差で求められる。[Library Checker の Static Range Sum](https://judge.yosupo.jp/problem/static_range_sum)

このモジュールは、累積和を `Vec` で返す関数 `prefix_sums` と、群の演算で区間集約を返す構造体 [`PrefixSums`](#静的な累積和-prefixsums)を提供する。

| 使いたいもの | 選ぶ API |
|---|---|
| 値の `Add` だけで足りる、`u64` の和をそのまま求める、メモリを最小にする | `prefix_sums`（`Vec` を返す） |
| 群の演算（非可換を含む）、`a.fold(l..r)` の呼び方、元の値の読み取り、セグメント木などとの差し替え | `PrefixSums` |

## 使い方

```rust
use competition::{PrefixSumsExt, prefix_sums};

let values = vec![3_i64, -1, 4];
let sums = prefix_sums(values, 0);
assert_eq!(sums[3] - sums[1], 3);

let sums = (1_u32..=3).map(|value| value * 2).prefix_sums(0);
assert_eq!(sums, [0, 2, 6, 12]);
```

自由関数の第 1 引数は `IntoIterator` を満たす有限の入力とする。`PrefixSumsExt` のメソッドはイテレーターチェーンを消費し、自由関数と同じ `Vec` を返す。借用した `Vec` から整数を渡すなら `prefix_sums(values.iter().copied(), 0)` と書ける。チェーンで絞り込んだ場合、区間の添字は絞り込み後の列に対するものになる。

## 正しさと計算量

先頭には型に合った加法単位元 `zero` を渡す。空入力の出力も `[zero]` になる。入力を 1 個読むたび、それまでの累積値に次の要素を右から加える。これにより、`sums[k]` は先頭 `k` 個の和になる。整数の加減算が型の範囲で行えるとき、`sums[r]` から両者に共通する先頭 `l` 個の和 `sums[l]` を引くと、半開区間 `[l, r)` の和になる。

直前の値を結果に残すため、要素型 `T` の `Clone` を使ってから `Add` で次の値を作る。加算の順序は入力順で、オーバーフローや丸めは型の加算の挙動に従う。`i64` で数学上の和を求める場合は、途中の累積値と区間和が表現可能な範囲に収まるようにする。

生成には要素の取得・複製・加算がそれぞれ `n` 回必要で、結果は `n + 1` 要素。各演算が定数時間なら生成は `O(n)`、生成後の区間和は `O(1)`。

## 提出形を検証する

[Library Checker の準備手順](../../tools/library-checker.md)で公式リポジトリを取得した後、次のコマンドで `static_range_sum` の[既存の提出例](../../../examples/library_checker_static_range_sum.rs)と [`from_unsigned` 版](../../../examples/library_checker_static_range_sum_unsigned.rs)を検証する。各提出例を 1 ファイルに展開し、`rustc --edition=2024 -O` でコンパイルして、公式チェッカーで照合する。

```bash
python3 .library-checker/problems/generate.py -p static_range_sum
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact static_range_sum --nocapture
```

`src/prefix_sums.rs` には `PrefixSums` も含まれるため、既存の関数だけを使う場合も依存先の展開が必要になる。[共通の展開処理](../../../tests/support/expand.rs)に `&["prefix_sums"]` を渡すと、`index_or_minus_one`・`algebra`・`collection` と、それらが使う `prime_field`・`binary_power`・`monoid`・`chmin_chmax` を補う。提出ファイルは `CARGO_TARGET_TMPDIR` の下の `static_range_sum/static_range_sum.rs` と `static_range_sum_unsigned/static_range_sum_unsigned.rs` に生成される。

## 静的な累積和 `PrefixSums`

[`PrefixSums`](../../../src/prefix_sums.rs) は更新のない列を受け取り、群の演算で任意区間の集約を O(1) で返す。[区間集約トレイト `FoldExt`](../fold/README.md) を実装するので、照会は[セグメント木](../segment-tree/README.md)や [Fenwick 木](../fenwick-tree/README.md)と同じ `a.fold(l..r)` で書ける。元の値も保持し、`a[i]` で読み取れる。更新の操作は持たない。

### 提出コードで何が変わるか

[比べた例題](#自作の例題) は次の 3 問。`solve` の入出力の部分は省く。

**Static Range Sum**（[Library Checker](https://judge.yosupo.jp/problem/static_range_sum)、`static_range_sum`）。長さ `N` の列と、半開区間の和を求める `Q` 個の照会。$N, Q \le 5 \times 10^5$、$0 \le a_i \le 10^9$ なので、和は `i64` に収まる。

```rust
// 既存の prefix_sums（Vec を返す）
let s = tokens.by_ref().take(n).map(|t| t.parse::<i64>().unwrap()).prefix_sums(0);
let answer = s[r] - s[l];

// 抽象版
let a = PrefixSums::new(tokens.by_ref().take(n).map(|t| t.parse::<i64>().unwrap()), Additive::new());
let answer = a.fold(l..r);

// ヘルパー（符号なしで読んだ値をそのまま渡す。戻り値は i64）
let a = PrefixSums::from_unsigned(tokens.by_ref().take(n).map(|t| t.parse::<u64>().unwrap()));
let answer = a.fold(l..r);
```

**一次関数の区間合成**（自作、`prefix_sums_composite`）。非可換な群の例。`prefix_sums` は `Add` で累積して差を取るため使えない。演算は提出側で `Group` を実装する。

```rust
use competition::{Fp, Group, Monoid, PrefixSums};

type Mint = Fp<998_244_353>;

/// x ↦ a·x + b（a ≠ 0）の合成。`op(f, g)` は f を先に適用する。
struct Affine;

impl Monoid for Affine {
    type Value = (Mint, Mint);
    fn identity(&self) -> (Mint, Mint) {
        (Mint::ONE, Mint::ZERO)
    }
    fn op(&self, f: &(Mint, Mint), g: &(Mint, Mint)) -> (Mint, Mint) {
        (f.0 * g.0, g.0 * f.1 + g.1)
    }
}

impl Group for Affine {
    fn inv(&self, f: &(Mint, Mint)) -> (Mint, Mint) {
        let a = f.0.inv();
        (a, -f.1 * a)
    }
}

let a = PrefixSums::new(functions, Affine);
for (l, r, x) in queries {
    let (p, q) = a.fold(l..r);
    println!("{}", p * x + q);
}
```

**文字の出現回数**（自作、`prefix_sums_count`）。区間に含まれる `a` の個数を求める。添字や個数を `usize` で扱う場面を想定する。

```rust
// 既存の prefix_sums（usize のまま差を取れる）
let c = s.bytes().map(|b| usize::from(b == b'a')).prefix_sums(0);
let answer = c[r] - c[l];

// 抽象版（符号付きに直して Additive を渡す）
let c = PrefixSums::new(s.bytes().map(|b| i64::from(b == b'a')), Additive::new());
let answer = c.fold(l..r);

// ヘルパー（戻り値は isize）
let c = PrefixSums::from_unsigned(s.bytes().map(|b| usize::from(b == b'a')));
let answer = c.fold(l..r);
```

**注意:** `u32` で読んだ値をヘルパーに渡すと `i32` で累積するので、和が約 $2.1 \times 10^9$ を超えると[前提条件](#契約)を外れる。$10^9$ 程度の値は `u64` か `i64` で読む。

比較の結果は次のとおり。

- 加法だけなら、既存の `prefix_sums` が最も短い。`PrefixSums` に置き換える理由は書く量ではなく、`s[r] - s[l]` の添字の取り違えをなくすこと、更新が必要になったときに構築の行だけをセグメント木や Fenwick 木に変えればよいこと、`a[i]` で元の値を読めること、非可換な群を扱えることにある。
- 符号なし整数には `Neg` がなく、`Additive<u64>` は `Group` にならない。1 問目と 3 問目のように値を自分で読み取るなら、読み取りの型を符号付きにすれば抽象版でも書く量はほぼ変わらない。`from_unsigned` が効くのは、別の処理で得た値（`CountTable` の回数、添字、他の関数が返す `Vec<usize>` など）がすでに符号なしの型で手元にある場合である。

  ```rust
  // counts: Vec<usize> は別の処理で求めた値
  let a = PrefixSums::new(counts.iter().map(|&c| isize::try_from(c).unwrap()), Additive::new()); // 抽象版
  let a = PrefixSums::from_unsigned(counts.iter().copied());                                    // ヘルパー
  ```

  抽象版では変換先の型を選び、`try_from` と `unwrap` を書く必要がある。`c as i64` と短く書くと、範囲外の値が黙って負の数になる。`from_unsigned` は同じ幅の符号付き整数を選び、範囲外ならパニックするので、[ヘルパーの採用基準](../../../AGENTS.md)の「書き間違えやすい箇所をなくせる」と「`solve` で書く量が明らかに減る」に当たるとして採用する。1 問目と 3 問目のヘルパー版も同じ書き方で書ける。
- 符号付きの値に対する `PrefixSums::additive(values)` のような短縮形は採用しない。省けるのは `Additive::new()` だけで、型の選択や変換の書き間違いも起きないため。
- `PrefixSumsExt` に `PrefixSums` を作るメソッドは追加しない。`new` が `IntoIterator` を受け取るので、イテレーターチェーンを 1 回の呼び出しで包めば足りる。既存の `PrefixSumsExt::prefix_sums` は今までどおり `Vec` を返す。

### 公開 API

```rust
pub struct PrefixSums<M: Monoid> { /* 元の値・累積値・演算 */ }

impl<M: Group> PrefixSums<M> {
    pub fn new(values: impl IntoIterator<Item = M::Value>, monoid: M) -> Self;
    pub fn fold(&self, range: impl RangeBounds<usize>) -> M::Value;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn as_slice(&self) -> &[M::Value];
}

impl<S> PrefixSums<Additive<S>>
where
    Additive<S>: Group<Value = S>,
{
    pub fn from_unsigned<T>(values: impl IntoIterator<Item = T>) -> Self
    where
        T: UnsignedToSigned<Signed = S>;
}

impl<M: Group> Index<usize> for PrefixSums<M> {
    type Output = M::Value;
}

impl<M: Group> CollectionTypes for PrefixSums<M> {
    type Key = usize;
    type Value = M::Value;
}
// LenExt・IsEmptyExt・HasKeyExt・LookupExt・EntriesExt（KeyRef = usize）・FoldExt を実装する。
```

- `prefix_sums` モジュールに置き、`PrefixSums` をクレート直下で再公開する。`UnsignedToSigned` は [出力テンプレート](../output-templates/README.md) で定義済みのトレイトを使う。
- `fold`・`len`・`is_empty` は固有メソッドとしても持ち、トレイトを `use` しなくても呼べる。トレイトの実装は固有メソッドに委譲する。
- `#[derive(Clone, Debug)]` を付ける。`Clone` は `M` と `M::Value` がともに `Clone` のとき、`Debug` はともに `Debug` のときに実装される。
- `IndexMut`・`SetExt` などの更新系は実装しない。元の値を書き換えると累積値と食い違うため。`Deref<Target = [M::Value]>` も実装しない。スライスの `len` などが `LenExt` と重なるうえ、スマートポインタでない型への `Deref` は意図を読み取りにくくする。スライスが必要なら `as_slice()` を使う。

### 契約

`m` を渡したモノイド、入力の値を順に $v_0, \dots, v_{n-1}$ とし、接頭辞の値を $P_0 = e$（`m.identity()`）、$P_{k+1} = P_k \cdot v_k$ と定める。

- **`new(values, monoid)`:** `values` を先頭から最後まで 1 回だけ読み、値を移動して保持する。`values` は有限とする。
- **`fold(range)`:** [`FoldExt` の契約](../fold/internals.md#契約)に従う。区間を `s..e` に解釈し、`m.op(&m.inv(&P_s), &P_e)` を返す。空区間では群の公理により単位元と等しい。区間が不正なときはパニックする。
- **`a[i]`・`lookup(&i)`:** `i < n` なら $v_i$ への参照を返す。`a[i]` は `i >= n` でパニックし、`lookup` は `None` を返す。`has_key(&i)` は `i < n`。
- **`entries()`・`as_slice()`:** 添字の昇順に $(i, v_i)$ を返す。`as_slice()` は入力順の元の値のスライス。
- **`len()`・`is_empty()`:** 要素数 `n` と `n == 0`。
- **構造体は値を複製しない。** `M::Value: Clone` を要求せず、構築・照会・読み取りで構造体自身は値を複製しない。演算の内部での複製はモノイドの実装による（`Additive` の `op` は両辺を複製する）。`fold(..r)` も $P_0^{-1} \cdot P_r$ として計算する。
- **`from_unsigned(values)`:** `PrefixSums::new(values.into_iter().map(UnsignedToSigned::to_signed), Additive::new())` と同じ。符号なし整数を同じ幅の符号付き整数（`u8`→`i8`、…、`u128`→`i128`、`usize`→`isize`）に変換し、`fold` もその型で返す。

| 入力 | 変換先 | 前提条件 |
|---|---|---|
| `u8`・`u16`・`u32`・`u64`・`u128` | `i8`・`i16`・`i32`・`i64`・`i128` | 各要素と途中の累積値が $2^{b-1}$ 未満（$b$ はビット幅） |
| `usize` | `isize` | 各要素と途中の累積値が `isize::MAX` 以下 |

- 要素が変換先に収まらない場合は、`UnsignedToSigned::to_signed` の契約どおり、その要素を読んだ時点でパニックする。
- 要素は収まるが累積値が収まらない入力は契約の範囲外とし、挙動を保証しない。参考として、変換先の型の `Add` に従うので、Cargo の既定のプロファイルでは debug ビルド（`overflow-checks` が有効）でパニックし、release ビルド（無効）では折り返す。
- 幅の違う型で累積したい場合は、呼び出し側で `map` を使って変換し、`new` に渡す。特に `u32` の入力は `i32` で累積するので、和が約 $2.1 \times 10^9$ を超えると前提を外れる。$10^9$ 程度の値の和には、`map(i64::from)` で `i64` にしてから `new` を使う。

### 正しさと計算量

結合則と逆元の性質から、次が成り立つ。

$$
P_s^{-1} \cdot P_e = P_s^{-1} \cdot (P_s \cdot v_s \cdots v_{e-1}) = (P_s^{-1} \cdot P_s) \cdot v_s \cdots v_{e-1} = v_s \cdots v_{e-1}
$$

逆元を左から掛けるので、可換性を使わない。右から掛けて $P_e \cdot P_s^{-1}$ とすると、非可換な演算では区間の値にならない。

| 操作 | 演算の回数 | 時間 |
|---|---|---|
| `new` | `identity` 1 回、`op` `n` 回 | O(n) |
| `fold` | `inv` 1 回、`op` 1 回 | O(1) |
| `a[i]`・`lookup`・`has_key`・`len`・`is_empty`・`as_slice` | なし | O(1) |
| `entries()` の全走査 | なし | O(n + 1) |

時間は演算と値の移動を定数時間とした場合。保持する値の個数は、元の値 `n` 個と累積値 `n + 1` 個に演算の値を加えた分で、構築の後は増えない。`IntoIterator` から長さが分からない入力では、`Vec` の確保済み容量が要素数より大きくなることがある（最大で約 2 倍）。キャッシュは持たない。

`Additive<T>` を符号付き整数で使う場合は、すべての $P_k$ が `T` で表せて `T::MIN` でないこと（逆元 $-P_k$ を計算するため）、照会する区間の値が `T` で表せることを前提とする。区間の値が収まっても途中の累積値があふれる場合は範囲外になる。

### 自作の例題

#### 一次関数の区間合成（`prefix_sums_composite`）

- **問題:** 一次関数 $f_i(x) = a_i x + b_i \bmod 998244353$ が `N` 個ある。各照会 `l r x` について、$f_l$ から $f_{r-1}$ までをこの順に `x` へ適用した値を出力する。`l == r` なら `x` をそのまま出力する。
- **入力:** 1 行目に `N Q`。続く `N` 行に `a_i b_i`。続く `Q` 行に `l r x`。
- **出力:** 照会ごとに 1 行。
- **制約:** $0 \le N \le 5 \times 10^5$、$1 \le Q \le 5 \times 10^5$、$1 \le a_i < 998244353$、$0 \le b_i < 998244353$、$0 \le l \le r \le N$、$0 \le x < 998244353$。実行時間は 1 ケース 5 秒以内。
- **答えが複数ある場合:** 答えは一意なので、出力をそのまま比べる。
- **提出例の `solve`:** [上の提出例](#提出コードで何が変わるか)の 2 問目。

| 名前 | 確かめること | 入力 | 期待出力 |
|---|---|---|---|
| `basic` | 先頭・途中・末尾の区間と空区間 | `3 5` / `2 1` / `3 0` / `1 5` / `0 3 1` / `1 3 2` / `0 1 0` / `2 2 7` / `2 3 0` | `14` / `11` / `1` / `7` / `5` |
| `order` | 合成の順序（逆順に適用すると `0 2 3` は 8 になる） | `2 3` / `2 0` / `1 1` / `0 2 3` / `1 2 3` / `0 1 3` | `7` / `4` / `6` |
| `modulus` | 法の直前の値と逆元 | `2 4` / `998244352 998244352` / `998244352 998244352` / `0 2 5` / `0 1 5` / `1 1 0` / `1 2 0` | `5` / `998244347` / `0` / `998244352` |
| `empty` | `N = 0` | `0 1` / `0 0 42` | `42` |

表の `/` は改行を表す。

#### 文字の出現回数（`prefix_sums_count`）

- **問題:** 英小文字からなる長さ `N` の文字列 `S` がある。各照会 `l r` について、`S` の半開区間 `[l, r)` に含まれる `a` の個数を出力する。
- **入力:** 1 行目に `N Q`。2 行目に `S`。続く `Q` 行に `l r`。
- **出力:** 照会ごとに 1 行。
- **制約:** $1 \le N \le 5 \times 10^5$、$1 \le Q \le 5 \times 10^5$、$0 \le l \le r \le N$。実行時間は 1 ケース 5 秒以内。
- **答えが複数ある場合:** 答えは一意なので、出力をそのまま比べる。
- **提出例の `solve`:** [上の提出例](#提出コードで何が変わるか)の 3 問目のヘルパー版。

| 名前 | 確かめること | 入力 | 期待出力 |
|---|---|---|---|
| `basic` | 全体・端・空区間 | `5 6` / `abaca` / `0 5` / `1 2` / `0 1` / `4 5` / `3 3` / `1 4` | `3` / `0` / `1` / `1` / `0` / `1` |
| `none` | `a` を含まない、`N = 1` | `1 3` / `b` / `0 1` / `0 0` / `1 1` | `0` / `0` / `0` |
| `all` | すべて `a` | `4 3` / `aaaa` / `0 4` / `1 3` / `2 2` | `4` / `2` / `0` |

### 検証条件

[既存の関数とメソッド](../../../tests/prefix_sums.rs)と[静的な累積和](../../../tests/static_prefix_sums.rs)は、次のコマンドで検証できる。

```bash
cargo test --test prefix_sums --test static_prefix_sums
cargo test --release --test prefix_sums --test static_prefix_sums
cargo test --doc
```

- **`FoldExt` の契約テスト:** [fold.md の検査関数](../fold/internals.md#契約テスト)を、`Additive<i64>`・`Additive<Fp<998244353>>`・上の `Affine` の `PrefixSums` に適用する。固定ケースは長さ 0〜3 と 2 のべきでない長さ、乱択は長さ 0〜20 の各 10 件で、愚直な畳み込みと比べる。シードを固定し、失敗した入力を出力する。
- **空入力:** `len() == 0`、`is_empty()`、`fold(..)` と `fold(0..0)` が単位元、`a[0]` がパニック、`lookup(&0)` が `None`、`entries()` が空、`as_slice()` が空。
- **読み取り:** `a[i]`・`lookup`・`has_key`・`entries`・`as_slice`・`len` が入力と一致する。すべての `i < n` で `fold(i..i + 1) == a[i]`。範囲外の `a[i]` がパニックする。
- **演算の回数:** 呼び出しを数えるモノイドで、`new` が `identity` 1 回・`op` `n` 回・`inv` 0 回、`fold` が `inv` 1 回・`op` 1 回であることを確かめる。
- **複製しないこと:** `Clone` を実装しない値型の群で、構築・`fold`・読み取りができる。
- **トレイトでの利用:** `FoldExt + LookupExt` などを要求するジェネリックな関数に渡せる。自由関数 `collection::fold` がメソッドと一致する。トレイトを `use` しなくても固有メソッドで呼べる。
- **更新系がないこと:** `a[i] = x`、`a.set(i, x)` が `compile_fail` になることを、通る通常例と対にして `cargo test --doc` で確かめる。`a.set` の例では `use competition::SetExt;` を書き、トレイトを読み込んでいないことが失敗の理由にならないようにする。
- **整数の境界:** `Additive<i64>` で累積値が `i64::MAX` に達する入力が正しく扱える。すべての $P_k$ が範囲内のまま、区間の値が `i64::MIN` や `i64::MAX` になる入力（例: $P_s = 1$、$P_e = $ `i64::MIN + 1`）が正しく扱える。$P_k$ が `i64::MIN` になる入力は契約の範囲外なので、乱択の範囲から除く。
- **`from_unsigned`:** 各符号なし型（`u8`〜`u128`・`usize`）で、`new` と `map` で書いた場合と一致する。要素が $2^{b-1} - 1$ なら構築でき、$2^{b-1}$ ならパニックする。要素は収まるが累積値だけが変換先を超える入力は契約の範囲外なので、`cfg(debug_assertions)` で `overflow-checks` が有効な既定の debug ビルドに限り、パニックすることを参考として確かめる（release ビルドでは検査しない）。
- **提出形**は[公式チェック](#提出形を検証する)と[自作例のテスト](../../../tests/problems/prefix_sums.rs)で検証する。

### 自作例の検証方法

```bash
cargo test --release --test problems prefix_sums:: -- --test-threads=1 --nocapture
cargo test --test problems prefix_sums:: -- --test-threads=1 --nocapture
```

各問のサンプルに加え、固定シードの乱択 42 件（各 50 照会）と、上限の $N = Q = 500000$ の 1 件を検証する。上限では $l = 0, \ldots, N-1$ について区間 $[l, N)$ を順に照会し、全出力を比較する。

- [一次関数の区間合成](../../../examples/prefix_sums_composite.rs)の乱択では、各関数を入力順に整数の剰余演算で直接適用する。上限では $f_i(x) = 2x + 1 - i$ とし、照会ごとに $x = l + 1$ を与える。$f_i(i + d) = i + 1 + 2d$ なので、答えは $N + 2^{N-l}$ を 998244353 で割った余りになる。期待値は 2 のべきの表から求める。
- [文字の出現回数](../../../examples/prefix_sums_count.rs)の乱択では部分文字列に含まれる `a` を数える。上限では `abc` を繰り返して長さ $N$ に切り、先頭 $k$ 文字の `a` の個数 $\lceil k/3 \rceil$ の差で照合する。

### 提出形の計測結果

Debian GNU/Linux 13（x86_64）、AMD EPYC 9V74（3 論理 CPU、割り当て上限 2 コア相当）、メモリ上限 8 GiB、rustc 1.100.1 で確認した。提出形はテスト側のプロファイルにかかわらず `rustc --edition=2024 -O` でビルドした。[計測区間](../../../tests/support/run.rs)は起動直後から終了確認までで、入出力を含み、入力生成・コンパイル・出力照合を除く。終了確認の間隔は最大約 5 ms で、表の値は ms 単位に丸めた。

公式ケースは [Library Checker の手順](../../tools/library-checker.md)に記載した上流版を使い、全問を直列に実行した。次のコマンドは他の問題の公式データも必要とする。`static_range_sum` だけを検証する場合は[上のコマンド](#提出形を検証する)を使う。

```bash
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --test-threads=1 --nocapture
```

| 提出例 | 入力 | release | debug |
|---|---|---:|---:|
| `static_range_sum`（既存の関数） | 公式 11 件の最長 | 91 ms | — |
| `static_range_sum_unsigned`（`from_unsigned`） | 公式 11 件の最長 | 97 ms | — |
| `prefix_sums_composite` | 50 万要素・50 万照会 | 102 ms | 92 ms |
| `prefix_sums_count` | 50 万文字・50 万照会 | 41 ms | 41 ms |

公式ケースは両提出例とも全件成功し、最長はどちらも `max_random_00`（50 万要素・50 万照会）だった。自作例は両プロファイルでサンプル計 7 件、乱択計 84 件、上限計 2 件の全出力が一致した。性能判定は release で 1 ケース 5 秒以内とし、自作例の debug では停止検知の上限を 15 秒とした。
