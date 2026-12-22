mod support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use support::Workspace;

/// 全テストで共有する解答用プロジェクト。ライブラリのビルドを 1 回で済ませるため。
fn workspace() -> &'static Workspace {
    static WORKSPACE: OnceLock<Workspace> = OnceLock::new();
    WORKSPACE.get_or_init(|| {
        let workspace = Workspace::at(Path::new(env!("CARGO_TARGET_TMPDIR")).join("cpt-judge"));
        // 既定のツールチェーンで確かめる。
        fs::remove_file(workspace.path("contest/rust-toolchain.toml")).unwrap();
        // `target/tmp` はこのリポジトリのワークスペースの中なので、独立したワークスペースにする。
        let manifest = workspace.path("contest/Cargo.toml");
        let text = fs::read_to_string(&manifest).unwrap() + "\n[workspace]\n";
        fs::write(manifest, text).unwrap();
        workspace
    })
}

/// 解答 `src/bin/<name>.rs` と `cases/<name>/` のケースを置く。
fn problem(name: &str, source: &str, cases: &[(&str, &str)]) {
    let contest = workspace().path("contest");
    fs::write(contest.join(format!("src/bin/{name}.rs")), source).unwrap();
    let dir = contest.join("cases").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (file, content) in cases {
        fs::write(dir.join(file), content).unwrap();
    }
}

fn cpt(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cpt"))
        .arg("test")
        .args(args)
        .arg("--library")
        .arg(workspace().path("competition"))
        .env("CONTEST_DIR", workspace().path("contest"))
        .env("NO_COLOR", "1")
        .env_remove("RUSTUP_TOOLCHAIN")
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// 結果の行から、ケース名と判定の組を取り出す。
fn verdicts(output: &Output) -> Vec<(String, String)> {
    stdout(output)
        .lines()
        .filter(|line| !line.starts_with(' '))
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let verdict = words.next()?;
            ["AC", "WA", "RE", "TLE", "--"]
                .contains(&verdict)
                .then(|| (words.next().unwrap().to_owned(), verdict.to_owned()))
        })
        .collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

/// 入力をそのまま出力する解答。比較の規則を確かめるのに使う。
const CAT: &str = r#"
use std::io::{Read, Write};
fn main() {
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input).unwrap();
    std::io::stdout().write_all(&input).unwrap();
}
"#;

