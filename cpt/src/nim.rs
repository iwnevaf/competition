//! Nim の解答のコンパイルと展開。

use crate::Bundle;
use crate::test_command::decode_json;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// 提出先と同じコンパイルの引数（`docs/nim/conventions.md` の「コンパイル条件」）。
const FLAGS: [&str; 3] = [
    "--opt:speed",
    "--multimethods:on",
    "--warning[SmallLshouldNotBeUsed]:off",
];

/// 生成物の置き場。同じ場所で同時にコンパイルしないように、破棄するまでロックする。
struct Output {
    dir: PathBuf,
    _lock: File,
}

impl Output {
    /// `dir` に `nimcache` と実行ファイル `solution` を作る。
    fn new(dir: PathBuf) -> Result<Self, String> {
        let io = |err: std::io::Error| format!("{}: {err}", dir.display());
        fs::create_dir_all(&dir).map_err(io)?;
        let lock = File::create(dir.join(".lock")).map_err(io)?;
        lock.lock().map_err(io)?;
        Ok(Self { dir, _lock: lock })
    }

    fn command(&self, release: bool) -> Command {
        let path = |option: &str, path: PathBuf| {
            let mut argument = std::ffi::OsString::from(option);
            argument.push(path);
            argument
        };
        let mut command = Command::new("nim");
        command
            .arg("cpp")
            .args(release.then_some("-d:release"))
            .args(FLAGS)
            .arg("--hints:off")
            .arg(path("--nimcache:", self.dir.join("nimcache")))
            .arg(path("-o:", self.executable()));
        command
    }

    fn executable(&self) -> PathBuf {
        self.dir
            .join(format!("solution{}", std::env::consts::EXE_SUFFIX))
    }
}

fn cannot_run(err: std::io::Error) -> String {
    format!("nim を実行できない: {err}")
}

/// 解答をそのままコンパイルし、実行ファイルのパスを返す。コンパイラの出力は標準エラー出力に流す。
pub(crate) fn build(solution: &Path, work: &Path, release: bool) -> Result<PathBuf, String> {
    let mode = if release { "nim-release" } else { "nim-debug" };
    let output = Output::new(work.join(mode))?;
    let status = output
        .command(release)
        .arg(solution)
        .stdin(Stdio::null())
        .stdout(std::io::stderr())
        .status()
        .map_err(cannot_run)?;
    if !status.success() {
        return Err(format!("{} のコンパイルに失敗した", solution.display()));
    }
    Ok(output.executable())
}

