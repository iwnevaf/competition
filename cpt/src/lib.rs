//! 解答用プロジェクトのコマンド `cpt`。解答とライブラリを 1 ファイルにまとめる展開もここにある。

mod check;
mod expand;
mod git;
pub mod judge;
pub mod nim;
pub mod project;
pub mod test_command;

pub use expand::{Library, declares_competition, submission};

use check::CheckProject;
use project::Language;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// 提出できるソースの大きさ（バイト）。
const SIZE_LIMIT: usize = 512 * 1024;

/// 展開の指定。
pub struct Options {
    /// 解答のソース。
    pub file: PathBuf,
    /// 解答の言語。
    pub language: Language,
    /// 解答用プロジェクト。Nim の解答の生成物を `target/cpt/` に置く。
    pub contest: PathBuf,
    /// ライブラリのリポジトリ。
    pub library: PathBuf,
    /// 使うモジュールだけに絞る。
    pub codeforces: bool,
    /// 未公開の変更があっても展開する。
    pub allow_unpublished: bool,
}

/// 提出ファイルの内容と警告。
pub struct Bundle {
    /// 提出ファイルの内容。
    pub source: String,
    /// 利用者に伝える警告。
    pub warnings: Vec<String>,
}

/// 解答を展開し、コンパイルできることを確かめる。
///
/// Rust では解答用プロジェクトの依存を使い、Nim では解答のあるディレクトリの `nim.cfg` を使う。
/// `codeforces` は Rust の解答だけに使え、 `cargo check` をモジュール数の 2 乗以下の回数だけ実行する。
pub fn bundle(options: &Options) -> Result<Bundle, String> {
    let file = fs::canonicalize(&options.file)
        .map_err(|err| format!("{}: {err}", options.file.display()))?;
    if options.language == Language::Nim {
        let solutions = fs::canonicalize(options.contest.join("nim")).ok();
        // 解答用プロジェクトの外のファイルでは、生成物を残さない。
        let (work, _temporary) = if file.parent() == solutions.as_deref() {
            let name = file.file_stem().unwrap_or_default();
            (project::work_dir(&options.contest, name), None)
        } else {
            // 同じプロセスから同時に呼ばれても重ならない名前にする。
            static COUNT: AtomicUsize = AtomicUsize::new(0);
            let count = COUNT.fetch_add(1, Ordering::Relaxed);
            let dir =
                std::env::temp_dir().join(format!("cpt-bundle-{}-{count}", std::process::id()));
            (dir.clone(), Some(TemporaryDir(dir)))
        };
        return Ok(bundle_nim(options, &file, &work)?.0);
    }
    let solution = fs::read_to_string(&file).map_err(|err| format!("{}: {err}", file.display()))?;
    if declares_competition(&solution) {
        return Err("解答に mod competition がある".to_owned());
    }
    let project = file
        .ancestors()
        .skip(1)
        .find(|dir| dir.join("Cargo.toml").is_file())
        .ok_or("解答の親ディレクトリに Cargo.toml がない")?;

    let mut warnings = Vec::new();
    let header = header(options, "//", &mut warnings)?;
    let library = Library::load(&options.library)?;
    let render = |modules: &str| submission(&header, &solution, modules);
    let checker = CheckProject::new(project)?;
    let mut source = render(&library.render(&library.module_names()));
    checker.check(&source)??;
    if options.codeforces {
        let keep = library.prune(
            |candidate| checker.check(candidate).map(|result| result.is_ok()),
            render,
        )?;
        source = render(&library.render(&keep));
    }

    let limit = if options.codeforces {
        65535
    } else {
        SIZE_LIMIT
    };
    warnings.extend(size_warning(source.len(), limit));
    Ok(Bundle { source, warnings })
}

/// Nim の解答を `work` で展開する。戻り値の 2 つ目は、展開したコードの実行ファイル。
fn bundle_nim(options: &Options, file: &Path, work: &Path) -> Result<(Bundle, PathBuf), String> {
    if options.codeforces {
        return Err("--codeforces は Nim の解答では使えない".to_owned());
    }
    let mut warnings = Vec::new();
    let header = header(options, "#", &mut warnings)?;
    let (mut bundle, executable) = nim::bundle(file, &options.library, &header, work)?;
    bundle.warnings.splice(0..0, warnings);
    Ok((bundle, executable))
}

/// 参照 URL を書いた、提出ファイルの先頭の行。`comment` はコメントの記号。
fn header(options: &Options, comment: &str, warnings: &mut Vec<String>) -> Result<String, String> {
    match git::published_url(&options.library) {
        Ok(url) => Ok(format!("{comment} competition: {url}\n")),
        Err(reason) if options.allow_unpublished => {
            warnings.push(format!("{reason}。参照 URL を付けずに展開した"));
            Ok(format!(
                "{comment} competition: 未公開の版（参照 URL なし）\n"
            ))
        }
        Err(reason) => Err(reason),
    }
}

/// 破棄するときに消すディレクトリ。
struct TemporaryDir(PathBuf);

impl Drop for TemporaryDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn size_warning(size: usize, limit: usize) -> Option<String> {
    (size > limit).then(|| format!("出力が {size} バイトで、上限の {limit} バイトを超える"))
}

/// 同じディレクトリの一時ファイルを経由して書き出す。`input` は上書きしない。
pub fn write_output(path: &Path, input: &Path, source: &str) -> Result<(), String> {
    if let (Ok(out), Ok(input)) = (fs::canonicalize(path), fs::canonicalize(input))
        && out == input
    {
        return Err("出力先が解答のファイルと同じ".to_owned());
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".{}.tmp", std::process::id()));
    fs::write(&temporary, source)
        .and_then(|()| fs::rename(&temporary, path))
        .map_err(|err| {
            let _ = fs::remove_file(&temporary);
            format!("{}: {err}", path.display())
        })
}

#[cfg(test)]
mod tests;
