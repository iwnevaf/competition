//! `cpt` コマンド。

use cpt::project::{self, Applied};
use cpt::{Options, bundle, write_output};
use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
usage: cpt <COMMAND> [ARGS]

commands:
  new     テンプレートを適用する
  bundle  提出用に展開する

`cpt <COMMAND> --help` で各コマンドの使い方を表示する。";
const NEW_USAGE: &str = "usage: cpt new [-f] <NAME>...";
const BUNDLE_USAGE: &str = "usage: cpt bundle <NAME | FILE> [-o <OUT>] [--codeforces] [--library <DIR>] [--allow-unpublished]";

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

fn new(args: Vec<OsString>) -> Result<ExitCode, String> {
    let mut force = false;
    let mut names = Vec::new();
    let mut options_ended = false;
    for arg in args {
        let arg = arg
            .into_string()
            .map_err(|arg| format!("使えない名前: {}", arg.display()))?;
        match arg.as_str() {
            _ if options_ended => names.push(arg),
            "--" => options_ended = true,
            "-h" | "--help" => {
                println!("{NEW_USAGE}");
                return Ok(ExitCode::SUCCESS);
            }
            text if text.len() > 1 && text[1..].bytes().all(|b| b == b'f') => force = true,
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
        &names,
        force,
        |applied| match applied {
            Applied::Created(path) => println!("作成: {}", path.display()),
            Applied::Skipped(path) => eprintln!("スキップ（既にある）: {}", path.display()),
        },
    )?;
    Ok(ExitCode::SUCCESS)
}

fn bundle_command(args: Vec<OsString>) -> Result<ExitCode, String> {
    let mut args = args.into_iter();
    let mut target = None;
    let mut output = None;
    let mut library = None;
    let mut codeforces = false;
    let mut allow_unpublished = false;
    while let Some(arg) = args.next() {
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
    let file = match target.to_str() {
        Some(text) => {
            let file = project::solution_path(&project::contest_dir(&library), text)?;
            if !project::is_path(text) && !file.exists() {
                return Err(format!(
                    "問題 {text} の解答 {} がない（ファイルを指すなら ./{text} と書く）",
                    file.display()
                ));
            }
            file
        }
        None => PathBuf::from(target),
    };
    let options = Options {
        file,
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
