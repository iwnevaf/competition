# 出力の定型

`Yes`・`No`、「見つかった位置か `-1`」など、答えの出力でよく使う形に値を変換する。

**使い分け:** 判定の答えには `yes_no`、`Option` の答えには `to_signed_or_minus_one`・`orMinusOne` を使う。Rust で値を 1 行に出力するには、`println!("{x}")` のほかに `x.println()` も使える。複数の値を空白で区切る操作はない。Rust では `join`、Nim では `join(" ")`（`std/strutils`）を使う。

- ソース: [Rust（`yes_no`）](../../../src/yes_no.rs) · [Rust（`index_or_minus_one`）](../../../src/index_or_minus_one.rs) · [Rust（`display_line`）](../../../src/display_line.rs) · [Nim（`yes_no`）](../../../nim/src/competition/yes_no.nim) · [Nim（`index_or_minus_one`）](../../../nim/src/competition/index_or_minus_one.nim)
- 内部: [トレイト、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [昇順かどうかの判定](../../examples/yes_no_sorted.md) | `yes_no` |
| [条件を満たす最初の位置](../../examples/first_index_or_minus_one.md) | `to_signed_or_minus_one` |
| [値の位置の照会](../../examples/queries_or_minus_one.md) | `to_string_or_minus_one` |
| [さまざまな値の出力](../../examples/display_line_types.md) | `println`（Rust のみ） |

[BFS](../bfs/README.md)・[DFS](../dfs/README.md)・[Dijkstra 法](../dijkstra/README.md)・[グリッド](../grid/README.md)の例題でも、到達できないときの `-1` などの出力に使う。

```rust
use competition::{DisplayLine, IndexOrMinusOne, YesNo};

let a = [1, 3, 5];
assert_eq!(a.is_sorted().yes_no(), "Yes");
assert_eq!(a.iter().position(|&x| x >= 4).to_signed_or_minus_one(), 2);
assert_eq!(a.iter().position(|&x| x >= 6).to_signed_or_minus_one(), -1);
a.is_sorted().yes_no().println(); // 標準出力に Yes と改行を書く
```

```nim
import competition

let a = @[1, 3, 5]
doAssert (a[0] <= a[1]).yesNo == "Yes"
doAssert a.iter.position(x => x >= 4).orMinusOne == 2
doAssert a.iter.position(x => x >= 6).orMinusOne == -1
```

## 入力

真偽値 $b$ 、整数の `Option` である $x$ 、出力する値 $x$ のどれかを受け取る。計算量は、整数の `Option` を符号付き整数にする操作と `yes_no` が $O(1)$ 、文字列を作る操作と出力する操作が出力の長さに比例する。

## 判定の答え

真偽値 $b$ を受け取り、出力する文字列を返す。

| Rust（必要な `use`） | Nim | 返す値 |
|---|---|---|
| `b.yes_no()`（`YesNo`）・`yes_no(b)` | `b.yesNo` | $b$ が真なら `"Yes"`、偽なら `"No"` |

`YES`・`NO` など、ほかの綴りには対応していない。

```rust
pub fn yes_no(value: bool) -> &'static str;
```

```nim
proc yesNo*(value: bool): string
```

## 値か -1

整数の `Option` を受け取り、値がなければ $-1$ に置き換える。

| Rust（必要な `use`） | Nim | 返す値 |
|---|---|---|
| `x.to_signed_or_minus_one()`（`IndexOrMinusOne`）・`to_signed_or_minus_one(x)` | `x.orMinusOne` | 値 $i$ があれば $i$ 、なければ $-1$ 。型は、同じ幅の符号付き整数 |
| `x.to_string_or_minus_one()`（`IndexOrMinusOne`）・`to_string_or_minus_one(x)` | `$x.orMinusOne` | 上の値の 10 進表記 |

- **使える型:** Rust では符号なし整数（`usize`・`u64` など）の `Option`。符号付き整数の `Option` には、`x.unwrap_or(-1)` を使う。Nim では、すべての整数型の `Option`。`Natural` などの範囲型は、元の整数型で返す。
- **前提:** 値は、同じ幅の符号付き整数で表せる。表せなければ、Rust ではパニックし、Nim では `Defect` になる。
- 1 始まりの位置を答えるときは、先に `x.map(|i| i + 1)` で 1 を足す。

```rust
pub fn to_signed_or_minus_one<T: UnsignedToSigned>(value: Option<T>) -> T::Signed;
pub fn to_string_or_minus_one<T: UnsignedToSigned>(value: Option<T>) -> String;
```

```nim
proc orMinusOne*[T: SomeInteger | system.range](value: Option[T]): auto
```

## 1 行の出力（Rust）

`Display` を実装した値 $x$ （整数・浮動小数・文字列・`Fp` など）を、改行を付けて書き出す。

| Rust（必要な `use`） | すること | 戻り値 |
|---|---|---|
| `x.println()`（`DisplayLine`）・`println_display(&x)` | 標準出力に `{x}` と改行を書く。`println!("{x}")` と同じ | なし |
| `x.write_line(&mut w)`（`DisplayLine`）・`write_line(&mut w, &x)` | `w` に `{x}` と改行を書く。`writeln!(w, "{x}")` と同じ | `io::Result<()>` |

- `println` は 1 行ごとに送り出すので、行数が多いと遅い。そのときは、`BufWriter` を作って `write_line` か `writeln!` を使う。
- 標準出力に書けなかったとき、`println` は `println!` と同じくパニックする。`write_line` は `Err` を返す。
- `Vec` や `Option` には使えない。

```rust
pub fn println_display<T: Display + ?Sized>(value: &T);
pub fn write_line<W: Write, T: Display + ?Sized>(writer: &mut W, value: &T) -> io::Result<()>;
```

Nim では標準の `echo` と `stdout.writeLine` で足りるので、用意していない。`echo` は 1 行ごとに送り出すので遅く、行数が多い出力では `stdout.writeLine` を使う。インタラクティブ問題では `echo` を使う。
