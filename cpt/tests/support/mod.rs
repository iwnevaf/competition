#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

pub fn examples() -> Vec<(String, String)> {
    let mut examples: Vec<_> = fs::read_dir(root().join("examples"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| {
            let id = path.file_stem().unwrap().to_str().unwrap().to_owned();
            (id, fs::read_to_string(path).unwrap())
        })
        .collect();
    examples.sort();
    examples
}

/// `toolchain` が `None` なら既定の `rustc` を使う。
pub fn rustc(toolchain: Option<&str>, edition: &str, source: &Path, extra: &[&str]) -> bool {
    let mut command = Command::new("rustc");
    command.args(toolchain.map(|name| format!("+{name}")));
    command
        .args(["--edition", edition, "--crate-name", "solution"])
        .args(extra)
        .arg(source)
        .arg("--out-dir")
        .arg(source.parent().unwrap())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}

/// `source` を書き出してバイナリにする。
pub fn compile(dir: &Path, toolchain: Option<&str>, source: &str) -> PathBuf {
    fs::create_dir_all(dir).unwrap();
    let path = dir.join("solution.rs");
    fs::write(&path, source).unwrap();
    assert!(
        rustc(toolchain, "2024", &path, &["-O"]),
        "コンパイルに失敗: {}",
        path.display()
    );
    dir.join(format!("solution{}", std::env::consts::EXE_SUFFIX))
}

/// `tests/problems/<id>` の入力をすべて流す。実行した件数を返す。
pub fn run_samples(id: &str, executable: &Path) -> usize {
    let Ok(entries) = fs::read_dir(root().join("tests/problems").join(id)) else {
        return 0;
    };
    let mut count = 0;
    for entry in entries {
        let input = entry.unwrap().path();
        if input.extension().is_none_or(|ext| ext != "in") {
            continue;
        }
        let output = Command::new(executable)
            .stdin(fs::File::open(&input).unwrap())
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", input.display());
        let expected = fs::read_to_string(input.with_extension("out")).unwrap();
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .split_whitespace()
                .eq(expected.split_whitespace()),
            "{}",
            input.display()
        );
        count += 1;
    }
    count
}

/// 並列に処理する。
pub fn parallel<T: Sync>(items: &[T], work: impl Fn(&T) + Sync) {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(item) =
                    items.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    work(item);
                }
            });
        }
    });
}

/// 公式の入力をすべて流してチェッカーで照合し、ケース数を返す。
pub fn check_official(problem: &Path, executable: &Path, actual: &Path) -> usize {
    let mut count = 0;
    for entry in fs::read_dir(problem.join("in")).unwrap() {
        let input = entry.unwrap().path();
        if input.extension().is_none_or(|ext| ext != "in") {
            continue;
        }
        let status = Command::new(executable)
            .stdin(fs::File::open(&input).unwrap())
            .stdout(fs::File::create(actual).unwrap())
            .status()
            .unwrap();
        assert!(status.success(), "{}", input.display());
        let expected = problem
            .join("out")
            .join(input.file_name().unwrap())
            .with_extension("out");
        let checker = problem.join(format!("checker{}", std::env::consts::EXE_SUFFIX));
        let status = Command::new(checker)
            .args([&input, actual, &expected])
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success(), "{}", input.display());
        count += 1;
    }
    assert!(count > 0);
    count
}

/// 雛形を一時ディレクトリに置き、隣に `competition` の写しを作る。
pub struct Workspace(pub PathBuf);

impl Workspace {
    pub fn new(name: &str) -> Self {
        Self::at(std::env::temp_dir().join(format!("bundle-{name}-{}", std::process::id())))
    }

    /// `dir` に作る。既にあれば作り直す。
    pub fn at(dir: PathBuf) -> Self {
        let _ = fs::remove_dir_all(&dir);
        let library = dir.join("competition");
        copy(&root().join("src"), &library.join("src"));
        copy(&root().join("nim/src"), &library.join("nim/src"));
        fs::copy(root().join("Cargo.toml"), library.join("Cargo.toml")).unwrap();
        fs::write(library.join(".gitignore"), "/target/\nCargo.lock\n").unwrap();
        let manifest = fs::read_to_string(library.join("Cargo.toml")).unwrap();
        let package = manifest.split("\n[workspace]").next().unwrap();
        fs::write(library.join("Cargo.toml"), package).unwrap();
        copy(&root().join("cpt/template"), &dir.join("contest"));
        // 雛形には両方の言語の解答がある。問題名だけで Rust の解答を指せるようにする。
        fs::remove_dir_all(dir.join("contest/nim")).unwrap();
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

    pub fn git(&self, args: &[&str]) {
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

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn copy(from: &Path, to: &Path) {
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
