# 入力の読み取り（Scanner）

空白と改行で区切られた入力を、先頭から 1 つずつ、指定した型で読む。

**使い分け:** 入力がすべて与えられる問題では、全体を読み切ってから渡す形で作る。インタラクティブ問題では、必要になったときに 1 行ずつ読む形で作る。値の読み方は同じ。空白を含む行を 1 行のまま読む操作はない。

- ソース: [Rust](../../../src/scanner.rs) · [Nim](../../../nim/src/competition/scanner.nim)
- 内部: [トレイト、正しさ、設計の判断、検証](internals.md)

| 例題 | 使う操作 |
|---|---|
| [A + B](../../examples/library_checker_aplusb.md) | `u64`・`nextInt` |
| [多数の A + B](../../examples/library_checker_many_aplusb.md) | 大きな入力 |
| [多数の A + B（128 ビット）](../../examples/library_checker_many_aplusb_128bit.md) | `i128`（Rust のみ） |
| [盤面への照会](../../examples/scanner_grid_query.md) | `vec`・`chars`・`usize1` |
| [整数の総和](../../examples/scanner_signed_sum.md) | `i64s`・`ints` |
| [数当て](../../examples/scanner_guess_number.md) | `interactive`・`string` |
| [整数の k 乗根](../../examples/library_checker_kth_root_integer.md) | `u64`・`u32`・`read(uint64)` |

ほかの[例題](../../examples/README.md)でも、入力の読み取りに使う。

```rust
use competition::Scanner;

// 提出コードでは Scanner::new(std::io::read_to_string(std::io::stdin()).unwrap())
let mut sc = Scanner::new("3 2\n1 -2 3\nabc\n");
let (n, k) = (sc.usize(), sc.usize1()); // usize1 は 1 を引く
assert_eq!((n, k), (3, 1));
assert_eq!(sc.i64s(n), [1, -2, 3]);
assert_eq!(sc.chars(), ['a', 'b', 'c']);
```

```nim
import competition

# 提出コードでは initScanner(stdin.readAll)
let sc = initScanner("3 2\n1 -2 3\nabc\n")
let (n, k) = (sc.nextInt, sc.nextInt1) # nextInt1 は 1 を引く
doAssert (n, k) == (3, 1)
doAssert sc.ints(n) == @[1, -2, 3]
doAssert sc.nextString == "abc"
```

## 状態

`sc` は、入力を空白で区切った**トークン**の列 $(t_0, t_1, \dots)$ と、読み取り位置 $i$ を持つ。はじめは $i = 0$ 。

- 空白は、スペース・タブ・改行（`\n`・`\r`）・改ページ（`\x0C`）とする。連続した空白や空行は 1 つの区切りとみなし、入力の先頭と末尾の空白は無視する。
- 値を 1 つ読む操作は、どれも $t_i$ を指定した型に直して返し、 $i$ を $1$ 増やす。行の区切りは意識しなくてよい。
- 読む操作は、書いた順に進む。`(sc.usize(), sc.usize())` のように 1 つの式に並べてもよい。
- **エラー:** トークンが残っていないときと、型に直せないとき（書式の誤り、整数の範囲外）は、Rust ではパニックし、Nim では `Defect` になる。型に直せないときのメッセージには、トークンと型名が出る。絶対値が大きすぎる浮動小数は、エラーにならずに無限大になる。
- 位置を戻す操作と、残りがあるかを調べる操作はない。

## 構築

| Rust | Nim | 読み方 |
|---|---|---|
| `Scanner::new(input)` | `initScanner(input)` | 文字列 `input` の全体から読む |
| `Scanner::from_reader(reader)` | `initScanner(file)` | トークンが必要になったときだけ、1 行ずつ読む |
| `Scanner::interactive()` | `interactiveScanner()` | 標準入力から、トークンが必要になったときだけ、1 行ずつ読む |

- 全体を読み切る提出コードでは、Rust は `Scanner::new(std::io::read_to_string(std::io::stdin()).unwrap())`、Nim は `initScanner(stdin.readAll)` と書く。
- `Scanner::interactive()` を使う間は、`std::io::stdin()` を直接読まない（入力待ちのまま止まる）。
- **インタラクティブ問題の出力:** 1 行ごとに送り出す必要がある。Rust の `println!` と Nim の `echo` は、行ごとに送り出す。Nim の `stdout.writeLine` は送り出さないので、使わない。

```rust
pub struct Scanner { /* 非公開 */ }
pub fn new(input: impl Into<String>) -> Self;
pub fn from_reader(reader: impl BufRead + 'static) -> Self;
pub fn interactive() -> Self;
```

```nim
type Scanner* = ref object
proc initScanner*(input: sink string): Scanner
proc initScanner*(file: File): Scanner
proc interactiveScanner*(): Scanner
```

## 1 つの値を読む

どれも、読むトークンと、その前の空白の長さに比例する時間がかかる。

