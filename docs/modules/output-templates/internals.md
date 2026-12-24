# 出力の定型の内部

[出力の操作](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

```rust
pub trait YesNo {
    fn yes_no(self) -> &'static str;
}

pub trait UnsignedToSigned: Copy {
    type Signed: Display;
    fn to_signed(self) -> Self::Signed;
    fn minus_one() -> Self::Signed;
}

pub trait IndexOrMinusOne {
    type Signed;
    fn to_signed_or_minus_one(self) -> Self::Signed;
    fn to_string_or_minus_one(self) -> String;
}

pub trait DisplayLine: Display {
    fn println(&self);
    fn write_line<W: Write>(&self, writer: &mut W) -> io::Result<()>;
}
```

| トレイト | 実装する型 |
|---|---|
| `YesNo` | `bool` |
| `UnsignedToSigned` | `usize`・`u8`・`u16`・`u32`・`u64`・`u128`。`Signed` は、同じ幅の符号付き整数 |
| `IndexOrMinusOne` | `Option<T>`（`T: UnsignedToSigned`） |
| `DisplayLine` | `Display` を実装するすべての型（`str` など大きさの決まらない型を含む） |

自由関数に実装を置き、メソッドはそれを呼ぶ。

## Nim での対応

- `orMinusOne` は、符号付き整数ではそのままの値を返す。符号なし整数は同じ幅の符号付き整数にする。`Natural` などの範囲型は、元の整数型として扱う。
- `DisplayLine` は移植しない。100 万行をファイルに出力する時間は、`echo` が 254 ミリ秒、`stdout.writeLine` が 43 ミリ秒だった。クエリが多い問題の提出例では、`stdout.writeLine` か、`collect` してからの出力を使う。

## 設計の判断

標準入出力は提出コードで扱う方針なので、値を文字列や符号付き整数に直すだけにし、標準出力に書くのは `println` だけとする。

- `yes_no`: `match` や `if` 式を書く形は文字列の綴り（`Yes`・`YES`）の書き間違いが起こりうる。メソッド形は `.yes_no()` の補完で探せる。**採用**（書き間違えやすい箇所をなくす）。
- `to_signed_or_minus_one`: `match` 3 行が 1 式になり、`-1` の書き忘れもなくなる。[条件を満たす最初の位置](../../examples/first_index_or_minus_one.md)と[値の位置の照会](../../examples/queries_or_minus_one.md)で同じ形が出る。**採用**。
- `to_string_or_minus_one`: 文字列に連結する場面で使う。`to_signed_or_minus_one().to_string()` でも書けるが、同じ連結が繰り返されるので **採用**。
- `println`（Display のメソッド）: `println!("{}", x)` を値の後ろに連ねるメソッドチェーンにでき、どの例題でも使える。**採用**。
- `x.println()` はメソッド、`println!` はマクロで名前空間が別なので衝突しない。`Display` を実装する型が同名の固有メソッドを持つ場合は、固有メソッドが優先される。
- `YES`・`NO` などの綴りは、必要な問題が出たときに別の関数として追加する。
- 1 始まりの出力は `map(|i| i + 1)` と合成すれば書けるので、提供しない。

## 検証条件

### 共通

- `yes_no`: `true` と `false`。
- 値か $-1$ : 値がない場合、 $0$ 、 $1$ 、符号付き側の最大値を変換できる。符号なし側で「符号付き側の最大値 $+ 1$ 」と型の最大値は失敗する。戻り値の型は、同じ幅の符号付き整数になる。10 進表記でも同じ値になる。

### Rust

- メソッド形と自由関数が同じ結果になる。
- `to_signed_or_minus_one`: `usize`・`u8`・`u16`・`u32`・`u64`・`u128` の各型。戻り値の型は、型を指定した `let` で確かめる。
- `to_string_or_minus_one`: `None` → `"-1"`、`Some(0)` → `"0"`、各型の `Some(符号付き側の MAX)` の 10 進表記（`u128` は 39 桁近い値）。乱択で `to_signed_or_minus_one(x).to_string()` と一致すること。
- `write_line`: `Vec<u8>` に書いて、整数・負の数・`f64`・`char`・`str`・`String`・空文字列・日本語を含む文字列・独自 `Display` 型で、`format!("{}\n", x)` のバイト列と一致すること。呼び出しを 2 回続けると 2 行になること。書き込み失敗（常に `Err` を返す `Write`）を `Err` として返すこと。
- `println_display` / `println`: 標準出力は直接検証しにくいため、子プロセスとして自作例題を実行し、`println!("{}", x)` を使った版と標準出力が完全に一致することを確かめる（整数・文字列・`f64`・独自 `Display` 型）。メソッド形が `write_line` と同じ文字列を出力すること。
- `write_line`・`println_display` の結果は、`format!("{}", value)` に改行 1 文字（`\n`）を足したものと一致する。`value` が空文字列でも、改行だけを出力する。標準出力の書き込みに失敗した場合は、`println!` と同じく panic する。

### Nim

- `orMinusOne`: `uint`・`uint8`〜`uint64` と、`int`・`int8`〜`int64` の各型。符号付き整数では、負の値と最小値もそのまま返す。
- `Natural`・`Positive`・`range[1'u8 .. 200'u8]` などの範囲型では、元の整数型の幅になる。浮動小数の範囲型はコンパイルエラーになる。
- 乱択で、`position` の結果が標準の `find` と一致する。

## 検証の方法と結果

Library Checker に対応する問題はない。提出形は[例題](README.md)で確かめる。[提出形のテスト](../../../tests/problems/output_templates.rs)では、`display_line_types` が `println!("{}", x)` で作った参照出力とバイト列まで一致することを、複数の `n` で確かめる。残りの 3 問は、乱択（シード固定）で愚直な参照実装と照合する。

```bash
# Rust
cargo test --test output_templates
cargo test --test problems output_templates

# Nim
nim r --hints:off nim/tests/run.nim test_output_templates
```
