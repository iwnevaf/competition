//! `cpt` コマンド。

mod add;

use cpt::project::{self, Applied, Language};
use cpt::test_command::{Build, TestOptions, test};
use cpt::{Options, bundle, write_output};
use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str = "\
usage: cpt <COMMAND> [ARGS]

commands:
  new     テンプレートを適用する
  add     テストケースを追加する
  test    テストケースで検証する
  bundle  提出用に展開する

`cpt <COMMAND> --help` で各コマンドの使い方を表示する。";
const NEW_USAGE: &str = "usage: cpt new [-f] [--lang <rust|nim>] <NAME>...";
const TEST_USAGE: &str = "usage: cpt test <NAME> [<CASE>...] [--lang <rust|nim>] [-t <SEC>] [-e <EPS>] [--debug | --bundled [--codeforces]] [--library <DIR>]";
const BUNDLE_USAGE: &str = "usage: cpt bundle <NAME | FILE> [--lang <rust|nim>] [-o <OUT>] [--codeforces] [--library <DIR>] [--allow-unpublished]";

/// 処理を進められなかったときの終了コード。
const FAILURE: u8 = 2;

fn main() -> ExitCode {
    match run(env::args_os().skip(1).collect()) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(FAILURE)
        }
    }
}

fn run(args: Vec<OsString>) -> Result<ExitCode, String> {
    let mut args = args.into_iter();
    let command = args.next();
    let args: Vec<_> = args.collect();
    let Some(command) = command else {
        return Err(USAGE.to_owned());
    };
    match command.to_str() {
        Some("new") => new(args),
        Some("add") => add::run(args),
        Some("test") => test_command(args),
        Some("bundle") => bundle_command(args),
        Some("-h" | "--help") => {
            println!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        _ => Err(format!("不明なコマンド {}\n{USAGE}", command.display())),
    }
}

/// インストール元のライブラリのリポジトリ。
fn installed_library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

/// `--lang` に続く値を読む。
fn language(value: Option<OsString>, usage: &str) -> Result<Language, String> {
    let value = value.ok_or_else(|| format!("--lang の値がない\n{usage}"))?;
    Language::parse(&value.to_string_lossy()).map_err(|message| format!("{message}\n{usage}"))
}

fn new(args: Vec<OsString>) -> Result<ExitCode, String> {
    let mut force = false;
    let mut names = Vec::new();
    let mut options_ended = false;
    let mut lang = Language::Rust;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let arg = arg
            .into_string()
            .map_err(|arg| format!("使えない名前: {}", arg.display()))?;
        match arg.as_str() {
            _ if options_ended => names.push(arg),
            "--" => options_ended = true,
            "--lang" => lang = language(args.next(), NEW_USAGE)?,
            "-h" | "--help" => {
                println!("{NEW_USAGE}");
                return Ok(ExitCode::SUCCESS);
            }
            text if text.starts_with("-f") && text[1..].bytes().all(|b| b == b'f') => force = true,
            text if text.starts_with('-') => {
                return Err(format!("不明な引数 {text}\n{NEW_USAGE}"));
            }
            _ => names.push(arg),
        }
    }
    if names.is_empty() {
        return Err(format!("問題名を指定する\n{NEW_USAGE}"));
    }
    let library = installed_library();
    let template = Path::new(env!("CARGO_MANIFEST_DIR")).join("template");
    let contest = project::contest_dir(&library);
    project::apply_template(
        &template,
        &contest,
        &library,
        lang,
        &names,
        force,
        |applied| match applied {
            Applied::Created(path) => println!("作成: {}", path.display()),
            Applied::Skipped(path) => eprintln!("スキップ（既にある）: {}", path.display()),
        },
    )?;
    Ok(ExitCode::SUCCESS)
}

