use super::{resolve_contest_dir, solution_path, validate_name};
use std::path::Path;

#[test]
fn validates_names() {
    for name in ["a", "A1", "ex_2", "abc-d", "_", "1"] {
        assert!(validate_name(name).is_ok(), "{name}");
    }
    for name in ["", "-a", "a/b", "../a", "a.rs", ".", "a b", "あ"] {
        assert!(validate_name(name).is_err(), "{name}");
    }
}

#[test]
fn distinguishes_name_and_path() {
    let contest = Path::new("/c");
    assert_eq!(
        solution_path(contest, "a").unwrap(),
        Path::new("/c/src/bin/a.rs")
    );
    for path in ["a.rs", "./a.rs", "src/bin/a.rs", "../x/a"] {
        assert_eq!(solution_path(contest, path).unwrap(), Path::new(path));
    }
    assert!(solution_path(contest, "-a").is_err());
    assert!(solution_path(contest, "a.b").is_err());
}

#[test]
fn resolves_contest_dir() {
    let library = Path::new("/home/u/competition");
    assert_eq!(
        resolve_contest_dir(None, library),
        Path::new("/home/u/contest")
    );
    assert_eq!(
        resolve_contest_dir(Some("".into()), library),
        Path::new("/home/u/contest")
    );
    assert_eq!(
        resolve_contest_dir(Some("/tmp/x".into()), library),
        Path::new("/tmp/x")
    );
}

#[test]
fn resolves_relative_paths_against_current_dir() {
    let current = std::env::current_dir().unwrap();
    assert_eq!(
        resolve_contest_dir(None, Path::new(".")),
        current.parent().unwrap().join("contest")
    );
    assert_eq!(
        resolve_contest_dir(Some("contest".into()), Path::new("/x/competition")),
        current.join("contest")
    );
}
