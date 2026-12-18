use std::fs;

pub fn submission(id: &str, modules: &[&str]) -> String {
    let mut source = String::new();
    for name in modules {
        let library = fs::read_to_string(format!("src/{name}.rs"))
            .unwrap_or_else(|err| panic!("src/{name}.rs: {err}"));
        source.push_str(&format!(
            "mod {name} {{\n#[allow(unused_imports)] use super::*;\n"
        ));
        for line in library.lines() {
            let trimmed = line.trim_start();
            if !trimmed.starts_with("///") && !trimmed.starts_with("use crate::") {
                source.push_str(line);
                source.push('\n');
            }
        }
        source.push_str(&format!("}}\npub use {name}::*;\n"));
    }
    let example = fs::read_to_string(format!("examples/{id}.rs"))
        .unwrap_or_else(|err| panic!("examples/{id}.rs: {err}"));
    for line in example.lines() {
        if !line.trim_start().starts_with("use competition::") {
            source.push_str(line);
            source.push('\n');
        }
    }
    source
}
