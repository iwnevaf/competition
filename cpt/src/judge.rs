//! テストケースの収集・実行・判定（`cpt test` の部品）。

use std::cmp::Ordering;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// テストケース。
#[derive(Debug)]
pub struct Case {
    /// ケース名（拡張子なし）。
    pub name: String,
    /// 入力のファイル。
    pub input: PathBuf,
    /// 期待出力のファイル。`None` なら実行だけのケース。
    pub expected: Option<PathBuf>,
}

/// `dir` 直下の `*.in` をケースとして自然順に集める。
///
/// 戻り値の 2 つ目は、`.in` のない `.out` についての警告。ディレクトリが読めなければ失敗する。
pub fn collect_cases(dir: &Path) -> Result<(Vec<Case>, Vec<String>), String> {
    let entries = fs::read_dir(dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    let mut cases = Vec::new();
    let mut warnings = Vec::new();
    for entry in entries {
        let path = entry.map_err(|err| err.to_string())?.path();
        if !path.is_file() {
            continue;
        }
        let (Some(stem), Some(extension)) = (
            path.file_stem().and_then(|stem| stem.to_str()),
            path.extension().and_then(|ext| ext.to_str()),
        ) else {
            continue;
        };
        match extension {
            "in" => {
                let expected = path.with_extension("out");
                cases.push(Case {
                    name: stem.to_owned(),
                    expected: expected.is_file().then_some(expected),
                    input: path,
                });
            }
            "out" if !path.with_extension("in").is_file() => {
                warnings.push(format!("入力のない期待出力を無視した: {}", path.display()));
            }
            _ => {}
        }
    }
    cases.sort_by(|a, b| natural_cmp(&a.name, &b.name));
    warnings.sort();
    Ok((cases, warnings))
}

/// 自然順で比べる。数字の並びは数値として比べ、同じ値なら文字列として比べる。
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    fn chunks(text: &str) -> Vec<&str> {
        let mut result = Vec::new();
        let mut start = 0;
        let bytes = text.as_bytes();
        for i in 1..=bytes.len() {
            if i == bytes.len() || bytes[i].is_ascii_digit() != bytes[start].is_ascii_digit() {
                result.push(&text[start..i]);
                start = i;
            }
        }
        result
    }
    let key = |chunk: &str| {
        if chunk.as_bytes()[0].is_ascii_digit() {
            let digits = chunk.trim_start_matches('0');
            (0, digits.len(), digits.to_owned())
        } else {
            (1, 0, chunk.to_owned())
        }
    };
    chunks(a)
        .into_iter()
        .map(key)
        .cmp(chunks(b).into_iter().map(key))
        .then_with(|| a.cmp(b))
}

/// トークンとその行番号（1 始まり）。
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// 行番号（1 始まり）。
    pub line: usize,
    /// トークンの文字列。
    pub text: String,
}

/// 最初に食い違ったトークン。
#[derive(Debug, Clone, PartialEq)]
pub struct Mismatch {
    /// トークンの番号（1 始まり）。
    pub index: usize,
    /// 期待出力のトークン。期待出力が先に尽きたら `None`。
    pub expected: Option<Token>,
    /// 出力のトークン。出力が先に尽きたら `None`。
    pub actual: Option<Token>,
}

fn tokens(text: &str) -> impl Iterator<Item = Token> + '_ {
    text.lines().enumerate().flat_map(|(line, content)| {
        content.split_ascii_whitespace().map(move |token| Token {
            line: line + 1,
            text: token.to_owned(),
        })
    })
}

/// 2 つのトークンが一致するか。`eps` があれば、`.` を含み有限の `f64` として読める組を誤差つきで比べる。
pub fn tokens_match(expected: &str, actual: &str, eps: Option<f64>) -> bool {
    if expected == actual {
        return true;
    }
    let Some(eps) = eps else {
        return false;
    };
    if !expected.contains('.') && !actual.contains('.') {
        return false;
    }
    match (expected.parse::<f64>(), actual.parse::<f64>()) {
        (Ok(b), Ok(a)) if a.is_finite() && b.is_finite() => {
            let diff = (a - b).abs();
            diff <= eps || diff <= eps * b.abs()
        }
        _ => false,
    }
}

/// 空白区切りのトークン列として比べ、最初の不一致を返す。
pub fn compare(expected: &str, actual: &str, eps: Option<f64>) -> Result<(), Mismatch> {
    let mut expected = tokens(expected);
    let mut actual = tokens(actual);
    for index in 1.. {
        match (expected.next(), actual.next()) {
            (None, None) => return Ok(()),
            (Some(e), Some(a)) if tokens_match(&e.text, &a.text, eps) => {}
            (expected, actual) => {
                return Err(Mismatch {
                    index,
                    expected,
                    actual,
                });
            }
        }
    }
    unreachable!()
}

/// 実行の結果。
#[derive(Debug)]
pub enum Outcome {
    /// 制限時間内に終了した。
    Exited(ExitStatus, Duration),
    /// 制限時間を超えたので強制終了した。
    TimedOut,
}

/// `program` を `input` を標準入力、`output` を標準出力として実行する。標準エラー出力は引き継ぐ。
///
/// 制限時間を超えたら強制終了し、終了を待ってから返す。
pub fn run(
    program: &Path,
    input: &Path,
    output: &Path,
    limit: Duration,
) -> Result<Outcome, String> {
    let io = |path: &Path, err: std::io::Error| format!("{}: {err}", path.display());
    let stdin = File::open(input).map_err(|err| io(input, err))?;
    let stdout = File::create(output).map_err(|err| io(output, err))?;
    let start = Instant::now();
    let mut child = Command::new(program)
        .stdin(stdin)
        .stdout(stdout)
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|err| io(program, err))?;
    loop {
        let status = child.try_wait().map_err(|err| err.to_string())?;
        let elapsed = start.elapsed();
        if let Some(status) = status {
            return Ok(if elapsed <= limit {
                Outcome::Exited(status, elapsed)
            } else {
                Outcome::TimedOut
            });
        }
        if elapsed >= limit {
            let _ = child.kill();
            child.wait().map_err(|err| err.to_string())?;
            return Ok(Outcome::TimedOut);
        }
        thread::sleep(Duration::from_millis(2).min(limit - elapsed));
    }
}

/// 先頭の `lines` 行と、省略した行数。
pub fn head(text: &str, lines: usize) -> (Vec<&str>, usize) {
    let all: Vec<&str> = text.lines().collect();
    let shown = all.len().min(lines);
    (all[..shown].to_vec(), all.len() - shown)
}

#[cfg(test)]
mod tests;
