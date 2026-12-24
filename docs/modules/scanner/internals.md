# 入力の読み取り（Scanner）

> #121 の仕様。#122 で実装済み。

空白（スペース・タブ・改行）で区切られたトークンを、先頭から順に任意の型として読む。proconio は AtCoder では使えるが Codeforces では使えないため、自作する。

出力（`BufWriter` の flush、インタラクティブ問題での自動 flush）は [#123](https://github.com/iwnevaf/competition/issues/123) で扱う。

## 提出例と使い分け

### A + B（Library Checker `aplusb`）

```rust
// 抽象版
let mut sc = Scanner::new(input);
let (a, b): (u64, u64) = (sc.read(), sc.read());
// ヘルパー
let (a, b) = (sc.u64(), sc.u64());
// 使わない場合
let mut tokens = input.split_whitespace();
let a: u64 = tokens.next().unwrap().parse().unwrap();
let b: u64 = tokens.next().unwrap().parse().unwrap();
```

### 1 始まりの辺を持つグラフ

```rust
// 抽象版
let (n, m): (usize, usize) = (sc.read(), sc.read());
let g = Graph::undirected(n, (0..m).map(|_| (sc.read::<usize>() - 1, sc.read::<usize>() - 1)));
// ヘルパー
let (n, m) = (sc.usize(), sc.usize());
let g = Graph::undirected(n, (0..m).map(|_| (sc.usize1(), sc.usize1())));
```

### グリッドと数列（自作 `scanner_grid_query`・`scanner_signed_sum`）

```rust
// 抽象版
let h: usize = sc.read();
let grid = sc.vec(h, |sc| sc.next_token().chars().collect::<Vec<_>>());
let a = sc.vec(n, |sc| sc.read::<i64>());
// ヘルパー
let h = sc.usize();
let grid = sc.vec(h, Scanner::chars);
let a = sc.i64s(n);
```

### 種類で分岐するクエリ

```rust
for _ in 0..q {
    match sc.u8() {
        0 => {
            let (p, x) = (sc.usize(), sc.u64());
            ...
        }
        _ => {
            let (l, r) = (sc.usize(), sc.usize());
            ...
        }
    }
}
```

### 判断

- **型ごとのヘルパー（`usize()`・`i64()` など）:** `read::<usize>()` の型注釈がなくなり、`sc.` からの補完で選べる。上の例すべてで使う。**採用**。
- **`usize1()`:** `- 1` の書き忘れをなくす。1 始まりの頂点番号・添字で繰り返し使う。**採用**。
- **`chars()`・`bytes()`:** グリッドの読み取りで `.chars().collect::<Vec<_>>()` の定型がなくなり、`sc.vec(h, Scanner::chars)` と書ける。**採用**。
- **複数形（`usizes(n)`・`i64s(n)` など）:** `sc.vec(n, Scanner::i64)` より短い。補完で迷わないように、すべての整数型にそろえる。**採用**。
- **`input!` マクロ（proconio 形式）:** **作らない**（iwnevaf, 2026-12-20, [#121](https://github.com/iwnevaf/competition/issues/121)）。型ごとのヘルパーで足りること、マクロでは読んだ値を必ず変数に束縛する必要があり、`f(sc.usize())` や `grid[sc.usize1()][sc.usize1()]` のように読んだ値をその場で使えないことが理由。
- **自由関数:** 操作はどれも `Scanner` の読み取り位置を進めるもので、自由関数にしても `read(&mut sc)` と書く量が増えるだけなので提供しない。

複数の値は、タプル式で `(sc.usize(), sc.usize())` と読む。Rust ではタプル式・関数の引数・添字式の評価が左から右と決まっているので、入力の順に読まれる。

ただし、プリミティブ型の複合代入（`+=` など）は例外で、右辺を先に評価してから左辺の添字を評価する。`cnt[sc.usize1()] += sc.u64();` に入力 `2 5` を与えると、5 を添字、2 を値として読んでしまう。複合代入の両辺で読む場合は、先に `let` で束縛する。

```rust
// 誤り: 右辺の sc.u64() が先に読まれる
cnt[sc.usize1()] += sc.u64();
// 正しい
let (i, x) = (sc.usize1(), sc.u64());
cnt[i] += x;
```

## 抽象版のインターフェース

```rust
/// 空白区切りのトークンを先頭から順に読む。
pub struct Scanner { /* 非公開 */ }

impl Scanner {
    /// 入力全体を受け取る。提出コードでは main で標準入力を読み切って渡す。
    pub fn new(input: impl Into<String>) -> Self;
    /// `reader` から、トークンが必要になったときだけ 1 行ずつ読み足す。
    pub fn from_reader(reader: impl BufRead + 'static) -> Self;
    /// 標準入力を `from_reader` で読む。インタラクティブ問題で使う。
    pub fn interactive() -> Self;

    /// 次のトークンを返し、読み取り位置を進める。
    pub fn next_token(&mut self) -> &str;
    /// 次のトークンを `T` に変換する。`let x: T = sc.read();` でも `sc.read::<T>()` でも使える。
    pub fn read<T>(&mut self) -> T
    where
        T: FromStr,
        T::Err: Debug;
    /// `f` を `n` 回呼んだ結果を、呼んだ順に Vec にする。
    pub fn vec<T>(&mut self, n: usize, f: impl FnMut(&mut Self) -> T) -> Vec<T>;
}
```

`T::Err: Debug` は、panic のメッセージに変換の失敗理由を含めるために要る。標準ライブラリの数値・`char`・`String`・`bool` はすべて満たす。

## ヘルパーのシグネチャ

どれも抽象版の呼び出し 1 つで実装し、独自のロジックを持たない。

```rust
impl Scanner {
    // 単数形: self.read::<T>()
    pub fn i8(&mut self) -> i8;      pub fn u8(&mut self) -> u8;
    pub fn i16(&mut self) -> i16;    pub fn u16(&mut self) -> u16;
    pub fn i32(&mut self) -> i32;    pub fn u32(&mut self) -> u32;
    pub fn i64(&mut self) -> i64;    pub fn u64(&mut self) -> u64;
    pub fn i128(&mut self) -> i128;  pub fn u128(&mut self) -> u128;
    pub fn isize(&mut self) -> isize; pub fn usize(&mut self) -> usize;
    pub fn f64(&mut self) -> f64;
    pub fn char(&mut self) -> char;
    pub fn string(&mut self) -> String;

    /// 1 始まりの値を読んで 0 始まりにする。self.usize().checked_sub(1)、0 なら panic。
    pub fn usize1(&mut self) -> usize;
    /// 次のトークンを文字の列にする。self.next_token().chars().collect()
    pub fn chars(&mut self) -> Vec<char>;
    /// 次のトークンをバイト列にする。self.next_token().bytes().collect()
    pub fn bytes(&mut self) -> Vec<u8>;

    // 複数形: self.vec(n, Self::<単数形>)
    pub fn i8s(&mut self, n: usize) -> Vec<i8>;      pub fn u8s(&mut self, n: usize) -> Vec<u8>;
    pub fn i16s(&mut self, n: usize) -> Vec<i16>;    pub fn u16s(&mut self, n: usize) -> Vec<u16>;
    pub fn i32s(&mut self, n: usize) -> Vec<i32>;    pub fn u32s(&mut self, n: usize) -> Vec<u32>;
    pub fn i64s(&mut self, n: usize) -> Vec<i64>;    pub fn u64s(&mut self, n: usize) -> Vec<u64>;
    pub fn i128s(&mut self, n: usize) -> Vec<i128>;  pub fn u128s(&mut self, n: usize) -> Vec<u128>;
    pub fn isizes(&mut self, n: usize) -> Vec<isize>; pub fn usizes(&mut self, n: usize) -> Vec<usize>;
}
```

`u8s(n)` は数値 `n` 個を読む。1 つのトークンをバイト列にするのは `bytes()` である。

## `Fp` の `FromStr`

`let x: Mint = sc.read();` で読めるように、[`Fp`](../prime-field/README.md) に `FromStr` を実装する。

```rust
impl<const P: u32> FromStr for Fp<P> {
    type Err = ParseFpError;
}
/// `Fp` の文字列からの変換に失敗したことを表す。Debug と Display を実装する。
pub struct ParseFpError { /* 非公開 */ }
```

- 書式は、省略できる符号（`+` か `-`）と、1 文字以上の 10 進の数字の列。桁数に上限はなく、値を `P` で割った余りにする。負の値は `From<i64>` などと同じく、`P` を法として非負の代表元にする。
- 空文字列、符号だけ、数字以外の文字（空白を含む）を含む場合は `Err` を返す。

## 契約

### トークンの区切り

- 区切り文字は ASCII の空白（`str::split_ascii_whitespace` と同じ。スペース・`\t`・`\n`・`\x0C`・`\r`）。連続した区切り、先頭・末尾の区切り、空行は無視する。`\r\n` の改行も扱える。
- トークンは区切り文字を含まない 1 文字以上の文字列で、全角文字などの非 ASCII 文字もそのまま含む。
- 入力は UTF-8 とする（`new` は `String` を受け取るので常に満たす。`from_reader` で UTF-8 でない行を読んだ場合は panic する）。

### 読み取り

- `next_token` は、トークンが残っていなければ panic する。空の入力や空白だけの入力では最初の呼び出しで panic する。
- `read` は `T::from_str` に従う。変換に失敗したら、そのトークン・`T` の型名・`T::Err` を含むメッセージで panic する。整数の範囲外、符号なし整数への負の値、`char` への 2 文字以上のトークンは、どれも変換の失敗として panic する。
- `read` は、変換に失敗した場合もトークンを 1 つ消費する（panic するので、続けて読むことは想定しない）。
- `vec(n, f)` は、`f` を `n` 回、添字の順に呼ぶ。`n == 0` では `f` を呼ばず、トークンを消費しない。
- 読み取り位置を戻す操作や、残りのトークンがあるかを調べる操作は提供しない。

### 読み足し（`from_reader`・`interactive`）

- トークンが残っていないときだけ、`reader` から 1 行を読む。行にトークンがなければ（空行）、さらに次の行を読む。必要なトークンを含む行より先は読まない。
- 読んだ行に複数のトークンがあれば、残りは次の呼び出しで使う。
- `reader` が EOF に達してもトークンがなければ panic する。最後の行に改行がなくても読める。
- 読み取りの I/O エラーは panic する。
- `new` と読み足しの方式で、同じ内容の入力からは同じトークン列が得られる。
- `interactive` は標準入力のロックを `Scanner` が持ち続ける。その間に `io::stdin()` を直接読むとデッドロックするので、入力はすべて `Scanner` から読む。

### ヘルパー

- 単数形・複数形のヘルパーは、対応する抽象版と同じ値を返し、同じ条件で panic する。
- `usize1` は、0 を読んだら panic する。`usize::MAX` を読んだら `usize::MAX - 1` を返す。
- `chars` は Unicode のスカラー値ごとに、`bytes` はバイトごとに分ける。

## 考え方と実装の方針

- `Scanner` は入力を `&str` の借用ではなく `String` として持つ。`interactive` のように後から読み足す場合も、同じ型・同じメソッドで扱うためである。`new` で入力を 1 回コピーするが、入力の大きさに比例する 1 回の処理なので、読み取り全体の計算量は変わらない。
- 内部では、持っている文字列と読み取り位置を覚え、`next_token` のたびに区切り文字を読み飛ばして次のトークンを切り出す。トークンを返すときに新しい `String` を作らない。
- 読み足しの方式では、トークンが尽きたら文字列を空にしてから次の行を読む。
- 数値の変換は標準ライブラリの `str::parse` を使う。自前の高速な整数変換は、`many_aplusb` などで `str::parse` が遅いと計測で分かってから検討する。

## 計算量

入力の長さを `L` バイトとする。

| 操作 | 時間 | メモリ |
|---|---|---|
| `new` | `O(L)`（コピー） | `O(L)` |
| `next_token`・`read`・単数形のヘルパー | 読み飛ばす区切り文字とトークンの長さに比例 | `read` が作る値の分（`string`・`chars`・`bytes` はトークンの長さに比例） |
| `vec(n, f)`・複数形のヘルパー | `f` の `n` 回分 | Vec の `n` 要素分 |
| 読み足し | 読んだ行の長さに比例 | 現在の 1 行分 |

入力全体を通した時間は `O(L)` である。

## 自作の例題

[自作の例題の手順](../../tools/self-made-problems.md)に従う。

### `scanner_grid_query`

- **問題:** `H` 行 `W` 列のグリッドが与えられる。`Q` 個の 1 始まりの位置 `(r, c)` について、そのマスの文字を答える。
- **入力:** `H W`、続けて `H` 行の文字列（各 `W` 文字）、`Q`、続けて `Q` 個の `r c`。
- **出力:** クエリごとに 1 行で、マスの文字。
- **制約:** `1 <= H, W <= 2000`、マスの文字は `.` か `#`、`1 <= Q <= 2×10^5`、`1 <= r <= H`、`1 <= c <= W`。
- **提出例の `solve`:**

  ```rust
  let mut sc = Scanner::new(input);
  let h = sc.usize();
  sc.usize(); // W は使わない
  let grid = sc.vec(h, Scanner::chars);
  let mut out = String::new();
  for _ in 0..sc.usize() {
      out.push(grid[sc.usize1()][sc.usize1()]);
      out.push('\n');
  }
  out
  ```

| 名前 | 入力 | 期待出力 | 確かめる境界 |
|---|---|---|---|
| `basic` | `2 3`<br>`.#.`<br>`##.`<br>`3`<br>`1 1`<br>`1 2`<br>`2 3` | `.`<br>`#`<br>`.` | 1 始まりの補正 |
| `one_cell` | `1 1`<br>`#`<br>`1`<br>`1 1` | `#` | 最小のグリッド |
| `corners` | `3 4`<br>`#...`<br>`....`<br>`...#`<br>`4`<br>`1 1`<br>`1 4`<br>`3 1`<br>`3 4` | `#`<br>`.`<br>`.`<br>`#` | 四隅、行と列の取り違え |
| `one_row` | `1 5`<br>`.#..#`<br>`2`<br>`1 2`<br>`1 5` | `#`<br>`#` | 1 行だけ |
| `one_column` | `4 1`<br>`.`<br>`#`<br>`.`<br>`#`<br>`2`<br>`4 1`<br>`1 1` | `#`<br>`.` | 1 列だけ |
| `repeated` | `1 2`<br>`#.`<br>`3`<br>`1 1`<br>`1 1`<br>`1 2` | `#`<br>`#`<br>`.` | 同じクエリの繰り返し |
| `crlf` | `basic` と同じ内容で、改行を `\r\n` にしたもの | `basic` と同じ | `\r\n` の改行 |
| `messy_whitespace` | `basic` と同じトークン列を、行頭・行末の空白、空行、タブ、1 行に複数のクエリを混ぜて並べたもの（末尾に改行なし） | `basic` と同じ | 区切りの揺れ |

`crlf` と `messy_whitespace` の入力は表に書ききれないため、`.in` ファイルを正とする。

### `scanner_signed_sum`

- **問題:** 符号付き 64 ビット整数 `N` 個の総和を求める。
- **入力:** `N`、続けて `a_1 … a_N`。
- **出力:** 総和。
- **制約:** `1 <= N <= 2×10^5`、`a_i` は `i64` の範囲。総和は `i128` に収まる。
- **提出例の `solve`:**

  ```rust
  let mut sc = Scanner::new(input);
  let n = sc.usize();
  sc.i64s(n).into_iter().map(i128::from).sum::<i128>()
  ```

| 名前 | 入力 | 期待出力 | 確かめる境界 |
|---|---|---|---|
| `basic` | `3`<br>`1 -2 3` | `2` | 負の値 |
| `single` | `1`<br>`-5` | `-5` | N の下限 |
| `zero` | `2`<br>`0 -0` | `0` | `-0` |
| `plus_sign` | `2`<br>`+7 -3` | `4` | `+` の符号（`str::parse` が受け付ける） |
| `i64_bounds` | `2`<br>`9223372036854775807 -9223372036854775808` | `-1` | `i64` の両端 |
| `over_i64` | `10`<br>`1000000000000000000` を 10 個 | `10000000000000000000` | 総和が `i64` を超える |
| `under_i64` | `10`<br>`-1000000000000000000` を 10 個 | `-10000000000000000000` | 総和が `i64` を下回る |
| `multiline` | `3`<br>`1`<br>`\t2`<br>`3` | `6` | 値が複数行に分かれ、タブを含む |

### `scanner_guess_number`（インタラクティブ）

- **問題:** ジャッジが `1` 以上 `N` 以下の整数 `x` を隠し持つ。`? m`（`1 <= m <= N`）と質問すると、`x >= m` なら `>=`、そうでなければ `<` が返る。30 回以内の質問で `x` を当て、`! x` と答える。
- **入力:** 最初に `N` が与えられる。以降は質問ごとに応答が 1 行で与えられる。
- **出力:** 質問と答え。各行の末尾で flush する（`println!` は改行で flush される）。
- **制約:** `1 <= N <= 10^9`。
- **答えの確かめ方:** テスト内のジャッジが、質問の書式と範囲、質問が 30 回以内であること、答えが `x` に等しいことを確かめる。
- **提出例:**

  ```rust
  fn solve(sc: &mut Scanner) {
      let n = sc.u32();
      let x = last_true(1..n + 1, |m| {
          println!("? {m}");
          sc.string() == ">="
      })
      .unwrap();
      println!("! {x}");
  }

  fn main() {
      solve(&mut Scanner::interactive());
  }
  ```

| 名前 | `N` | `x` | 確かめる境界 |
|---|---|---|---|
| `one` | 1 | 1 | 範囲が 1 点（提出例は `? 1` を 1 回質問する） |
| `two_low` | 2 | 1 | 小さい範囲の下端 |
| `two_high` | 2 | 2 | 小さい範囲の上端 |
| `small_low` | 10 | 1 | 下端 |
| `small_high` | 10 | 10 | 上端 |
| `large_low` | `10^9` | 1 | 大きい範囲の下端 |
| `large_high` | `10^9` | `10^9` | 大きい範囲の上端、質問回数の上限 |
| `large_power` | `10^9` | `2^29` | 2 のべき |

インタラクティブ問題のサンプルは `.in`・`.out` の組ではなく、テスト内に `(N, x)` の表として持つ。テストは提出形のバイナリを起動し、標準入出力をパイプでつないでジャッジ役を務める。ジャッジは応答を書くたびに flush し、提出側が EOF を待たずに応答することを確かめる。

## 検証条件

### Library Checker

- [A + B](https://judge.yosupo.jp/problem/aplusb)（`aplusb`）: `examples/library_checker_aplusb.rs` を `Scanner` で書き直して通す。
- [Many A + B](https://judge.yosupo.jp/problem/many_aplusb)（`many_aplusb`）: `T <= 10^6`、`A, B <= 10^18` の公式ケースを 5 秒以内で通す。入力の読み取りの速さを確かめる。
- [Many A + B (128 bit)](https://judge.yosupo.jp/problem/many_aplusb_128bit)（`many_aplusb_128bit`）: `T <= 5×10^5`、`|A|, |B| <= 10^37` の公式ケースを `i128()` で通す。

### 固定ケース

- 空の入力・空白だけの入力で `next_token`・`read`・各ヘルパーが panic する。
- 区切り: 連続したスペース、タブ、`\r\n`、`\x0C`、先頭・末尾の空白、空行、末尾に改行がない入力。
- 全角文字を含むトークン（`あい` を `chars` で 2 要素、`bytes` で 6 要素）。`char` に `あ` を読める。
- すべての整数型で、`MIN`・`MAX` を読めて、`MIN - 1`・`MAX + 1` に当たる文字列で panic する。符号なし整数に `-1`・`-0` で panic（`str::parse` に従う）。`i128::MIN`・`u128::MAX` を含む。
- `f64` で `1.5`・`-0.5`・`1e9`・整数の書式 `3` を読める。
- `char` に 2 文字のトークンで panic。`string` は `String` をそのまま返す。
- `usize1` で `1` が 0、`0` で panic、`usize::MAX` が `usize::MAX - 1`。
- `read` を型注釈（`let x: u64 = sc.read();`）とターボフィッシュ（`sc.read::<u64>()`）の両方で呼べる。関数の引数の型から推論する呼び出し（`f(sc.read())`）も通る。
- panic のメッセージに、トークンと型名が含まれる。
- `vec(0, f)` が `f` を呼ばず、トークンを消費しない。`vec` が `f` を添字の順に呼ぶ。
- タプル式 `(sc.usize(), sc.usize())` が入力の順に読む。
- 上の複合代入の注意が正しいことを、`cnt[sc.usize1()] += sc.u64();` が右辺を先に読む固定ケースで確かめる（Rust の評価順が文書の記述どおりであることの確認）。
- 複数形のヘルパーが、`vec(n, Self::<単数形>)` と同じ結果を返す（各整数型、`n = 0` を含む）。
- 読み足しの方式:
  - 読んだ行を記録する `BufRead` を使い、1 行目のトークンだけを読む間は 2 行目を読まないこと、空行を飛ばすこと。
  - 1 行に複数のトークンがある場合、残りを次の呼び出しで使う。
  - EOF でトークンがなければ panic、最後の行に改行がなくても読める。
  - UTF-8 でない行で panic する。
- `Fp<998244353>` の `FromStr`: `0`、`998244352`、`998244353`（0）、`-1`（998244352）、`+5`、`-998244353`（0）、100 桁の数字の列（独立に計算した余りと比べる）、`Fp<2>` での `1` と `-1`。空文字列・`-`・`+`・`1a`・` 1`・`1.0` で `Err`。`sc.read::<Fp<998244353>>()` と `let x: Fp<998244353> = sc.read();` で読める。

### 乱択

- ランダムな整数（各整数型の全範囲）・文字列のトークン列を、ランダムな区切り（スペース・タブ・`\r\n`・空行の組み合わせ）でつないだ入力を作り、`new` と `from_reader` の両方で読んだ結果が元の列と一致することを確かめる。シードを固定し、失敗した入力を出力する。
- `Fp` の `FromStr` で、ランダムな符号付き整数の文字列（`i128` の範囲と、それを超える桁数）を、`From<i128>` や独立に書いた余りの計算と比べる。

### 大きな入力

release ビルドで次を確かめる。debug ビルドの上限は実装 PR で緩めに定め、実行環境とともに記録する。

- 契約テスト: `i64` の範囲の整数 `2×10^6` 個（約 40 MB）を `new` で読み、1 秒以内。
- `scanner_grid_query`: `H = W = 2000`、`Q = 2×10^5` を 2 秒以内（提出形）。
- `scanner_signed_sum`: `N = 2×10^5` で `a_i` がすべて `i64::MIN`、すべて `i64::MAX`、乱数の 3 通りを 2 秒以内（提出形）。

## 実装と計測結果

実装は [`src/scanner.rs`](../../../src/scanner.rs) と、`Fp` の `FromStr` は [`src/prime_field.rs`](../../../src/prime_field.rs)。提出形の例は [grid_query](../../../examples/scanner_grid_query.rs)・[signed_sum](../../../examples/scanner_signed_sum.rs)・[guess_number](../../../examples/scanner_guess_number.rs)・[aplusb](../../../examples/library_checker_aplusb.rs)・[many_aplusb](../../../examples/library_checker_many_aplusb.rs)・[many_aplusb_128bit](../../../examples/library_checker_many_aplusb_128bit.rs) にある。

契約は [`tests/scanner.rs`](../../../tests/scanner.rs)、自作の例題は [`tests/problems/scanner.rs`](../../../tests/problems/scanner.rs) で検証する。整数型ごとのヘルパーはマクロで定義し、doc コメントは型をまとめて書いている。

- `scanner_guess_number` のテストは、提出形のバイナリの標準入出力をパイプでつなぎ、テスト内のジャッジが応答する。ジャッジは答えを受け取るまで標準入力を閉じない。`Scanner::new(io::read_to_string(stdin))` に差し替えた提出が時間切れで失敗することを、手元で一度確かめた。乱択の 50 ケース（シード固定）も同じ方法で確かめる。
- 時間上限は、契約テストの `2×10^6` 個の読み取りが release ビルドで 1 秒・debug ビルドで 10 秒。自作の例題（提出形は常に `-O` でビルドする）は 1 回の実行につき release で 2 秒、debug で 4 秒。

2026-12-20 に Linux（22 スレッド）、rustc 1.99.1 で測った値は次のとおり。

- 契約テストの `i64` `2×10^6` 個（release）: 約 0.06 秒。
- `scanner_grid_query` の上限の入力（`H = W = 2000`、`Q = 2×10^5`、約 5.8 MB）: 約 0.04 秒。
- `scanner_signed_sum` の上限の入力（`N = 2×10^5`、乱数）: 約 0.02 秒。
- `many_aplusb`（`rustc --edition=2024 -O`）: 公式 9 ケースがすべて成功し、最長は約 0.19 秒。
- `many_aplusb_128bit`: 公式 10 ケースがすべて成功し、最長は約 0.25 秒。
- `aplusb`: 公式 12 ケースがすべて成功。

`str::parse` で上限 5 秒に対して十分速いため、自前の整数変換は入れていない。
