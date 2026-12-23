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

/// Nim の解答の問題名として使えるかを確かめる。
///
/// ファイル名がモジュール名になるので、英字で始まり、英数字と `_` だけからなり、`_` が連続しない名前に限る。
/// `competition` はライブラリと重なるので使えない。大文字小文字を区別しないファイルシステムもあるので、`Competition` なども除く。
pub fn validate_nim_name(name: &str) -> Result<(), String> {
    validate_name(name)?;
    let valid = name.starts_with(|c: char| c.is_ascii_alphabetic())
        && !name.contains('-')
        && !name.contains("__")
        && !name.eq_ignore_ascii_case("competition");
    if valid {
        Ok(())
    } else {
        Err(format!(
            "Nim の解答に使えない名前: {name:?}（英字で始め、英数字と連続しない _ だけを使う。competition は使えない）"
        ))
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

/// 解答の言語。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// Rust。
    Rust,
    /// Nim。
    Nim,
}

impl Language {
    /// `--lang` の値を読む。
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "rust" => Ok(Language::Rust),
            "nim" => Ok(Language::Nim),
            _ => Err(format!("--lang には rust か nim を指定する: {text}")),
        }
    }
}

/// `cpt bundle` の引数をパスとみなすか。`/` を含むか、`.rs` か `.nim` で終わる。
pub fn is_path(argument: &str) -> bool {
    argument.contains('/') || argument.ends_with(".rs") || argument.ends_with(".nim")
}

/// 解答のパスから言語を決める。`.nim` なら Nim、それ以外は Rust。`language` と食い違えば失敗する。
pub fn language_of(path: &Path, language: Option<Language>) -> Result<Language, String> {
    let actual = if path.extension().is_some_and(|extension| extension == "nim") {
        Language::Nim
    } else {
        Language::Rust
    };
    if language.is_some_and(|language| language != actual) {
        return Err(format!("--lang と拡張子が食い違う: {}", path.display()));
    }
    Ok(actual)
}

/// 問題名 `name` の解答のパス。
pub fn solution_of(contest: &Path, name: &str, language: Language) -> PathBuf {
    match language {
        Language::Rust => contest.join("src").join("bin").join(format!("{name}.rs")),
        Language::Nim => contest.join("nim").join(format!("{name}.nim")),
    }
}

/// 問題名 `name` の生成物を置く場所。
pub fn work_dir(contest: &Path, name: impl AsRef<Path>) -> PathBuf {
    contest.join("target").join("cpt").join(name)
}

/// 問題名 `name` にある解答をすべて返す。`language` があれば、その言語だけを調べる。
///
/// 1 つもなければ失敗する。
pub fn solutions_of(
    contest: &Path,
    name: &str,
    language: Option<Language>,
) -> Result<Vec<(Language, PathBuf)>, String> {
    validate_name(name)?;
    let candidates: Vec<_> = [Language::Rust, Language::Nim]
        .into_iter()
        .filter(|candidate| language.is_none_or(|language| language == *candidate))
        .map(|language| (language, solution_of(contest, name, language)))
        .collect();
    let found: Vec<_> = candidates
        .iter()
        .filter(|(_, path)| path.is_file())
        .cloned()
        .collect();
    if found.is_empty() {
        let paths: Vec<_> = candidates
            .iter()
            .map(|(_, path)| path.display().to_string())
            .collect();
        return Err(format!("解答 {} がない", paths.join("・")));
    }
    if matches!(found[..], [(Language::Nim, _)]) {
        validate_nim_name(name)?;
    }
    Ok(found)
}

/// 問題名 `name` の解答を 1 つに決める。両方の言語にあり、`language` がなければ失敗する。
pub fn solution_in(
    contest: &Path,
    name: &str,
    language: Option<Language>,
) -> Result<(Language, PathBuf), String> {
    let mut found = solutions_of(contest, name, language)?;
    if found.len() > 1 {
        return Err(format!(
            "{name} の解答が Rust と Nim の両方にある（--lang rust か --lang nim で選ぶ）"
        ));
    }
    Ok(found.remove(0))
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
/// Nim の設定には `library` の場所を書く。
/// 解答を 1 つ処理するたびに `report` を呼ぶので、途中で失敗しても、それまでの結果は伝わる。
pub fn apply_template(
    template: &Path,
    contest: &Path,
    library: &Path,
    language: Language,
    names: &[String],
    force: bool,
    mut report: impl FnMut(Applied),
) -> Result<(), String> {
    if names.is_empty() {
        return Err("問題名を指定する".to_owned());
    }
    let (validate, files): (fn(&str) -> _, _) = match language {
        Language::Rust => (
            validate_name,
            &["Cargo.toml", "rust-toolchain.toml", ".gitignore"][..],
        ),
        Language::Nim => (validate_nim_name, &[".gitignore"][..]),
    };
    names.iter().try_for_each(|name| validate(name))?;
    let solution = solution_of(template, "a", language);
    let dir = match language {
        Language::Rust => contest.join("src").join("bin"),
        Language::Nim => contest.join("nim"),
    };
    fs::create_dir_all(&dir).map_err(io(&dir))?;
    for file in files {
        let target = contest.join(file);
        if !target.exists() {
            fs::copy(template.join(file), &target).map_err(io(&target))?;
        }
    }
    let config = dir.join("nim.cfg");
    if language == Language::Nim && !config.exists() {
        let source = template.join("nim").join("nim.cfg");
        let text = fs::read_to_string(&source).map_err(io(&source))?;
        fs::write(&config, nim_config(&text, contest, library)).map_err(io(&config))?;
    }
    names.iter().try_for_each(|name| {
        let target = solution_of(contest, name, language);
        if target.exists() && !force {
            report(Applied::Skipped(target));
        } else {
            fs::copy(&solution, &target).map_err(io(&target))?;
            report(Applied::Created(target));
        }
        Ok(())
    })
}

/// 雛形の `nim.cfg` に、`library` の場所を書き入れる。
///
/// 雛形は、隣の `competition` を相対パスで指す。そこにライブラリがなければ絶対パスに直す。
/// `nim.cfg` では `$` が変数を表すので、`$$` と書く。
fn nim_config(text: &str, contest: &Path, library: &Path) -> String {
    let real = |path: &Path| {
        fs::canonicalize(path)
            .or_else(|_| std::path::absolute(path))
            .unwrap_or_else(|_| path.to_owned())
    };
    let library = real(library);
    if real(contest).with_file_name("competition") == library {
        return text.to_owned();
    }
    let path = library.display().to_string();
    text.replace(
        "$config/../../competition",
        &path
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('$', "$$"),
    )
}

/// 入出力のエラーにパスを添える。
fn io(path: &Path) -> impl FnOnce(std::io::Error) -> String + '_ {
    move |err| format!("{}: {err}", path.display())
}

#[cfg(test)]
mod tests;
