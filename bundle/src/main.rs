//! `competition-bundle` コマンド。

use competition_bundle::{Options, bundle, write_output};
use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str =
    "competition-bundle <FILE> [-o <OUT>] [--codeforces] [--library <DIR>] [--allow-unpublished]";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let mut file = None;
    let mut output = None;
    let mut library = None;
    let mut codeforces = false;
    let mut allow_unpublished = false;
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .map(PathBuf::from)
                .ok_or_else(|| format!("値がない\n{USAGE}"))
        };
        match arg.to_str() {
            Some("-o") => output = Some(value()?),
            Some("--library") => library = Some(value()?),
            Some("--codeforces") => codeforces = true,
            Some("--allow-unpublished") => allow_unpublished = true,
            Some("-h" | "--help") => {
                println!("{USAGE}");
                return Ok(());
            }
            Some(text) if text.starts_with('-') => {
                return Err(format!("不明な引数 {text}\n{USAGE}"));
            }
            _ if file.is_none() => file = Some(PathBuf::from(arg)),
            _ => return Err(format!("解答は 1 つだけ指定する\n{USAGE}")),
        }
    }
    let options = Options {
        file: file.ok_or_else(|| format!("解答を指定する\n{USAGE}"))?,
        library: library.unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .to_owned()
        }),
        codeforces,
        allow_unpublished,
    };
    let result = bundle(&options)?;
    for warning in &result.warnings {
        eprintln!("warning: {warning}");
    }
    match output {
        Some(path) => write_output(&path, &options.file, &result.source),
        None => {
            use std::io::Write;
            std::io::stdout()
                .write_all(result.source.as_bytes())
                .map_err(|err| err.to_string())
        }
    }
}
