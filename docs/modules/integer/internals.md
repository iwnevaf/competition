# 整数の補助の内部

[`gcd`・`lcm`・`floor_div`・`ceil_div`](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

```rust
/// 符号付き・符号なしのプリミティブ整数型を、同じ境界で受け取るための別名トレイト。
/// 条件を満たす型すべてに実装される（個別に実装する必要はない）。
pub trait Integer:
    Copy + Ord + Zero + One
    + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self>
    + Div<Output = Self> + Rem<Output = Self>
{}
impl<T> Integer for T where /* 上と同じ */ {}
```

自由関数が抽象版で、次の二つが薄いラッパー（ヘルパー）である。どちらも自由関数を呼ぶだけで、独自のロジックを持たない。

```rust
/// `a.gcd(b)`・`a.lcm(b)`・`a.floor_div(b)`・`a.ceil_div(b)`。`T: Integer` すべてに実装する。
pub trait IntegerExt: Integer {
    fn gcd(self, other: Self) -> Self;
    fn lcm(self, other: Self) -> Self;
    fn floor_div(self, other: Self) -> Self;
    fn ceil_div(self, other: Self) -> Self;
}

/// `values.iter().copied().gcd_all()`・`.lcm_all()`。イテレーターのチェーンの末尾に書ける。
pub trait IntegerIteratorExt: Iterator
where
    Self::Item: Integer,
{
    fn gcd_all(self) -> Self::Item;
    fn lcm_all(self) -> Self::Item;
}
```

メソッド名は標準ライブラリの整数型の名前と重ならないものにする。標準ライブラリには不安定版の `div_floor`、符号なしだけ安定の `div_ceil` があり、固有メソッドはトレイトのメソッドより優先されるため、同じ名前にすると型によって別の実装が呼ばれる。`gcd`・`lcm` は現時点（Rust 1.99.1）で標準ライブラリにない。将来追加された場合は、`unstable_name_collisions` の警告が出る可能性がある。

`Integer` は `Copy` を要求するため、多倍長整数は対象外（[#60](https://github.com/iwnevaf/competition/issues/60) で別に扱う）。`Fp<P>` は `Rem` を持たないので `Integer` にならない。

## Nim での対応

- `gcd` は `math.gcd` を再公開する。標準のものは、`gcd(x, 2)` のように符号なし整数と整数リテラルを渡すとコンパイルできないので、その形を受ける版を足す。
- `lcm`・`floorDiv`・`ceilDiv` は、組み込みの整数型すべてに定義する。標準の `lcm` は `lcm(0, 0)` がゼロ除算になり、負の値で負を返す。標準の `ceilDiv` は負の値を扱えない。標準の `floorDiv` は実行時検査が切られていて、ゼロ除算とオーバーフローが `Defect` にならない。
- `Natural` などの範囲型は、元の整数型として扱う。

## 正しさと計算量

`gcd` は、互除法 `(a, b) ← (b, a % b)` を `b == 0` まで繰り返す。どの段階でも `gcd(a, b)` が変わらず（`a % b = a − q·b` が `a` と `b` の公約数で割り切れるため）、最後の `a` が最大公約数になる。符号付きでは `%` の結果の符号が `a` に従うが、絶対値が小さくなる点は同じなので、最後に絶対値を取れば符号が正規化される。反復回数は、隣り合う Fibonacci 数のとき最大で、`O(log min(|a|, |b|))`。各反復で `%` を 1 回行う。

`lcm` は `gcd · lcm = |a · b|` を使う。`floor_div` は `q = a / b`、`r = a % b` として、`r ≠ 0` で `r` と `b` の符号が異なるときだけ `q` を 1 減らす（`/` は 0 方向へ丸めるため）。`ceil_div` はその反対に、符号が同じときだけ 1 増やす。どちらも `O(1)`。

`gcd_all`・`lcm_all` は要素数 `n` に対して `gcd`・`lcm` を `n` 回呼ぶ。`gcd_all` は累積値が単調に小さくなるので、全体で `O(n + log max)` で済む。

Nim 版の `gcd` は標準の実装（2 進法）で、`gcdAll` は累積値で割り切れる要素では `gcd` を呼ばない。

## 設計の判断

ヘルパーを決めたときの比較（Rust 版）を示す。

```rust
// 例 1: 配列全体の GCD と、周期の LCM（`a: Vec<u64>`）
let g = gcd_all(a.iter().copied());          // 抽象版
let g = a.iter().copied().gcd_all();          // ヘルパー
let l = lcm_all(b.iter().copied());
let l = b.iter().copied().lcm_all();

// 例 2: 負の座標を含む切り上げ除算（`x: i64`、`w: i64 > 0`）
let cells = ceil_div(x, w);                   // 抽象版
let cells = x.ceil_div(w);                    // ヘルパー（`(x + w - 1) / w` は x < 0 で誤る）

// 例 3: 分数の約分（`p`, `q: i64`）
let g = gcd(p, q);                            // 抽象版
let g = p.gcd(q);                             // ヘルパー
```

- 例 1 は、`gcd_all` のほうが `fold(0, |g, x| gcd(g, x))` の初期値（`0`）を書き間違えない。チェーンの末尾に書ける形は、`.copied()` の直後に補完で見つかるので、書く量が減る。
- 例 2 は、`(x + w - 1) / w` が負の `x` で誤るという書き間違えやすい箇所をなくす。これは抽象版でも同じだが、メソッド形は `x.` の補完から探せる。
- 例 3 は、抽象版と書く量がほぼ同じ。メソッド形は左から右に読める。

以上より、メソッド形とイテレーター形をヘルパーとして採用する（複数の例題で同じ書き方が繰り返される、書き間違えやすい箇所をなくす、の基準による）。拡張 Euclid と中国剰余定理は対象外で、必要になった時点で別の仕様 Issue にする。

## 検証条件

愚直解（定義どおりの探索）との比較に加え、小さい型は全組み合わせを試す。Library Checker に対応する問題はない。

- **`gcd`**: 両方 0、片方 0、片方が 1、等しい値、倍数どうし、互いに素、符号の混在（`i8`・`i16` で最小値を除く全組み合わせ、符号なしの `u8`・`u16` も全組み合わせ）。各型の最大値付近。
- **`lcm`**: どちらか 0、互いに素（積）、一方が他方の倍数、符号の混在、結果が型の最大値ちょうどになる値。結果が収まらない値は debug で panic すること（`cfg(debug_assertions)` のときだけ検証）。
- **`gcd_all`・`lcm_all`**: 空入力（0 と 1）、要素 1 個、0 を含む、要素の順序を入れ替えても同じ結果、イテレーター形が自由関数と同じ結果。
- **`floor_div`・`ceil_div`**: `i8` の全組み合わせ（`b ≠ 0`、`MIN / -1` を除く）を `i16` で計算した定義どおりの値と比べる。割り切れる場合と割り切れない場合、被除数が 0、`b == 1`・`-1`、符号なしで標準の `/`・`div_ceil` と一致、`b == 0` で panic、`MIN / -1` で panic（release ビルドでも）。
- **メソッド形**: 自由関数に委譲していること（同じ入力で同じ結果）。

計算量は、Rust 版で、隣り合う Fibonacci 数（`u64` で表せる最大のもの）の反復回数が $1.45 \log_2 \min(a, b) + 2$ 以下であることを確かめる。回数は、`%` を数える `Copy` な型で `Integer` を実装して数える。

上の検証条件のうち、Rust でパニックするとしたものは、Nim の符号付き整数ではビルドの設定によらず `Defect` になることを確かめる。符号なし整数の `lcm` は、結果が収まらなければ値が回る。

## 検証の方法と結果

提出形は[約分と切り上げ](../../examples/integer_gcd_ceil_div.md)で確かめる。

```bash
cargo test --test integer
nim r --hints:off nim/tests/run.nim test_integer
```

`i16`・`u16` の全組み合わせは合計約 86 億組になるため、Rust 版は `cargo test --release --test integer_exhaustive`、Nim 版は `nim/tests/integer_exhaustive.nim` で検証する。各行の期待値は、一方の数の約数を昇順にたどり、その倍数の欄を上書きして求める。
