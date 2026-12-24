//! Nim の解答に対する `cpt`。`nim` が要るテストは `#[ignore]` にしている。
//!
//! 実行方法: `cargo test -p cpt --test nim -- --ignored`（`nim` 2.2.4 を PATH に入れておく）。

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use support::{Workspace, copy, parallel, root};

/// 解答用プロジェクトの場所。中身は `cpt new` で作る。
struct Contest {
    workspace: Workspace,
}

impl Contest {
    /// 解答用プロジェクトのディレクトリがない状態で始める。
    fn new(name: &str) -> Self {
        let workspace = Workspace::new(&format!("nim-{name}"));
        fs::remove_dir_all(workspace.path("contest")).unwrap();
        Self { workspace }
    }

    /// `cpt new --lang nim a` を済ませた状態で始める。
    fn with_solution(name: &str, source: &str) -> Self {
        let contest = Self::new(name);
        contest.ok(&["new", "--lang", "nim", "a"]);
        contest.write("nim/a.nim", source);
        contest
    }

    fn path(&self, file: &str) -> PathBuf {
        self.workspace.path("contest").join(file)
    }

    fn write(&self, file: &str, content: &str) {
        let path = self.path(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.path(file)).unwrap()
    }

    /// `test` と `bundle` では、テスト用に写したライブラリを使う。
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cpt"));
        command
            .args(args)
            .env("CONTEST_DIR", self.workspace.path("contest"))
            .env("NO_COLOR", "1")
            .current_dir(&self.workspace.0)
            .stdin(Stdio::null());
        if ["test", "bundle"].contains(&args[0]) {
            command
                .arg("--library")
                .arg(self.workspace.path("competition"));
        }
        command
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// 成功することを確かめて、標準出力を返す。
    fn ok(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(output.status.success(), "{args:?}: {}", stderr(&output));
        String::from_utf8(output.stdout).unwrap()
    }

    /// 終了コード 2 で失敗することを確かめて、標準エラー出力を返す。
    fn error(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
        assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
        stderr(&output)
    }