/// 解答を展開し、`work` でコンパイルできることを確かめる。展開したコードは `work/submit.nim` にも置く。
///
/// 戻り値の 2 つ目は、展開したコードの実行ファイル。
pub(crate) fn bundle(
    file: &Path,
    library: &Path,
    header: &str,
    work: &Path,
) -> Result<(Bundle, PathBuf), String> {
    let solution = fs::read_to_string(file).map_err(|err| format!("{}: {err}", file.display()))?;
    let source = expand(header, &solution, &load(library)?)?;
    let output = Output::new(work.join("nim-bundled"))?;
    let submit = work.join("submit.nim");
    let io = |err: std::io::Error| format!("{}: {err}", submit.display());
    fs::write(&submit, &source).map_err(io)?;
    // 標準入力から渡すと、解答の隣にファイルを作らずに、作業ディレクトリの nim.cfg が使われる。
    let dir = file.parent().unwrap_or(Path::new("."));
    let result = output
        .command(true)
        .args(["-d:nimBetterRun", "-"])
        .current_dir(dir)
        .stdin(File::open(&submit).map_err(io)?)
        .output()
        .map_err(cannot_run)?;
    if !result.status.success() {
        return Err(format!(
            "展開したコードのコンパイルに失敗した（stdinfile.nim は {}）\n{}{}",
            submit.display(),
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    let record = output.dir.join("nimcache").join("solution.json");
    let record =
        fs::read_to_string(&record).map_err(|err| format!("{}: {err}", record.display()))?;
    if let Some(path) = local_dependency(&dependencies(&record), dir) {
        return Err(format!(
            "提出先にないファイルを使っている: {}",
            path.display()
        ));
    }
    let bundle = Bundle {
        warnings: crate::size_warning(source.len(), crate::SIZE_LIMIT)
            .into_iter()
            .collect(),
        source,
    };
    Ok((bundle, output.executable()))
}

/// `-d:nimBetterRun` で nimcache に残る記録から、コンパイルに使ったファイルを取り出す。
fn dependencies(record: &str) -> Vec<PathBuf> {
    record
        .lines()
        .skip_while(|line| line.trim() != "\"depfiles\": [")
        .filter_map(|line| decode_json(line.trim().strip_prefix('"')?))
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .collect()
}

/// 解答のディレクトリかライブラリにあるソースを返す。Nim 本体と nimble のパッケージは除く。
///
/// `nim.cfg` は `--library` と別の写しを指せるので、ライブラリは場所ではなく末尾のパスで見分ける。
fn local_dependency(files: &[PathBuf], dir: &Path) -> Option<PathBuf> {
    let real = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let dir = real(dir);
    let is_library = |path: &Path| {
        path.ends_with("src/competition.nim")
            || path
                .parent()
                .is_some_and(|dir| dir.ends_with("src/competition"))
    };
    let files: Vec<PathBuf> = files.iter().map(|path| real(path)).collect();
    let nim = files
        .iter()
        .find(|path| path.ends_with("lib/system.nim"))
        .and_then(|path| path.ancestors().nth(2));
    files
        .iter()
        .filter(|path| !path.ends_with("nim.cfg") && !path.ends_with("config.nims"))
        .filter(|path| nim.is_none_or(|nim| !path.starts_with(nim)))
        .filter(|path| {
            !path.iter().any(|part| {
                ["pkgs", "pkgs2", "nimbledeps"]
                    .iter()
                    .any(|dir| part == *dir)
            })
        })
        .find(|path| path.starts_with(&dir) || is_library(path))
        .cloned()
}

/// `root/nim/src/competition.nim` の `import` の順に、モジュールを 1 つに連結する。
///
/// 文書の行と、ライブラリ内のモジュールを指す `import`・`export` を除く。
pub fn load(root: &Path) -> Result<String, String> {
    let src = root.join("nim").join("src");
    let read = |path: PathBuf| {
        fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))
    };
    let entry = read(src.join("competition.nim"))?;
    let modules: Vec<&str> = entry.lines().filter_map(internal_import).collect();
    let mut output = String::new();
    let mut append = |name: &str, text: &str| {
        let kept: String = text
            .lines()
            .filter(|line| !is_doc(line) && !is_internal(line, &modules))
            .flat_map(|line| [line, "\n"])
            .collect();
        match competition_import(&kept) {
            Some(line) => Err(format!("{name} に展開できない行がある: {line}")),
            None => {
                output.push_str(&kept);
                Ok(())
            }
        }
    };
    for module in &modules {
        let file = format!("{module}.nim");
        append(&file, &read(src.join("competition").join(&file))?)?;
    }
    append("competition.nim", &entry)?;
    Ok(output)
}

/// 解答の `import competition` だけの行をライブラリの中身で置き換え、先頭に `header` を置く。
///
/// ほかの形で `competition` を `import` していればエラーを返す。
pub fn expand(header: &str, solution: &str, library: &str) -> Result<String, String> {
    let code = code_only(solution);
    let mut output = header.to_owned();
    let mut rest = String::new();
    let mut expanded = false;
    for (line, code) in solution.lines().zip(code.lines()) {
        if code.trim_end() == "import competition" && line.trim_end() == code.trim_end() {
            if expanded {
                return Err("import competition は 1 回だけ書く".to_owned());
            }
            expanded = true;
            output.push_str(library);
            rest.push('\n');
        } else {
            output.push_str(line);
            output.push('\n');
            rest.push_str(line);
            rest.push('\n');
        }
    }
    match competition_import(&rest) {
        Some(line) => Err(format!(
            "import competition は、行頭から単独の行に書く: {line}"
        )),
        None => Ok(output),
    }
}

fn is_doc(line: &str) -> bool {
    line.trim_start().starts_with("##")
}

fn internal_import(line: &str) -> Option<&str> {
    line.strip_prefix("import competition/").map(str::trim_end)
}

fn is_internal(line: &str, modules: &[&str]) -> bool {
    internal_import(line).is_some_and(|name| modules.contains(&name))
        || line
            .strip_prefix("export ")
            .is_some_and(|name| modules.contains(&name.trim()))
}

/// `competition` かその中のモジュールを指す `import`・`from`・`include` があれば、その最初の行を返す。
fn competition_import(source: &str) -> Option<&str> {
    let code = code_only(source);
    let code: Vec<&str> = code.lines().collect();
    let indent = |line: &str| line.len() - line.trim_start().len();
    source.lines().enumerate().find_map(|(index, original)| {
        let line = code[index];
        let start = line.split_inclusive([';', ':']).find_map(|part| {
            let offset = part.as_ptr() as usize - line.as_ptr() as usize;
            let keyword = part.split_whitespace().next()?;
            ["import", "from", "include"]
                .contains(&keyword)
                .then_some(offset)
        })?;
        // 字下げの深い行と、`,` に続く行は、同じ文の続き。
        let mut statement = line[start..].trim().to_owned();
        for next in code[index + 1..]
            .iter()
            .filter(|next| !next.trim().is_empty())
        {
            if indent(next) <= indent(line) && !statement.ends_with(',') {
                break;
            }
            statement.push(' ');
            statement.push_str(next.trim());
        }
        let modules = if statement.starts_with("from") {
            statement.split(" import").next().unwrap_or("")
        } else {
            statement.split(" except ").next().unwrap_or("")
        };
        modules
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|word| word == "competition")
            .then_some(original)
    })
}

