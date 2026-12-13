#!/usr/bin/env bash
set -euo pipefail
shopt -s nullglob

problem_id=aplusb

if [[ $# -ne 1 ]]; then
    printf '使い方: bash %s <library-checker-problems のディレクトリ>\n' "$0" >&2
    exit 2
fi

problem_dir="$1/sample/$problem_id"
checker="$problem_dir/checker"
inputs=("$problem_dir"/in/*.in)
if [[ ! -x "$checker" || ${#inputs[@]} -eq 0 ]]; then
    printf '%s: 公式チェッカーまたは入力が見つかりません (%s)\n' "$problem_id" "$problem_dir" >&2
    exit 1
fi

repo_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf -- "$work_dir"' EXIT

if ! rustc --edition=2024 -O "$repo_dir/examples/library_checker_aplusb.rs" -o "$work_dir/solution"; then
    printf '%s: 提出コードのコンパイルに失敗しました\n' "$problem_id" >&2
    exit 1
fi

for input in "${inputs[@]}"; do
    case_name=${input##*/}
    expected="$problem_dir/out/${case_name%.in}.out"

    if [[ ! -f "$expected" ]]; then
        printf '%s: 期待出力が見つかりません (%s)\n' "$problem_id" "$case_name" >&2
        exit 1
    fi

    if ! "$work_dir/solution" < "$input" > "$work_dir/actual.out"; then
        printf '%s: 提出コードの実行に失敗しました (%s)\n' "$problem_id" "$case_name" >&2
        exit 1
    fi

    if ! checker_result=$("$checker" "$input" "$work_dir/actual.out" "$expected" 2>&1); then
        printf '%s: 公式チェッカーが失敗しました (%s)\n%s\n' "$problem_id" "$case_name" "$checker_result" >&2
        exit 1
    fi
done

printf '%s: %d ケース成功\n' "$problem_id" "${#inputs[@]}"
