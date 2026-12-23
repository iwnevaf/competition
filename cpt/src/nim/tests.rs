use super::{Source, code_only, competition_import, dependencies, load, local_dependency};
use std::path::{Path, PathBuf};

/// 解答を `a.nim`、ライブラリの全行を `lib.nim` として展開する。
fn expand(header: &str, solution: &str, library: &str) -> Result<String, String> {
    expand_source(header, solution, library).map(|source| source.text)
}

fn expand_source(header: &str, solution: &str, library: &str) -> Result<Source, String> {
    let mut source = Source::default();
    for (index, line) in library.lines().enumerate() {
        source.push(line, Path::new("lib.nim"), index + 1);
    }
    super::expand(header, Path::new("a.nim"), solution, &source)
}

#[test]
fn reports_original_locations() {
    let solution = "# 1\nimport competition\necho 3\n";
    let source = expand_source("# url\n", solution, "x\ny\n").unwrap();
    assert_eq!(source.text(), "# url\n# 1\nx\ny\necho 3\n");
    assert_eq!(
        source.locate(
            "stdinfile.nim(5, 2) from here\nstdinfile.nim(4, 1) Error: [stdinfile.nim(2, 1)]\nb.nim(5, 1)"
        ),
        "a.nim(3, 2) from here\nlib.nim(2, 1) Error: [a.nim(1, 1)]\nb.nim(5, 1)"
    );
    for message in [
        "stdinfile.nim(6, 1)",
        "stdinfile.nim(0, 1)",
        "stdinfile.nim(",
        "x",
    ] {
        assert_eq!(source.locate(message), message);
    }
}

#[test]
fn replaces_only_standalone_import() {
    let solution = "import std/strutils\nimport competition\necho 1";
    assert_eq!(
        expand("# url\n", solution, "lib\n").unwrap(),
        "# url\nimport std/strutils\nlib\necho 1\n"
    );
    assert_eq!(expand("", "echo 1\n", "lib\n").unwrap(), "echo 1\n");
    assert_eq!(
        expand("", "import competition \r\n", "lib\n").unwrap(),
        "lib\n"
    );
    assert_eq!(
        expand("", "\u{feff}import competition\n", "lib\n").unwrap(),
        "lib\n"
    );
    // 文字列やコメントの中の行は置き換えない。
    for solution in [
        "echo \"\"\"\nimport competition\n\"\"\"\n",
        "#[\nimport competition\n]#\n",
    ] {
        assert_eq!(expand("", solution, "lib\n").unwrap(), solution);
    }
}

#[test]
fn rejects_other_forms_of_import() {
    for solution in [
        "import competition, std/strutils",
        "import std/strutils, competition",
        "import std/strutils,\n  competition",
        "import std/strutils,\ncompetition",
        "import\n  std/strutils,\n\n  competition",
        "from competition import gcd",
        "import competition except gcd",
        "import competition as c",
        "import competition/algebra",
        "import ../competition/nim/src/competition",
        "import competition # コメント",
        "import competition;",
        "  import competition",
        "when true: import competition",
        "echo 1; import competition",
        "let c = '\"'\nimport competition, x",
        "let c = '\\''\nimport competition, x",
        "let s = r\"\\\"\nimport competition, x",
        "include competition",
        "from std/strutils import split; import competition",
        "import std/strutils except split; import competition",
        "import std/strutils; from competition import gcd",
        "import std/os; import std/strutils,\n  competition",
        "import std/os,\n  std/strutils; import competition",
        "import std/strutils,\n  competition; let x = 1",
        "when true: echo 1; import competition",
        "import competition\nimport competition",
        "import competition\nfrom competition import gcd",
    ] {
        assert!(expand("", solution, "").is_err(), "{solution}");
    }
}

#[test]
fn accepts_unrelated_text() {
    for solution in [
        "import std/strutils\nlet competition = 1",
        "import std/strutils # competition",
        "echo \"import competition, x\"",
        "import competition_utils",
        "import std/strutils; let competition = 1",
        "import std/strutils; echo 1\nlet competition = 1",
        "import std/os,\n  std/strutils; let competition = 1",
        "from std/strutils import split; let competition = 1",
        "from std/strutils import competition",
        "let x = 1'u8\nlet y = \"#[\"\necho y",
    ] {
        assert_eq!(expand("", solution, "").unwrap(), format!("{solution}\n"));
    }
}

