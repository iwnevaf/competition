#[path = "support/run.rs"]
mod run;

use run::run_with_time_limit;
use std::env::{self, consts::EXE_SUFFIX};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const PROBLEMS_VAR: &str = "LIBRARY_CHECKER_PROBLEMS";
const TIME_LIMIT: Duration = Duration::from_secs(10);

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn aplusb() {
    let source = expand::submission("library_checker_aplusb", &["scanner"]);
    verify("sample", "aplusb", "aplusb", &source);
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn many_aplusb() {
    for problem in ["many_aplusb", "many_aplusb_128bit"] {
        let source = expand::submission(&format!("library_checker_{problem}"), &["scanner"]);
        verify_with_time_limit("sample", problem, problem, &source, Duration::from_secs(5));
    }
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn kth_root_integer() {
    let library = read_source("src/binary_search.rs");
    let example = read_source("examples/library_checker_kth_root_integer.rs");
    let source: String = library
        .lines()
        .filter(|line| !line.trim_start().starts_with("///"))
        .chain(
            example
                .lines()
                .filter(|&line| line != "use competition::BinarySearchRangeExt;"),
        )
        .flat_map(|line| [line, "\n"])
        .collect();
    verify(
        "number_theory",
        "kth_root_integer",
        "kth_root_integer",
        &source,
    );
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn matrix_product() {
    let libraries = ["src/monoid.rs", "src/binary_power.rs", "src/prime_field.rs"].map(read_source);
    let example = read_source("examples/library_checker_matrix_product.rs");
    let source: String = libraries
        .iter()
        .flat_map(|library| library.lines())
        .filter(|line| {
            let line = line.trim_start();
            !line.starts_with("///") && !line.starts_with("use crate::")
        })
        .chain(
            example
                .lines()
                .filter(|&line| line != "use competition::Fp;"),
        )
        .flat_map(|line| [line, "\n"])
        .collect();
    verify(
        "linear_algebra",
        "matrix_product",
        "matrix_product",
        &source,
    );
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn pow_of_matrix() {
    let monoid = read_source("src/monoid.rs");
    let library = read_source("src/binary_power.rs");
    let example = read_source("examples/library_checker_pow_of_matrix.rs");
    let source: String = monoid
        .lines()
        .chain(library.lines())
        .filter(|line| {
            let line = line.trim_start();
            !line.starts_with("///") && !line.starts_with("use crate::")
        })
        .chain(
            example
                .lines()
                .filter(|&line| line != "use competition::{Monoid, binary_pow};"),
        )
        .flat_map(|line| [line, "\n"])
        .collect();
    verify_with_time_limit(
        "linear_algebra",
        "pow_of_matrix",
        "pow_of_matrix",
        &source,
        Duration::from_secs(5),
    );
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn static_range_count_distinct() {
    let library = read_source("src/coordinate_compression.rs");
    let example = read_source("examples/library_checker_static_range_count_distinct.rs");
    let source: String = library
        .lines()
        .filter(|line| !line.trim_start().starts_with("///"))
        .chain(
            example
                .lines()
                .filter(|&line| line != "use competition::compress;"),
        )
        .flat_map(|line| [line, "\n"])
        .collect();
    verify(
        "data_structure",
        "static_range_count_distinct",
        "static_range_count_distinct",
        &source,
    );
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn static_range_count_distinct_count_table() {
    let source = expand::submission(
        "library_checker_static_range_count_distinct_count_table",
        &["chmin_chmax", "collection", "count_table"],
    );
    verify(
        "data_structure",
        "static_range_count_distinct",
        "static_range_count_distinct_count_table",
        &source,
    );
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn enumerate_primes() {
    let source = expand::submission("library_checker_enumerate_primes", &["prime_sieve"]);
    verify(
        "number_theory",
        "enumerate_primes",
        "enumerate_primes",
        &source,
    );
}

fn read_source(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// `label` は検証の名前で、作業ディレクトリと表示に使う。同じ問題を複数の提出コードで
/// 検証するときにも、作業ディレクトリが衝突しないようにする。
fn verify(category: &str, problem: &str, label: &str, source: &str) {
    verify_with_time_limit(category, problem, label, source, TIME_LIMIT);
}

fn verify_with_time_limit(
    category: &str,
    problem: &str,
    label: &str,
    source: &str,
    time_limit: Duration,
) {
    let root = env::var_os(PROBLEMS_VAR)
        .unwrap_or_else(|| panic!("{PROBLEMS_VAR} に library-checker-problems の場所を指定する"));
    let problem_dir = std::path::absolute(root)
        .unwrap()
        .join(category)
        .join(problem);
    let checker = problem_dir.join(format!("checker{EXE_SUFFIX}"));
    let inputs = input_files(&problem_dir.join("in"));
    assert!(
        checker.is_file() && !inputs.is_empty(),
        "{label}: 公式チェッカーまたは入力が見つかりません ({})",
        problem_dir.display()
    );

    let work_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(label);
    fs::create_dir_all(&work_dir).unwrap();
    let source_path = work_dir.join(format!("{label}.rs"));
    let solution = work_dir.join(format!("solution{EXE_SUFFIX}"));
    let actual = work_dir.join("actual.out");
    fs::write(&source_path, source).unwrap();
    let status = Command::new("rustc")
        .args(["--edition=2024", "-O"])
        .arg(&source_path)
        .arg("-o")
        .arg(&solution)
        .status()
        .unwrap();
    assert!(
        status.success(),
        "{label}: 提出コードのコンパイルに失敗しました"
    );

    for input in &inputs {
        let case = input.file_stem().unwrap().to_string_lossy();
        let expected = problem_dir.join("out").join(format!("{case}.out"));
        assert!(
            expected.is_file(),
            "{label}: 期待出力が見つかりません ({case})"
        );

        let (status, elapsed) = run_with_time_limit(&solution, input, &actual, time_limit)
            .unwrap_or_else(|| panic!("{label}: 時間制限 {time_limit:?} を超えました ({case})"));
        assert!(
            status.success(),
            "{label}: 提出コードの実行に失敗しました ({case}, {status})"
        );

        println!("{label} {case}: {elapsed:.3?}");
        let result = Command::new(&checker)
            .args([input, &actual, &expected])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{label}: 公式チェッカーが失敗しました ({case})\n{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
    println!("{label}: {} ケース成功", inputs.len());
}

fn input_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut inputs: Vec<_> = entries
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "in"))
        .collect();
    inputs.sort();
    inputs
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn tree_diameter() {
    let files = [
        "src/graph.rs",
        "src/depth_first_search.rs",
        "examples/library_checker_tree_diameter.rs",
    ]
    .map(read_source);
    let source: String = files
        .iter()
        .flat_map(|file| file.lines())
        .filter(|line| {
            let line = line.trim_start();
            !line.starts_with("///")
                && !line.starts_with("use crate::")
                && !line.starts_with("use competition::")
        })
        .flat_map(|line| [line, "\n"])
        .collect();
    verify_with_time_limit(
        "tree",
        "tree_diameter",
        "tree_diameter",
        &source,
        Duration::from_secs(5),
    );
}

#[path = "support/expand.rs"]
mod expand;

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn shortest_path() {
    let source = expand::submission(
        "library_checker_shortest_path",
        &[
            "monoid",
            "binary_power",
            "prime_field",
            "algebra",
            "graph",
            "dijkstra",
        ],
    );
    verify_with_time_limit(
        "graph",
        "shortest_path",
        "shortest_path",
        &source,
        Duration::from_secs(5),
    );
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn associative_array() {
    let hash = expand::submission(
        "library_checker_associative_array",
        &["chmin_chmax", "collection"],
    );
    let tree = hash.replace(
        "type Table = std::collections::HashMap",
        "type Table = std::collections::BTreeMap",
    );
    assert_ne!(hash, tree);
    for (label, source) in [
        ("associative_array_hash", hash),
        ("associative_array_tree", tree),
    ] {
        verify_with_time_limit(
            "data_structure",
            "associative_array",
            label,
            &source,
            Duration::from_secs(5),
        );
    }
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn static_range_sum() {
    for label in ["static_range_sum", "static_range_sum_unsigned"] {
        let source = expand::submission(&format!("library_checker_{label}"), &["prefix_sums"]);
        verify_with_time_limit(
            "data_structure",
            "static_range_sum",
            label,
            &source,
            Duration::from_secs(5),
        );
    }
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn point_add_range_sum() {
    for (label, module) in [
        ("point_add_range_sum", "segment_tree"),
        ("point_add_range_sum_fenwick", "fenwick_tree"),
    ] {
        let source = expand::submission(&format!("library_checker_{label}"), &[module]);
        verify_with_time_limit(
            "data_structure",
            "point_add_range_sum",
            label,
            &source,
            Duration::from_secs(5),
        );
    }
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/tools/library-checker.md）"]
fn point_set_range_composite() {
    let id = "point_set_range_composite";
    let source = expand::submission(&format!("library_checker_{id}"), &["segment_tree"]);
    verify_with_time_limit("data_structure", id, id, &source, Duration::from_secs(5));
}
