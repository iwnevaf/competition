# max・min の内部

[`max`・`min`](README.md) を使うだけなら読まなくてよい。

## Nim での対応

標準の `max`・`min` は `import` なしで使えるので、モジュールは作らない。等しい値では `max` も左の引数を返す点が、Rust 版と違う。

## 設計の判断

`std::cmp::max`・`std::cmp::min` に委譲するだけの関数を、クレートから公開する。`use std::cmp::{max, min};` を書く手間をなくすためである。

rust-analyzer は、未 import の関数を補完に出して `use` を自動で足す。しかし `std::cmp::max`・`std::cmp::min` だけは候補に出ない（rust-analyzer 1.97 を LSP で直接動かして確かめた。同じ `std::cmp` の `max_by`・`Reverse` や `std::mem::swap` は出る。原因は特定できていない）。ライブラリから公開すれば、`use competition::*;` の下で他の関数と同じように使える。

## 検証条件

Library Checker に対応する問題はない。

- 大小の各順序（`a < b`、`a > b`）で正しい方を返すこと。
- 同値のとき、`min` は左、`max` は右を返すこと（比較に使うキーのほかに識別子を持つ構造体で確かめる）。
- 各整数型の最小値・最大値の境界。
- 空でない文字列など、`Copy` でない型でも使えること。
- `std::cmp::min`・`std::cmp::max` と結果が一致すること（乱択で比較）。

Nim では、提出例が標準の `max`・`min` でコンパイルでき、上の「等しい値」の挙動になることを確かめる。

## 検証の方法と結果

提出形は [3 つの整数の最大値と最小値の差](../../examples/min_max_range.md)で確かめる。Rust 版は、展開後（全体・`--codeforces`）にもコンパイルできることを確かめる。

```bash
cargo test --test min_max
nim r --hints:off nim/tests/run.nim test_min_max
```
