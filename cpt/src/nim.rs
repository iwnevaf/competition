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
        // Nim はオプションのパスにある `$` を変数とみなす。
        let path = |option: &str, path: PathBuf| match path.to_str() {
            Some(path) => format!("{option}{}", path.replace('$', "$$")).into(),
            None => {
                let mut argument = std::ffi::OsString::from(option);
                argument.push(path);
                argument
            }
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
        .current_dir(solution.parent().unwrap_or(Path::new(".")))
        .stdin(Stdio::null())
        .stdout(std::io::stderr())
        .status()
        .map_err(cannot_run)?;
    if !status.success() {
        return Err(format!("{} のコンパイルに失敗した", solution.display()));
    }
    Ok(output.executable())
}

/// 行ごとに元の場所を覚えているソース。
#[derive(Default)]
pub struct Source {
    text: String,
    origins: Vec<(PathBuf, usize)>,
}

impl Source {
    /// ソースの内容。
    pub fn text(&self) -> &str {
        &self.text
    }

    /// `file` の `number` 行目（1 始まり）を足す。
    fn push(&mut self, line: &str, file: &Path, number: usize) {
        self.text.push_str(line);
        self.text.push('\n');
        self.origins.push((file.to_owned(), number));
    }

    fn append(&mut self, other: &Source) {
        self.text.push_str(&other.text);
        self.origins.extend_from_slice(&other.origins);
    }

    /// コンパイラの出力にある `stdinfile.nim(行, 桁)` を、元のファイルと行に直す。
    fn locate(&self, message: &str) -> String {
        let marker = "stdinfile.nim(";
        let mut parts = message.split(marker);
        let mut output = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            let digits = part.bytes().take_while(u8::is_ascii_digit).count();
            let origin = part[..digits]
                .parse::<usize>()
                .ok()
                .and_then(|line| self.origins.get(line.checked_sub(1)?));
            match origin {
                Some((file, line)) => {
                    output.push_str(&format!("{}({line}{}", file.display(), &part[digits..]));
                }
                None => {
                    output.push_str(marker);
                    output.push_str(part);
                }
            }
        }
        output
    }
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
    let source = expand(header, file, &solution, &load(library)?)?;
    let output = Output::new(work.join("nim-bundled"))?;
    let submit = work.join("submit.nim");
    let io = |err: std::io::Error| format!("{}: {err}", submit.display());
    fs::write(&submit, source.text()).map_err(io)?;
    // 標準入力から渡すと、解答の隣にファイルを作らずに、作業ディレクトリの nim.cfg が使われる。
    let dir = file.parent().unwrap_or(Path::new("."));
    let cache = output.dir.join("nimcache");
    // 前回の記録を読まないように、先に消す。
    let record = cache.join("solution.json");
    if record.exists() {
        fs::remove_file(&record).map_err(|err| format!("{}: {err}", record.display()))?;
    }
    let result = output
        .command(true)
        // エラーの場所を直せるように、設定によらず `stdinfile.nim` の前にパスを付けさせない。
        .args(["--listFullPaths:off", "-d:nimBetterRun", "-"])
        .current_dir(dir)
        .stdin(File::open(&submit).map_err(io)?)
        .output()
        .map_err(cannot_run)?;
    if !result.status.success() {
        let message = [result.stdout, result.stderr].concat();
        return Err(format!(
            "展開したコードのコンパイルに失敗した\n{}",
            source.locate(&String::from_utf8_lossy(&message))
        ));
    }
    let text = fs::read_to_string(&record).map_err(|err| format!("{}: {err}", record.display()))?;
    let unknown = || format!("{}: 依存の記録を読み取れない", record.display());
    let files = dependencies(&text, dir).ok_or_else(unknown)?;
    if let Some(path) = local_dependency(&files, &cache).ok_or_else(unknown)? {
        return Err(format!(
            "提出先にないファイルを使っている: {}",
            path.display()
        ));
    }
    let bundle = Bundle {
        warnings: crate::size_warning(source.text.len(), crate::SIZE_LIMIT)
            .into_iter()
            .collect(),
        source: source.text,
    };
    Ok((bundle, output.executable()))
}

/// `-d:nimBetterRun` で nimcache に残る記録から、コンパイルに使ったファイルを取り出す。
///
/// `depfiles` には Nim のソース・設定と `staticRead` で読んだファイルが、`compile` には C のソースが並ぶ。
/// どちらも、パスとハッシュ・コマンドの組である。相対パスは `dir` から解決する。
/// 記録の形が想定と違えば `None` を返す。
fn dependencies(record: &str, dir: &Path) -> Option<Vec<PathBuf>> {
    let mut paths = Vec::new();
    let mut sections = 0;
    // 対象の配列の中にいる間の、`[` の深さ。
    let mut depth = 0;
    for line in record.lines().map(str::trim) {
        if depth == 0 {
            let name = line.strip_suffix(": [");
            if name.is_some_and(|name| ["\"depfiles\"", "\"compile\""].contains(&name)) {
                sections += 1;
                depth = 1;
            } else if ["\"depfiles\"", "\"compile\""]
                .iter()
                .any(|name| line.starts_with(name))
            {
                // 空の配列は 1 行で書かれる。
                line.trim_end_matches(',').ends_with(": []").then_some(())?;
                sections += 1;
            }
        } else if line == "[" {
            depth += 1;
        } else if line == "]" || line == "]," {
            depth -= 1;
        } else if let Some(path) = line.strip_suffix(',') {
            // 組の 1 つ目だけが `,` で終わる。
            paths.push(dir.join(decode_json(path.strip_prefix('"')?)?));
        }
    }
    (sections == 2 && depth == 0).then_some(paths)
}

