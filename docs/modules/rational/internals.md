# 有理数

仕様は #59 で決め、`Rational<T>` を #70、`LazyRational<T>` と相互の型変換を #71 で実装した。

分子・分母を整数で持つ有理数を、四則と大小比較ができる型として提供する。次の二つの型を用意し、相互に変換できるようにする。

| 型 | 表現 | 四則 | 比較 | 向く用途 |
|---|---|---|---|---|
| `Rational<T>` | 常に既約・分母が正 | `O(log)`（`gcd` を使う） | `O(log)`、桁あふれしない | 和を重ねる計算、`HashSet`・`HashMap` のキー、既約分数の出力 |
| `LazyRational<T>` | 分母が正。約分は明示したときだけ | `O(1)` | `O(1)`（交差積） | 入力から作った比のソート・比較 |

## 擬似 `solve`

```rust
type Q = Rational<i64>;
type L = LazyRational<i64>;

// 例 1: Σ 1/a_i を既約分数で出力する（a_i ≤ 40 なので、分母 lcm(a_i) ≤ lcm(1..40) ≈ 5.3·10^15 が i64 に収まる）
let s: Q = a.iter().map(|&x| Q::new(1, x)).sum();
println!("{} {}", s.numer(), s.denom());

// 例 2: 原点を通る直線（x ≠ 0 の点を通るもの）の向きの種類数
let slopes: HashSet<Q> = pts.iter().map(|&(x, y)| Q::new(y, x)).collect();
let kinds = slopes.len();

// 例 3: 比 v_i / w_i の大きい順に貪欲に取る（v, w ≤ 10^9）
items.sort_by_key(|&(v, w)| Reverse(L::new(v, w)));

// 例 4: 比較は O(1) で行い、最後に一度だけ約分して出力する
let best = items.iter().map(|&(v, w)| L::new(v, w)).max().unwrap();
let best = Q::from(best);
println!("{}", best);
```

## 抽象版のインターフェース

`T` は符号付きのプリミティブ整数型（`i8`〜`i128`・`isize`）とする。境界は [整数の補助](../integer/README.md) の `Integer` に `Neg` を加えたもので、符号なし整数は `Neg` を持たないので対象外。`Copy` を要求するので、多倍長整数（#60）も対象外。

### `Rational<T>`

```rust
/// 既約で分母が正の形に、常に正規化した有理数。0 は 0/1。
pub struct Rational<T> { /* num: T, den: T */ }

impl<T: Integer + Neg<Output = T>> Rational<T> {
    /// num / den を既約にして作る。den == 0 で panic。
    pub fn new(num: T, den: T) -> Self;
    /// den == 0 なら None。
    pub fn checked_new(num: T, den: T) -> Option<Self>;
    /// n / 1。
    pub fn from_integer(n: T) -> Self;
    /// 既約の分子。
    pub fn numer(self) -> T;
    /// 既約の分母。常に正。
    pub fn denom(self) -> T;
    /// ⌊self⌋。
    pub fn floor(self) -> T;
    /// ⌈self⌉。
    pub fn ceil(self) -> T;
    /// 逆数。0 で panic。
    pub fn recip(self) -> Self;
    /// 絶対値。
    pub fn abs(self) -> Self;
}
```

実装するトレイト:

- `Add`・`Sub`・`Mul`・`Div`（右辺が `Rational<T>` のときと `T` のとき）、`Neg`、各複合代入。
- `Clone`・`Copy`（`T: Copy` なので derive する）。
- `PartialEq`・`Eq`・`Hash`（表現が一意なので、フィールドの比較で値の比較になる。derive する）、`Ord`・`PartialOrd`（`partial_cmp` は `Some(self.cmp(other))`）。
- `Display`・`Debug`（どちらも `"n/d"`。整数でも `"n/1"`）、`Default`（0/1。derive すると 0/0 になるので手で実装する）。
- `Sum`・`Product`（空なら 0・1）。値の `Sum<Self>` と参照の `Sum<&'a Self>`（`Product` も同じ）を実装し、`a.iter().sum()` とも書けるようにする。
- `From<T>`、`From<LazyRational<T>>`。
- `Zero`・`One`。これで `Additive<Rational<T>>`（`Group` にもなる）と `Multiplicative<Rational<T>>` が使える。`Bounded` は実装しないので、`Min`・`Max` のモノイドは使えない。