    /// `nim/` にあるファイルの名前を返す。
    fn solutions(&self) -> Vec<String> {
        names(&self.path("nim"))
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn template(file: &str) -> String {
    fs::read_to_string(root().join("cpt/template").join(file)).unwrap()
}

#[test]
fn applies_nim_template_without_overwriting() {
    let contest = Contest::new("new");
    let output = contest.ok(&["new", "--lang", "nim", "a", "ex_1"]);
    assert!(output.contains("a.nim") && output.contains("ex_1.nim"));
    assert_eq!(names(&contest.path("")), [".gitignore", "nim"]);
    assert_eq!(contest.solutions(), ["a.nim", "ex_1.nim", "nim.cfg"]);
    assert_eq!(contest.read("nim/a.nim"), template("nim/a.nim"));
    assert_eq!(contest.read(".gitignore"), template(".gitignore"));
    // インストール元のライブラリは隣にないので、絶対パスになる。
    assert_eq!(
        contest.read("nim/nim.cfg"),
        template("nim/nim.cfg").replace("$config/../../competition", root().to_str().unwrap())
    );

    for file in ["nim/a.nim", "nim/nim.cfg", ".gitignore"] {
        contest.write(file, "edited");
    }
    let output = contest.run(&["new", "a", "b", "--lang", "nim"]);
    assert!(output.status.success());
    assert!(stderr(&output).contains("スキップ"));
    assert_eq!(contest.read("nim/a.nim"), "edited");
    assert_eq!(contest.read("nim/b.nim"), template("nim/a.nim"));
    contest.ok(&["new", "-f", "--lang", "nim", "a"]);
    assert_eq!(contest.read("nim/a.nim"), template("nim/a.nim"));
    for file in ["nim/nim.cfg", ".gitignore"] {
        assert_eq!(contest.read(file), "edited", "{file}");
    }

    // 既定は Rust で、同じ問題に両方の解答を置ける。
    contest.ok(&["new", "a"]);
    contest.ok(&["new", "--lang", "rust", "c"]);
    assert_eq!(names(&contest.path("src/bin")), ["a.rs", "c.rs"]);
}

#[test]
fn rejects_invalid_names_before_creating_anything() {
    let contest = Contest::new("names");
    for name in [
        "1",
        "a-b",
        "_a",
        "a__b",
        "competition",
        "Competition",
        "",
        "a.nim",
        "../a",
    ] {
        contest.error(&["new", "--lang", "nim", name]);
        contest.error(&["new", "a", name, "--lang", "nim"]);
        assert!(!contest.path("").exists(), "{name}");
    }
    for args in [
        &["new", "--lang"][..],
        &["new", "a", "--lang", "python"],
        &["new", "--lang", "nim"],
        &["add", "--lang", "python", "a"],
        &["add", "a", "--lang"],
        &["test", "a", "--lang", "python"],
        &["bundle", "a", "--lang", "python"],
    ] {
        assert!(contest.error(args).contains("usage: cpt"), "{args:?}");
    }
    assert!(!contest.path("").exists());
}

#[test]
fn selects_language_for_add() {
    let contest = Contest::new("add");
    fs::write(contest.workspace.path("paste"), "1\n---\n2\n").unwrap();
    let add = |args: &[&str]| {
        let paste = fs::File::open(contest.workspace.path("paste")).unwrap();
        contest
            .command(args)
            .stdin(paste)
            .output()
            .unwrap()
            .status
            .code()
    };
    let count = || names(&contest.path("cases/a")).len();
    assert_eq!(add(&["add", "a"]), Some(2));
    assert!(!contest.path("").exists());

    contest.write("nim/a.nim", "");
    assert_eq!(add(&["add", "a"]), Some(0));
    assert_eq!(add(&["add", "--lang", "nim", "a"]), Some(0));
    assert_eq!(add(&["add", "a", "--lang", "rust"]), Some(2));
    assert_eq!(count(), 4);
    contest.write("src/bin/a.rs", "");
    assert_eq!(add(&["add", "a"]), Some(0));
    assert_eq!(add(&["add", "a", "--lang", "rust"]), Some(0));
    assert_eq!(count(), 8);

    // 使えない名前の Nim の解答は、手で置いたものも扱わない。
    contest.write("nim/a-b.nim", "");
    assert_eq!(add(&["add", "a-b"]), Some(2));
    contest.write("src/bin/a-b.rs", "");
    assert_eq!(add(&["add", "a-b"]), Some(0));
}

#[test]
fn rejects_ambiguous_or_missing_solution() {
    let contest = Contest::new("select");
    for command in ["test", "bundle"] {
        assert!(contest.error(&[command, "a"]).contains("がない"));
    }
    assert!(!contest.path("").exists());
    contest.write("cases/a/1.in", "1\n");
    contest.write("nim/a.nim", "echo 1\n");
    for command in ["test", "bundle"] {
        let message = contest.error(&[command, "a", "--lang", "rust"]);
        assert!(message.contains("a.rs がない"), "{message}");
    }
    contest.write("src/bin/a.rs", "fn main() {}\n");
    for command in ["test", "bundle"] {
        let message = contest.error(&[command, "a"]);
        assert!(message.contains("--lang nim"), "{message}");
        let args = [command, "b", "--lang", "nim"];
        assert!(contest.error(&args).contains("b.nim がない"));
    }

    // パスで指定したときは拡張子で決める。
    for (path, language) in [
        ("contest/nim/a.nim", "rust"),
        ("contest/src/bin/a.rs", "nim"),
    ] {
        let message = contest.error(&["bundle", path, "--lang", language]);
        assert!(message.contains("食い違う"), "{message}");
    }
    let message = contest.error(&["bundle", "a.nim"]);
    assert!(message.contains("a.nim: "), "{message}");

    for args in [
        &["bundle", "a", "--lang", "nim", "--codeforces"][..],
        &["bundle", "contest/nim/a.nim", "--codeforces"],
        &["test", "a", "--lang", "nim", "--bundled", "--codeforces"],
        &["test", "a", "--lang", "nim", "--codeforces"],
    ] {
        assert!(contest.error(args).contains("--codeforces は"), "{args:?}");
    }
    assert!(!contest.path("target").exists());
}

#[test]
fn rejects_unsupported_import_before_compiling() {
    let contest = Contest::new("import");
    for source in [
        "import competition, std/strutils\n",
        "from competition import gcd\n",
        "import competition except gcd\n",
    ] {
        contest.write("nim/a.nim", source);
        contest.write("submit.nim", "old");
        let message = contest.error(&["bundle", "a", "-o", "contest/submit.nim"]);
        assert!(message.contains("単独の行"), "{message}");
        assert_eq!(contest.read("submit.nim"), "old");
    }
}

#[test]
fn detects_unpublished_nim_library() {
    let contest = Contest::new("publish");
    contest.write("nim/a.nim", "import competition\n");
    let library = contest.workspace.path("competition/nim/src/competition");
    fs::write(library.join("extra.nim"), "").unwrap();
    assert!(contest.error(&["bundle", "a"]).contains("未コミット"));
    contest.workspace.git(&["add", "."]);
    contest.workspace.git(&["commit", "--quiet", "-m", "next"]);
    assert!(contest.error(&["bundle", "a"]).contains("origin/main"));
}

#[test]
fn reports_missing_nim() {
    let contest = Contest::new("missing");
    contest.write("nim/a.nim", "echo 1\n");
    contest.write("cases/a/1.in", "1\n");
    let output = contest
        .command(&["test", "a"])
        .env("PATH", contest.workspace.path("empty"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("nim を実行できない"));
}

#[test]
#[ignore = "Nim 2.2.4 が PATH に必要"]
fn new_solution_tests_and_bundles() {
    let contest = Contest::new("fresh");
    contest.ok(&["new", "--lang", "nim", "a"]);
    // テンプレートの解答は何も出力しないので、期待出力が空のケースが通る。
    contest.write("cases/a/1.in", "1\n");
    contest.write("cases/a/1.out", "");
    for args in [
        &["test", "a"][..],
        &["test", "a", "--lang", "nim"],
        &["test", "a", "--debug"],
        &["test", "a", "--bundled"],
    ] {
        assert!(contest.ok(args).contains("1/1 AC"), "{args:?}");
    }

    let source = contest.ok(&["bundle", "a"]);
    assert!(source.starts_with("# competition: https://github.com/iwnevaf/competition/tree/"));
    assert!(!source.contains("import competition"));
    let submit = contest.path("submit.nim");
    contest.ok(&["bundle", "a", "-o", submit.to_str().unwrap()]);
    assert_eq!(contest.read("submit.nim"), source);
    // パスで指定しても同じ出力になる。`a.nim` もパスとみなす。
    assert_eq!(contest.ok(&["bundle", "contest/nim/a.nim"]), source);
    let output = contest
        .command(&["bundle", "a.nim", "--lang", "nim"])
        .current_dir(contest.path("nim"))
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(output.stdout).unwrap(), source);

    assert_eq!(contest.solutions(), ["a.nim", "nim.cfg"]);
    assert_eq!(names(&contest.path("target")), ["cpt"]);
    assert_eq!(names(&contest.path("target/cpt")), ["a"]);

    // 雛形のままの nim.cfg は、隣の competition を指す。
    contest.write("nim/nim.cfg", &template("nim/nim.cfg"));
    assert!(contest.ok(&["test", "a"]).contains("1/1 AC"));

    // BOM が付いていても、展開した結果は変わらない。
    contest.write("nim/a.nim", &format!("\u{feff}{}", template("nim/a.nim")));
    assert!(contest.ok(&["test", "a"]).contains("1/1 AC"));
    assert_eq!(contest.ok(&["bundle", "a"]), source);
    contest.write("nim/a.nim", &template("nim/a.nim"));

    // 両方にあれば選べる。
    contest.write("src/bin/a.rs", "fn main() { missing(); }\n");
    assert!(contest.ok(&["test", "a", "--lang", "nim"]).contains("AC"));
    assert_eq!(contest.ok(&["bundle", "--lang", "nim", "a"]), source);

    // 出力先が解答と同じなら書かない。
    contest.error(&["bundle", "contest/nim/a.nim", "-o", "contest/nim/a.nim"]);
    assert_eq!(contest.read("nim/a.nim"), template("nim/a.nim"));

    // 未公開の変更があれば、許可したときだけ、警告して展開する。
    fs::write(contest.workspace.path("competition/untracked"), "").unwrap();
    contest.error(&["bundle", "--lang", "nim", "a"]);
    for args in [
        &["bundle", "--lang", "nim", "a", "--allow-unpublished"][..],
        &["test", "--lang", "nim", "a", "--bundled"],
    ] {
        let output = contest.run(args);
        assert!(output.status.success(), "{args:?}: {}", stderr(&output));
        let warning = stderr(&output);
        assert!(
            warning.contains("warning: ライブラリに未コミットの変更がある"),
            "{args:?}: {warning}"
        );
        if args[0] == "bundle" {
            let source = String::from_utf8(output.stdout).unwrap();
            assert!(source.starts_with("# competition: 未公開の版"));
        }
    }
}

#[test]
#[ignore = "Nim 2.2.4 が PATH に必要"]
fn judges_nim_solution() {
    let contest = Contest::with_solution(
        "judge",
        r#"import std/[os, strutils]
let word = stdin.readAll.strip
case word
of "mode": echo defined(release)
of "exit": quit(3)
of "overflow":
  var x = int.high - paramCount()
  inc x
  echo x
of "loop":
  while true: sleep(10)
else:
  stderr.writeLine "debug-marker"
  echo word
"#,
    );
    for (case, input, expected) in [
        ("ac", "ok", Some("ok")),
        ("exit", "exit", Some("x")),
        ("loop", "loop", None),
        ("over", "overflow", None),
        ("run", "ok", None),
        ("wa", "ok", Some("ng")),
    ] {
        contest.write(&format!("cases/a/{case}.in"), input);
        if let Some(expected) = expected {
            contest.write(&format!("cases/a/{case}.out"), expected);
        }
    }
    let output = contest.run(&["test", "a", "-t", "0.5"]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let verdicts: Vec<_> = stdout
        .lines()
        .filter(|line| !line.starts_with(' ') && !line.contains('/'))
        .map(|line| {
            let mut words = line.split_whitespace();
            (words.next().unwrap(), words.next().unwrap())
        })
        .collect();
    assert_eq!(
        verdicts,
        [
            ("AC", "ac"),
            ("RE", "exit"),
            ("TLE", "loop"),
            ("RE", "over"),
            ("--", "run"),
            ("WA", "wa")
        ]
    );
    assert!(stderr(&output).contains("debug-marker"));

    // ビルドの方式によって `-d:release` の有無が変わる。
    contest.write("cases/a/mode.in", "mode");
    for (args, release) in [
        (&["test", "a", "mode"][..], "true"),
        (&["test", "a", "mode", "--debug"], "false"),
        (&["test", "a", "mode", "--bundled"], "true"),
    ] {
        contest.write("cases/a/mode.out", release);
        assert!(contest.ok(args).contains("1/1 AC"), "{args:?}");
    }

    // 展開しても、解答の行番号でエラーを示す。
    contest.write("nim/a.nim", "import competition\n\necho missing\n");
    for args in [&["test", "a"][..], &["test", "a", "--bundled"]] {
        let message = contest.error(args);
        assert!(message.contains("undeclared identifier"), "{message}");
        assert!(message.contains("nim/a.nim(3, 6)"), "{message}");
        assert!(!message.contains("stdinfile"), "{message}");
    }
    assert_eq!(contest.solutions(), ["a.nim", "nim.cfg"]);
}

#[test]
#[ignore = "Nim 2.2.4 が PATH に必要"]
fn rejects_unsupported_solutions() {
    let contest = Contest::with_solution("limit", "");
    contest.write("nim/helper.nim", "proc help*(): int = 1\n");
    contest.write("helper.nim", "proc help*(): int = 1\n");
    contest.write("lib/configured.nim", "proc help*(): int = 1\n");
    contest.write("data.txt", "1\n");
    contest.write("helper.c", "int help(void) { return 1; }\n");
    let config = contest.read("nim/nim.cfg") + "path = \"$config/../lib\"\n";
    contest.write("nim/nim.cfg", &config);
    contest.write("submit.nim", "old");
    let expanded = "import competition\n";
    for (source, reason) in [
        // モジュール名での修飾。
        ("echo competition.zero(int)\n", "undeclared"),
        ("echo algebra.zero(int)\n", "undeclared"),
        // 同じ引数の手続きと、同じ名前の型。
        ("proc nextInt(sc: Scanner): int = 1\n", "redefinition"),
        (
            "proc yesNo(cond: bool): string = \"\"\necho yesNo(true)\n",
            "ambiguous",
        ),
        ("type Scanner = object\n", "redefinition"),
        // 提出先にないファイル。
        ("import helper\necho help()\n", "contest/nim/helper.nim"),
        ("include helper\necho help()\n", "contest/nim/helper.nim"),
        ("import ../helper\necho help()\n", "contest/helper.nim"),
        (
            "import configured\necho help()\n",
            "contest/lib/configured.nim",
        ),
        (
            "const data = staticRead(\"../data.txt\")\necho data\n",
            "contest/data.txt",
        ),
        ("{.compile: \"../helper.c\".}\n", "contest/helper.c"),
        ("import \"competition\"\n", "nim/src/competition.nim"),
    ] {
        contest.write("nim/a.nim", &format!("{expanded}{source}"));
        let message = contest.error(&["bundle", "a", "-o", "contest/submit.nim"]);
        assert!(message.contains(reason), "{source}: {message}");
        assert_eq!(contest.read("submit.nim"), "old", "{source}");
    }
    contest.write("nim/a.nim", &format!("{expanded}echo zero(int)\n"));
    contest.ok(&["bundle", "a", "-o", "contest/submit.nim"]);

    // 最上位の定数は、展開したときだけライブラリの公開名と衝突する。`solve` の中なら衝突しない。
    let global = "const modulus = 7\ntype Mint = Fp[modulus]\necho Mint.init(8), Mint.modulus\n";
    let local = "proc solve() =\n  let modulus = 7\n  echo modulus, Fp[5].modulus\nsolve()\n";
    contest.write("cases/a/1.in", "");
    contest.write("nim/a.nim", &format!("{expanded}{global}"));
    contest.ok(&["test", "a"]);
    contest.error(&["test", "a", "--bundled"]);
    contest.error(&["bundle", "a"]);
    contest.write("nim/a.nim", &format!("{expanded}{local}"));
    contest.ok(&["test", "a", "--bundled"]);

    // ライブラリを使わない解答には、何も入れない。
    contest.write("nim/a.nim", "echo 1\n");
    let source = contest.ok(&["bundle", "a"]);
    assert_eq!(source.lines().count(), 2, "{source}");
    assert!(source.ends_with("\necho 1\n"), "{source}");
}

/// パスに `$` があっても使える。`--listFullPaths` を有効にしていても、エラーの場所は変わらない。
#[test]
#[ignore = "Nim 2.2.4 が PATH に必要"]
fn supports_dollar_in_path_and_full_paths() {
    let contest = Contest::new("dollar");
    let dir = contest.workspace.path("con$test");
    let run = |args: &[&str]| {
        let output = contest
            .command(args)
            .env("CONTEST_DIR", &dir)
            .output()
            .unwrap();
        (output.status.code(), stderr(&output))
    };
    assert_eq!(run(&["new", "--lang", "nim", "a"]).0, Some(0));
    fs::create_dir_all(dir.join("cases/a")).unwrap();
    fs::write(dir.join("cases/a/1.in"), "").unwrap();
    for args in [&["test", "a"][..], &["bundle", "a"]] {
        let (code, message) = run(args);
        assert_eq!(code, Some(0), "{args:?}: {message}");
    }
    let config = fs::read_to_string(dir.join("nim/nim.cfg")).unwrap() + "listFullPaths:on\n";
    fs::write(dir.join("nim/nim.cfg"), config).unwrap();
    fs::write(
        dir.join("nim/a.nim"),
        "import competition\n\necho missing\n",
    )
    .unwrap();
    let (code, message) = run(&["bundle", "a"]);
    assert_eq!(code, Some(2), "{message}");
    let place = format!("{}(3, 6)", dir.join("nim/a.nim").display());
    let line = message.lines().find(|line| line.contains("undeclared"));
    assert!(
        line.is_some_and(|line| line.starts_with(&place)),
        "{message}"
    );
}

#[test]
#[ignore = "Nim 2.2.4 が PATH に必要"]
fn bundles_file_with_config_in_its_directory() {
    let contest = Contest::new("path");
    let dir = contest.workspace.path("elsewhere");
    fs::create_dir_all(&dir).unwrap();
    // Nim の問題名に使えない名前でも、パスで指定すれば展開できる。
    fs::write(
        dir.join("a-b.nim"),
        "import competition\nwhen not defined(marker): {.error: \"no config\".}\necho zero(int)\n",
    )
    .unwrap();
    // 一時ディレクトリは、成功しても失敗しても残らない。
    let temporary = contest.workspace.path("tmp");
    fs::create_dir_all(&temporary).unwrap();
    let bundle = || {
        let output = contest
            .command(&["bundle", "elsewhere/a-b.nim"])
            .env("TMPDIR", &temporary)
            .output()
            .unwrap();
        assert!(names(&temporary).is_empty(), "{:?}", names(&temporary));
        output
    };
    let output = bundle();
    assert_eq!(output.status.code(), Some(2));
    let message = stderr(&output);
    assert!(message.contains("no config"), "{message}");
    assert!(message.contains("elsewhere/a-b.nim(2, "), "{message}");
    fs::write(dir.join("nim.cfg"), "define:marker\n").unwrap();
    let output = bundle();
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(String::from_utf8_lossy(&output.stdout).contains("ViewIter"));
    assert_eq!(names(&dir), ["a-b.nim", "nim.cfg"]);
    assert!(!contest.path("").exists());
}

/// 総和が 64 ビットを超えるので対象外のサンプル（`docs/nim/modules.md` の「検証条件」）。
const EXCLUDED: [&str; 2] = [
    "scanner_signed_sum/over_i64",
    "scanner_signed_sum/under_i64",
];

/// すべての提出例を展開してコンパイルし、`tests/problems/` のサンプルを流す。
#[test]
#[ignore = "Nim 2.2.4 が PATH に必要で時間がかかる"]
fn bundles_all_examples() {
    let contest = Contest::with_solution("examples", "");
    let examples: Vec<String> = names(&root().join("nim/examples"))
        .iter()
        .filter_map(|file| Some(file.strip_suffix(".nim")?.to_owned()))
        .collect();
    assert!(!examples.is_empty());
    parallel(&examples, |name| {
        let file = format!("nim/{name}.nim");
        fs::copy(
            root().join("nim/examples").join(format!("{name}.nim")),
            contest.path(&file),
        )
        .unwrap();
        let problem = root().join("tests/problems").join(name);
        if problem.is_dir() {
            copy(&problem, &contest.path("cases").join(name));
            let samples: Vec<String> = names(&problem)
                .iter()
                .filter_map(|file| Some(file.strip_suffix(".in")?.to_owned()))
                .filter(|case| !EXCLUDED.contains(&format!("{name}/{case}").as_str()))
                .collect();
            let mut args = vec!["test", name, "--bundled", "-t", "10"];
            args.extend(samples.iter().map(String::as_str));
            let output = contest.ok(&args);
            let samples = samples.len();
            assert!(
                output.contains(&format!("{samples}/{samples} AC")),
                "{name}: {output}"
            );
            println!("{name}: {samples} サンプル");
        } else {
            // サンプルのない例は、展開とコンパイルだけを確かめる。
            contest.ok(&["bundle", name]);
            println!("{name}: サンプルなし");
        }
        let source = contest.read(&format!("target/cpt/{name}/submit.nim"));
        for line in source.lines().map(str::trim_start) {
            assert!(
                !line.starts_with("##") && !line.starts_with("import competition"),
                "{name}: {line}"
            );
        }
    });
}
