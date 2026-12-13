# 累積和

先頭からの和を 1 回計算しておくと、同じ列に対する区間和を差で求められる。[Library Checker の Static Range Sum](https://judge.yosupo.jp/problem/static_range_sum)

## 使い方

```rust
use competition::{PrefixSumsExt, prefix_sums};

let values = vec![3_i64, -1, 4];
let sums = prefix_sums(values, 0);
assert_eq!(sums[3] - sums[1], 3);

let sums = (1_u32..=3).map(|value| value * 2).prefix_sums(0);
assert_eq!(sums, [0, 2, 6, 12]);
```

自由関数の第 1 引数は `IntoIterator` を満たす有限の入力とする。`PrefixSumsExt` のメソッドはイテレーターチェーンを消費し、自由関数と同じ `Vec` を返す。借用した `Vec` から整数を渡すなら `prefix_sums(values.iter().copied(), 0)` と書ける。チェーンで絞り込んだ場合、区間の添字は絞り込み後の列に対するものになる。

## 正しさと計算量

先頭には型に合った加法単位元 `zero` を渡す。空入力の出力も `[zero]` になる。入力を 1 個読むたび、それまでの累積値に次の要素を右から加える。これにより、`sums[k]` は先頭 `k` 個の和になる。整数の加減算が型の範囲で行えるとき、`sums[r]` から両者に共通する先頭 `l` 個の和 `sums[l]` を引くと、半開区間 `[l, r)` の和になる。

直前の値を結果に残すため、要素型 `T` の `Clone` を使ってから `Add` で次の値を作る。加算の順序は入力順で、オーバーフローや丸めは型の加算の挙動に従う。`i64` で数学上の和を求める場合は、途中の累積値と区間和が表現可能な範囲に収まるようにする。

生成には要素の取得・複製・加算がそれぞれ `n` 回必要で、結果は `n + 1` 要素。各演算が定数時間なら生成は `O(n)`、生成後の区間和は `O(1)`。

## 提出形を検証する

[Library Checker で検証する](library-checker.md) の手順で公式リポジトリを取得し、`lc_problems` をその作業ディレクトリに設定する。次の Bash コマンドは、doc コメントを省いた単一の提出ファイルを作り、問題 ID `static_range_sum` の公式チェッカーで検証する。

```bash
(
    set -euo pipefail
    shopt -s nullglob

    python3 "$lc_problems/generate.py" -p static_range_sum
    problem_dir="$lc_problems/data_structure/static_range_sum"
    inputs=("$problem_dir"/in/*.in)
    test "${#inputs[@]}" -gt 0

    submission_dir=$(mktemp -d)
    {
        sed '/^[[:space:]]*\/\/\//d' src/prefix_sums.rs
        sed '/^use competition::PrefixSumsExt;$/d' examples/library_checker_static_range_sum.rs
    } > "$submission_dir/static_range_sum.rs"
    rustc --edition=2024 -O "$submission_dir/static_range_sum.rs" -o "$submission_dir/static_range_sum"

    for input in "${inputs[@]}"; do
        case_name=${input##*/}
        printf 'static_range_sum: %s\n' "$case_name"
        "$submission_dir/static_range_sum" < "$input" > "$submission_dir/actual.out"
        "$problem_dir/checker" "$input" "$submission_dir/actual.out" "$problem_dir/out/${case_name%.in}.out"
    done
    printf 'static_range_sum: %d ケース成功\n' "${#inputs[@]}"
    printf '提出ファイル: %s/static_range_sum.rs\n' "$submission_dir"
)
```
