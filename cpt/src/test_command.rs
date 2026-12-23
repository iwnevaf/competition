//! `cpt test`: テストケースで解答を検証する。

use crate::judge::{self, Case, Mismatch, Outcome};
use crate::project::{self, Language};
use crate::{Options, bundle, bundle_nim, nim};
use std::fs;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::Duration;

/// 表示する行数の上限（入力・期待出力・出力のそれぞれ）。
const SHOWN_LINES: usize = 50;

/// ビルドの方式。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Build {
    /// `cargo build --release`、または `nim cpp -d:release`。
    Release,
    /// `cargo build`、または `-d:release` を外した `nim cpp`。
    Debug,
    /// 展開したコードを、`rustc -O` か `nim cpp -d:release` でコンパイルする。`codeforces` なら絞り込んで展開する。
    Bundled {
        /// モジュールを絞り込む。
        codeforces: bool,
    },
}

/// `cpt test` の指定。
#[derive(Debug)]
pub struct TestOptions {
    /// 解答用プロジェクト。
    pub contest: PathBuf,
    /// ライブラリのリポジトリ（`Build::Bundled` で使う）。
    pub library: PathBuf,
    /// 問題名。
    pub name: String,
    /// 解答の言語。`None` なら、解答がある方を使う。
    pub language: Option<Language>,
    /// 実行するケース名。空なら全ケース。
    pub cases: Vec<String>,
    /// 1 ケースの時間制限。
    pub limit: Duration,
    /// 浮動小数の許容誤差。
    pub eps: Option<f64>,
    /// ビルドの方式。
    pub build: Build,
}

/// 判定。
enum Verdict {
    Accepted,
    /// 不一致の位置と、表示用の期待出力・出力。
    WrongAnswer {
        mismatch: Mismatch,
        expected: String,
        output: String,
    },
    RuntimeError(ExitStatus),
    TimeLimitExceeded,
    /// 実行だけのケースが正常に終了した。
    Ran,
}

impl Verdict {
    fn label(&self) -> &'static str {
        match self {
            Verdict::Accepted => "AC",
            Verdict::WrongAnswer { .. } => "WA",
            Verdict::RuntimeError(_) => "RE",
            Verdict::TimeLimitExceeded => "TLE",
            Verdict::Ran => "--",
        }
    }

    /// ANSI エスケープの色番号。
    fn color(&self) -> Option<u8> {
        match self {
            Verdict::Accepted => Some(32),
            Verdict::WrongAnswer { .. } => Some(31),
            Verdict::RuntimeError(_) | Verdict::TimeLimitExceeded => Some(33),
            Verdict::Ran => None,
        }
    }
}

