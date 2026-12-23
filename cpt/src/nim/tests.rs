use super::{code_only, competition_import, dependencies, expand, load, local_dependency};
use std::path::{Path, PathBuf};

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
    let library = load(root).unwrap();
    assert!(library.contains("ViewIter"));
    assert!(competition_import(&library).is_none());
    assert!(library.lines().all(|line| !line.trim().starts_with("##")));
    // モジュールは入口の `import` の順に並ぶ。
    let position = |text: &str| library.find(text).unwrap();
    assert!(position("template zero*") < position("competitionFns = "));
    assert!(position("competitionFns = ") < position("ViewIter*"));
}

#[test]
fn finds_local_dependency() {
    let record = r#"{
  "outputFile": "/x/solution",
  "depfiles": [
    [
      "/opt/nim/lib/system.nim",
      "00"
    ],
    [
      "/c/nim/a \"b\".nim",
      "11"
    ]
  ],
"#;
    let files = dependencies(record);
    assert_eq!(
        files,
        [
            Path::new("/opt/nim/lib/system.nim"),
            Path::new("/c/nim/a \"b\".nim")
        ]
    );
    let find = |dir: &str| local_dependency(&files, Path::new(dir));
    assert_eq!(find("/c/nim").as_deref(), Some(files[1].as_path()));
    assert_eq!(find("/x"), None);
    // Nim 本体・パッケージ・設定ファイルは、解答のディレクトリの下にあってもよい。
    assert_eq!(find("/opt"), None);
    for (file, local) in [
        ("/c/.nimble/pkgs2/x/x.nim", false),
        ("/c/nim.cfg", false),
        ("/l/nim/src/competition.nim", true),
        ("/l/nim/src/competition/gcd.nim", true),
        ("/l/nim/src/gcd.nim", false),
    ] {
        let found = local_dependency(&[PathBuf::from(file)], Path::new("/c"));
        assert_eq!(found.is_some(), local, "{file}");
    }
}
