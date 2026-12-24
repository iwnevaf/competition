use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn template() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("template")
}

/// `contest` を `CONTEST_DIR` にして、`dir` で `cpt` を実行する。
fn cpt(contest: &Path, dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cpt"))
        .args(args)
        .env("CONTEST_DIR", contest)
        .current_dir(dir)
        .output()
        .unwrap()
}

/// テスト用の一時ディレクトリ。
struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("cpt-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn applies_template_without_overwriting() {
    let temp = Temp::new("new");
    let contest = temp.0.join("contest");
    let run = |args: &[&str]| cpt(&contest, &temp.0, args);
    let solution = fs::read_to_string(template().join("src/bin/a.rs")).unwrap();
    let read = |file: &str| fs::read_to_string(contest.join(file)).unwrap();

    let output = run(&["new", "a", "b"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("作成: "));
    assert_eq!(read("src/bin/a.rs"), solution);
    assert_eq!(read("src/bin/b.rs"), solution);
    for file in ["Cargo.toml", "rust-toolchain.toml", ".gitignore"] {
        assert_eq!(
            read(file),
            fs::read_to_string(template().join(file)).unwrap(),
            "{file}"
        );
    }

    fs::write(contest.join("src/bin/a.rs"), "solved").unwrap();
    fs::write(contest.join("Cargo.toml"), "edited").unwrap();
    let output = run(&["new", "a", "c"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("スキップ"));
    assert_eq!(read("src/bin/a.rs"), "solved");
    assert_eq!(read("src/bin/c.rs"), solution);
    assert_eq!(read("Cargo.toml"), "edited");

    // -f は解答だけを上書きし、設定は変えない。位置は名前の前でも後でもよく、getopts と同じく -ff・-- も使える。
    for args in [
        &["new", "-f", "a"][..],
        &["new", "a", "-f"],
        &["new", "-ff", "a"],
        &["new", "-f", "--", "a"],
    ] {
        fs::write(contest.join("src/bin/a.rs"), "solved").unwrap();
        assert!(run(args).status.success(), "{args:?}");
        assert_eq!(read("src/bin/a.rs"), solution, "{args:?}");
        assert_eq!(read("Cargo.toml"), "edited");
    }
    fs::write(contest.join("src/bin/a.rs"), "solved").unwrap();
    assert!(run(&["new", "--", "a"]).status.success());
    assert_eq!(read("src/bin/a.rs"), "solved");

    for args in [
        &["new"][..],
        &["new", "-f"],
        &["new", "d", "../e"],
        &["new", "d", "-e"],
        &["new", "-x", "d"],
        &["new", "d", ""],
        &["new", "d", "e.rs"],
    ] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(!contest.join("src/bin/d.rs").exists(), "{args:?}");
    }
}

#[test]
fn names_of_f_are_not_force() {
    let temp = Temp::new("force-name");
    let contest = temp.0.join("contest");
    let run = |args: &[&str]| cpt(&contest, &temp.0, args);
    let solution = fs::read_to_string(template().join("src/bin/a.rs")).unwrap();
    let path = |name: &str| contest.join(format!("src/bin/{name}.rs"));
    assert!(run(&["new", "a"]).status.success());
    fs::write(path("a"), "solved").unwrap();

    // 2 文字目以降がすべて f でも、- で始まらなければ問題名とみなす。
    for name in ["f", "af", "ff", "aff"] {
        assert!(run(&["new", "a", name]).status.success(), "{name}");
        assert_eq!(fs::read_to_string(path("a")).unwrap(), "solved", "{name}");
        assert_eq!(fs::read_to_string(path(name)).unwrap(), solution, "{name}");
    }
    fs::write(path("af"), "solved").unwrap();
    assert!(run(&["new", "-f", "af"]).status.success());
    assert_eq!(fs::read_to_string(path("af")).unwrap(), solution);

    // -f に似た引数と ASCII でない名前は、何も書かずに失敗する。
    for arg in ["-", "--f", "-fx", "-あ", "あ", "あf", "éf"] {
        let output = run(&["new", "a", "d", arg]);
        assert_eq!(output.status.code(), Some(2), "{arg}");
        assert_eq!(fs::read_to_string(path("a")).unwrap(), "solved", "{arg}");
        assert!(!path("d").exists(), "{arg}");
    }
}

#[test]
fn reports_files_created_before_failure() {
    let temp = Temp::new("partial");
    let contest = temp.0.join("contest");
    fs::create_dir_all(contest.join("src/bin/b.rs")).unwrap();
    let output = cpt(&contest, &temp.0, &["new", "-f", "x", "b", "y"]);
    assert_eq!(output.status.code(), Some(2));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("x.rs"), "{stdout}");
    assert!(contest.join("src/bin/x.rs").is_file());
    assert!(!contest.join("src/bin/y.rs").exists());
}

#[test]
fn template_ignores_cases() {
    let ignore = fs::read_to_string(template().join(".gitignore")).unwrap();
    assert!(ignore.lines().any(|line| line == "/cases/"));
}

#[test]
fn uses_contest_dir_regardless_of_current_dir() {
    let temp = Temp::new("cwd");
    let contest = temp.0.join("contest");
    let elsewhere = temp.0.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    assert!(cpt(&contest, &elsewhere, &["new", "a"]).status.success());
    assert!(contest.join("src/bin/a.rs").is_file());
    assert!(!elsewhere.join("src").exists());
}

#[test]
fn reports_usage() {
    let temp = Temp::new("usage");
    let run = |args: &[&str]| cpt(&temp.0, &temp.0, args);
    for args in [&[][..], &["unknown"], &["--version"]] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("usage: cpt"));
    }
    for args in [
        &["--help"][..],
        &["-h"],
        &["new", "--help"],
        &["bundle", "--help"],
    ] {
        let output = run(args);
        assert!(output.status.success(), "{args:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("usage: cpt"));
    }
    assert!(!temp.0.join("src").exists());
}
