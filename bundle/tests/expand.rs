mod support;

use competition_bundle::{Library, declares_competition, submission};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use support::{check_official, compile, examples, parallel, root, run_samples, rustc};

fn temporary(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn prune<'a>(
    library: &'a Library,
    solution: &str,
    dir: &Path,
    toolchain: Option<&str>,
) -> (BTreeSet<&'a str>, String) {
    let render = |modules: &str| submission("", solution, modules);
    let path = dir.join("check.rs");
    let keep = library
        .prune(
            |source| {
                fs::write(&path, source)?;
                Ok::<_, std::io::Error>(rustc(toolchain, "2024", &path, &["--emit=metadata"]))
            },
            render,
        )
        .unwrap();
    let source = render(&library.render(&keep));
    (keep, source)
}

fn full(library: &Library, solution: &str) -> String {
    submission("", solution, &library.render(&library.module_names()))
}

#[test]
fn full_output_has_no_docs_tests_or_module_files() {
    let library = Library::load(&root()).unwrap();
    let source = library.render(&library.module_names());
    for line in source.lines().map(str::trim) {
        assert!(
            !line.starts_with("///") && !line.starts_with("//!"),
            "{line}"
        );
        assert!(line != "#[cfg(test)]", "{line}");
        assert!(
            !((line.starts_with("mod ") || line.starts_with("pub mod ")) && line.ends_with(';')),
            "{line}"
        );
    }
}

#[test]
fn examples_compile_and_pass_samples() {
    let library = Library::load(&root()).unwrap();
    let samples = std::sync::atomic::AtomicUsize::new(0);
    parallel(&examples(), |(id, solution)| {
        let dir = temporary(&format!("full/{id}"));
        let executable = compile(&dir, None, &full(&library, solution));
        samples.fetch_add(
            run_samples(id, &executable),
            std::sync::atomic::Ordering::Relaxed,
        );
    });
    assert!(samples.into_inner() > 0);
}

#[test]
fn prunes_to_used_modules() {
    let library = Library::load(&root()).unwrap();
    let dir = temporary("prune");
    let keep = |solution| prune(&library, solution, &dir, None).0;
    assert!(keep("fn main() {}").is_empty());
    assert_eq!(
        keep("use competition::*;\nfn main() { UnionFind::new(1); }"),
        BTreeSet::from(["union_find"])
    );
    let segment_tree =
        "use competition::*;\nfn main() { segment_tree([1], Additive::<i64>::new()); }";
    let kept = keep(segment_tree);
    for name in [
        "segment_tree",
        "algebra",
        "monoid",
        "collection",
        "chmin_chmax",
    ] {
        assert!(kept.contains(name), "{name}");
    }
    assert!(!kept.contains("union_find") && !kept.contains("rational"));
    assert_eq!(
        prune(&library, segment_tree, &dir, None).1,
        prune(&library, segment_tree, &dir, None).1
    );
}

#[test]
fn supports_solution_styles() {
    let library = Library::load(&root()).unwrap();
    let dir = temporary("styles");
    for solution in [
        "use competition::*;\nfn main() { let mut x = 2; chmin!(x, 1); chmax(&mut x, 3); }",
        "use competition::chmin;\nfn main() { let mut x = 2; chmin!(x, 1); chmin(&mut x, 0); }",
        "fn main() { let _ = competition::gcd(4u64, 6); }",
        "use competition::collection;\nfn main() { collection::swap(&mut [1, 2][..], 0, 1); }",
        "#![allow(unused_variables)]\nuse competition::*;\nfn main() { let x = UnionFind::new(1); }",
    ] {
        compile(&dir, None, &full(&library, solution));
        compile(&dir, None, &prune(&library, solution, &dir, None).1);
    }
    for solution in [
        "mod a { use competition::UnionFind; }\nfn main() {}",
        "fn main() { let mut x = 2; competition::chmin!(x, 1); }",
    ] {
        let path = dir.join("limit.rs");
        fs::write(&path, full(&library, solution)).unwrap();
        assert!(
            !rustc(None, "2024", &path, &["--emit=metadata"]),
            "{solution}"
        );
    }
}

#[test]
fn detects_competition_module() {
    for solution in ["mod competition {}", "  pub mod competition;"] {
        assert!(declares_competition(solution));
    }
    for solution in [
        "mod competition_a {}",
        "// mod competition {}",
        "use competition::*;",
    ] {
        assert!(!declares_competition(solution));
    }
}

#[test]
#[ignore = "rustc 1.89.0 が必要で時間がかかる"]
fn judge_versions() {
    let library = Library::load(&root()).unwrap();
    let toolchain = Some("1.89.0");
    parallel(&examples(), |(id, solution)| {
        let dir = temporary(&format!("judge/{id}"));
        let source = full(&library, solution);
        let samples = run_samples(id, &compile(&dir, toolchain, &source));
        let path = dir.join("edition2021.rs");
        fs::write(&path, &source).unwrap();
        assert!(
            rustc(toolchain, "2021", &path, &["--emit=metadata"]),
            "{id}: edition 2021"
        );
        let pruned = prune(&library, solution, &dir, toolchain).1;
        assert!(pruned.len() <= 65535, "{id}: {}", pruned.len());
        let executable = compile(&dir.join("pruned"), toolchain, &pruned);
        assert_eq!(run_samples(id, &executable), samples);
        println!("{id}: {} / {} バイト", pruned.len(), source.len());
    });
}

#[test]
#[ignore = "Library Checker の公式ケースが必要（docs/library-checker.md）"]
fn library_checker() {
    let problems = std::env::var_os("LIBRARY_CHECKER_PROBLEMS")
        .expect("LIBRARY_CHECKER_PROBLEMS に library-checker-problems の場所を指定する");
    let problems = root().join(problems);
    let library = Library::load(&root()).unwrap();
    for (category, problem) in [
        ("data_structure", "unionfind"),
        ("data_structure", "point_add_range_sum"),
        ("graph", "shortest_path"),
    ] {
        let dir = temporary(&format!("checker/{problem}"));
        let solution =
            fs::read_to_string(root().join(format!("examples/library_checker_{problem}.rs")))
                .unwrap();
        for (mode, source) in [
            ("full", full(&library, &solution)),
            ("pruned", prune(&library, &solution, &dir, None).1),
        ] {
            let executable = compile(&dir.join(mode), None, &source);
            let cases = check_official(
                &problems.join(category).join(problem),
                &executable,
                &dir.join(mode).join("actual.out"),
            );
            println!("{problem} {mode}: {cases} ケース成功");
        }
    }
}
