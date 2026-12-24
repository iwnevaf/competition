//! `docs/examples/` に載せたファイルが正本と一致し、載せ忘れがないことを確かめる。
//!
//! 書き方は `docs/tools/self-made-problems.md` の「例題の文書」に従う。
//! 環境変数 `UPDATE_DOCS=1` を付けて実行すると、文書を正本に合わせて書き換える。

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// 仕様 PR で、まだ提出例のない文書に書く行。
const PLANNED: &str = "> **未実装**";

/// 行全体が `[表示](参照先)` の形なら、参照先を返す。
fn source_link(line: &str) -> Option<&str> {
    let (label, target) = line
        .strip_prefix('[')?
        .strip_suffix(')')?
        .split_once("](")?;
    (!label.contains(']') && !target.contains(['(', ')'])).then_some(target)
}

/// 正本に合わせた例題の文書。
#[derive(Default)]
struct Embedded {
    doc: String,
    /// コードブロックに載せた正本。
    sources: Vec<String>,
    /// コードブロックを除いた部分。
    prose: String,
}

/// 各コードブロックの中身を、直前のリンクの参照先の内容に置き換えた文書を返す。
///
/// 直前にリンクのないコードブロックは、入力の形式などを書く `text` のものと、
/// [`PLANNED`] の行がある文書でだけ許す。`text` のものも、サンプルの節には置けない。
fn embed(doc: &str, read: impl Fn(&str) -> Result<String, String>) -> Result<Embedded, String> {
    let planned = doc.lines().any(|line| line == PLANNED);
    let mut result = Embedded::default();
    let mut previous = "";
    let mut samples = false;
    let mut lines = doc.lines().enumerate();
    while let Some((index, line)) = lines.next() {
        result.doc.push_str(line);
        result.doc.push('\n');
        if !line.starts_with("```") {
            if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
                return Err(format!(
                    "{} 行目: コードブロックは行頭の ``` で始める",
                    index + 1
                ));
            }
            if line.starts_with("## ") {
                samples = line == "## サンプル";
            }
            if !line.trim().is_empty() {
                without_block(previous)?;
                previous = line;
            }
            result.prose.push_str(line);
            result.prose.push('\n');
            continue;
        }
        let mut body = String::new();
        loop {
            let (_, line) = lines
                .next()
                .ok_or(format!("{} 行目: コードブロックが閉じていない", index + 1))?;
            if line == "```" {
                break;
            }
            body.push_str(line);
            body.push('\n');
        }
        match source_link(previous) {
            Some(target) => {
                let source = read(target)?;
                result.sources.push(target.to_string());
                result.doc.push_str(&source);
                if !source.is_empty() && !source.ends_with('\n') {
                    result.doc.push('\n');
                }
            }
            None if planned || (line == "```text" && !samples) => result.doc.push_str(&body),
            None => {
                return Err(format!(
                    "{} 行目: コードブロックの直前に、正本へのリンクだけの行がない",
                    index + 1
                ));
            }
        }
        result.doc.push_str("```\n");
        previous = "";
    }
    without_block(previous)?;
    Ok(result)
}

/// 直後にコードブロックを置くはずのリンクの行なら、エラーを返す。
fn without_block(line: &str) -> Result<(), String> {
    match source_link(line) {
        Some(target) if !target.starts_with("http") => {
            Err(format!("{target}: リンクの直後にコードブロックがない"))
        }
        _ => Ok(()),
    }
}

/// 全角の約物の直後にあり、GitHub で数式にならない `$` を含む行の番号を返す。
fn unrendered_math(doc: &str) -> Vec<usize> {
    let mut code = false;
    let mut found = Vec::new();
    for (index, line) in doc.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            code = !code;
            continue;
        }
        // 偶数番目が、`` ` `` で囲まれていない部分。
        let outside = line.split('`').step_by(2);
        // 偶数番目の終わりが、数式を開く `$` の直前。
        let broken = |part: &str| {
            let pieces: Vec<&str> = part.split('$').collect();
            pieces[..pieces.len() - 1]
                .iter()
                .step_by(2)
                .any(|before| before.ends_with(['、', '。', '（', '）', '「', '」', '・', '：']))
        };
        if !code && outside.into_iter().any(broken) {
            found.push(index + 1);
        }
    }
    found
}

