//! 解答用プロジェクトの場所と、問題名・ケース名の規則。

use std::fs;
use std::path::{Path, PathBuf};

/// 問題名・ケース名として使えるかを確かめる。英数字・`_`・`-` だけからなり、先頭が `-` でない。
pub fn validate_name(name: &str) -> Result<(), String> {
    let valid = !name.is_empty()
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if valid {
        Ok(())
    } else {
        Err(format!("使えない名前: {name:?}"))
    }
}

/// 解答用プロジェクトの場所。環境変数 `CONTEST_DIR` があればそれ、なければ `library` の隣の `contest`。
///
/// 戻り値は絶対パスにする（相対パスはカレントディレクトリから解決する）。`library` は絶対パスにしてから隣をとるので、
/// `.` のような相対パスでもよい。
pub fn contest_dir(library: &Path) -> PathBuf {
    resolve_contest_dir(std::env::var_os("CONTEST_DIR"), library)
}

fn resolve_contest_dir(variable: Option<std::ffi::OsString>, library: &Path) -> PathBuf {
    let absolute = |path: &Path| std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
    match variable {
        Some(dir) if !dir.is_empty() => absolute(Path::new(&dir)),
        _ => absolute(library)
            .parent()
            .unwrap_or(Path::new(".."))
            .join("contest"),
    }
}

/// `cpt bundle` の引数を解答のパスに直す。`/` を含むか `.rs` で終わる引数はパス、それ以外は問題名とみなす。
pub fn solution_path(contest: &Path, argument: &str) -> Result<PathBuf, String> {
    if is_path(argument) {
        Ok(PathBuf::from(argument))
    } else {
        validate_name(argument)?;
        Ok(solution_of(contest, argument))
    }
}

/// `cpt bundle` の引数をパスとみなすか。`/` を含むか `.rs` で終わる。
pub fn is_path(argument: &str) -> bool {
    argument.contains('/') || argument.ends_with(".rs")
}

/// 問題名 `name` の解答のパス。
pub fn solution_of(contest: &Path, name: &str) -> PathBuf {
    contest.join("src").join("bin").join(format!("{name}.rs"))
}

/// テンプレートを適用した結果。
pub enum Applied {
    /// 作成した、または `force` で上書きした。
    Created(PathBuf),
    /// 既にあるので飛ばした。
    Skipped(PathBuf),
}

/// 雛形 `template` を解答用プロジェクト `contest` に適用する。
///
/// 名前をすべて確かめてから書き込む。設定ファイルは、ない場合だけコピーする。
/// 解答を 1 つ処理するたびに `report` を呼ぶので、途中で失敗しても、それまでの結果は伝わる。
pub fn apply_template(
    template: &Path,
    contest: &Path,
    names: &[String],
    force: bool,
    mut report: impl FnMut(Applied),
) -> Result<(), String> {
    if names.is_empty() {
        return Err("問題名を指定する".to_owned());
    }
    names.iter().try_for_each(|name| validate_name(name))?;
    let bin = contest.join("src").join("bin");
    fs::create_dir_all(&bin).map_err(io(&bin))?;
    for file in ["Cargo.toml", "rust-toolchain.toml", ".gitignore"] {
        let target = contest.join(file);
        if !target.exists() {
            fs::copy(template.join(file), &target).map_err(io(&target))?;
        }
    }
    let solution = template.join("src").join("bin").join("a.rs");
    names.iter().try_for_each(|name| {
        let target = solution_of(contest, name);
        if target.exists() && !force {
            report(Applied::Skipped(target));
        } else {
            fs::copy(&solution, &target).map_err(io(&target))?;
            report(Applied::Created(target));
        }
        Ok(())
    })
}

/// 入出力のエラーにパスを添える。
fn io(path: &Path) -> impl FnOnce(std::io::Error) -> String + '_ {
    move |err| format!("{}: {err}", path.display())
}

#[cfg(test)]
mod tests;