fn test_command(args: Vec<OsString>) -> Result<ExitCode, String> {
    let mut args = args.into_iter();
    let mut names = Vec::new();
    let mut limit = Duration::from_secs(2);
    let mut eps = None;
    let mut debug = false;
    let mut bundled = false;
    let mut codeforces = false;
    let mut library = None;
    let mut lang = None;
    while let Some(arg) = args.next() {
        let arg = arg
            .into_string()
            .map_err(|arg| format!("使えない名前: {}", arg.display()))?;
        let mut number = |what: &str, positive: bool| -> Result<f64, String> {
            let value = args
                .next()
                .ok_or_else(|| format!("{arg} の値がない\n{TEST_USAGE}"))?;
            value
                .to_str()
                .and_then(|text| text.parse::<f64>().ok())
                .filter(|value| value.is_finite() && (*value > 0.0 || !positive && *value == 0.0))
                .ok_or_else(|| {
                    let range = if positive {
                        "正の数"
                    } else {
                        "0 以上の数"
                    };
                    format!(
                        "{what}には{range}を指定する: {}\n{TEST_USAGE}",
                        value.display()
                    )
                })
        };
        match arg.as_str() {
            "-t" => {
                let seconds = number("時間制限", true)?;
                limit = Duration::try_from_secs_f64(seconds)
                    .ok()
                    .filter(|limit| !limit.is_zero())
                    .ok_or_else(|| {
                        format!("時間制限には正の数を指定する: {seconds}\n{TEST_USAGE}")
                    })?;
            }
            "-e" => eps = Some(number("許容誤差", false)?),
            "--debug" => debug = true,
            "--library" => {
                library =
                    Some(PathBuf::from(args.next().ok_or_else(|| {
                        format!("--library の値がない\n{TEST_USAGE}")
                    })?));
            }
            "--lang" => lang = Some(language(args.next(), TEST_USAGE)?),
            "--bundled" => bundled = true,
            "--codeforces" => codeforces = true,
            "-h" | "--help" => {
                println!("{TEST_USAGE}");
                return Ok(ExitCode::SUCCESS);
            }
            text if text.starts_with('-') => {
                return Err(format!("不明な引数 {text}\n{TEST_USAGE}"));
            }
            _ => names.push(arg),
        }
    }
    if codeforces && !bundled {
        return Err(format!(
            "--codeforces は --bundled と一緒に使う\n{TEST_USAGE}"
        ));
    }
    if debug && bundled {
        return Err(format!(
            "--debug と --bundled は同時に使えない\n{TEST_USAGE}"
        ));
    }
    let mut names = names.into_iter();
    let name = names
        .next()
        .ok_or_else(|| format!("問題名を指定する\n{TEST_USAGE}"))?;
    let cases: Vec<String> = names.collect();
    cases
        .iter()
        .try_for_each(|case| project::validate_name(case))?;
    let library = library.unwrap_or_else(installed_library);
    let options = TestOptions {
        contest: project::contest_dir(&library),
        library,
        name,
        language: lang,
        cases,
        limit,
        eps,
        build: if bundled {
            Build::Bundled { codeforces }
        } else if debug {
            Build::Debug
        } else {
            Build::Release
        },
    };
    Ok(if test(&options)? {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn bundle_command(args: Vec<OsString>) -> Result<ExitCode, String> {
    let mut args = args.into_iter();
    let mut target = None;
    let mut output = None;
    let mut library = None;
    let mut codeforces = false;
    let mut allow_unpublished = false;
    let mut lang = None;
    while let Some(arg) = args.next() {
        if arg == "--lang" {
            lang = Some(language(args.next(), BUNDLE_USAGE)?);
            continue;
        }
        let mut value = || {
            args.next()
                .map(PathBuf::from)
                .ok_or_else(|| format!("値がない\n{BUNDLE_USAGE}"))
        };
        match arg.to_str() {
            Some("-o") => output = Some(value()?),
            Some("--library") => library = Some(value()?),
            Some("--codeforces") => codeforces = true,
            Some("--allow-unpublished") => allow_unpublished = true,
            Some("-h" | "--help") => {
                println!("{BUNDLE_USAGE}");
                return Ok(ExitCode::SUCCESS);
            }
            Some(text) if text.starts_with('-') => {
                return Err(format!("不明な引数 {text}\n{BUNDLE_USAGE}"));
            }
            _ if target.is_none() => target = Some(arg),
            _ => return Err(format!("解答は 1 つだけ指定する\n{BUNDLE_USAGE}")),
        }
    }
    let target = target.ok_or_else(|| format!("解答を指定する\n{BUNDLE_USAGE}"))?;
    let library = library.unwrap_or_else(installed_library);
    let contest = project::contest_dir(&library);
    let (language, file) = match target.to_str() {
        Some(name) if !project::is_path(name) => {
            project::solutions_of(&contest, name, lang)
                .map_err(|message| format!("{message}（ファイルを指すなら ./{name} と書く）"))?;
            project::solution_in(&contest, name, lang)?
        }
        _ => {
            let file = PathBuf::from(target);
            (project::language_of(&file, lang)?, file)
        }
    };
    let options = Options {
        file,
        language,
        contest,
        library,
        codeforces,
        allow_unpublished,
    };
    let result = bundle(&options)?;
    for warning in &result.warnings {
        eprintln!("warning: {warning}");
    }
    match output {
        Some(path) => write_output(&path, &options.file, &result.source)?,
        None => {
            use std::io::Write;
            std::io::stdout()
                .write_all(result.source.as_bytes())
                .map_err(|err| err.to_string())?
        }
    }
    Ok(ExitCode::SUCCESS)
}
