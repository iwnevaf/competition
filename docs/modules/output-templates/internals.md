# 出力テンプレート（Yes/No・-1 出力・Display の 1 行出力）

> #94 の仕様。#95 で実装済み。

アルゴリズムではなく、提出コードの `solve` の末尾で繰り返し書く出力の定型をまとめる。標準入出力は提出コードで扱う方針なので、ここの API は値を文字列や符号付き整数に直すだけにし、`println` を呼ぶのは [Display の 1 行出力](#display-の-1-行出力) だけとする。

## 提出例と使い分け

以下は入力の読み取りを略した擬似 `solve`。

### 判定問題（自作 yes_no_sorted）

数列 `a` が昇順に並んでいるかを `Yes` / `No` で答える。

```rust
// 抽象版（自由関数）
println!("{}", yes_no(a.windows(2).all(|w| w[0] <= w[1])));
// ヘルパー（メソッド形）
a.windows(2).all(|w| w[0] <= w[1]).yes_no().println();
// 使わない場合
println!("{}", if a.windows(2).all(|w| w[0] <= w[1]) { "Yes" } else { "No" });
```

### 最初の位置または -1（自作 first_index_or_minus_one）

数列 `a` で最初に `x` 以上になる添字を 0 始まりで出力し、なければ -1 を出力する。

```rust
// 使わない場合
match a.iter().position(|&v| v >= x) {
    Some(i) => println!("{i}"),
    None => println!("-1"),
}
// 抽象版
println!("{}", to_signed_or_minus_one(a.iter().position(|&v| v >= x)));
// ヘルパー（メソッド形）
a.iter().position(|&v| v >= x).to_signed_or_minus_one().println();
```

### 複数の答えを 1 行にそろえる（自作 queries_or_minus_one）

クエリごとに「見つかった位置または -1」を、空白区切りの 1 行で出力する。文字列を返す形が要る。

```rust
let line = queries.iter()
    .map(|&x| a.iter().position(|&v| v == x).to_string_or_minus_one())
    .collect::<Vec<_>>()
    .join(" ");
line.println();
```

### 判断

- `yes_no`: 3 つの書き方のうち、`if` 式を書く形は文字列の綴り（`Yes`・`YES`）の書き間違いが起こりうる。メソッド形は `.yes_no()` の補完で探せる。**採用**（書き間違えやすい箇所をなくす）。
- `to_signed_or_minus_one`: `match` 3 行が 1 式になり、`-1` の書き忘れもなくなる。2 問で同じ形が出る。**採用**。
- `to_string_or_minus_one`: 文字列に連結する場面で使う。`to_signed_or_minus_one().to_string()` でも書けるが、同じ連結が繰り返されるので **採用**。
- `println`（Display のメソッド）: `println!("{}", x)` を値の後ろに連ねるメソッドチェーンにでき、上の 3 例すべてで使う。**採用**。

自由関数を抽象版、メソッド形をヘルパーとする。どれも抽象版の呼び出しだけで実装する。

## 抽象版のインターフェース

```rust
// module yes_no
/// `true` なら `"Yes"`、`false` なら `"No"`。
pub fn yes_no(value: bool) -> &'static str;

// module index_or_minus_one
/// 符号なし整数と、同じ幅の符号付き整数の対応。
/// `usize`↔`isize`、`u8`↔`i8`、`u16`↔`i16`、`u32`↔`i32`、`u64`↔`i64`、`u128`↔`i128` に実装する。
pub trait UnsignedToSigned: Copy {
    type Signed: std::fmt::Display;
    /// 値を保ったまま符号付きにする。表せない値（`Signed::MAX` 超）は panic する。
    fn to_signed(self) -> Self::Signed;
    /// `Self::Signed` の `-1`。
    fn minus_one() -> Self::Signed;
}
/// `Some(i)` なら `i` を符号付きにした値、`None` なら `-1`。
/// `i` が符号付き側の最大値を超えるときは panic する（添字としては起こらない）。
pub fn to_signed_or_minus_one<T: UnsignedToSigned>(value: Option<T>) -> T::Signed;
/// `to_signed_or_minus_one(value)` の 10 進表記。`Some(3)` → `"3"`、`None` → `"-1"`。
pub fn to_string_or_minus_one<T: UnsignedToSigned>(value: Option<T>) -> String;

// module display_line
/// `value` を `Display` で整形して末尾に `\n` を付けて `writer` に書く。
/// `writeln!(writer, "{}", value)` と同じ結果になる。
pub fn write_line<W: std::io::Write, T: std::fmt::Display + ?Sized>(
    writer: &mut W,
    value: &T,
) -> std::io::Result<()>;
/// `println!("{}", value)` と同じ。標準出力に 1 行出力する。
pub fn println_display<T: std::fmt::Display + ?Sized>(value: &T);
```

`write_line` は検証と、バッファ付き出力（`BufWriter`）に書く提出コードのための抽象版で、`println_display` は標準出力へ書く版。

## ヘルパー（メソッド形）

```rust
/// `bool` に生やす。`x.yes_no()` は `yes_no(x)`。
pub trait YesNo { fn yes_no(self) -> &'static str; }
impl YesNo for bool {}

/// `Option<T>`（`T: UnsignedToSigned`、つまり `usize`・`u8`・`u16`・`u32`・`u64`・`u128`）に生やす。
/// `to_signed_or_minus_one(x)`・`to_string_or_minus_one(x)` と同じ。
pub trait IndexOrMinusOne {
    type Signed;
    fn to_signed_or_minus_one(self) -> Self::Signed;
    fn to_string_or_minus_one(self) -> String;
}
impl<T: UnsignedToSigned> IndexOrMinusOne for Option<T> {}

/// `Display` を実装するすべての型（`str` などサイズ不定の型を含む）に生やす。
/// `x.println()` は `println_display(&x)`、`x.write_line(w)` は `write_line(w, &x)`。
pub trait DisplayLine: std::fmt::Display {
    fn println(&self);
    fn write_line<W: std::io::Write>(&self, writer: &mut W) -> std::io::Result<()>;
}
impl<T: std::fmt::Display + ?Sized> DisplayLine for T {}
```

- `yes_no` は `Yes` / `No` の綴りに固定する。`YES` / `NO` など別の綴りは、必要な問題が出たときに別の関数として仕様 Issue で追加する。
- `Option<usize>` など符号なし整数の `Some(i)` を `i + 1` で出す 1 始まりの出力は、`map(|i| i + 1)` と合成すれば書けるので、今回は提供しない。
- `x.println()` はメソッド、`println!` はマクロで名前空間が別なので衝突しない。`Display` を実装する型が同名の固有メソッドを持つ場合は固有メソッドが優先される。
- `Vec` や `Option` など `Display` を持たない型には使えない。空白区切りなど複数要素の出力は対象外とする。
- 標準出力の書き込みに失敗（閉じたパイプなど）した場合は、`println!` と同じく panic する。

## 契約

- `yes_no`: 引数が `true` のとき完全一致で `"Yes"`、`false` のとき `"No"`。先頭のみ大文字。
- `to_signed_or_minus_one`: `None` は `-1`。`Some(i)` は `i` を同じ幅の符号付き整数にしたもの（`i = 0` は `0`）。戻り値の型は `usize`→`isize`、`u8`→`i8`、`u16`→`i16`、`u32`→`i32`、`u64`→`i64`、`u128`→`i128`。`i` が符号付き側の最大値を超えるときは panic（`debug` / `release` を問わない）。符号付き整数の `Option` は対象外とする。
- `to_string_or_minus_one`: `to_signed_or_minus_one` の結果を `to_string` したものと常に一致する。先頭に `+` や余分な空白は付けない。
- `write_line` / `println_display`: 整形の結果は `format!("{}", value)` に改行 1 文字（`\n`）を足したものと一致する。幅・精度などの指定は持たず、`value` 側の `Display` の実装に従う。`value` が空文字列でも改行だけを出力する。
- 計算量はいずれも出力の長さに比例する。

## 検証条件

Library Checker に対応する問題はない。

- `yes_no`: `true` / `false`。メソッド形が自由関数と同じ結果になること。
- `to_signed_or_minus_one`: `None`、`Some(0)`、`Some(1)`、各型（`usize`・`u8`・`u16`・`u32`・`u64`・`u128`）について、`Some(符号付き側の MAX)` が変換でき、`Some(MAX + 1)` と `Some(符号なし側の MAX)` が panic すること。戻り値の型が対応する符号付き型になること（型を指定した `let` で確かめる）。
- `to_string_or_minus_one`: `None` → `"-1"`、`Some(0)` → `"0"`、各型の `Some(符号付き側の MAX)` の 10 進表記（`u128` は 39 桁近い値）。乱択で `to_signed_or_minus_one(x).to_string()` と一致すること。
- `write_line`: `Vec<u8>` に書いて、整数・負の数・`f64`・`char`・`str`・`String`・空文字列・日本語を含む文字列・独自 `Display` 型で、`format!("{}\n", x)` のバイト列と一致すること。呼び出しを 2 回続けると 2 行になること。書き込み失敗（常に `Err` を返す `Write`）を `Err` として返すこと。
- `println_display` / `println`: 標準出力は直接検証しにくいため、子プロセスとして自作例題を実行し、`println!("{}", x)` を使った版と標準出力が完全に一致することを確かめる（整数・文字列・`f64`・独自 `Display` 型）。メソッド形が `write_line` と同じ文字列を出力すること。
- 提出形: 上の 3 つの擬似 `solve` を、標準入力の読み取りを含む形に直し、自作例題として次のサンプルで通ること。

入力は 1 行目に個数（と `x` や `q`）、続く行に数列とクエリを空白区切りで並べる。提出例は `examples/`、サンプルは `tests/problems/<問題 ID>/` に置く。

| 例題 | 入力 | 期待出力 | 確かめる境界 |
|---|---|---|---|
| yes_no_sorted | `3` / `1 2 2` | `Yes` | 同値を含む昇順 |
| yes_no_sorted | `3` / `1 3 2` | `No` | 昇順でない |
| yes_no_sorted | `1` / `5` | `Yes` | 要素 1 個 |
| yes_no_sorted | `4` / `3 3 3 3` | `Yes` | すべて同値 |
| yes_no_sorted | `3` / `3 2 1` | `No` | 降順 |
| yes_no_sorted | `3` / `-5 -5 0` | `Yes` | 負の値 |
| first_index_or_minus_one | `4 5` / `1 3 5 7` | `2` | 見つかる |
| first_index_or_minus_one | `3 10` / `1 3 5` | `-1` | 見つからない |
| first_index_or_minus_one | `3 0` / `1 3 5` | `0` | 先頭 |
| first_index_or_minus_one | `3 5` / `1 3 5` | `2` | 末尾 |
| first_index_or_minus_one | `1 1` / `1` | `0` | 要素 1 個 |
| queries_or_minus_one | `4 3` / `1 3 5 7` / `5 2 1` | `2 -1 0` | 見つかる・見つからない混在 |
| queries_or_minus_one | `2 2` / `4 4` / `4 4` | `0 0` | 重複は最初の添字 |
| queries_or_minus_one | `1 1` / `9` / `8` | `-1` | すべて見つからない |
| queries_or_minus_one | `3 1` / `1 2 3` / `3` | `2` | クエリ 1 個 |
| display_line_types | `7` | `7`・`1.75`・`n=7`・`x`・`日本語`・空行・`(7, -7)`（各 1 行） | 整数・`f64`・`String`・`char`・`str`・空文字列・独自 `Display` |
| display_line_types | `0` | `0`・`0`・`n=0`・`x`・`日本語`・空行・`(0, 0)` | 0 と整数に見える `f64` |
| display_line_types | `-3` | `-3`・`-0.75`・`n=-3`・`x`・`日本語`・空行・`(-3, 3)` | 負の値 |

`display_line_types` は、`println!("{}", x)` で作った参照出力とバイト列まで一致することを、複数の `n` で `tests/problems/output_templates.rs` が確かめる。乱択（シード固定）では、3 問を愚直な参照実装と照合する。

例題の書き方と検証の手順は [自作の例題で検証する](../../tools/self-made-problems.md) に従う。
