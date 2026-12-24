# Union Find

`UnionFind` は、要素をグループに分け、グループの併合と同一グループの判定を扱う。辺が追加されるたびに併合すれば、無向グラフの連結性を判定できる。[Library Checker の Unionfind](https://judge.yosupo.jp/problem/unionfind)

## 実装と正しさ

各集合を親ポインタの木で表す。根は自分自身を親に持ち、要素が同じ集合に属することと根が一致することは同値になる。初期状態では各要素が根なので、すべて単独の集合である。

`unite` は異なる根のうち、サイズが小さい木の根をもう一方の根につなぐ。これで両方の木にあった要素の根が一致し、ほかの木はそのまま残る。根ごとに保持するサイズは、併合した二つのサイズの和になる。

`same` と `unite` が根を探すときは、通過した頂点の親を祖父母に付け替える。付け替え先は同じ木の先祖なので根は変わらず、次の探索でたどる辺が減る。この経路圧縮のために `same` も可変借用を取る。

サイズで併合すると、ある頂点の深さが増えるたびに所属する集合のサイズが少なくとも倍になる。経路圧縮を組み合わせた場合、`unite` と `same` の時間は償却 `O(α(n))` になる。`α` は逆アッカーマン関数である。初期化とメモリ使用量は `O(n)`。[Tarjan と van Leeuwen による併合探索の解析](https://doi.org/10.1145/62.2160)

## 提出形を検証する

[Library Checker で検証する](../../tools/library-checker.md) の手順で公式リポジトリを取得し、作業ディレクトリを指す `lc_problems` を設定する。ケースの生成では問題 ID に `unionfind` を指定する。次の Bash コマンドをこのリポジトリのルートで実行すると、doc コメントを省いた単一の提出ファイルを作り、公式チェッカーで検証できる。

```bash
(
    set -euo pipefail
    shopt -s nullglob

    python3 "$lc_problems/generate.py" -p unionfind
    problem_dir="$lc_problems/data_structure/unionfind"
    inputs=("$problem_dir"/in/*.in)
    test "${#inputs[@]}" -gt 0

    submission_dir=$(mktemp -d)
    {
        sed '/^[[:space:]]*\/\/\//d' src/union_find.rs
        sed '/^use competition::UnionFind;$/d' examples/library_checker_unionfind.rs
    } > "$submission_dir/unionfind.rs"
    rustc --edition=2024 -O "$submission_dir/unionfind.rs" -o "$submission_dir/unionfind"

    for input in "${inputs[@]}"; do
        case_name=${input##*/}
        printf 'unionfind: %s\n' "$case_name"
        "$submission_dir/unionfind" < "$input" > "$submission_dir/actual.out"
        "$problem_dir/checker" "$input" "$submission_dir/actual.out" "$problem_dir/out/${case_name%.in}.out"
    done
    printf 'unionfind: %d ケース成功\n' "${#inputs[@]}"
    printf '提出ファイル: %s/unionfind.rs\n' "$submission_dir"
)
```