/// 入力の最初の語で振る舞いを変える解答。
const BEHAVIOR: &str = r#"
use std::io::{Read, Write};
fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let mut words = input.split_whitespace();
    match words.next().unwrap() {
        "ok" => println!("1 2\n3"),
        "panic" => panic!("boom"),
        "exit3" => std::process::exit(3),
        "loop" => {
            std::fs::write(words.next().unwrap(), std::process::id().to_string()).unwrap();
            loop {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        "sleep" => {
            std::thread::sleep(std::time::Duration::from_millis(300));
            println!("1 2\n3");
        }
        "stderr" => {
            eprintln!("debug-marker-on-stderr");
            println!("1 2\n3");
        }
        "lines" => (1..=60).for_each(|i| println!("{i}")),
        "big" => {
            let line = "1234567890 ".repeat(100) + "\n";
            let mut out = std::io::BufWriter::new(std::io::stdout().lock());
            for _ in 0..5000 {
                out.write_all(line.as_bytes()).unwrap();
            }
        }
        other => panic!("unknown {other}"),
    }
}
"#;

#[test]
fn judges_each_verdict() {
    let big_expected = ("1234567890 ".repeat(100) + "\n").repeat(5000);
    let lines_expected: String = (1..=60).map(|i| format!("{i}\n")).collect();
    problem(
        "behavior",
        BEHAVIOR,
        &[
            ("ac.in", "ok"),
            ("ac.out", "1 2\n3\n"),
            ("wa.in", "ok"),
            ("wa.out", "1 2\n4\n"),
            ("panic.in", "panic"),
            ("panic.out", "x"),
            ("exit.in", "exit3"),
            ("exit.out", "x"),
            ("sleep.in", "sleep"),
            ("sleep.out", "1 2 3"),
            ("stderr.in", "stderr"),
            ("stderr.out", "1 2 3"),
            ("lines.in", "lines"),
            ("lines.out", &lines_expected.replace("60\n", "61\n")),
            ("big.in", "big"),
            ("big.out", &big_expected),
            ("run.in", "ok"),
            ("runre.in", "panic"),
        ],
    );

    let output = cpt(&["behavior", "ac", "sleep", "stderr", "big", "run"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        verdicts(&output),
        pairs(&[
            ("ac", "AC"),
            ("big", "AC"),
            ("run", "--"),
            ("sleep", "AC"),
            ("stderr", "AC"),
        ])
    );
    assert!(stderr(&output).contains("debug-marker-on-stderr"));
    assert!(stdout(&output).contains("4/4 AC、最大"));
    // 実行だけのケースの出力を表示する。
    assert!(stdout(&output).contains("     --- 出力 ---\n     1 2\n     3\n"));

    let output = cpt(&["behavior", "wa"]);
    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains(
            "最初の不一致: 3 番目のトークン（期待出力 2 行目、出力 2 行目）: 期待 \"4\"、出力 \"3\""
        ),
        "{text}"
    );
    for title in ["入力", "期待出力", "出力"] {
        assert!(text.contains(&format!("     --- {title} ---\n")), "{text}");
    }
    assert!(text.contains("0/1 AC（WA 1）"), "{text}");

    let output = cpt(&["behavior", "panic", "exit"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(verdicts(&output), pairs(&[("exit", "RE"), ("panic", "RE")]));
    assert!(stdout(&output).contains("終了コード 3"));
    assert!(stdout(&output).contains("終了コード 101"));
    assert!(stdout(&output).contains("0/2 AC（RE 2）"));

    // 実行だけのケースでも RE は失敗になる。分母には数えない。
    let output = cpt(&["behavior", "runre", "ac"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains("1/1 AC（RE 1）"),
        "{}",
        stdout(&output)
    );

    // 50 行を超える表示は省略する。
    let output = cpt(&["behavior", "lines"]);
    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(text.contains("（ほか 10 行）"), "{text}");
    assert!(!text.contains("     51\n"), "{text}");
    assert!(text.contains("60 番目のトークン（期待出力 60 行目、出力 60 行目）"));
}

#[test]
#[cfg(target_os = "linux")]
fn kills_on_time_limit() {
    let pid_file = workspace().path("contest/target/loop.pid");
    let _ = fs::remove_file(&pid_file);
    problem(
        "looping",
        BEHAVIOR,
        &[
            ("1.in", &format!("loop {}", pid_file.display())),
            ("1.out", "x"),
            ("2.in", "ok"),
            ("2.out", "1 2 3"),
            ("3.in", "sleep"),
            ("3.out", "1 2 3"),
        ],
    );
    // ビルドを済ませてから時間を測る。
    cpt(&["looping", "2"]);
    let start = Instant::now();
    let output = cpt(&["looping", "1", "2", "-t", "0.5"]);
    let elapsed = start.elapsed();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(verdicts(&output), pairs(&[("1", "TLE"), ("2", "AC")]));
    assert!(stdout(&output).contains("1/2 AC（TLE 1）、最大 500 ms"));
    assert!(elapsed < Duration::from_secs(10), "{elapsed:?}");
    let pid = fs::read_to_string(&pid_file).unwrap();
    assert!(
        !Path::new("/proc").join(pid.trim()).exists(),
        "強制終了した解答 {pid} が残っている"
    );

    // 0.3 秒眠る解答は、制限 0.2 秒で TLE になる（負荷で遅れても結果は変わらない）。
    let output = cpt(&["looping", "3", "-t", "0.2"]);
    assert_eq!(verdicts(&output), pairs(&[("3", "TLE")]));
}

#[test]
fn compares_tokens() {
    problem(
        "cat",
        CAT,
        &[
            ("same.in", "1 2\n3\n"),
            ("same.out", "1 2\n3\n"),
            ("no-newline.in", "1 2\n3"),
            ("no-newline.out", "1 2\n3\n"),
            ("trailing-space.in", "1 2  \n3 \n\n\n"),
            ("trailing-space.out", "1 2\n3\n"),
            ("newline-vs-space.in", "1\n2\n3\n"),
            ("newline-vs-space.out", "1 2 3\n"),
            ("crlf.in", "1 2\r\n3\r\n"),
            ("crlf.out", "1 2\n3\n"),
            ("missing.in", "1 2\n"),
            ("missing.out", "1 2\n3\n"),
            ("extra.in", "1 2\n3 4\n"),
            ("extra.out", "1 2\n3\n"),
            ("empty.in", ""),
            ("empty.out", "1\n"),
            ("float-exact.in", "1.0\n"),
            ("float-exact.out", "1.00\n"),
            ("float-close.in", "1.0000005\n"),
            ("float-close.out", "1.0\n"),
            ("float-far.in", "1.000002\n"),
            ("float-far.out", "1.0\n"),
            ("float-relative.in", "1000000500.0\n"),
            ("float-relative.out", "1000000000.0\n"),
            ("big-integer.in", "1000000000000000001\n"),
            ("big-integer.out", "1000000000000000000\n"),
            ("word.in", "Yes\n"),
            ("word.out", "yes\n"),
        ],
    );
    let output = cpt(&["cat"]);
    assert_eq!(output.status.code(), Some(1));
    let expected_without_eps = [
        ("big-integer", "WA"),
        ("crlf", "AC"),
        ("empty", "WA"),
        ("extra", "WA"),
        ("float-close", "WA"),
        ("float-exact", "WA"),
        ("float-far", "WA"),
        ("float-relative", "WA"),
        ("missing", "WA"),
        ("newline-vs-space", "AC"),
        ("no-newline", "AC"),
        ("same", "AC"),
        ("trailing-space", "AC"),
        ("word", "WA"),
    ];
    assert_eq!(verdicts(&output), pairs(&expected_without_eps));
    assert!(stdout(&output).contains(
        "最初の不一致: 3 番目のトークン（期待出力 2 行目、出力 なし）: 期待 \"3\"、出力 なし"
    ));
    assert!(stdout(&output).contains(
        "最初の不一致: 4 番目のトークン（期待出力 なし、出力 2 行目）: 期待 なし、出力 \"4\""
    ));

    let output = cpt(&["cat", "-e", "1e-6"]);
    let with_eps: Vec<_> = verdicts(&output)
        .into_iter()
        .filter(|(name, _)| name.starts_with("float") || name == "big-integer")
        .collect();
    assert_eq!(
        with_eps,
        pairs(&[
            ("big-integer", "WA"),
            ("float-close", "AC"),
            ("float-exact", "AC"),
            ("float-far", "WA"),
            ("float-relative", "AC"),
        ])
    );
}

#[test]
fn selects_cases() {
    problem(
        "order",
        CAT,
        &[
            ("10.in", "a"),
            ("10.out", "a"),
            ("2.in", "a"),
            ("2.out", "a"),
            ("1.in", "a"),
            ("1.out", "a"),
            ("sample-10.in", "a"),
            ("sample-10.out", "a"),
            ("sample-2.in", "a"),
            ("sample-2.out", "a"),
            ("orphan.out", "a"),
        ],
    );
    let output = cpt(&["order"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let names: Vec<_> = verdicts(&output)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(names, ["1", "2", "10", "sample-2", "sample-10"]);
    assert!(stderr(&output).contains("orphan.out"));

    let output = cpt(&["order", "sample-10", "2"]);
    assert_eq!(output.status.code(), Some(0));
    let names: Vec<_> = verdicts(&output)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(names, ["2", "sample-10"]);

    for args in [
        &["order", "3"][..],
        &["order", "1", "orphan"],
        &["order", "1", "../x"],
    ] {
        let output = cpt(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(verdicts(&output).is_empty(), "{args:?}");
    }

    problem("nocases", CAT, &[("only.out", "a")]);
    let output = cpt(&["nocases"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("ケースがない"));

    fs::remove_dir_all(workspace().path("contest/cases/nocases")).unwrap();
    assert_eq!(cpt(&["nocases"]).status.code(), Some(2));
    assert_eq!(cpt(&["missing-solution"]).status.code(), Some(2));
}

#[test]
fn reports_build_failure() {
    problem(
        "broken",
        "fn main() { let x: u32 = \"no\"; }",
        &[("1.in", ""), ("1.out", "")],
    );
    let output = cpt(&["broken"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("error[E0308]"),
        "{}",
        stderr(&output)
    );
    assert!(verdicts(&output).is_empty());
}

#[test]
fn detects_overflow_in_debug_build() {
    problem(
        "overflow",
        "fn main() {\n    let mut s = String::new();\n    std::io::stdin().read_line(&mut s).unwrap();\n    let x: u8 = s.trim().parse().unwrap();\n    println!(\"{}\", x + 1);\n}\n",
        &[("1.in", "255\n"), ("1.out", "0\n")],
    );
    assert_eq!(cpt(&["overflow"]).status.code(), Some(0));
    let output = cpt(&["overflow", "--debug"]);
    assert_eq!(verdicts(&output), pairs(&[("1", "RE")]));
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn runs_bundled_solution() {
    let source = r#"use competition::*;
use std::io;

fn solve(sc: &mut Scanner) {
    let a: u64 = sc.read();
    let b: u64 = sc.read();
    println!("{}", gcd(a, b));
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?));
    Ok(())
}
"#;
    problem(
        "bundled",
        source,
        &[
            ("1.in", "12 18\n"),
            ("1.out", "6\n"),
            ("2.in", "7 5\n"),
            ("2.out", "1\n"),
        ],
    );
    for args in [
        &["bundled"][..],
        &["bundled", "--bundled"],
        &["bundled", "--bundled", "--codeforces"],
    ] {
        let output = cpt(args);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{args:?}\n{}",
            stderr(&output)
        );
        assert_eq!(verdicts(&output), pairs(&[("1", "AC"), ("2", "AC")]));
    }
    let submit = workspace().path("contest/target/cpt/bundled/submit.rs");
    assert!(
        fs::read_to_string(submit)
            .unwrap()
            .contains("mod competition")
    );

    // 相対パスの CONTEST_DIR でも、展開したコードをコンパイルできる。
    let output = Command::new(env!("CARGO_BIN_EXE_cpt"))
        .args(["test", "bundled", "--bundled", "--library"])
        .arg(workspace().path("competition"))
        .current_dir(&workspace().0)
        .env("CONTEST_DIR", "contest")
        .env("NO_COLOR", "1")
        .env_remove("RUSTUP_TOOLCHAIN")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(verdicts(&output), pairs(&[("1", "AC"), ("2", "AC")]));

    // 解答の出力の一時ファイルを残さない。
    let leftovers: Vec<_> = fs::read_dir(workspace().path("contest/target/cpt/bundled"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("actual-"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

#[test]
fn runs_bundled_with_unpublished_library() {
    // 共有のプロジェクトとは別に、未コミットの変更があるライブラリを用意する。
    let workspace = Workspace::new("judge-unpublished");
    fs::remove_file(workspace.path("contest/rust-toolchain.toml")).unwrap();
    fs::write(workspace.path("competition/untracked"), "").unwrap();
    let contest = workspace.path("contest");
    fs::write(
        contest.join("src/bin/a.rs"),
        "fn main() { println!(\"{}\", competition::gcd(4u64, 6)); }\n",
    )
    .unwrap();
    fs::create_dir_all(contest.join("cases/a")).unwrap();
    fs::write(contest.join("cases/a/1.in"), "").unwrap();
    fs::write(contest.join("cases/a/1.out"), "2\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_cpt"))
        .args(["test", "a", "--bundled", "--library"])
        .arg(workspace.path("competition"))
        .env("CONTEST_DIR", &contest)
        .env_remove("RUSTUP_TOOLCHAIN")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stderr(&output).contains("warning: "), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("未コミット"),
        "{}",
        stderr(&output)
    );
    assert!(
        fs::read_to_string(contest.join("target/cpt/a/submit.rs"))
            .unwrap()
            .starts_with("// competition: 未公開の版")
    );
}

#[test]
fn rejects_bad_arguments() {
    problem("args", CAT, &[("1.in", "a"), ("1.out", "a")]);
    for args in [
        &[][..],
        &["args", "--codeforces"],
        &["args", "--debug", "--bundled"],
        &["args", "-t"],
        &["args", "-t", "abc"],
        &["args", "-t", "0"],
        &["args", "-t", "-1"],
        &["args", "-t", "inf"],
        &["args", "-t", "1e20"],
        &["args", "-t", "1e-300"],
        &["args", "-e", "-1"],
        &["args", "-e", "x"],
        &["args", "-x"],
        &["-a"],
    ] {
        let output = cpt(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(verdicts(&output).is_empty(), "{args:?}");
    }
    assert!(stderr(&cpt(&["args", "-t", "-1"])).contains("時間制限には正の数を指定する"));
    let help = cpt(&["--help"]);
    assert!(help.status.success());
    assert!(stdout(&help).contains("usage: cpt test"));
}
