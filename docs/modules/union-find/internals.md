# Union Find の内部

[`UnionFind`](README.md) を使うだけなら読まなくてよい。

## 正しさと計算量

各集合を親ポインタの木で表す。根は自分自身を親に持ち、要素が同じ集合に属することと根が一致することは同値になる。初期状態では各要素が根なので、すべて単独の集合である。

`unite` は異なる根のうち、サイズが小さい木の根をもう一方の根につなぐ。これで両方の木にあった要素の根が一致し、ほかの木はそのまま残る。根ごとに保持するサイズは、併合した二つのサイズの和になる。

`same` と `unite` が根を探すときは、通過した頂点の親を祖父母に付け替える。付け替え先は同じ木の先祖なので根は変わらず、次の探索でたどる辺が減る。この経路圧縮のために `same` も可変借用（Nim では `var`）で受ける。

サイズで併合すると、ある頂点の深さが増えるたびに所属する集合のサイズが少なくとも倍になる。経路圧縮を組み合わせた場合、`unite` と `same` の時間は償却 `O(α(n))` になる。`α` は逆アッカーマン関数である。初期化とメモリ使用量は `O(n)`。[Tarjan と van Leeuwen による併合探索の解析](https://doi.org/10.1145/62.2160)

## 検証条件

両方の言語で、次を確かめる。

- 併合の繰り返しと重複した併合、同じ要素どうしの併合。
- 空の `uf` と、範囲外の添字で失敗すること。
- 4 頂点以下のすべてのグラフで、愚直な成分の番号付けと一致すること。

Nim では、さらに乱択の併合、代入した複製の独立、サイズによる併合と経路圧縮で木が深くならないこと、大きな入力を確かめる。

## 検証の方法と結果

提出形は[連結性の判定](../../examples/library_checker_unionfind.md)で確かめる。公式ケースの用意は [Library Checker で検証する](../../tools/library-checker.md)に従う（問題 ID は `unionfind`）。Rust 版の公式ケースは、`cpt` の[展開の検証](../../tools/bundle.md#検証条件)の中で確かめる。

```bash
# Rust
cargo test --test union_find
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems cargo test -p cpt --test expand -- --ignored --exact library_checker

# Nim
nim r --hints:off nim/tests/run.nim test_union_find
LIBRARY_CHECKER_PROBLEMS=.library-checker/problems nim r --hints:off nim/tests/library_checker.nim unionfind
```
