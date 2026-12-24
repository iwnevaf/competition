# 連結性の判定

[Library Checker: Unionfind](https://judge.yosupo.jp/problem/unionfind)（問題 ID `unionfind`）

使うモジュール: [Union Find](../modules/union-find/README.md)

## 問題の要約

$N$ 頂点 $0$ 辺の無向グラフに、次の $Q$ 個のクエリを順に処理する。

- `0 u v`: 頂点 $u$ と $v$ を結ぶ辺を足す。
- `1 u v`: 頂点 $u$ と $v$ が連結なら `1`、そうでなければ `0` を出力する。

制約は $1 \le N, Q \le 2 \times 10^5$ である。

正確な制約、入出力の形式、サンプルは、上のリンク先を参照する。

## 考え方

辺を足すことは、両端の連結成分を併合することに当たる。連結成分をグループとする `UnionFind` を持ち、`0` のクエリで `unite`、`1` のクエリで `same` を呼ぶ。全体で $O(N + Q \alpha(N))$ になる。

## 実装例

### Rust

[`examples/library_checker_unionfind.rs`](../../examples/library_checker_unionfind.rs)

```rust
use competition::UnionFind;
use std::io::{self, Write};

enum Query {
    Unite(usize, usize),
    Same(usize, usize),
}

fn solve(n: usize, queries: impl IntoIterator<Item = Query>) -> Vec<bool> {
    let mut uf = UnionFind::new(n);
    let mut answers = Vec::new();
    for query in queries {
        match query {
            Query::Unite(a, b) => uf.unite(a, b),
            Query::Same(a, b) => answers.push(uf.same(a, b)),
        }
    }
    answers
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut words = input.split_whitespace();
    let mut read = || words.next().unwrap().parse::<usize>().unwrap();
    let n = read();
    let q = read();
    let queries = (0..q).map(|_| {
        let (kind, a, b) = (read(), read(), read());
        match kind {
            0 => Query::Unite(a, b),
            1 => Query::Same(a, b),
            _ => unreachable!(),
        }
    });

    let mut output = io::BufWriter::new(io::stdout().lock());
    for answer in solve(n, queries) {
        writeln!(output, "{}", u8::from(answer))?;
    }
    output.flush()
}
```

### Nim

[`nim/examples/library_checker_unionfind.nim`](../../nim/examples/library_checker_unionfind.nim)

```nim
import competition

proc solve(sc: Scanner) =
  let (n, q) = (sc.nextInt, sc.nextInt)
  var uf = initUnionFind(n)
  for _ in 0 ..< q:
    let (kind, u, v) = (sc.nextInt, sc.nextInt, sc.nextInt)
    if kind == 0: uf.unite(u, v)
    else: stdout.writeLine ord(uf.same(u, v))

solve(initScanner(stdin.readAll))
```
