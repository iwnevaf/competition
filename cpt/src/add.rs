//! `cpt add`: 貼り付けた入力と期待出力を保存する。

use cpt::project;
use std::ffi::OsString;
use std::fs;
use std::io::{self, IsTerminal, Read, Write};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: cpt add [-f] [--lang <rust|nim>] <NAME> [<CASE>]";

pub(super) fn run(args: Vec<OsString>) -> Result<ExitCode, String> {
    let mut force = false;
    let mut names = Vec::new();
    let mut language = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let arg = arg
            .into_string()
            .map_err(|arg| format!("使えない名前: {}", arg.display()))?;
        match arg.as_str() {
            "-f" => force = true,
            "--lang" => language = Some(super::language(args.next(), USAGE)?),
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(ExitCode::SUCCESS);
            }
            _ => {
                project::validate_name(&arg)?;
                names.push(arg);
            }
        }
    }
    let [name, ..] = names.as_slice() else {
        return Err(format!("問題名を指定する\n{USAGE}"));
    };
    if names.len() > 2 {
        return Err(format!("ケース名は 1 つまで指定できる\n{USAGE}"));
    }
    let contest = project::contest_dir(&super::installed_library());
    project::solutions_of(&contest, name, language)?;
    let dir = contest.join("cases").join(name);
    let base = match names.get(1) {
        Some(case) => {
            let base = dir.join(case);
            if !force && used(&base)? {
                return Err(format!(
                    "ケース {case} は既にある（上書きするには -f を付ける）"
                ));
            }
            base
        }
        None => {
            force = false;
            let mut number = 1usize;
            while used(&dir.join(number.to_string()))? {
                number += 1;
            }
            dir.join(number.to_string())
        }
    };

    let (input, expected) = read_blocks().map_err(|err| format!("標準入力: {err}"))?;
    if input.trim().is_empty() {
        return Err("入力が空".to_owned());
    }
    fs::create_dir_all(&dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    let expected = (!expected.trim().is_empty()).then_some(expected.as_str());
    save_case(&base, &input, expected, force)?;
    let mut stdout = io::stdout().lock();
    for ext in ["in"].into_iter().chain(expected.map(|_| "out")) {
        writeln!(stdout, "作成: {}", base.with_extension(ext).display())
            .map_err(|err| format!("ケースは保存済み。標準出力: {err}"))?;
    }
    Ok(ExitCode::SUCCESS)
}

fn used(base: &Path) -> Result<bool, String> {
    for ext in ["in", "out"] {
        let path = base.with_extension(ext);
        if path
            .try_exists()
            .map_err(|err| format!("{}: {err}", path.display()))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 端末では EOF ごとに 1 ブロック、パイプでは最初の区切り行の前後を返す。
fn read_blocks() -> io::Result<(String, String)> {
    let mut stdin = io::stdin().lock();
    let terminal = stdin.is_terminal();
    let mut read = || -> io::Result<String> {
        let mut bytes = Vec::new();
        stdin.read_to_end(&mut bytes)?;
        if terminal {
            check_lines(&bytes)?;
        }
        let text = String::from_utf8(bytes)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        let mut text = text.replace("\r\n", "\n").replace('\r', "\n");
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        Ok(text)
    };
    if terminal {
        eprintln!("入力を貼り付けて、最後に Ctrl-D を押す:");
        let input = read()?;
        eprintln!(
            "期待出力を貼り付けて Ctrl-D を押す（出力なしのケースにするなら、何も入れずに Ctrl-D）:"
        );
        return Ok((input, read()?));
    }
    let mut input = read()?;
    let mut offset = 0;
    for line in input.split_inclusive('\n') {
        if line == "---\n" {
            let expected = input.split_off(offset + line.len());
            input.truncate(offset);
            return Ok((input, expected));
        }
        offset += line.len();
    }
    Ok((input, String::new()))
}

/// 改行を除くバイト数が端末の上限に達すると、切り詰めの有無を判別できない。
const LINE_LIMIT: usize = if cfg!(target_os = "linux") {
    4095
} else {
    1023
};

fn check_lines(bytes: &[u8]) -> io::Result<()> {
    if bytes
        .split(|&b| b == b'\n')
        .any(|line| line.len() >= LINE_LIMIT)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "端末で長い行が切り詰められた可能性があります。ファイルから読み込んでください（例: cpt add a < file）",
        ));
    }
    Ok(())
}

/// 両方を書き終えてから反映し、期待出力の更新に失敗したら入力を元に戻す。
fn save_case(base: &Path, input: &str, expected: Option<&str>, force: bool) -> Result<(), String> {
    let temp = base.with_file_name(format!(".cpt-add-{}", std::process::id()));
    fs::create_dir(&temp).map_err(|err| format!("{}: {err}", temp.display()))?;
    let backup = temp.join("old");
    let mut keep_backup = false;
    let result = (|| -> io::Result<()> {
        let new_in = temp.join("input");
        let new_out = temp.join("expected");
        fs::write(&new_in, input)?;
        if let Some(text) = expected {
            fs::write(&new_out, text)?;
        }

        let original = base.with_extension("in");
        let output = base.with_extension("out");
        let replace = force && original.try_exists()?;
        if replace {
            fs::hard_link(&original, &backup)?;
        }
        install(&new_in, &original, force)?;
        let update = if expected.is_some() {
            install(&new_out, &output, force)
        } else if force {
            match fs::remove_file(&output) {
                Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
                result => result,
            }
        } else {
            Ok(())
        };
        if let Err(err) = update {
            let restore = if replace {
                fs::rename(&backup, &original)
            } else {
                fs::remove_file(&original)
            };
            if let Err(rollback) = restore {
                keep_backup = true;
                return Err(io::Error::other(format!(
                    "{err}。入力の復元にも失敗: {rollback}（一時ファイル: {}）",
                    temp.display()
                )));
            }
            return Err(err);
        }
        Ok(())
    })();
    if !keep_backup {
        let _ = fs::remove_dir_all(&temp);
    }
    result.map_err(|err| format!("{}: {err}", base.display()))
}

/// 新規作成では、読み取り中に同名のファイルができても上書きしない。
fn install(source: &Path, target: &Path, force: bool) -> io::Result<()> {
    if force {
        if target.is_file() {
            let old = fs::OpenOptions::new().write(true).open(target)?;
            fs::set_permissions(source, old.metadata()?.permissions())?;
        }
        fs::rename(source, target)
    } else {
        fs::hard_link(source, target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_terminal_lines_at_byte_limit() {
        let short = "a".repeat(LINE_LIMIT - 1);
        assert!(check_lines(format!("{short}\n{short}\n").as_bytes()).is_ok());
        for line in [format!("{short}a"), format!("{short}あ"), "a".repeat(10000)] {
            let err = check_lines(format!("1\n{line}\n").as_bytes()).unwrap_err();
            assert!(err.to_string().contains("cpt add a < file"));
        }
    }
}
