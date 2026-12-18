#[path = "problems/bfs.rs"]
mod bfs;
#[path = "problems/dfs.rs"]
mod dfs;
#[path = "support/distances.rs"]
mod distances;
#[path = "problems/output_templates.rs"]
mod output_templates;
#[path = "support/dfs.rs"]
mod reference;
#[path = "support/run.rs"]
mod run;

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
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(id);
        fs::create_dir_all(&dir).unwrap();
        let mut source = String::new();
        for name in modules {
            let library = fs::read_to_string(format!("src/{name}.rs"))
                .unwrap_or_else(|err| panic!("src/{name}.rs: {err}"));
            source.push_str(&format!(
                "mod {name} {{\n#[allow(unused_imports)] use super::*;\n"
            ));
            for line in library.lines() {
                let trimmed = line.trim_start();
                if !trimmed.starts_with("///") && !trimmed.starts_with("use crate::") {
                    source.push_str(line);
                    source.push('\n');
                }
            }
            source.push_str(&format!("}}\npub use {name}::*;\n"));
        }
        let example = fs::read_to_string(format!("examples/{id}.rs"))
            .unwrap_or_else(|err| panic!("examples/{id}.rs: {err}"));
        for line in example.lines() {
            if !line.trim_start().starts_with("use competition::") {
                source.push_str(line);
                source.push('\n');
            }
        }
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
        let status = run::run_with_time_limit(&self.executable, &stdin, &stdout, limit)
            .unwrap_or_else(|| panic!("時間制限 {limit:?} を超過"));
        assert!(status.success(), "提出コードの実行に失敗 {status}");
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