/// `directory` 以下の Markdown のファイル。
fn markdown(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(markdown(&path));
        } else if path.extension().is_some_and(|extension| extension == "md") {
            files.push(path);
        }
    }
    files
}

/// 更新中の文書をほかの検査が読まないように、1 つのテストの中で順に実行する。
#[test]
fn documents_match_the_repository() {
    let documents = code_blocks_match_their_sources();
    every_source_is_documented(&documents);
    math_is_rendered_on_github();
}

/// 例題の文書を正本と比べ、`UPDATE_DOCS=1` なら書き換える。正本に合わせた文書を返す。
fn code_blocks_match_their_sources() -> Vec<(PathBuf, Embedded)> {
    let update = std::env::var_os("UPDATE_DOCS").is_some_and(|value| value == "1");
    let directory = Path::new("docs/examples");
    let files = markdown(directory);
    assert!(!files.is_empty(), "例題の文書がない");
    let mut documents = Vec::new();
    for path in files {
        let doc = fs::read_to_string(&path).unwrap();
        let name = path.file_stem().unwrap().to_str().unwrap();
        for source in [
            format!("examples/{name}.rs"),
            format!("nim/examples/{name}.nim"),
        ] {
            assert!(
                !Path::new(&source).exists() || doc.lines().all(|line| line != PLANNED),
                "{}: {source} があるのに「未実装」の行が残っている",
                path.display()
            );
        }
        let expected = embed(&doc, |target| {
            fs::read_to_string(directory.join(target)).map_err(|err| format!("{target}: {err}"))
        })
        .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        if update && doc != expected.doc {
            fs::write(&path, &expected.doc).unwrap();
        } else {
            assert!(
                doc == expected.doc,
                "{} が正本と異なる。`UPDATE_DOCS=1 cargo test --test example_docs` で更新する",
                path.display()
            );
        }
        documents.push((path, expected));
    }
    documents
}

/// すべての例題が一覧にあり、すべての提出例とサンプルがどれかの文書に載っていることを確かめる。
fn every_source_is_documented(documents: &[(PathBuf, Embedded)]) {
    let index = fs::read_to_string("docs/examples/README.md").unwrap();
    let mut embedded = HashSet::new();
    let mut mentioned = String::new();
    for (path, document) in documents {
        let name = path.file_name().unwrap().to_str().unwrap();
        assert!(
            name == "README.md" || index.contains(&format!("]({name})")),
            "docs/examples/README.md に {name} がない"
        );
        if name != "README.md" {
            embedded.extend(&document.sources);
            mentioned += &document.prose;
        }
    }
    let mut directories = vec![PathBuf::from("examples"), PathBuf::from("nim/examples")];
    for entry in fs::read_dir("tests/problems").unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            directories.push(path);
        }
    }
    for directory in directories {
        for entry in fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            let listed = path.extension().is_some_and(|extension| {
                ["rs", "nim", "in", "out"].iter().any(|x| extension == *x)
            });
            let target = format!("../../{}", path.display());
            // 改行が CRLF のサンプルは、コードブロックに載せずに文中のリンクで示す。
            let crlf = path
                .extension()
                .is_some_and(|extension| extension == "in" || extension == "out")
                && [path.clone(), path.with_extension("in")]
                    .iter()
                    .any(|file| fs::read(file).is_ok_and(|bytes| bytes.contains(&b'\r')));
            assert!(
                !listed
                    || embedded.contains(&target)
                    || crlf && mentioned.contains(&format!("]({target})")),
                "{} が docs/examples/ のどの文書にも載っていない",
                path.display()
            );
        }
    }
}

