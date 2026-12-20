use std::fs;
use std::path::Path;
use std::process::{Command, Output};

/// 公開済みの版を指す参照 URL を返す。
///
/// 未コミット・未追跡のファイルがあるか、`HEAD` が `origin/main` に含まれなければ
/// エラーを返す。判定には手元の追跡ブランチを使う。
pub fn published_url(library: &Path) -> Result<String, String> {
    let status = run(library, &["status", "--porcelain", "--untracked-files=all"])?;
    if !status.status.success() {
        return Err("ライブラリの git status に失敗した".to_owned());
    }
    if !status.stdout.is_empty() {
        return Err("ライブラリに未コミットの変更がある".to_owned());
    }
    let published = run(
        library,
        &[
            "merge-base",
            "--is-ancestor",
            "HEAD",
            "refs/remotes/origin/main",
        ],
    )?;
    if !published.status.success() {
        return Err("ライブラリの HEAD が origin/main に含まれない".to_owned());
    }
    let head = run(library, &["rev-parse", "HEAD"])?;
    let manifest = fs::read_to_string(library.join("Cargo.toml")).map_err(|err| err.to_string())?;
    let repository = manifest
        .lines()
        .find_map(|line| line.strip_prefix("repository = \"")?.strip_suffix('"'))
        .ok_or("ライブラリの Cargo.toml に repository がない")?;
    Ok(format!(
        "{repository}/tree/{}",
        String::from_utf8_lossy(&head.stdout).trim()
    ))
}

fn run(dir: &Path, args: &[&str]) -> Result<Output, String> {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|err| format!("git を実行できない: {err}"))
}
