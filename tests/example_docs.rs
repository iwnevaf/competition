//! `docs/examples/` に載せたファイルが正本と一致することを確かめる。
//!
//! 書き方は `docs/self-made-problems.md` の「例題の文書」に従う。
//! 環境変数 `UPDATE_DOCS=1` を付けて実行すると、文書を正本に合わせて書き換える。

use std::fs;
use std::path::Path;

/// 行全体が `[表示](参照先)` の形なら、参照先を返す。
fn source_link(line: &str) -> Option<&str> {
    let (label, target) = line
        .strip_prefix('[')?
        .strip_suffix(')')?
        .split_once("](")?;
    (!label.contains(']') && !target.contains(['(', ')'])).then_some(target)
}

/// 各コードブロックの中身を、直前のリンクの参照先の内容に置き換えた文書を返す。
///
/// 直前にリンクのないコードブロックは、「未実装」と書いた文書でだけ許す。
fn embed(doc: &str, read: impl Fn(&str) -> Result<String, String>) -> Result<String, String> {
    let mut result = String::new();
    let mut previous = "";
    let mut lines = doc.lines().enumerate();
    while let Some((index, line)) = lines.next() {
        result.push_str(line);
        result.push('\n');
        if !line.starts_with("```") {
            if !line.trim().is_empty() {
                previous = line;
            }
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
                result.push_str(source.trim_end());
                result.push('\n');
            }
            None if doc.contains("未実装") => result.push_str(&body),
            None => {
                return Err(format!(
                    "{} 行目: コードブロックの直前に、正本へのリンクだけの行がない",
                    index + 1
                ));
            }
        }
        result.push_str("```\n");
        previous = "";
    }
    Ok(result)
}

#[test]
fn code_blocks_match_their_sources() {
    let update = std::env::var_os("UPDATE_DOCS").is_some_and(|value| value == "1");
    let directory = Path::new("docs/examples");
    let mut count = 0;
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "md") {
            continue;
        }
        let doc = fs::read_to_string(&path).unwrap();
        let expected = embed(&doc, |target| {
            fs::read_to_string(directory.join(target)).map_err(|err| format!("{target}: {err}"))
        })
        .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        if update && doc != expected {
            fs::write(&path, expected).unwrap();
        } else {
            assert!(
                doc == expected,
                "{} が正本と異なる。`UPDATE_DOCS=1 cargo test --test example_docs` で更新する",
                path.display()
            );
        }
        count += 1;
    }
    assert!(count > 0, "例題の文書がない");
}

#[test]
fn embed_replaces_only_linked_blocks() {
    let read = |target: &str| match target {
        "a.rs" => Ok("new\n\nbody\n".to_string()),
        _ => Err(format!("{target}: ない")),
    };
    let doc = "本文 [x](b.rs)\n\n[`a.rs`](a.rs)\n\n```rust\nold\n```\n\n終わり\n";
    let expected = "本文 [x](b.rs)\n\n[`a.rs`](a.rs)\n\n```rust\nnew\n\nbody\n```\n\n終わり\n";
    assert_eq!(embed(doc, read).unwrap(), expected);
    assert_eq!(embed(expected, read).unwrap(), expected);

    assert!(embed("[`b.rs`](b.rs)\n\n```rust\n```\n", read).is_err());
    assert!(embed("[`a.rs`](a.rs)\n\n```rust\nold\n", read).is_err());
    let unlinked = "[a](a.rs) の例\n\n```rust\nold\n```\n";
    assert!(embed(unlinked, read).is_err());
    let planned = format!("この API は未実装。\n\n{unlinked}");
    assert_eq!(embed(&planned, read).unwrap(), planned);
}
