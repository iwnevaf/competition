# 遅延イテレータの試作

[仕様](../../../docs/nim/iterator.md)の方式を選ぶために作った試作と計測。ライブラリではない。段階 2 の実装で同じ計測と検証を引き継いだら削除する。

| ファイル | 内容 |
|---|---|
| `direct_call.nim` | 採用した方式の試作（`map`・`filter`・`flatMap`・`sum` だけ） |
| `bench_direct_call.nim` | 採用した方式と手書きループの計測 |
| `bench_next.nim` | 直接呼び出しのまま、`items` の代わりに `next` で回した計測 |
| `pointer_call.nim`・`bench_pointer_call.nim` | 不採用にした `nimcall` のポインタの方式と計測（計測用で、既知の不具合は直していない） |
| `test_usage.nim` | 総称関数・入れ子・`var` 引数・`openArray`・名前付き関数などの使い方 |
| `test_review.nim`・`chain_module.nim` | レビューで見つかった、寿命・クロージャ・再帰・モジュールをまたぐ使い方 |
| `test_random.nim` | 3 重の入れ子を手書きループと比べる乱択（シード固定、20,000 回） |
| `gen_closure_bench.py` | 不採用にしたクロージャ方式 3 種のソースを生成する |

```sh
nim cpp -r -d:release --opt:speed --multimethods:on test_usage.nim
nim cpp -r -d:release --opt:speed --multimethods:on test_random.nim
nim cpp -r -d:release --opt:speed --multimethods:on test_review.nim
nim cpp -d:release --opt:speed --multimethods:on bench_direct_call.nim && ./bench_direct_call 3
```
