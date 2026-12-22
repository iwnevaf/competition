mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use support::{compile, root};

/// 雛形を一時ディレクトリに置き、隣に `competition` の写しを作る。
struct Workspace(PathBuf);

impl Workspace {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("bundle-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let library = dir.join("competition");
        copy(&root().join("src"), &library.join("src"));
        fs::copy(root().join("Cargo.toml"), library.join("Cargo.toml")).unwrap();
        fs::write(library.join(".gitignore"), "/target/\nCargo.lock\n").unwrap();
        let manifest = fs::read_to_string(library.join("Cargo.toml")).unwrap();
        let package = manifest.split("\n[workspace]").next().unwrap();
        fs::write(library.join("Cargo.toml"), package).unwrap();
        copy(&root().join("cpt/template"), &dir.join("contest"));
        let workspace = Self(dir);
        for args in [
            &["init", "--quiet"][..],
            &["add", "."],
            &["commit", "--quiet", "-m", "init"],
            &["update-ref", "refs/remotes/origin/main", "HEAD"],
        ] {
            workspace.git(args);
        }
        workspace
    }

    fn git(&self, args: &[&str]) {
        let status = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .arg("-C")
            .arg(self.0.join("competition"))
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn bundle(&self, args: &[&str]) -> Output {
        self.bundle_in(&self.path("contest"), args)
    }

    /// `dir` で `cpt bundle` を実行する。`CONTEST_DIR` は付けない。
    fn bundle_in(&self, dir: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cpt"))
            .arg("bundle")
            .args(args)
            .arg("--library")
            .arg(self.path("competition"))
            .current_dir(dir)
            .env_remove("RUSTUP_TOOLCHAIN")
            .env_remove("CONTEST_DIR")
            .output()
            .unwrap()
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn success(output: &Output) -> &Output {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

#[test]
#[ignore = "rustc 1.89.0 が必要（雛形のツールチェーン）"]
fn template_builds_and_bundles() {
    let workspace = Workspace::new("template");
    let status = Command::new("cargo")
        .args(["build", "--quiet", "--bin", "a"])
        .current_dir(workspace.path("contest"))
        .env_remove("RUSTUP_TOOLCHAIN")
        .env_remove("CARGO_TARGET_DIR")
        .status()
        .unwrap();
    assert!(status.success());
    for args in [
        &["src/bin/a.rs", "-o", "submit.rs"][..],
        &["src/bin/a.rs", "--codeforces", "-o", "submit.rs"],
        &["a", "-o", "submit.rs"],
    ] {
        success(&workspace.bundle(args));
        let source = fs::read_to_string(workspace.path("contest/submit.rs")).unwrap();
        assert!(source.starts_with("// competition: https://github.com/iwnevaf/competition/tree/"));
        compile(&workspace.path("build"), Some("1.89.0"), &source);
    }
}

#[test]
fn checks_publication_and_keeps_output_on_failure() {
    let workspace = Workspace::new("publish");
    // 既定のツールチェーンで確かめる。
    fs::remove_file(workspace.path("contest/rust-toolchain.toml")).unwrap();
    let submit = workspace.path("contest/submit.rs");
    let args = ["src/bin/a.rs", "-o", "submit.rs"];
    let allow = ["src/bin/a.rs", "-o", "submit.rs", "--allow-unpublished"];
    let rejected = |reason: &str| {
        fs::write(&submit, "old").unwrap();
        let output = workspace.bundle(&args);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success() && stderr.contains(reason),
            "{stderr}"
        );
        assert_eq!(fs::read_to_string(&submit).unwrap(), "old");
        success(&workspace.bundle(&allow));
        let source = fs::read_to_string(&submit).unwrap();
        assert!(source.starts_with("// competition: 未公開の版"));
    };

    success(&workspace.bundle(&args));
    fs::write(workspace.path("competition/untracked"), "").unwrap();
    rejected("未コミット");
    workspace.git(&["add", "."]);
    rejected("未コミット");
    workspace.git(&["commit", "--quiet", "-m", "next"]);
    rejected("origin/main");
    workspace.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    success(&workspace.bundle(&args));

    for solution in [
        "mod competition {}\nfn main() {}",
        "fn main() { missing(); }",
    ] {
        fs::write(workspace.path("contest/src/bin/b.rs"), solution).unwrap();
        fs::write(&submit, "old").unwrap();
        let output = workspace.bundle(&["src/bin/b.rs", "-o", "submit.rs"]);
        assert!(!output.status.success());
        assert_eq!(fs::read_to_string(&submit).unwrap(), "old");
    }
    let same = workspace.bundle(&["src/bin/a.rs", "-o", "src/bin/a.rs"]);
    assert!(!same.status.success());
}

#[test]
fn bundles_solution_with_external_dependency() {
    let workspace = Workspace::new("external");
    fs::remove_file(workspace.path("contest/rust-toolchain.toml")).unwrap();
    let helper = workspace.path("contest/helper");
    fs::create_dir_all(helper.join("src")).unwrap();
    fs::write(
        helper.join("Cargo.toml"),
        "[package]\nname = \"helper\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(helper.join("src/lib.rs"), "pub fn one() -> u64 { 1 }\n").unwrap();
    // 確認用プロジェクトは場所が違うので、テストでは依存を絶対パスで書く。
    let manifest = workspace.path("contest/Cargo.toml");
    let mut text = fs::read_to_string(&manifest).unwrap();
    text.push_str(&format!("helper = {{ path = {:?} }}\n", helper));
    text.push_str("\n[workspace]\nexclude = [\"helper\"]\n");
    fs::write(manifest, text).unwrap();
    fs::write(
        workspace.path("contest/src/bin/a.rs"),
        "use competition::*;\nfn main() { println!(\"{}\", gcd(helper::one(), 2)); }\n",
    )
    .unwrap();
    success(&workspace.bundle(&["src/bin/a.rs"]));
    success(&workspace.bundle(&["src/bin/a.rs", "--codeforces"]));
}

#[test]
fn bundles_by_problem_name() {
    let workspace = Workspace::new("name");
    fs::remove_file(workspace.path("contest/rust-toolchain.toml")).unwrap();
    let by_path = success(&workspace.bundle(&["src/bin/a.rs"])).stdout.clone();
    // 問題名は --library の隣の contest/ から探すので、どこで実行してもよい。
    let by_name = success(&workspace.bundle_in(&workspace.0, &["a"]))
        .stdout
        .clone();
    assert_eq!(by_path, by_name);
    // `/` を含むか `.rs` で終わる引数は、カレントディレクトリからのパスとみなす。
    let bin = workspace.path("contest/src/bin");
    for path in ["a.rs", "./a.rs"] {
        assert_eq!(success(&workspace.bundle_in(&bin, &[path])).stdout, by_path);
    }
    for args in [&["b"][..], &["-a"], &["a.b"], &["a", "b"], &[""]] {
        let output = workspace.bundle(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
    }
    let missing = workspace.bundle(&["b"]);
    assert!(String::from_utf8_lossy(&missing.stderr).contains("./b"));

    // 相対パスの --library でも、その隣の contest/ を使う。
    let output = Command::new(env!("CARGO_BIN_EXE_cpt"))
        .args(["bundle", "a", "--library", "."])
        .current_dir(workspace.path("competition"))
        .env_remove("RUSTUP_TOOLCHAIN")
        .env_remove("CONTEST_DIR")
        .output()
        .unwrap();
    assert_eq!(success(&output).stdout, by_path);
}

#[test]
fn bundles_right_after_new() {
    let workspace = Workspace::new("fresh");
    let contest = workspace.path("contest");
    fs::remove_dir_all(&contest).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_cpt"))
        .args(["new", "a"])
        .env("CONTEST_DIR", &contest)
        .output()
        .unwrap();
    success(&output);
    // 既定のツールチェーンで確かめる（雛形の 1.89.0 は template_builds_and_bundles で扱う）。
    fs::remove_file(contest.join("rust-toolchain.toml")).unwrap();
    let source = String::from_utf8(success(&workspace.bundle(&["a"])).stdout.clone()).unwrap();
    assert!(source.contains("mod competition"));
}
