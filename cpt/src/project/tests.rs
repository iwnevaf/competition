use super::{
    Language, is_path, language_of, nim_config, resolve_contest_dir, solution_in, solution_of,
    validate_name, validate_nim_name,
};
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
fn validates_nim_names() {
    for name in ["a", "A1", "ex_2", "a_", "type", "competition2"] {
        assert!(validate_nim_name(name).is_ok(), "{name}");
    }
    for name in [
        "",
        "1",
        "a-b",
        "-a",
        "_a",
        "a__b",
        "a.nim",
        "あ",
        "competition",
        "Competition",
        "COMPETITION",
    ] {
        assert!(validate_nim_name(name).is_err(), "{name}");
    }
}

#[test]
fn distinguishes_name_and_path() {
    let contest = Path::new("/c");
    assert_eq!(
        solution_of(contest, "a", Language::Rust),
        Path::new("/c/src/bin/a.rs")
    );
    assert_eq!(
        solution_of(contest, "a", Language::Nim),
        Path::new("/c/nim/a.nim")
    );
    for path in ["a.rs", "./a.rs", "src/bin/a.rs", "../x/a", "a.nim", "./a"] {
        assert!(is_path(path), "{path}");
    }
    for name in ["a", "-a", "a.b", "rs", "nim"] {
        assert!(!is_path(name), "{name}");
    }
    for name in ["-a", "a.b"] {
        assert!(solution_in(contest, name, None).is_err(), "{name}");
    }
}

#[test]
fn decides_language_from_extension() {
    use Language::{Nim, Rust};
    let language = |path: &str, option| language_of(Path::new(path), option).ok();
    for option in [None, Some(Nim)] {
        assert_eq!(language("x/a.nim", option), Some(Nim));
    }
    for option in [None, Some(Rust)] {
        assert_eq!(language("a.rs", option), Some(Rust));
        assert_eq!(language("./a", option), Some(Rust));
    }
    assert_eq!(language("a.nim", Some(Rust)), None);
    assert_eq!(language("a.rs", Some(Nim)), None);
    assert_eq!(language("./a", Some(Nim)), None);
}

#[test]
fn writes_library_path_in_nim_config() {
    let text = "path = \"$config/../../competition/nim/src\"\n";
    let config =
        |contest: &str, library: &str| nim_config(text, Path::new(contest), Path::new(library));
    assert_eq!(config("/nowhere/contest", "/nowhere/competition"), text);
    for (contest, library) in [
        ("/nowhere/contest", "/nowhere/library"),
        ("/nowhere/x/contest", "/nowhere/competition"),
    ] {
        assert_eq!(
            config(contest, library),
            format!("path = \"{library}/nim/src\"\n")
        );
    }
    assert_eq!(
        config("/nowhere/contest", "/nowhere/$a \"b\""),
        "path = \"/nowhere/$$a \\\"b\\\"/nim/src\"\n"
    );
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