/// ケースを集め、ビルドして実行し、結果を標準出力に書く。すべて通れば `true` を返す。
///
/// ケースの指定・ビルドの誤りなど、判定まで進めない場合は `Err` を返す。
pub fn test(options: &TestOptions) -> Result<bool, String> {
    let (language, solution) =
        project::solution_in(&options.contest, &options.name, options.language)?;
    if language == Language::Nim && options.build == (Build::Bundled { codeforces: true }) {
        return Err("--codeforces は Nim の解答では使えない".to_owned());
    }
    let cases = select_cases(options)?;
    let work = project::work_dir(&options.contest, &options.name);
    fs::create_dir_all(&work).map_err(|err| format!("{}: {err}", work.display()))?;
    let executable = build(options, language, &solution, &work)?;

    let color = std::io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty());
    let width = cases.iter().map(|case| case.name.len()).max().unwrap_or(0);
    let cleanup = Removed(work.join(format!("actual-{}.out", std::process::id())));
    let actual = cleanup.0.as_path();
    let mut counts = [0usize; 4];
    let mut judged = 0;
    let mut max_time = Duration::ZERO;
    for case in &cases {
        let outcome = judge::run(&executable, &case.input, actual, options.limit)?;
        let (verdict, time) = match outcome {
            Outcome::TimedOut => (Verdict::TimeLimitExceeded, options.limit),
            Outcome::Exited(status, time) if !status.success() => {
                (Verdict::RuntimeError(status), time)
            }
            Outcome::Exited(_, time) => match &case.expected {
                None => (Verdict::Ran, time),
                Some(expected) => {
                    let expected = read(expected)?;
                    let output = read(actual)?;
                    match judge::compare(&expected, &output, options.eps) {
                        Ok(()) => (Verdict::Accepted, time),
                        Err(mismatch) => (
                            Verdict::WrongAnswer {
                                mismatch,
                                expected,
                                output,
                            },
                            time,
                        ),
                    }
                }
            },
        };
        max_time = max_time.max(time);
        judged += usize::from(case.expected.is_some());
        match verdict {
            Verdict::Accepted => counts[0] += 1,
            Verdict::WrongAnswer { .. } => counts[1] += 1,
            Verdict::RuntimeError(_) => counts[2] += 1,
            Verdict::TimeLimitExceeded => counts[3] += 1,
            Verdict::Ran => {}
        }

        let label = paint(&format!("{:<4}", verdict.label()), verdict.color(), color);
        println!("{label} {:<width$} {:>6} ms", case.name, time.as_millis());
        match &verdict {
            Verdict::WrongAnswer {
                mismatch,
                expected,
                output,
            } => {
                println!("     {}", describe(mismatch));
                print_block("入力", &read(&case.input)?);
                print_block("期待出力", expected);
                print_block("出力", output);
            }
            Verdict::RuntimeError(status) => println!("     {}", describe_status(status)),
            Verdict::Ran => print_block("出力", &read(actual)?),
            Verdict::Accepted | Verdict::TimeLimitExceeded => {}
        }
    }

    let failures: Vec<String> = ["WA", "RE", "TLE"]
        .iter()
        .zip(&counts[1..])
        .filter(|(_, count)| **count > 0)
        .map(|(label, count)| format!("{label} {count}"))
        .collect();
    let detail = if failures.is_empty() {
        String::new()
    } else {
        format!("（{}）", failures.join("、"))
    };
    println!(
        "{}/{judged} AC{detail}、最大 {} ms",
        counts[0],
        max_time.as_millis()
    );
    Ok(failures.is_empty())
}

/// 破棄するときにファイルを消す。途中で失敗して戻る場合も片付ける。
struct Removed(PathBuf);

impl Drop for Removed {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// `cases/<NAME>/` から、指定されたケースを自然順に選ぶ。
fn select_cases(options: &TestOptions) -> Result<Vec<Case>, String> {
    let dir = options.contest.join("cases").join(&options.name);
    if !dir.is_dir() {
        return Err(format!("ケースがない: {}", dir.display()));
    }
    let (cases, warnings) = judge::collect_cases(&dir)?;
    for warning in warnings {
        eprintln!("warning: {warning}");
    }
    let missing: Vec<&str> = options
        .cases
        .iter()
        .filter(|name| !cases.iter().any(|case| &case.name == *name))
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "ケースがない: {}（{}）",
            missing.join(", "),
            dir.display()
        ));
    }
    let cases: Vec<Case> = cases
        .into_iter()
        .filter(|case| options.cases.is_empty() || options.cases.contains(&case.name))
        .collect();
    if cases.is_empty() {
        return Err(format!("ケースがない: {}", dir.display()));
    }
    Ok(cases)
}