/// 提出先にないファイルを返す。
///
/// Nim 本体・nimble のパッケージ・設定ファイル・`cache` に生成されたもののほかは、すべて提出先にないとみなす。
/// Nim 本体の場所が分からなければ、外側の `None` を返す。
fn local_dependency(files: &[PathBuf], cache: &Path) -> Option<Option<PathBuf>> {
    let real = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let cache = real(cache);
    let files: Vec<PathBuf> = files.iter().map(|path| real(path)).collect();
    // `system.nim` は必ず最初に読まれる。配布物では `lib/` の隣の `compiler/` と `dist/` にもソースがある。
    let lib = files
        .iter()
        .find(|path| path.ends_with("system.nim"))?
        .parent()?;
    let mut nim = vec![lib.to_owned()];
    if lib.ends_with("lib") {
        nim.extend(["compiler", "dist"].map(|dir| lib.with_file_name(dir)));
    }
    let is_package = |path: &Path| {
        let parts: Vec<_> = path.iter().collect();
        parts.windows(2).any(|pair| {
            [".nimble", "nimble", "nimbledeps"]
                .iter()
                .any(|dir| pair[0] == *dir)
                && ["pkgs", "pkgs2"].iter().any(|dir| pair[1] == *dir)
        })
    };
    let missing = files
        .iter()
        .find(|path| {
            !(path.ends_with("nim.cfg")
                || path.ends_with("config.nims")
                || path.starts_with(&cache)
                || nim.iter().any(|dir| path.starts_with(dir))
                || is_package(path))
        })
        .cloned();
    Some(missing)
}

/// `root/nim/src/competition.nim` の `import` の順に、モジュールを 1 つに連結する。
///
/// 文書の行と、ライブラリ内のモジュールを指す `import`・`export` を除く。
pub fn load(root: &Path) -> Result<Source, String> {
    let src = root.join("nim").join("src");
    let read =
        |path: &Path| fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()));
    let entry_path = src.join("competition.nim");
    let entry = read(&entry_path)?;
    let modules: Vec<&str> = entry.lines().filter_map(internal_import).collect();
    let mut output = Source::default();
    let mut append = |path: &Path, text: &str| {
        let mut kept = Source::default();
        for (index, line) in text.lines().enumerate() {
            if !is_doc(line) && !is_internal(line, &modules) {
                kept.push(line, path, index + 1);
            }
        }
        if let Some(line) = competition_import(&kept.text) {
            return Err(format!("{} に展開できない行がある: {line}", path.display()));
        }
        output.append(&kept);
        Ok(())
    };
    for module in &modules {
        let path = src.join("competition").join(format!("{module}.nim"));
        append(&path, &read(&path)?)?;
    }
    append(&entry_path, &entry)?;
    Ok(output)
}

/// 解答の `import competition` だけの行をライブラリの中身で置き換え、先頭に `header` を置く。
///
/// `file` は解答のパスで、エラーの場所を示すのに使う。BOM は除く。
/// ほかの形で `competition` を `import` していればエラーを返す。
pub fn expand(
    header: &str,
    file: &Path,
    solution: &str,
    library: &Source,
) -> Result<Source, String> {
    let solution = solution.strip_prefix('\u{feff}').unwrap_or(solution);
    let code = code_only(solution);
    let mut output = Source::default();
    header.lines().for_each(|line| output.push(line, file, 1));
    let mut rest = String::new();
    let mut expanded = false;
    for (index, (line, code)) in solution.lines().zip(code.lines()).enumerate() {
        if code.trim_end() == "import competition" && line.trim_end() == code.trim_end() {
            if expanded {
                return Err("import competition は 1 回だけ書く".to_owned());
            }
            expanded = true;
            output.append(library);
        } else {
            output.push(line, file, index + 1);
            rest.push_str(line);
        }
        rest.push('\n');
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
    let refers = |statement: &str| {
        // `:` の後に続く文も調べる（`when true: import …`）。
        let start = statement.split_inclusive(':').find_map(|part| {
            let offset = part.as_ptr() as usize - statement.as_ptr() as usize;
            let keyword = part.split_whitespace().next()?;
            ["import", "from", "include"]
                .contains(&keyword)
                .then_some(offset)
        });
        let Some(start) = start else { return false };
        let statement = statement[start..].trim();
        let modules = if statement.starts_with("from") {
            statement.split(" import").next().unwrap_or("")
        } else {
            statement.split(" except ").next().unwrap_or("")
        };
        modules
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|word| word == "competition")
    };
    source.lines().enumerate().find_map(|(index, original)| {
        let line = code[index];
        let (complete, last) = line.rsplit_once(';').unwrap_or(("", line));
        // 字下げの深い行と、`,` に続く行は、行末の文の続き。
        let mut statement = last.trim_end().to_owned();
        for next in code[index + 1..]
            .iter()
            .filter(|next| !next.trim().is_empty())
        {
            if statement.contains(';') || indent(next) <= indent(line) && !statement.ends_with(',')
            {
                break;
            }
            statement.push(' ');
            statement.push_str(next.trim());
        }
        let last = statement.split(';').next().unwrap_or("");
        complete
            .split(';')
            .chain([last])
            .any(refers)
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