### `LazyRational<T>`

```rust
/// 分母が正の有理数。約分は reduce と Rational への変換のときだけ行う。
pub struct LazyRational<T> { /* num: T, den: T */ }

impl<T: Integer + Neg<Output = T>> LazyRational<T> {
    /// num / den を、分母が正になるよう符号だけ直して作る（約分しない）。den == 0 で panic。
    pub fn new(num: T, den: T) -> Self;
    /// den == 0 なら None。
    pub fn checked_new(num: T, den: T) -> Option<Self>;
    /// n / 1。
    pub fn from_integer(n: T) -> Self;
    /// 分子。既約とは限らない。
    pub fn numer(self) -> T;
    /// 分母。常に正だが、既約とは限らない。
    pub fn denom(self) -> T;
    /// ⌊self⌋。
    pub fn floor(self) -> T;
    /// ⌈self⌉。
    pub fn ceil(self) -> T;
    /// 逆数。0 で panic。
    pub fn recip(self) -> Self;
    /// 絶対値。
    pub fn abs(self) -> Self;
    /// 既約にした値を返す。分母は正のまま。
    pub fn reduce(self) -> Self;
}
```

実装するトレイト:

- `Add`・`Sub`・`Mul`・`Div`（右辺が `LazyRational<T>` のときと `T` のとき）、`Neg`、各複合代入。
- `Clone`・`Copy`（`T: Copy` なので derive する）。
- `PartialEq`・`Eq`、`Ord`・`PartialOrd`（交差積で比べる。`2/4 == 1/2`。フィールドの比較になる derive はしない。`partial_cmp` は `Some(self.cmp(other))`）。
- `Hash` は**実装しない**。約分していない値は同じ数でも表現が違うので、`Eq` と矛盾しない `Hash` を `O(1)` では作れない。キーにするときは `Rational<T>` に変換する。
- `Display`・`Debug`（どちらも保持している `"n/d"`。約分しない）、`Default`（0/1。手で実装する）。
- `Sum`・`Product`（空なら 0/1・1/1）。`Rational` と同じく、値と参照の両方を実装する。
- `From<T>`、`From<Rational<T>>`。
- `Zero`・`One`（`Additive`・`Multiplicative` で使える。法則は `Eq` の意味で成り立つ）。

### 相互の型変換

| 変換 | 計算量 | 結果 |
|---|---|---|
| `LazyRational::from(r: Rational<T>)` | `O(1)` | 既約のまま |
| `Rational::from(l: LazyRational<T>)` | `O(log min(\|num\|, den))` | 既約にする。`l.reduce()` と同じ分子・分母 |

`Into` もあるので、型が推論できる場所では `.into()` でもよい。二つの型で同じ値を比べるときは、どちらかに変換してから比べる（型をまたぐ `PartialEq`・`PartialOrd` は実装しない）。

## 契約

### 共通

- **不変条件:** 分母は正。分子・分母は `T::MIN` にならない。
- **型の最小値:** `new` などに `T::MIN` を渡さない（`gcd` と同じく、絶対値が表せないので契約外。挙動は定めない）。演算の結果の分子・分母が `T::MIN` になる入力も契約外とする。`T::MIN + 1` は範囲内。
- **分母 0:** `new`・`/`（右辺が 0）・`recip`（0 の逆数）は release ビルドでも panic する。`checked_new` は `None` を返す。`±∞` は表さない。垂直の向きを扱うときは、提出側で分けるか、偏角ソート（#61）を使う。
- **桁あふれ:** 下に書く条件を満たさない場合の挙動は、`T` の演算に従う（debug は panic、release は wrap）。
- **`floor`・`ceil`:** `floor_div(num, den)`・`ceil_div(num, den)` と同じ値を返す。`O(1)`。