#[test]
fn blanks_comments_and_literals() {
    for (source, code) in [
        ("a # b\nc", "a    \nc"),
        ("a #[ b #[ c ]# \n d ]# e", "a              \n      e"),
        ("a ##[ b ]## e", "a           e"),
        (r#"a "b\"c" d"#, "a        d"),
        (r#"a r"b\" d"#, "a r     d"),
        (r#"a r"b""c" d"#, "a r       d"),
        ("a \"\"\"b\"\"\"\" d", "a          d"),
        ("'\"' '\\'' '#' 1'u8", "             1'u8"),
        ("a \"b\nc", "a   \nc"),
    ] {
        assert_eq!(code_only(source), code, "{source}");
    }
}

#[test]
fn library_has_no_docs_or_internal_imports() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let source = load(root).unwrap();
    let library = source.text();
    assert!(library.contains("ViewIter"));
    assert!(competition_import(library).is_none());
    assert!(library.lines().all(|line| !line.trim().starts_with("##")));
    // モジュールは入口の `import` の順に並ぶ。
    let position = |text: &str| library.find(text).unwrap();
    assert!(position("template zero*") < position("competitionFns = "));
    assert!(position("competitionFns = ") < position("ViewIter*"));
}

#[test]
fn reads_dependencies_from_build_record() {
    let record = r#"{
  "outputFile": "/x/solution",
  "compile": [
    [
      "./../c.c",
      "gcc -c ./../c.c"
    ],
    [
      "/x/nimcache/@ma.nim.cpp",
      "g++ -c"
    ]
  ],
  "link": [
    "/x/a.o",
    "/x/b.o"
  ],
  "depfiles": [
    [
      "/c/nim/a \"b\".nim",
      "11"
    ]
  ],
  "nimexe": "00"
}"#;
    let read = |record: &str| dependencies(record, Path::new("/c/nim"));
    let expected = [
        "/c/nim/./../c.c",
        "/x/nimcache/@ma.nim.cpp",
        "/c/nim/a \"b\".nim",
    ]
    .map(PathBuf::from);
    assert_eq!(read(record).unwrap(), expected);
    // 対象の配列の後に、`,` で終わる文字列の行があっても混ざらない。
    let reordered = record.replace(
        "\"link\": [\n    \"/x/a.o\",",
        "\"nimexe\":\n  \"00\",\n  \"link\": [\n    \"/x/a.o\",",
    );
    assert_ne!(reordered, record);
    assert_eq!(read(&reordered).unwrap(), expected);
    let empty = "{\n  \"compile\": [],\n  \"depfiles\": []\n}";
    assert_eq!(read(empty), Some(vec![]));
    // 形が想定と違えば、依存なしとはみなさない。
    for broken in [
        "",
        "{}",
        "{\n  \"compile\": []\n}",
        &record.replace("\"depfiles\"", "\"files\""),
        &record.replace("\"./../c.c\"", "\"\\uZZZZ\""),
        &record.replace("\"./../c.c\"", "1"),
        &record.replace("  ],\n  \"nimexe\": \"00\"\n}", ""),
        record.split("  ],\n  \"nimexe\"").next().unwrap(),
    ] {
        assert_eq!(read(broken), None, "{broken}");
    }
}

#[test]
fn finds_files_missing_in_judge() {
    let find = |system: &str, file: &str| {
        let files = [system, file].map(PathBuf::from);
        local_dependency(&files, Path::new("/x/nimcache"))
            .unwrap()
            .is_some()
    };
    for (file, missing) in [
        ("/opt/nim/lib/std/x.nim", false),
        ("/opt/nim/compiler/ast.nim", false),
        ("/opt/nim/dist/checksums/src/checksums/md5.nim", false),
        ("/opt/nim/helper.nim", true),
        ("/x/nimcache/@ma.nim.cpp", false),
        ("/c/.nimble/pkgs2/x/x.nim", false),
        ("/opt/nimble/pkgs/x/x.nim", false),
        ("/c/nim.cfg", false),
        ("/c/config.nims", false),
        ("/c/pkgs/x.nim", true),
        ("/c/helper.nim", true),
        ("/c/data.txt", true),
        ("/l/nim/src/competition/gcd.nim", true),
        ("/opt/x.nim", true),
    ] {
        assert_eq!(find("/opt/nim/lib/system.nim", file), missing, "{file}");
    }
    // `lib/` のない配置。
    assert!(!find("/usr/lib/nim/system.nim", "/usr/lib/nim/std/x.nim"));
    assert!(find("/usr/lib/nim/system.nim", "/usr/lib/x.nim"));
    // 共有の `lib/` に直接置かれていても、隣のディレクトリは通さない。
    assert!(find("/usr/local/lib/system.nim", "/usr/local/src/x.nim"));
    // `system.nim` が見つからなければ、依存なしとはみなさない。
    for files in [vec![], vec![PathBuf::from("/c/helper.nim")]] {
        assert_eq!(local_dependency(&files, Path::new("/x/nimcache")), None);
    }
}
