use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn run(contest: &Path, args: &[&str]) -> Output {
    Command::new(root().join("scripts/new-contest"))
        .args(args)
        .env("CONTEST_DIR", contest)
        .output()
        .unwrap()
}

#[test]
fn applies_template_without_overwriting() {
    let contest = std::env::temp_dir().join(format!("new-contest-{}", std::process::id()));
    let _ = fs::remove_dir_all(&contest);
    let template = fs::read_to_string(root().join("bundle/template/src/bin/a.rs")).unwrap();
    let read = |file: &str| fs::read_to_string(contest.join(file)).unwrap();

    assert!(run(&contest, &["a", "b"]).status.success());
    assert_eq!(read("src/bin/a.rs"), template);
    assert_eq!(read("src/bin/b.rs"), template);
    for file in ["Cargo.toml", "rust-toolchain.toml", ".gitignore"] {
        assert!(contest.join(file).exists(), "{file}");
    }

    fs::write(contest.join("src/bin/a.rs"), "solved").unwrap();
    fs::write(contest.join("Cargo.toml"), "edited").unwrap();
    assert!(run(&contest, &["a", "c"]).status.success());
    assert_eq!(read("src/bin/a.rs"), "solved");
    assert_eq!(read("src/bin/c.rs"), template);
    assert_eq!(read("Cargo.toml"), "edited");

    assert!(run(&contest, &["-f", "a"]).status.success());
    assert_eq!(read("src/bin/a.rs"), template);

    for args in [&[][..], &["d", "../e"], &["-x", "d"]] {
        assert!(!run(&contest, args).status.success(), "{args:?}");
        assert!(!contest.join("src/bin/d.rs").exists());
    }

    fs::remove_dir_all(&contest).unwrap();
}
