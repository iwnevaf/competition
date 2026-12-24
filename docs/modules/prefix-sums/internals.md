# 累積和の内部

[`prefix_sums`・`PrefixSums`](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

| 条件 | 実装するトレイト |
|---|---|
| `I: Iterator` | `PrefixSumsExt`（自由関数 `prefix_sums` に委譲する） |
| `M: Group` | `CollectionTypes`（`Key = usize`、`Value = M::Value`）・`LenExt`・`IsEmptyExt`・`HasKeyExt`・`LookupExt`・`EntriesExt`（`KeyRef = usize`）・`FoldExt`・`Index<usize>` |
| `M` と `M::Value` が `Clone`（`Debug`） | `Clone`（`Debug`） |

- `fold`・`len`・`is_empty` は固有メソッドとしても持ち、トレイトを `use` しなくても呼べる。トレイトの実装は固有メソッドに委譲する。
- `UnsignedToSigned` は[出力テンプレート](../output-templates/README.md)で定義済みのトレイトを使う。
- 更新系と `Deref<Target = [M::Value]>` は実装しない。元の値を書き換えると累積値と食い違い、`Deref` ではスライスの `len` などが `LenExt` と重なるためである。

## Nim での対応

- `prefix_sums(values, zero)` は `values.prefixSums(zero)`、`PrefixSums::new` は `initPrefixSums`、`as_slice` は `values`（`lent seq` を返す）。全体の `fold(..)` は引数なしの `fold` にした。
- `inv` のないモノイドで `initPrefixSums` を呼ぶと、コンパイルエラーになる。
- 範囲が不正なら、`-d:danger` でも `Defect` になる。

## 正しさと計算量

**`prefix_sums`:** 入力を 1 個読むたび、それまでの累積値に次の要素を右から加える。`sums[r]` から、両者に共通する先頭 `l` 個の和 `sums[l]` を引くと、区間 `[l, r)` の和になる。生成には要素の取得・複製・加算がそれぞれ $n$ 回必要で、結果は $n + 1$ 要素。

**`PrefixSums`:** `fold(l..r)` は $P_l^{-1} \cdot P_r$ を計算する。結合則と逆元の性質から、次が成り立つ。

$$
P_l^{-1} \cdot P_r = P_l^{-1} \cdot (P_l \cdot v_l \cdots v_{r-1}) = (P_l^{-1} \cdot P_l) \cdot v_l \cdots v_{r-1} = v_l \cdots v_{r-1}
$$

逆元を左から掛けるので、可換性を使わない。右から掛けて $P_r \cdot P_l^{-1}$ とすると、非可換な演算では区間の値にならない。

| 操作 | 演算の回数 | 時間 |
|---|---|---|
| `new` | `identity` 1 回、`op` $n$ 回 | $O(n)$ |
| `fold` | `inv` 1 回、`op` 1 回 | $O(1)$ |
| `a[i]`・`lookup`・`has_key`・`len`・`is_empty`・`as_slice` | なし | $O(1)$ |

元の値 $n$ 個と累積値 $n + 1$ 個を保持する。長さが分からない入力では、確保済みの容量が要素数より大きくなることがある（最大で約 2 倍）。キャッシュは持たない。構造体自身は値を複製せず、`M::Value: Clone` を要求しない。`fold(..r)` も $P_0^{-1} \cdot P_r$ として計算する。

## 設計の判断

[静的な区間和](../../examples/library_checker_static_range_sum.md)・[一次関数の区間合成](../../examples/prefix_sums_composite.md)・[文字の出現回数](../../examples/prefix_sums_count.md)の 3 問で、`solve` の形を比べた。

```rust
// 静的な区間和: 既存の prefix_sums
let s = tokens.by_ref().take(n).map(|t| t.parse::<i64>().unwrap()).prefix_sums(0);
let answer = s[r] - s[l];
// 抽象版
let a = PrefixSums::new(tokens.by_ref().take(n).map(|t| t.parse::<i64>().unwrap()), Additive::new());
let answer = a.fold(l..r);
// ヘルパー
let a = PrefixSums::from_unsigned(tokens.by_ref().take(n).map(|t| t.parse::<u64>().unwrap()));
let answer = a.fold(l..r);
```

- 加法だけなら、既存の `prefix_sums` が最も短い。`PrefixSums` に置き換える理由は書く量ではなく、`s[r] - s[l]` の添字の取り違えをなくすこと、更新が必要になったときに構築の行だけをセグメント木や Fenwick 木に変えればよいこと、`a[i]` で元の値を読めること、非可換な群を扱えることにある。
- 符号なし整数には `Neg` がなく、`Additive<u64>` は `Group` にならない。静的な区間和と文字の出現回数のように値を自分で読み取るなら、読み取りの型を符号付きにすれば抽象版でも書く量はほぼ変わらない。`from_unsigned` が効くのは、別の処理で得た値（`CountTable` の回数、添字、他の関数が返す `Vec<usize>` など）がすでに符号なしの型で手元にある場合である。

  ```rust
  // counts: Vec<usize> は別の処理で求めた値
  let a = PrefixSums::new(counts.iter().map(|&c| isize::try_from(c).unwrap()), Additive::new()); // 抽象版
  let a = PrefixSums::from_unsigned(counts.iter().copied());                                    // ヘルパー
  ```

  抽象版では変換先の型を選び、`try_from` と `unwrap` を書く必要がある。`c as i64` と短く書くと、範囲外の値が黙って負の数になる。`from_unsigned` は同じ幅の符号付き整数を選び、範囲外ならパニックするので、[ヘルパーの採用基準](../../../AGENTS.md)の「書き間違えやすい箇所をなくせる」と「`solve` で書く量が明らかに減る」に当たるとして採用する。静的な区間和と文字の出現回数のヘルパー版も同じ書き方で書ける。
- 符号付きの値に対する `PrefixSums::additive(values)` のような短縮形は採用しない。省けるのは `Additive::new()` だけで、型の選択や変換の書き間違いも起きないため。
- `PrefixSumsExt` に `PrefixSums` を作るメソッドは追加しない。`new` が `IntoIterator` を受け取るので、イテレータのチェーンを 1 回の呼び出しで包めば足りる。既存の `PrefixSumsExt::prefix_sums` は今までどおり `Vec` を返す。

累積値のあふれは検査しない。変換先の型の `Add` に従うので、Cargo の既定のプロファイルでは debug ビルドでパニックし、release ビルドでは折り返す。

## 検証条件

Nim 版でも、`from_unsigned` と、トレイトに関わるものを除いて同じ条件を確かめる。

- **`FoldExt` の契約テスト:** [`fold` の検査関数](../fold/internals.md#検証条件)を、`Additive<i64>`・`Additive<Fp<998244353>>`・[`Affine`](../../examples/prefix_sums_composite.md) の `PrefixSums` に適用する。固定ケースは長さ 0〜3 と 2 のべきでない長さ、乱択は長さ 0〜20 の各 10 件で、愚直な畳み込みと比べる。シードを固定し、失敗した入力を出力する。
- **空入力:** `len() == 0`、`is_empty()`、`fold(..)` と `fold(0..0)` が単位元、`a[0]` がパニック、`lookup(&0)` が `None`、`entries()` が空、`as_slice()` が空。
- **読み取り:** `a[i]`・`lookup`・`has_key`・`entries`・`as_slice`・`len` が入力と一致する。すべての `i < n` で `fold(i..i + 1) == a[i]`。範囲外の `a[i]` がパニックする。
- **演算の回数:** 呼び出しを数えるモノイドで、`new` が `identity` 1 回・`op` `n` 回・`inv` 0 回、`fold` が `inv` 1 回・`op` 1 回であることを確かめる。
- **複製しないこと:** `Clone` を実装しない値型の群で、構築・`fold`・読み取りができる。
- **トレイトでの利用:** `FoldExt + LookupExt` などを要求するジェネリックな関数に渡せる。自由関数 `collection::fold` がメソッドと一致する。トレイトを `use` しなくても固有メソッドで呼べる。
- **更新系がないこと:** `a[i] = x`、`a.set(i, x)` が `compile_fail` になることを、通る通常例と対にして `cargo test --doc` で確かめる。`a.set` の例では `use competition::SetExt;` を書き、トレイトを読み込んでいないことが失敗の理由にならないようにする。
- **整数の境界:** `Additive<i64>` で累積値が `i64::MAX` に達する入力が正しく扱える。すべての $P_k$ が範囲内のまま、区間の値が `i64::MIN` や `i64::MAX` になる入力（例: $P_s = 1$、 $P_e = $ `i64::MIN + 1`）が正しく扱える。 $P_k$ が `i64::MIN` になる入力は契約の範囲外なので、乱択の範囲から除く。
- **`from_unsigned`:** 各符号なし型（`u8`〜`u128`・`usize`）で、`new` と `map` で書いた場合と一致する。要素が $2^{b-1} - 1$ なら構築でき、 $2^{b-1}$ ならパニックする。要素は収まるが累積値だけが変換先を超える入力は契約の範囲外なので、`cfg(debug_assertions)` で `overflow-checks` が有効な既定の debug ビルドに限り、パニックすることを参考として確かめる（release ビルドでは検査しない）。

## 検証の方法と結果

```bash
# Rust
cargo test --test prefix_sums --test static_prefix_sums
cargo test --release --test problems prefix_sums:: -- --test-threads=1 --nocapture
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test --release --test library_checker -- --ignored --exact static_range_sum --nocapture

# Nim
nim r --hints:off nim/tests/run.nim test_prefix_sums
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems nim r --hints:off nim/tests/library_checker.nim static_range_sum
```

公式ケースの用意は[Library Checker で検証する](../../tools/library-checker.md)に従う。[展開処理](../../../tests/support/expand.rs)に `&["prefix_sums"]` を渡すと、`index_or_minus_one`・`algebra`・`collection` と、それらが使う `prime_field`・`binary_power`・`monoid`・`chmin_chmax` を補う。

各問のサンプルに加え、固定シードの乱択 42 件（各 50 照会）と、上限の $N = Q = 500000$ の 1 件を検証する。上限では $l = 0, \ldots, N-1$ について区間 $[l, N)$ を順に照会し、全出力を比較する。

- [一次関数の区間合成](../../../examples/prefix_sums_composite.rs)の乱択では、各関数を入力順に整数の剰余演算で直接適用する。上限では $f_i(x) = 2x + 1 - i$ とし、照会ごとに $x = l + 1$ を与える。 $f_i(i + d) = i + 1 + 2d$ なので、答えは $N + 2^{N-l}$ を 998244353 で割った余りになる。期待値は 2 のべきの表から求める。
- [文字の出現回数](../../../examples/prefix_sums_count.rs)の乱択では部分文字列に含まれる `a` を数える。上限では `abc` を繰り返して長さ $N$ に切り、先頭 $k$ 文字の `a` の個数 $\lceil k/3 \rceil$ の差で照合する。

### Rust 版の計測結果

Debian GNU/Linux 13（x86_64）、AMD EPYC 9V74（3 論理 CPU、割り当て上限 2 コア相当）、メモリ上限 8 GiB、rustc 1.100.1 で確認した。提出形はテスト側のプロファイルにかかわらず `rustc --edition=2024 -O` でビルドした。[計測区間](../../../tests/support/run.rs)は起動直後から終了確認までで、入出力を含み、入力生成・コンパイル・出力照合を除く。終了確認の間隔は最大約 5 ms で、表の値は ms 単位に丸めた。

| 提出例 | 入力 | release | debug |
|---|---|---:|---:|
| `static_range_sum`（既存の関数） | 公式 11 件の最長 | 91 ms | — |
| `static_range_sum_unsigned`（`from_unsigned`） | 公式 11 件の最長 | 97 ms | — |
| `prefix_sums_composite` | 50 万要素・50 万照会 | 102 ms | 92 ms |
| `prefix_sums_count` | 50 万文字・50 万照会 | 41 ms | 41 ms |

公式ケースは両提出例とも全件成功し、最長はどちらも `max_random_00`（50 万要素・50 万照会）だった。自作例は両プロファイルでサンプル計 7 件、乱択計 84 件、上限計 2 件の全出力が一致した。性能判定は release で 1 ケース 5 秒以内とし、自作例の debug では停止検知の上限を 15 秒とした。

### Nim 版の計測結果

長さと照会数が 50 万の一次関数の合成では、構築 7 ミリ秒・照会 150 ミリ秒前後（Rust 版は 8・130）だった。提出例全体の CPU 時間は Rust 版の 1.3〜2.2 倍で、差の大半は入出力である（2026-12-23、Linux、GCC 15、`-d:release`、他の処理と並行）。
