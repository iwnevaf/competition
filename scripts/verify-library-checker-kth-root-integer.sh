#!/usr/bin/env bash
set -euo pipefail
shopt -s nullglob

problem_id=kth_root_integer

if [[ $# -ne 1 ]]; then
    printf '使い方: bash %s <library-checker-problems のディレクトリ>\n' "$0" >&2
    exit 2
fi

problem_dir="$1/number_theory/$problem_id"
inputs=("$problem_dir"/in/*.in)
if [[ ! -x "$problem_dir/checker" || ${#inputs[@]} -eq 0 ]]; then
    printf '%s: 公式チェッカーまたは入力が見つかりません (%s)\n' "$problem_id" "$problem_dir" >&2
    exit 1
fi

repo_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf -- "$work_dir"' EXIT

{
    sed '/^[[:space:]]*\/\/\//d' "$repo_dir/src/binary_search.rs"
    sed '/^use competition::BinarySearchRangeExt;$/d' "$repo_dir/examples/library_checker_kth_root_integer.rs"
} > "$work_dir/$problem_id.rs"
rustc --edition=2024 -O "$work_dir/$problem_id.rs" -o "$work_dir/solution"

for input in "${inputs[@]}"; do
    case_name=${input##*/}
    printf '%s: %s\n' "$problem_id" "$case_name"
    timeout 10s "$work_dir/solution" < "$input" > "$work_dir/actual.out"
    "$problem_dir/checker" "$input" "$work_dir/actual.out" "$problem_dir/out/${case_name%.in}.out"
done

printf '%s: %d ケース成功\n' "$problem_id" "${#inputs[@]}"
