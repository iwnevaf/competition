#[path = "problems/bfs.rs"]
mod bfs;
#[path = "problems/collection.rs"]
mod collection;
#[path = "problems/dfs.rs"]
mod dfs;
#[path = "problems/dijkstra.rs"]
mod dijkstra;
#[path = "support/distances.rs"]
mod distances;
#[path = "support/expand.rs"]
mod expand;
#[path = "problems/fenwick_tree.rs"]
mod fenwick_tree;
#[path = "problems/grid.rs"]
mod grid;
#[path = "problems/output_templates.rs"]
mod output_templates;
#[path = "problems/prefix_sums.rs"]
mod prefix_sums;
#[path = "problems/prime.rs"]
mod prime;
#[path = "support/dfs.rs"]
mod reference;
#[path = "support/run.rs"]
mod run;
#[path = "problems/scanner.rs"]
mod scanner;
#[path = "problems/segment_tree.rs"]
mod segment_tree;

use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

struct Submission {
    dir: PathBuf,
    executable: PathBuf,
}

impl Submission {
    fn compile(id: &str, modules: &[&str]) -> Self {
        Self::compile_source(id, &expand::submission(id, modules))
    }

    fn compile_source(id: &str, source: &str) -> Self {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(id);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{id}.rs"));
        fs::write(&path, source).unwrap();
        let executable = dir.join(format!("solution{EXE_SUFFIX}"));
        let status = Command::new("rustc")
            .args(["--edition=2024", "-O"])
            .arg(path)
            .arg("-o")
            .arg(&executable)
            .status()
            .unwrap();
        assert!(status.success(), "{id} のコンパイルに失敗");
        Self { dir, executable }
    }

    fn run(&self, input: &str, limit: Duration) -> String {
        let stdin = self.dir.join("input.in");
        let stdout = self.dir.join("actual.out");
        fs::write(&stdin, input).unwrap();
        let (status, elapsed) = run::run_with_time_limit(&self.executable, &stdin, &stdout, limit)
            .unwrap_or_else(|| panic!("時間制限 {limit:?} を超過"));
        assert!(status.success(), "提出コードの実行に失敗 {status}");
        if limit >= Duration::from_secs(5) {
            println!("{}: {elapsed:.3?}", self.dir.display());
        }
        fs::read_to_string(stdout).unwrap()
    }

    fn samples(&self, id: &str, check: impl Fn(&str, &str)) {
        let dir = Path::new("tests/problems").join(id);
        let mut count = 0;
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "in") {
                continue;
            }
            let input = fs::read_to_string(&path).unwrap();
            let expected = fs::read_to_string(path.with_extension("out")).unwrap();
            let actual = self.run(&input, Duration::from_secs(2));
            assert!(
                actual.split_whitespace().eq(expected.split_whitespace()),
                "{}\n期待出力 {expected}\n実出力 {actual}",
                path.display()
            );
            check(&input, &actual);
            count += 1;
        }
        assert!(count > 0, "{id} のサンプルがない");
    }
}