fn math_is_rendered_on_github() {
    for directory in ["docs/modules", "docs/examples"] {
        for path in markdown(Path::new(directory)) {
            let lines = unrendered_math(&fs::read_to_string(&path).unwrap());
            assert!(
                lines.is_empty(),
                "{} の {lines:?} 行目: `$` の前に半角空白を入れる",
                path.display()
            );
        }
    }
}

#[test]
fn unrendered_math_finds_full_width_punctuation() {
    let doc = "値、$x$\n値、 $x$、 $y$。\n値、`$x`\n```\n、$x$\n```\n（$x$）\n";
    assert_eq!(unrendered_math(doc), [1, 7]);
}

#[test]
fn embed_replaces_only_linked_blocks() {
    let read = |target: &str| match target {
        "a.rs" => Ok("new\n\nbody\n".to_string()),
        "blank.in" => Ok("0\n\n".to_string()),
        "empty.out" => Ok(String::new()),
        "open.out" => Ok("0".to_string()),
        _ => Err(format!("{target}: ない")),
    };
    let doc = "本文 [x](b.rs)\n\n[`a.rs`](a.rs)\n\n```rust\nold\n```\n\n終わり\n";
    let expected = "本文 [x](b.rs)\n\n[`a.rs`](a.rs)\n\n```rust\nnew\n\nbody\n```\n\n終わり\n";
    assert_eq!(embed(doc, read).unwrap().doc, expected);
    assert_eq!(embed(expected, read).unwrap().doc, expected);

    assert!(embed("[`b.rs`](b.rs)\n\n```rust\n```\n", read).is_err());
    assert!(embed("[`a.rs`](a.rs)\n\n```rust\nold\n", read).is_err());
    let unlinked = "[a](a.rs) の例\n\n```rust\nold\n```\n";
    assert!(embed(unlinked, read).is_err());
    // 本文に語が出てくるだけでは許さない。
    assert!(embed(&format!("別解は未実装。\n\n{unlinked}"), read).is_err());
    let format = "### 入力\n\n```text\nN\n```\n";
    assert_eq!(embed(format, read).unwrap().doc, format);
    assert!(embed(&format!("## サンプル\n\n{format}"), read).is_err());
    let planned = format!("{PLANNED}\n\n{unlinked}");
    assert_eq!(embed(&planned, read).unwrap().doc, planned);

    // 末尾の空行も含めて載せる。
    let blank = embed("[a](blank.in)\n\n```text\n```\n", read).unwrap().doc;
    assert_eq!(blank, "[a](blank.in)\n\n```text\n0\n\n```\n");
    let empty = "[a](empty.out)\n\n```text\n```\n";
    assert_eq!(embed(empty, read).unwrap().doc, empty);
    let open = embed("[a](open.out)\n\n```text\n```\n", read).unwrap().doc;
    assert_eq!(open, "[a](open.out)\n\n```text\n0\n```\n");

    assert!(embed("[a](a.rs)\n\n本文\n", read).is_err());
    assert!(embed("[a](a.rs)\n", read).is_err());
    assert!(embed("[a](https://example.com)\n\n本文\n", read).is_ok());
    assert!(embed("- x\n\n  ```rust\n  ```\n", read).is_err());
    assert!(embed("~~~rust\n~~~\n", read).is_err());

    // コードブロックの中のリンクは、載せた正本とも、文中のリンクともみなさない。
    let quoted = embed("```text\n[a](a.rs)\n```\n\n[b](a.rs) の例\n", read).unwrap();
    assert!(quoted.sources.is_empty());
    assert_eq!(quoted.prose, "\n[b](a.rs) の例\n");
    assert_eq!(embed(doc, read).unwrap().sources, ["a.rs"]);
}