### `Rational<T>`

- **正規化:** 生成と各演算の後に、`gcd` で約分して分母を正にする。0 は 0/1。
- **乗除算:** 先に交差して約分する。$g_1 = \gcd(a, d)$、$g_2 = \gcd(c, b)$ として
  $$\frac{a}{b}\cdot\frac{c}{d} = \frac{(a/g_1)(c/g_2)}{(b/g_2)(d/g_1)}$$
  この右辺はすでに既約なので、**結果の分子・分母が `T` に収まれば、途中でも桁あふれしない**。除算は逆数との乗算として扱い、符号を分母から分子へ移す。
- **加減算:** Knuth の方法を使う。$g = \gcd(b, d)$、$t = a\,(d/g) + c\,(b/g)$、$g' = \gcd(t, g)$ として
  $$\frac{a}{b} + \frac{c}{d} = \frac{t/g'}{(b/g)\,(d/g')}$$
  この右辺は既約である。途中の値 $a\,(d/g)$・$c\,(b/g)$・$t$ と、結果の分母 $(b/g)\,(d/g')$ が `T` に収まることを条件とする（$g' \mid g \mid d$ なので $d/g'$ は整数）。$t$ は結果の分子の $g'$ 倍である。$a\,(d/g)$・$c\,(b/g)$ は、打ち消し合うと結果よりずっと大きくなりうる（例: $\frac{10^{18}}{1} + \frac{1 - 10^{18}}{1} = 1$）。
- **右辺が `T` のとき:** $\frac{a}{b} \pm n = \frac{a \pm n b}{b}$ は既約のままなので、`gcd` を使わない。$n b$ と $a \pm n b$ が `T` に収まることを条件とする。乗除算は `Rational::from_integer(n)` との演算と同じ値を返し、条件も同じ（結果が収まれば途中でもあふれない）。
- **比較:** 連分数展開で比べ、**どの値でも桁あふれしない**。整数部 $\lfloor a/b \rfloor$・$\lfloor c/d \rfloor$ を比べて異なれば、その順序で決まる。整数部と余り $r_1 \in [0, b)$・$r_2 \in [0, d)$ は `/`・`%` で求める。Rust の `%` は被除数と同じ符号を返すので、`r = a % b` が負なら整数部から 1 を引き、`r + b` を余りとする（$b > 0$ なので桁あふれしない。整数部は `floor_div(a, b)` と同じ値になる）。`a - q * b` は `q * b` が桁あふれしうるので使わない。どちらかが 0 なら、それで決まる。どちらも正なら、$b/r_1$ と $d/r_2$ を比べた結果の逆を返す。反復回数は互除法と同じく `O(log min(b, d))`。

### `LazyRational<T>`

- **正規化:** 分母の符号だけを常に直す（`new`、負の値での除算、`recip`）。約分は `reduce` と `Rational` への変換のときだけ行う。
- **四則:** 公式どおりに `O(1)` で計算する。
  $$\frac{a}{b} \pm \frac{c}{d} = \frac{a d \pm c b}{b d},\qquad \frac{a}{b}\cdot\frac{c}{d} = \frac{a c}{b d},\qquad \frac{a}{b} \div \frac{c}{d} = \frac{a d}{b c}$$
  右辺が `T` のときは $\frac{a}{b} \pm n = \frac{a \pm n b}{b}$、$\frac{a}{b} \cdot n = \frac{a n}{b}$、$\frac{a}{b} \div n = \frac{a}{b n}$（$n < 0$ なら符号を直す）とする。
  途中の値と結果の分子・分母が `T` に収まることを条件とする。約分した結果が収まっても、途中で桁あふれすることがある。演算を重ねると分母が積で増える（$k$ 個の和では最大で各分母の積）ので、必要なら途中で `reduce` するか、`Rational` を使う。`Sum`・`Product` も同じ。
- **比較（`Eq`・`Ord`）:** $a d$ と $c b$ を比べる（分母が正なので場合分けは不要）。$|a|\,d$ と $|c|\,b$ が `T` に収まれば、正しい結果を返す。入力の分子・分母の絶対値が $10^9$ 以下なら `i64`、$10^{18}$ 以下なら `i128` で足りる。
- **`reduce`:** 分子・分母を `gcd` で割る。`O(log min(|num|, den))`。

## 正しさと計算量

`Rational` の表現が一意であること: 既約で分母が正の分数は、値ごとにただ一つである。どの演算の後もこの形に正規化するので、フィールドの比較が値の比較と一致し、`Hash` を derive できる。

乗算で交差約分した右辺が既約であること: $\gcd(a, b) = \gcd(c, d) = 1$ と $g_1$・$g_2$ の取り方から、$a/g_1$ と $d/g_1$、$c/g_2$ と $b/g_2$ は互いに素。さらに $a$ と $b$、$c$ と $d$ も互いに素なので、分子の素因数は分母に現れない。

加算の右辺が既約であること（Knuth, TAOCP 4.5.1）: $b = g b'$、$d = g d'$ とおくと $\gcd(b', d') = 1$ で、分母は $b' d' (g/g')$ になる。

- $\gcd(t, b') = \gcd(a d', b') = 1$（$a$ と $b'$、$d'$ と $b'$ がそれぞれ互いに素）。同様に $\gcd(t, d') = 1$。
- $g' = \gcd(t, g)$ なので $\gcd(t/g', g/g') = 1$。

よって $t/g'$ は $b'$・$d'$・$g/g'$ のどれとも互いに素で、その積である分母とも互いに素になる。

連分数による比較の正しさ: $x = q + r_1/b$、$y = q + r_2/d$ と整数部が等しいとき、$x < y \iff r_1/b < r_2/d \iff b/r_1 > d/r_2$（どちらも正）。各段階の $(b, r_1)$・$(d, r_2)$ は互除法の 1 ステップなので、`O(log min(b, d))` 回で余りが 0 になって止まる。値は単調に小さくなるので、桁あふれしない。

| 操作 | `Rational` | `LazyRational` |
|---|---|---|
| 生成 | `O(log)` | `O(1)` |
| 四則 | `O(log)`（`gcd` を 2 回） | `O(1)` |
| 右辺が `T` の加減算 | `O(1)` | `O(1)` |
| 比較 | `O(log min(b, d))` | `O(1)` |
| `floor`・`ceil`・`abs`・`Neg` | `O(1)` | `O(1)` |

相互の型変換は、`Rational` → `LazyRational` が `O(1)`、`LazyRational` → `Rational` が `O(log)`（[相互の型変換](#相互の型変換)）。

`n` 個のソートは、`Rational` で `O(n log n · log V)`、`LazyRational` で `O(n log n)`（`V` は分母の最大値）。

## 提出例の比較

ヘルパーを足すかどうかを、抽象版だけで書いた `solve` と、型を使わずに書いた `solve` で比べる。

```rust
// 例 1: Σ 1/a_i（a_i ≤ 40。分母は lcm(1..40) ≈ 5.3·10^15 以下で、途中の値も i64 に収まる）
// 型を使わない場合
let (mut p, mut q) = (0i64, 1i64);
for &x in &a {
    p = p * x + q;
    q *= x;
    let g = gcd(p, q);
    p /= g;
    q /= g;
}
// 抽象版
let s: Q = a.iter().map(|&x| Q::new(1, x)).sum();

// 例 2: 向きの種類数
// 型を使わない場合（符号の正規化を忘れやすい）
let slopes: HashSet<(i64, i64)> = pts.iter().map(|&(x, y)| {
    let g = gcd(x, y);
    let (x, y) = (x / g, y / g);
    if x < 0 { (-x, -y) } else { (x, y) }
}).collect();
// 抽象版
let slopes: HashSet<Q> = pts.iter().map(|&(x, y)| Q::new(y, x)).collect();

// 例 3: 比の降順ソート（v, w ≤ 10^9）
// 型を使わない場合（交差積の向きと型を書き間違えやすい）
items.sort_by(|&(v1, w1), &(v2, w2)| (v2 * w1).cmp(&(v1 * w2)));
// 抽象版
items.sort_by_key(|&(v, w)| Reverse(L::new(v, w)));
```

- 抽象版は、約分の忘れ・分母の符号の正規化・交差積の向きという書き間違えやすい箇所をなくす。これが型を採る理由である。
- 抽象版だけで、`Q::new(n, d)` と `From<T>`・右辺が `T` の演算（`r + 1`。`T` が具体的な型なので、リテラルの型も推論される）で十分短い。自由関数の `frac(n, d)` や、変換用の `to_rational()`・`to_lazy()` を足しても、書く量は `Q::new`・`Q::from` とほとんど変わらない。

以上より、**ヘルパーは設けない**（§2 の基準のどれも満たさない）。型の別名（`type Q = Rational<i64>;`）は提出側で定義する。

## 実装上の依存

[整数の補助](../integer/README.md) の `Integer`・`gcd`・`floor_div`・`ceil_div`、[代数構造](../algebra/README.md) の `Zero`・`Additive`、[モノイド](../monoid/README.md) の `One`・`Multiplicative` を使う。いずれも実装済み。

## 検証条件

Library Checker に対応する問題はないため、問題 ID はない。愚直解（`i128` に広げた交差積と、定義どおりの約分）と比べる。小さい値（$|num| \le 30$、$1 \le |den| \le 30$）は全組み合わせを試し、`i64` の広い範囲は乱択で試す。乱択はシードを固定し、失敗した入力を出力する。

### 共通（両方の型に適用する）

- **分母が負:** `new(1, -2)` が `new(-1, 2)` と等しく、`denom()` が正であること。
- **分子が 0:** `new(0, 5)`・`new(0, -3)` が `zero()` と等しいこと。`Rational` では `denom() == 1`。
- **分母 0:** `new(_, 0)`・`x / zero()`・`x / 0`・`zero().recip()` が release ビルドでも panic すること。`checked_new(_, 0)` は `None`。
- **型の最小値付近:** `i64::MIN + 1`・`i64::MAX` を分子・分母に含む値の生成・比較・`floor`・`ceil`・`abs`・`Neg`。
- **四則:** 愚直解と一致すること。右辺が `T` の演算が、`from_integer` との演算と一致すること。
- **`floor`・`ceil`:** 負の値・整数の値で `floor_div`・`ceil_div` と一致すること。
- **代数構造:** `Additive`・`Multiplicative` の単位元と逆元、`Sum`・`Product` の空入力が 0・1 になること。
- **`Ord` と `Eq` の整合:** `a.cmp(&b) == Equal` と `a == b` が一致すること。

### `Rational<T>`

- **約分で変わる値の等しさ:** `new(2, 4) == new(1, 2)`、`new(-6, -4) == new(3, 2)`、ハッシュ値も等しいこと。各演算の結果が既約で分母が正であること（`gcd(numer, denom) == 1`）。
- **大小比較での桁あふれ:** 交差積では `i64` からあふれる組み合わせを正しく比べること。例: $M = 2^{63} - 1$ として $\frac{M-1}{M}$ と $\frac{M-2}{M-1}$、$\frac{M}{M-1}$ と $\frac{M-1}{M-2}$、整数部の等しい大きな値どうし、負の値どうし。
- **乗算の上限:** 交差約分しなければ途中であふれ、結果は `i64` に収まる入力（例: $\frac{M}{2} \cdot \frac{2}{M}$）が正しく計算されること。結果が収まらない入力は debug で panic すること（`cfg(debug_assertions)` のときだけ検証）。
- **加減算の上限:** 素朴な $b d$ ではあふれ、Knuth の方法では収まる入力が正しく計算されること（例: $\frac{1}{M-1} + \frac{1}{M-1}$、$\frac{1}{M-1} - \frac{1}{M-1}$）。途中の値 $t$ があふれる入力は debug で panic すること（`cfg(debug_assertions)` のときだけ検証）。右辺が `T` の加減算で、$n b$ が収まる上限ちょうどの入力が正しく計算されること。
- **比較の計算量:** 隣り合う Fibonacci 数の比どうしで、反復回数が `1.45 · log₂(min(b, d)) + 2` 以下であること。反復 1 回は、整数部どうしを 1 度比べることとする。数え方（演算を数える型を使う、テスト用の内部関数で数えるなど）は実装 PR で決める。

### `LazyRational<T>`

- **約分していない等しい値:** `new(2, 4) == new(1, 2)`、`cmp` が `Equal` になること。`numer()`・`denom()` は約分されないこと（`new(2, 4).numer() == 2`）。
- **分母の符号:** 負の値による除算・`recip` の後も、`denom()` が正であること。
- **比較の上限:** 交差積がちょうど `i64::MAX` になる値で、比較が正しいこと。$|num|, den \le 10^9$ の乱択で、`Rational` の比較と一致すること。
- **`reduce`:** 結果が既約で、値が変わらないこと。

### 相互の型変換

- `Rational::from(l)` の分子・分母が `l.reduce()` と一致すること。
- `Rational::from(LazyRational::from(r)) == r`（往復で変わらない）。
- `LazyRational` で計算して `Rational` に変換した値と、`Rational` で計算した値が、桁あふれしない範囲で一致すること。

### 実装での検証

`Rational<T>` は [テスト](../../../tests/rational.rs) と [提出例](../../../examples/rational_fraction_sum.rs)、`LazyRational<T>` と相互の型変換は [テスト](../../../tests/lazy_rational.rs) と [提出例](../../../examples/lazy_rational_ratio_sort.rs) で確かめる。

- `Rational<T>` の小さい値: 生成・`floor`・`ceil`・`Neg`・`abs`・`recip` は、$|num| \le 30$・$1 \le |den| \le 30$ の分子・分母の組をすべて試す。二項演算と比較は、そこから作った値を重複なく並べ、その全組を試す（同じ値の別の表現は、生成のテストで既約の形にそろうことを確かめているため）。
- 比較の反復回数は、`%` を数える型 `Counted` で数える。1 回の反復で余りを 2 回求めるので、`%` の回数の半分を反復回数とする。比べる前の生成で呼ぶ `gcd` の `%` は数えない。
- `LazyRational<T>` の小さい値: 生成・`floor`・`ceil`・`Neg`・`abs`・`recip`・`reduce`・`Rational` への変換は、$|num| \le 30$・$1 \le |den| \le 30$ の組をすべて試す。二項演算と比較は、分母が正の組（生成で分母の符号がそろうことは別に確かめている）の全組を試し、結果の分子・分母が公式どおりであることと、値が `i128` の愚直解と等しいことを確かめる。
- 提出例は、`cargo run --example rational_fraction_sum`・`cargo run --example lazy_rational_ratio_sort` に入力を与えて確かめる。

### 実行時間

- `n = 2·10^5` 個の値のソートが、release ビルドで 1 秒以内に終わること。`Rational<i64>` は分子・分母の絶対値を $10^{18}$ 以下、`LazyRational<i64>` は $10^9$ 以下とする。入力の条件・ビルド設定・実行環境をテストに記録する。
