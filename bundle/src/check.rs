use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

/// 解答用プロジェクトの依存を引き継いだ、コンパイル確認用のプロジェクト。
pub struct CheckProject {
    dir: PathBuf,
    _lock: File,
}

impl CheckProject {
    /// `project/target/competition-bundle` に作る。同時に使えるのは 1 プロセスだけ。
    pub fn new(project: &Path) -> Result<Self, String> {
        let base = project.join("target").join("competition-bundle");
        let dir = base.join("check");
        let io = |err: std::io::Error| format!("{}: {err}", dir.display());
        fs::create_dir_all(dir.join("src")).map_err(io)?;
        let lock = File::create(base.join("lock")).map_err(io)?;
        lock.lock().map_err(io)?;
        let manifest = fs::read_to_string(project.join("Cargo.toml")).map_err(io)?;
        fs::write(dir.join("Cargo.toml"), check_manifest(&manifest)?).map_err(io)?;
        match fs::copy(project.join("Cargo.lock"), dir.join("Cargo.lock")) {
            Err(err) if err.kind() != std::io::ErrorKind::NotFound => return Err(io(err)),
            _ => {}
        }
        Ok(Self { dir, _lock: lock })
    }

    /// `source` を `cargo check` する。失敗した場合はコンパイラの出力を返す。
    pub fn check(&self, source: &str) -> Result<Result<(), String>, String> {
        fs::write(self.dir.join("src/main.rs"), source).map_err(|err| err.to_string())?;
        let output = Command::new("cargo")
            .args(["check", "--quiet"])
            .current_dir(&self.dir)
            .env("CARGO_TARGET_DIR", self.dir.with_file_name("target"))
            .output()
            .map_err(|err| format!("cargo を実行できない: {err}"))?;
        Ok(if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).into_owned())
        })
    }
}

/// パッケージ情報と依存だけを残し、`competition` の依存を外す。
fn check_manifest(manifest: &str) -> Result<String, String> {
    let mut output = String::new();
    let mut keep = false;
    let mut dependencies = false;
    let mut section = "";
    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            section = trimmed.trim_matches(['[', ']']);
            dependencies = section.ends_with("dependencies");
            if section.contains("dependencies.competition") {
                return Err("competition の依存は 1 行で書く".to_owned());
            }
            keep = dependencies
                || section == "package"
                || section == "features"
                || section.starts_with("profile.")
                || section.contains("dependencies.");
        }
        let key = trimmed.split(['=', '.', ' ']).next().unwrap_or("");
        let dropped = (dependencies && key == "competition")
            || (section == "package"
                && ["default-run", "build", "autobins", "workspace"].contains(&key));
        if keep && !dropped {
            output.push_str(line);
            output.push('\n');
        }
    }
    output.push_str("\n[workspace]\n");
    Ok(output)
}

#[cfg(test)]
mod tests;