| 読む値 | Rust | Nim |
|---|---|---|
| 整数 | `sc.usize()`・`sc.i64()`・`sc.u64()` など、整数型の名前のメソッド | `sc.nextInt`（`int`） |
| 1 始まりの番号を 0 始まりに直した値 | `sc.usize1()` | `sc.nextInt1` |
| 浮動小数 | `sc.f64()` | `sc.nextFloat` |
| 1 文字 | `sc.char()` | `sc.nextChar`（1 バイト） |
| 文字列 | `sc.string()` | `sc.nextString` |
| 文字の列 | `sc.chars()`（`Vec<char>`）・`sc.bytes()`（`Vec<u8>`） | `sc.chars`（`seq[char]`、1 バイトずつ） |
| 型 `T` の値 | `sc.read::<T>()`・`let x: T = sc.read();` | `sc.read(T)` |
| トークンそのもの | `sc.next_token()`（`&str`） | `sc.nextToken`（`string`） |

- `usize1`・`nextInt1` は、トークンの値 $v$ について $v - 1$ を返す。 $v \ge 1$ を前提とし、それ以外なら、Rust ではパニックし、Nim では `Defect` になる。
- 整数は 10 進で、先頭に `+` を付けられる。符号付きの型では `-` も付けられる。
- 1 つのトークンが 2 文字以上のとき、`char`・`nextChar` は失敗する。
- [`Fp`](../prime-field/README.md) も `sc.read::<Mint>()`・`sc.read(Mint)` で読める。

```rust
pub fn next_token(&mut self) -> &str;
pub fn read<T>(&mut self) -> T
where
    T: FromStr,
    T::Err: Debug;
pub fn usize1(&mut self) -> usize;
pub fn f64(&mut self) -> f64;
pub fn char(&mut self) -> char;
pub fn string(&mut self) -> String;
pub fn chars(&mut self) -> Vec<char>;
pub fn bytes(&mut self) -> Vec<u8>;
// ほかに i8・i16・i32・i64・i128・isize・u8・u16・u32・u64・u128・usize
```

```nim
proc nextToken*(sc: Scanner): string
proc read*[T](sc: Scanner; t: typedesc[T]): T
proc nextInt*(sc: Scanner): int
proc nextInt1*(sc: Scanner): int
proc nextFloat*(sc: Scanner): float
proc nextChar*(sc: Scanner): char
proc nextString*(sc: Scanner): string
proc chars*(sc: Scanner): seq[char]
```

## 複数の値を読む

| 読む値 | Rust | Nim |
|---|---|---|
| 整数を $n$ 個 | `sc.usizes(n)`・`sc.i64s(n)` など、整数型の名前に `s` を付けたメソッド | `sc.ints(n)` |
| `f` で $n$ 回読んだ値 | `sc.vec(n, f)` | `sc.readSeq(n, f)` |

- `f` は `sc` を受け取って値を 1 つ返す関数で、 $n$ 回、順に呼ぶ。結果を呼んだ順に並べて返す。 $n = 0$ なら何も読まない。Nim で $n$ が負なら `Defect` になる。
- 盤面は `sc.vec(h, Scanner::bytes)`・`sc.readSeq(h, s => s.nextString)`、組の列は `sc.vec(m, |sc| (sc.usize1(), sc.usize1()))`・`sc.readSeq(m, s => (s.nextInt1, s.nextInt1))` と書く。
- Rust の `u8s(n)` は、数値を $n$ 個読む。1 つのトークンをバイト列にするのは `bytes()` である。

```rust
pub fn vec<T>(&mut self, n: usize, f: impl FnMut(&mut Self) -> T) -> Vec<T>;
// ほかに i8s・i16s・i32s・i64s・i128s・isizes・u8s・u16s・u32s・u64s・u128s・usizes
```

```nim
proc ints*(sc: Scanner; n: int): seq[int]
template readSeq*(sc: Scanner; n: int; f: untyped): untyped
```

## 複合代入での注意（Rust）

組み込みの数値型の `+=` などでは、左右の両方で読むと、右辺が先に読まれる（`Fp` などの型では、左辺の添字が先になる）。`cnt[sc.usize1()] += sc.u64();` に入力 `2 5` を与えると、`5` を添字として読んでしまう。先に `let` で受ける。

```rust
let mut sc = competition::Scanner::new("2 5");
let mut cnt = [0; 3];
let (i, x) = (sc.usize1(), sc.u64());
cnt[i] += x;
assert_eq!(cnt, [0, 5, 0]);
```

Nim では左辺の添字が先に読まれるので、`cnt[sc.nextInt1] += sc.nextInt` と書ける。

## 読める型の追加

| | Rust | Nim |
|---|---|---|
| はじめから読める型 | `FromStr` を実装した型（組み込みの数値・`char`・`bool`・`String` など） | 組み込みの整数型とその範囲型（`Natural` など）、`float`・`float32`・`char`・`bool`・`string` |
| 独自の型 | `FromStr` を実装する。`Err` には `Debug` が要る | 失敗したときに `ValueError` を送出する `parse(T, s)` を定義する。`s` は `string` か `openArray[char]` |

```nim
proc parse*[T: SomeInteger](t: typedesc[T]; s: openArray[char]): T
proc parse*[T: SomeFloat](t: typedesc[T]; s: openArray[char]): T
proc parse*(t: typedesc[char]; s: openArray[char]): char
proc parse*(t: typedesc[bool]; s: openArray[char]): bool
proc parse*(t: typedesc[string]; s: openArray[char]): string
```
