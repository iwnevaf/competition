mod support;

use std::fs;
use std::io::{Write, pipe};
use std::process::{Command, Output};
use support::Workspace;

impl Workspace {
    fn add(&self, args: &[&str], input: &str, code: i32) -> Output {
        let (reader, mut writer) = pipe().unwrap();
        writer.write_all(input.as_bytes()).unwrap();
        drop(writer);
        let output = Command::new(env!("CARGO_BIN_EXE_cpt"))
            .arg("add")
            .args(args)
            .current_dir(&self.0)
            .env("CONTEST_DIR", "contest")
            .stdin(reader)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code), "{args:?}: {output:?}");
        output
    }
}

#[test]
fn splits_only_at_first_exact_separator_and_normalizes() {
    let w = Workspace::new("add-split");
    let dir = w.path("contest/cases/a");
    let output = w.add(&["a"], " 1\r\n\r\n--- \r2\r---\r\n 3\r---\n4", 0);
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("作成: {0}/1.in\n作成: {0}/1.out\n", dir.display())
    );
    assert_eq!(
        fs::read_to_string(dir.join("1.in")).unwrap(),
        " 1\n\n--- \n2\n"
    );
    assert_eq!(
        fs::read_to_string(dir.join("1.out")).unwrap(),
        " 3\n---\n4\n"
    );
    w.add(&["a"], "5", 0);
    assert_eq!(fs::read_to_string(dir.join("2.in")).unwrap(), "5\n");
    assert!(!dir.join("2.out").exists());
}

#[test]
fn picks_first_unused_number_and_judges_saved_case() {
    let w = Workspace::new("add-test");
    let contest = w.path("contest");
    fs::remove_file(contest.join("rust-toolchain.toml")).unwrap();
    fs::write(
        contest.join("src/bin/a.rs"),
        r#"fn main() {
        let mut s = String::new();
        std::io::stdin().read_line(&mut s).unwrap();
        println!("{}", s.trim().parse::<i32>().unwrap() * 2);
    }"#,
    )
    .unwrap();
    let dir = contest.join("cases/a");
    fs::create_dir_all(&dir).unwrap();
    w.add(&["a", "sample-1"], "1", 0);
    w.add(&["a"], "2", 0);
    assert!(dir.join("1.in").exists());
    fs::write(dir.join("3.out"), "old").unwrap();
    w.add(&["a"], "3\n---\n6", 0);
    w.add(&["-f", "a"], "4\n---", 0);
    assert!(dir.join("4.in").exists());
    assert!(!dir.join("4.out").exists());
    assert_eq!(fs::read_to_string(dir.join("3.out")).unwrap(), "old");
    let output = Command::new(env!("CARGO_BIN_EXE_cpt"))
        .args(["test", "a", "2"])
        .env("CONTEST_DIR", contest)
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("1/1 AC"));
}

#[test]
fn protects_existing_files_and_removes_stale_output() {
    let w = Workspace::new("add-force");
    let dir = w.path("contest/cases/a");
    fs::create_dir_all(&dir).unwrap();
    let input = dir.join("x.in");
    let expected = dir.join("x.out");
    fs::write(&expected, "old").unwrap();
    w.add(&["a", "x"], "1", 2);
    assert!(!input.exists());
    assert_eq!(fs::read_to_string(&expected).unwrap(), "old");
    w.add(&["-f", "a", "x"], "2\n---\n3", 0);
    w.add(&["a", "x"], "4", 2);
    w.add(&["-f", "a", "x"], "\n---\n4", 2);
    assert_eq!(fs::read_to_string(&input).unwrap(), "2\n");
    assert_eq!(fs::read_to_string(&expected).unwrap(), "3\n");
    w.add(&["a", "x", "-f"], "5\n---\n \t\n", 0);
    w.add(&["a", "x"], "6\n---\n7", 2);
    assert_eq!(fs::read_to_string(input).unwrap(), "5\n");
    assert!(!expected.exists());
}

#[test]
fn rejects_invalid_requests_before_creating_cases() {
    let w = Workspace::new("add-errors");
    w.add(&["--help"], "", 0);
    for args in [
        &[][..],
        &["missing"],
        &["../a"],
        &["a", "../x"],
        &["a", "-x"],
        &["a", "1", "2"],
    ] {
        w.add(args, "1", 2);
    }
    for input in ["", " \t\r\n", "---\n1"] {
        w.add(&["a"], input, 2);
    }
    assert!(!w.path("contest/cases").exists());
}

#[test]
fn failed_output_update_keeps_original_case() {
    let w = Workspace::new("add-rollback");
    let dir = w.path("contest/cases/a");
    fs::create_dir_all(dir.join("x.out")).unwrap();
    let input = dir.join("x.in");
    for paste in ["1\n---\n2", "3"] {
        let result = w.add(&["-f", "a", "x"], paste, 2);
        assert!(result.stdout.is_empty());
        assert!(!input.exists());
        fs::write(&input, "old").unwrap();
        let result = w.add(&["-f", "a", "x"], paste, 2);
        assert!(result.stdout.is_empty());
        assert_eq!(fs::read_to_string(&input).unwrap(), "old");
        assert!(dir.join("x.out").is_dir());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        fs::remove_file(&input).unwrap();
    }
}

#[test]
fn closed_stdout_does_not_split_case() {
    let w = Workspace::new("add-stdout");
    let (reader, writer) = pipe().unwrap();
    drop(reader);
    let (input, mut paste) = pipe().unwrap();
    paste.write_all(b"1\n---\n2").unwrap();
    drop(paste);
    let result = Command::new(env!("CARGO_BIN_EXE_cpt"))
        .args(["add", "a"])
        .env("CONTEST_DIR", w.path("contest"))
        .stdin(input)
        .stdout(writer)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("保存済み"));
    let dir = w.path("contest/cases/a");
    assert_eq!(fs::read_to_string(dir.join("1.in")).unwrap(), "1\n");
    assert_eq!(fs::read_to_string(dir.join("1.out")).unwrap(), "2\n");
}

#[test]
fn file_input_accepts_long_lines() {
    let w = Workspace::new("add-long");
    let line = "1".repeat(10_000);
    let paste = w.path("paste");
    fs::write(&paste, format!("{line}\n---\n{line}")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_cpt"))
        .args(["add", "a"])
        .env("CONTEST_DIR", w.path("contest"))
        .stdin(fs::File::open(paste).unwrap())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    for ext in ["in", "out"] {
        let file = w.path("contest/cases/a/1").with_extension(ext);
        assert_eq!(fs::read_to_string(file).unwrap(), format!("{line}\n"));
    }
}