/// 実行ファイルを作り、そのパスを返す。
fn build(
    options: &TestOptions,
    language: Language,
    solution: &Path,
    work: &Path,
) -> Result<PathBuf, String> {
    let bundle_options = |codeforces| Options {
        file: solution.to_owned(),
        language,
        contest: options.contest.clone(),
        library: options.library.clone(),
        codeforces,
        allow_unpublished: true,
    };
    if language == Language::Nim {
        return match options.build {
            Build::Release | Build::Debug => {
                nim::build(solution, work, options.build == Build::Release)
            }
            Build::Bundled { codeforces } => {
                let (bundled, executable) =
                    bundle_nim(&bundle_options(codeforces), solution, work)?;
                for warning in &bundled.warnings {
                    eprintln!("warning: {warning}");
                }
                Ok(executable)
            }
        };
    }
    match options.build {
        Build::Release | Build::Debug => {
            let mut command = Command::new("cargo");
            command.args(["build", "--bin", &options.name]);
            if options.build == Build::Release {
                command.arg("--release");
            }
            let output = command
                .arg("--message-format=json-render-diagnostics")
                .current_dir(&options.contest)
                .stdin(Stdio::null())
                .stderr(Stdio::inherit())
                .output()
                .map_err(|err| format!("cargo を実行できない: {err}"))?;
            if !output.status.success() {
                return Err(format!("{} のビルドに失敗した", options.name));
            }
            executable_of(&String::from_utf8_lossy(&output.stdout), &options.name)
                .ok_or_else(|| "ビルドした実行ファイルが見つからない".to_owned())
        }
        Build::Bundled { codeforces } => {
            let bundled = bundle(&bundle_options(codeforces))?;
            for warning in &bundled.warnings {
                eprintln!("warning: {warning}");
            }
            let source = work.join("submit.rs");
            fs::write(&source, &bundled.source)
                .map_err(|err| format!("{}: {err}", source.display()))?;
            let executable = work.join(format!("solution{}", std::env::consts::EXE_SUFFIX));
            let status = Command::new("rustc")
                .args(["--edition=2024", "-O", "--crate-name", "solution"])
                .arg(&source)
                .arg("-o")
                .arg(&executable)
                .current_dir(&options.contest)
                .stdin(Stdio::null())
                .status()
                .map_err(|err| format!("rustc を実行できない: {err}"))?;
            if !status.success() {
                return Err("展開したコードのコンパイルに失敗した".to_owned());
            }
            Ok(executable)
        }
    }
}

/// `cargo build --message-format=json` の出力から、`name` の実行ファイルのパスを取り出す。
fn executable_of(messages: &str, name: &str) -> Option<PathBuf> {
    messages
        .lines()
        .filter(|line| line.contains("\"reason\":\"compiler-artifact\""))
        .filter(|line| line.contains("\"kind\":[\"bin\"]"))
        .filter(|line| line.contains(&format!("\"name\":\"{name}\"")))
        .find_map(|line| json_string(line, "executable"))
        .map(PathBuf::from)
}

/// 1 行の JSON から、キー `key` の文字列の値を取り出す。
fn json_string(line: &str, key: &str) -> Option<String> {
    let start = line.find(&format!("\"{key}\":\""))? + key.len() + 4;
    decode_json(&line[start..])
}

/// 開く引用符の直後から始まる JSON の文字列を、閉じる引用符まで読む。
pub(crate) fn decode_json(text: &str) -> Option<String> {
    let mut value = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(value),
            '\\' => match chars.next()? {
                'n' => value.push('\n'),
                't' => value.push('\t'),
                'u' => {
                    let code: String = chars.by_ref().take(4).collect();
                    value.push(char::from_u32(u32::from_str_radix(&code, 16).ok()?)?);
                }
                other => value.push(other),
            },
            c => value.push(c),
        }
    }
    None
}

fn read(path: &Path) -> Result<String, String> {
    fs::read(path)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|err| format!("{}: {err}", path.display()))
}

fn paint(text: &str, code: Option<u8>, enabled: bool) -> String {
    match code {
        Some(code) if enabled => format!("\x1b[{code}m{text}\x1b[0m"),
        _ => text.to_owned(),
    }
}

fn print_block(title: &str, text: &str) {
    println!("     --- {title} ---");
    let (lines, omitted) = judge::head(text, SHOWN_LINES);
    for line in lines {
        println!("     {line}");
    }
    if omitted > 0 {
        println!("     （ほか {omitted} 行）");
    }
}

fn describe(mismatch: &Mismatch) -> String {
    let side = |token: &Option<judge::Token>| match token {
        Some(token) => (
            format!("{} 行目", token.line),
            format!("\"{}\"", token.text),
        ),
        None => ("なし".to_owned(), "なし".to_owned()),
    };
    let (expected_line, expected) = side(&mismatch.expected);
    let (actual_line, actual) = side(&mismatch.actual);
    format!(
        "最初の不一致: {} 番目のトークン（期待出力 {expected_line}、出力 {actual_line}）: 期待 {expected}、出力 {actual}",
        mismatch.index
    )
}

fn describe_status(status: &ExitStatus) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return format!("シグナル {signal} で終了した");
        }
    }
    match status.code() {
        Some(code) => format!("終了コード {code}"),
        None => status.to_string(),
    }
}

#[cfg(test)]
mod tests;
