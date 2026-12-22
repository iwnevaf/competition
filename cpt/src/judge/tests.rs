use super::{Mismatch, Token, collect_cases, compare, head, natural_cmp, tokens_match};
use std::fs;

#[test]
fn sorts_naturally() {
    let mut names = vec![
        "10",
        "2",
        "1",
        "sample-10",
        "sample-2",
        "b",
        "a",
        "01",
        "sample-1",
        "a10",
        "a9",
    ];
    names.sort_by(|a, b| natural_cmp(a, b));
    assert_eq!(
        names,
        [
            "01",
            "1",
            "2",
            "10",
            "a",
            "a9",
            "a10",
            "b",
            "sample-1",
            "sample-2",
            "sample-10"
        ]
    );
    // 桁数の大きい数でも溢れない。
    assert!(natural_cmp("99999999999999999999999", "100000000000000000000000").is_lt());
}

#[test]
fn ignores_whitespace_differences() {
    for actual in [
        "1 2\n3\n",
        "1 2\n3",
        "1\t2 3",
        "1 2  \n3  \n\n",
        "1\r\n2\r\n3\r\n",
    ] {
        assert_eq!(compare("1 2\n3\n", actual, None), Ok(()), "{actual:?}");
    }
    assert_eq!(compare("", "", None), Ok(()));
    assert_eq!(compare("\n", "  ", None), Ok(()));
}

#[test]
fn reports_first_mismatch() {
    let token = |line, text: &str| {
        Some(Token {
            line,
            text: text.to_owned(),
        })
    };
    assert_eq!(
        compare("1 2\n7 4\n", "1 2\n\n8 4\n", None),
        Err(Mismatch {
            index: 3,
            expected: token(2, "7"),
            actual: token(3, "8"),
        })
    );
    assert_eq!(
        compare("1 2", "1", None),
        Err(Mismatch {
            index: 2,
            expected: token(1, "2"),
            actual: None,
        })
    );
    assert_eq!(
        compare("1", "1\n2", None),
        Err(Mismatch {
            index: 2,
            expected: None,
            actual: token(2, "2"),
        })
    );
    assert_eq!(compare("1", "", None).unwrap_err().index, 1);
}

#[test]
fn compares_floats_with_tolerance() {
    let eps = Some(1e-6);
    // 2 進で正確に表せる値で、ちょうど EPS の境界を確かめる。
    assert!(tokens_match("1.0", "1.25", Some(0.25)));
    assert!(tokens_match("1.0", "0.75", Some(0.25)));
    assert!(!tokens_match("1.0", "1.2500001", Some(0.25)));
    assert!(tokens_match("1.0", "1.0000005", eps));
    assert!(!tokens_match("1.0", "1.000002", eps));
    // 相対誤差だけを満たす。
    assert!(tokens_match("1000000000.0", "1000000500.0", eps));
    assert!(!tokens_match("1000000000.0", "1000002000.0", eps));
    // 一方だけが `.` を含む。
    assert!(tokens_match("1", "1.0000001", eps));
    assert!(tokens_match("2.0", "2", eps));
    // `.` を含まない組は厳密に比べる。
    assert!(!tokens_match(
        "1000000000000000000",
        "1000000000000000001",
        eps
    ));
    assert!(!tokens_match("1e5", "100000", eps));
    // 数値でないもの、有限でないもの。
    assert!(!tokens_match("a.b", "a.c", eps));
    assert!(!tokens_match("inf", "inf.0", eps));
    assert!(!tokens_match("1.0", "nan", eps));
    assert!(!tokens_match("NaN.", "NaN", eps));
    assert!(tokens_match("inf", "inf", eps));
    // `-e` がなければ厳密に比べる。
    assert!(!tokens_match("1.0", "1.00", None));
    assert!(tokens_match("1.0", "1.00", eps));
}

#[test]
fn collects_cases() {
    let dir = std::env::temp_dir().join(format!("cpt-judge-cases-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("sub.in")).unwrap();
    for file in [
        "10.in",
        "10.out",
        "2.in",
        "2.out",
        "1.in",
        "only.out",
        "note.txt",
        "sample-1.in",
        "sample-1.out",
    ] {
        fs::write(dir.join(file), "").unwrap();
    }
    let (cases, warnings) = collect_cases(&dir).unwrap();
    let summary: Vec<_> = cases
        .iter()
        .map(|case| (case.name.as_str(), case.expected.is_some()))
        .collect();
    assert_eq!(
        summary,
        [("1", false), ("2", true), ("10", true), ("sample-1", true)]
    );
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("only.out"));
    fs::remove_dir_all(&dir).unwrap();
    assert!(collect_cases(&dir).is_err());
}

#[test]
fn shows_head() {
    let text: String = (1..=60).map(|i| format!("{i}\n")).collect();
    let (lines, omitted) = head(&text, 50);
    assert_eq!(lines.len(), 50);
    assert_eq!(lines[49], "50");
    assert_eq!(omitted, 10);
    assert_eq!(head("a\nb", 50), (vec!["a", "b"], 0));
}
