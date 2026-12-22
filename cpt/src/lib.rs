//! 解答用プロジェクトのコマンド `cpt`。解答とライブラリを 1 ファイルにまとめる展開もここにある。

mod check;
mod expand;
mod git;
pub mod judge;
pub mod project;
pub mod test_command;

pub use expand::{Library, declares_competition, submission};

use check::CheckProject;
use std::fs;
use std::path::{Path, PathBuf};

/// 展開の指定。
pub struct Options {
    /// 解答のソース。
    pub file: PathBuf,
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

/// 解答を展開し、解答用プロジェクトの依存でコンパイルできることを確かめる。
///
/// `codeforces` では `cargo check` をモジュール数の 2 乗以下の回数だけ実行する。
pub fn bundle(options: &Options) -> Result<Bundle, String> {
    let file = fs::canonicalize(&options.file)
        .map_err(|err| format!("{}: {err}", options.file.display()))?;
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
    let header = match git::published_url(&options.library) {
        Ok(url) => format!("// competition: {url}\n"),
        Err(reason) if options.allow_unpublished => {
            warnings.push(format!("{reason}。参照 URL を付けずに展開した"));
            "// competition: 未公開の版（参照 URL なし）\n".to_owned()
        }
        Err(reason) => return Err(reason),
    };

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
        512 * 1024
    };
    warnings.extend(size_warning(source.len(), limit));
    Ok(Bundle { source, warnings })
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
