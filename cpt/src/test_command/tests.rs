use super::{executable_of, json_string};
use std::path::Path;

#[test]
fn finds_executable_in_cargo_messages() {
    let messages = concat!(
        r#"{"reason":"compiler-artifact","target":{"name":"competition"},"executable":null}"#,
        "\n",
        r#"{"reason":"compiler-artifact","target":{"kind":["custom-build"],"name":"a"},"executable":"/build/a"}"#,
        "\n",
        r#"{"reason":"compiler-artifact","target":{"kind":["bin"],"name":"ab"},"executable":"/x/ab"}"#,
        "\n",
        r#"{"reason":"compiler-artifact","target":{"kind":["bin"],"name":"a"},"executable":"/p q/\"t\"\\a"}"#,
        "\n",
        r#"{"reason":"build-finished","success":true}"#,
    );
    assert_eq!(
        executable_of(messages, "a").as_deref(),
        Some(Path::new("/p q/\"t\"\\a"))
    );
    assert_eq!(
        executable_of(messages, "ab").as_deref(),
        Some(Path::new("/x/ab"))
    );
    assert_eq!(executable_of(messages, "c"), None);
    assert_eq!(executable_of(messages, "competition"), None);
}

#[test]
fn decodes_json_escapes() {
    assert_eq!(
        json_string(r#"{"k":"a\u00e9\/b\n"}"#, "k").as_deref(),
        Some("aé/b\n")
    );
    assert_eq!(json_string(r#"{"k":"unterminated"#, "k"), None);
    assert_eq!(json_string(r#"{"other":"x"}"#, "k"), None);
}
