# 階乗の表と二項係数の内部

> **未実装**（実装は [#162](https://github.com/iwnevaf/competition/issues/162)）

[`FactorialTable`](README.md) を使うだけなら読まなくてよい。

## Rust のトレイト

新しいトレイトは作らない。`factorial_table` と `binomial` は、`factorial_table` モジュールに置く `Fp<P>` の固有実装とする。`FactorialTable<P>` には `Clone`・`Debug` を実装する。

## Nim での対応

`factorialTable` と単発の `binomial` は、`Fp[P]` の型を第 1 引数に取る。型名 `FactorialTable` と手続き名 `factorialTable` は、先頭の 1 文字が違うので別の名前になる。標準ライブラリの `math.fac`・`math.binom` とは名前が重ならない。

`var t: FactorialTable[P]` と宣言しただけの値は、表を持たないので照会に使えない。

## 正しさと計算量

**表:** $N < P$ なら、 $1, \dots, N$ はどれも素数 $P$ の倍数ではないので、 $N!$ に逆元がある。 $i! = (i-1)! \cdot i$ で階乗を前から求める。逆元は $(N!)^{-1}$ だけを 1 度計算し、 $((i-1)!)^{-1} = (i!)^{-1} \cdot i$ で後ろから求める。乗算は約 $2N$ 回、逆元の計算は 1 回である。1 つずつ逆元を計算すると $O(N \log P)$ になる。

**表の二項係数:** $k \le n \le N$ なら $k$ と $n - k$ も $N$ 以下なので、 $\binom{n}{k} \equiv n! \cdot (k!)^{-1} \cdot ((n-k)!)^{-1} \pmod P$ が成り立つ。

**単発の二項係数:** $r = \min(k, n - k)$ とおく。整数の等式

$$
n (n-1) \cdots (n-r+1) = \binom{n}{r} \cdot r!
$$

の両辺を $P$ で割った余りで考える。 $r < P$ なら $r!$ に逆元があるので、左辺に $(r!)^{-1}$ を掛けると $\binom{n}{r} = \binom{n}{k}$ の余りになる。この議論は $n$ の大きさによらないので、 $n \ge P$ でも正しい。分子と分母を別々に掛けるので、逆元の計算は最後の 1 回だけで済む。

**メモリ:** 4 バイトの値を $2(N+1)$ 個持つ。 $N = 10^7$ で約 80 MB になる。

## 設計の判断

- **`Mint::` から始める:** 表は `FactorialTable::new(N)` ではなく `Mint::factorial_table(N)` で作る。`new` の形では、`println!("{}", t.binomial(9, 2))` のように答えの型がほかで決まらないと法を推論できず、コンパイルエラーになった（rustc 1.100.1）。法は `Mint` にすでに書いてあるので、 $P$ を書き直さずに済み、Rust と Nim の書き方もそろう。
- **自由関数を置かない:** 単発の `binomial(n, k)` を自由関数にすると、表と同じ理由で法を推論できないことがある。`Mint::binomial` は関連関数でレシーバーがなく、AGENTS.md §2 の「自由関数とメソッドの両方」には当たらない。表の操作は、どれも表の値をレシーバーに取るメソッドだけにする。自由関数にしても短くならない。
- **上限を固定する:** 必要に応じて表を伸ばす方式は、照会に可変借用が要り、クロージャの中で使いにくくなる。 $N$ は制約から決まるので、作るときに決める。
- **$k > n$ は $0$ 、 $n > N$ は失敗:** $k > n$ の $0$ は数学の定義どおりで、総和の範囲を簡単に書ける。 $n > N$ は表の大きさの見積もり違いなので、答えが $0$ になる場合も含めて知らせる。
- **Nim の負の引数:** [Nim 版の規約](../../nim/conventions.md#型の対応)のとおり契約の範囲外とし、Rust で表せない入力に別の意味を持たせない。
- **Lucas の定理:** 入れない。候補とした Library Checker の [`binomial_coefficient_prime_mod`](https://judge.yosupo.jp/problem/binomial_coefficient_prime_mod) の制約は $0 \le n, k < \min(m, 10^7)$ で、 $n$ は法未満である。
- **Library Checker の問題:** 上の問題は法 $m$ が入力で与えられ、`Fp<P>` では表せない。実行時に決まる法の型（[#163](https://github.com/iwnevaf/competition/issues/163)）の検証に使い、この仕様は自作の例題で検証する。
- **含めていない操作:** 順列の数は `t.factorial(n) * t.inv_factorial(n - k)` で、多項係数は `inv_factorial` を続けて掛けて書ける。重複組合せ $\binom{n+k-1}{k}$ は $n = 0$ の扱いを間違えやすいので、使う問題が出たらヘルパーとして検討する。

### 提出例の比較

既存の `Fp` だけで書いた場合と比べる。どちらも、型の別名と入力の読み取りは同じである。

[多数の二項係数](../../examples/binomial_queries.md)では、表の構築と 3 つの値の積を毎回書くことになる。

```rust
// 表を手で書く
let n_max = 1_000_000;
let mut fact = vec![Mint::ONE; n_max + 1];
for i in 1..=n_max {
    fact[i] = fact[i - 1] * i;
}
let mut inv_fact = vec![fact[n_max].inv(); n_max + 1];
for i in (0..n_max).rev() {
    inv_fact[i] = inv_fact[i + 1] * (i + 1);
}
let answer = if k > n { Mint::ZERO } else { fact[n] * inv_fact[k] * inv_fact[n - k] };

// FactorialTable
let table = Mint::factorial_table(1_000_000);
let answer = table.binomial(n, k);
```

[大きい n の二項係数](../../examples/binomial_single.md)では、 $k$ と $n - k$ の小さい方を選ぶことと、逆元の計算を 1 回にまとめることを書き忘れやすい。

```rust
// 手で書く
let r = k.min(n - k);
let (mut num, mut den) = (Mint::ONE, Mint::ONE);
for i in 0..r {
    num *= n - i;
    den *= i + 1;
}
let answer = num / den;

// Mint::binomial
let answer = Mint::binomial(n, k);
```

Nim でも同じ差になる。どちらの操作も抽象版として提供し、これに重ねるヘルパーは設けない。

## 検証条件

両方の言語に共通:

- **表の全探索:** $P = 2, 3, 5, 7, 13$ と、 $0 \le N < P$ のすべての $N$ で表を作る。 $0 \le n \le N$ の `factorial` を愚直な積と比べ、`factorial(n) * inv_factorial(n)` が $1$ になることを確かめる。 $0 \le k \le n + 2$ の `binomial` を、パスカルの三角形の余りと比べる。
- **単発の全探索:** 同じ $P$ で、 $0 \le n \le 2P + 3$ 、 $0 \le k \le n + 2$ をパスカルの三角形の余りと比べる。 $n \ge P$ で $\min(k, n-k) < P$ の組を含む。前提を満たさない組では失敗することを確かめる。
- **固定ケース:** $n = 0$ 、 $k = 0$ 、 $k = n$ 、 $k = n + 1$ 、 $n = N$ 、 $N = 0$ 、 $N = P - 1$ 。単発では $n = P - 1, P, P + 1$ （ $P = 998244353$ ）と、 $k$ と $n - k$ のそれぞれが小さい場合。
- **失敗:** $N = P$ と $N = P + 1$ の表の作成、 $n = N + 1$ の 3 つの照会、 $n = N + 1$ で $k > n$ の `binomial`、単発で $\min(k, n - k) = P$ 。
- **乱択:** $P = 998244353$ ・ $1000000007$ で、 $N \le 1000$ の表と単発が一致し、パスカルの三角形の余りとも一致する。シードを固定し、失敗時は法・シード・ $n$ ・ $k$ を表示する。
- **実行時間:** `binomial_queries` の上限（ $Q = 2 \times 10^5$ ）と `binomial_single` の上限を、提出形で 2 秒以内。 $N = 10^7$ の表の作成と $10^6$ 回の照会を、release ビルドで 5 秒以内。debug ビルドの上限は実装 PR で定める。

Rust に固有:

- `factorial_table(usize::MAX)` が、メモリの確保や桁あふれではなく、 $N < P$ の検査でパニックする。
- `Mint::binomial(usize::MAX, 2)` を `u128` の計算と比べる。
- `println!("{}", t.binomial(9, 2) * t.binomial(8, 1))` が、型注釈なしでコンパイルできる。

Nim に固有:

- 負の $N$ ・ $n$ ・ $k$ で `Defect` になる。`-d:danger` でも失敗の条件を検出する。
- `nim c` と `nim cpp` の両方でコンパイルできる。

## 検証の方法と結果

仕様の段階では、使い捨ての試作（リポジトリには入れていない）を同じシグネチャで両方の言語に書き、上の全探索・失敗のケースと、例題の全サンプルが通ることを確かめた。

2026-12-28 に、試作の時間を 3 回ずつ測った。環境は 4 コアの仮想マシン（Xeon 2.10 GHz、コアの固定なし）、rustc 1.100.1（`cargo build --release`）、Nim 2.2.4（`nim cpp -d:release --opt:speed`）、 $P = 998244353$ 。照会は $n \le N$ 、 $k \le n$ の乱数である。

| 処理 | Rust | Nim |
|---|---|---|
| 表の作成、 $N = 2 \times 10^5$ | 1.7〜2.1 ms | 2.8〜3.1 ms |
| 表の作成、 $N = 10^6$ | 8.5〜10.2 ms | 13.7〜15.4 ms |
| 表の作成、 $N = 10^7$ | 84〜102 ms | 138〜140 ms |
| $10^6$ 回の照会、 $N = 2 \times 10^5$ | 6.1〜7.5 ms | 11.4〜27.1 ms |
| $10^6$ 回の照会、 $N = 10^7$ | 39〜40 ms | 53〜61 ms |
| 単発、 $n = 10^9$ 、 $k = 2 \times 10^5$ | 0.6〜0.8 ms | 0.8 ms |

実装 PR で、実装したコードで測り直す。