/// コメントと、文字列・文字のリテラルの中身を空白に置き換える。行の数は変わらない。
fn code_only(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let at = |i: usize, text: &str| {
        text.chars()
            .enumerate()
            .all(|(k, c)| chars.get(i + k) == Some(&c))
    };
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut output = String::with_capacity(source.len());
    let mut i = 0;
    while i < chars.len() {
        let after_word = i > 0 && is_word(chars[i - 1]);
        let end = if at(i, "#[") || at(i, "##[") {
            let (open, close) = if at(i, "##[") {
                ("##[", "]##")
            } else {
                ("#[", "]#")
            };
            let mut depth = 1;
            let mut j = i + open.len();
            while j < chars.len() && depth > 0 {
                if at(j, close) {
                    depth -= 1;
                    j += close.len();
                } else if at(j, open) {
                    depth += 1;
                    j += open.len();
                } else {
                    j += 1;
                }
            }
            j
        } else if chars[i] == '#' {
            (i..chars.len())
                .find(|&j| chars[j] == '\n')
                .unwrap_or(chars.len())
        } else if at(i, "\"\"\"") {
            // 閉じる直前の `"` は中身に含まれるので、最後の 3 つで閉じる。
            (i + 3..chars.len())
                .find(|&j| at(j, "\"\"\"") && !at(j + 1, "\"\"\""))
                .map_or(chars.len(), |j| j + 3)
        } else if chars[i] == '"' {
            // 識別子に続く文字列（`r"…"` など）では `\` が特別な意味を持たず、`""` が `"` を表す。
            let mut j = i + 1;
            while j < chars.len() && chars[j] != '\n' {
                if after_word && at(j, "\"\"") || !after_word && chars[j] == '\\' {
                    j += 2;
                } else if chars[j] == '"' {
                    j += 1;
                    break;
                } else {
                    j += 1;
                }
            }
            j.min(chars.len())
        } else if chars[i] == '\'' && !after_word {
            let first = if at(i + 1, "\\") { i + 3 } else { i + 2 };
            (first..chars.len())
                .take_while(|&j| chars[j] != '\n')
                .find(|&j| chars[j] == '\'')
                .map_or(i + 1, |j| j + 1)
        } else {
            output.push(chars[i]);
            i += 1;
            continue;
        };
        output.extend(
            chars[i..end]
                .iter()
                .map(|&c| if c == '\n' { '\n' } else { ' ' }),
        );
        i = end;
    }
    output
}

#[cfg(test)]
mod tests;
