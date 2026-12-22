use std::fs;

fn module(source: &mut String, path: &str) {
    let library = fs::read_to_string(format!("src/{path}.rs"))
        .unwrap_or_else(|err| panic!("src/{path}.rs: {err}"));
    for line in library.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("///") || trimmed.starts_with("use crate::") {
            continue;
        }
        if let Some(name) = line.strip_prefix("mod ").and_then(|s| s.strip_suffix(';'))
            && name != "tests"
        {
            source.push_str(&format!("mod {name} {{\n"));
            module(source, &format!("{path}/{name}"));
            source.push_str("}\n");
        } else {
            source.push_str(line);
            source.push('\n');
        }
    }
}

pub fn library(modules: &[&str]) -> String {
    let mut modules = modules.to_vec();
    for (name, dependency) in [
        ("grid", "graph"),
        ("fenwick_tree", "algebra"),
        ("fenwick_tree", "collection"),
        ("segment_tree", "algebra"),
        ("segment_tree", "collection"),
        ("prefix_sums", "index_or_minus_one"),
        ("prefix_sums", "algebra"),
        ("prefix_sums", "collection"),
        ("count_table", "collection"),
        ("collection", "chmin_chmax"),
        ("trial_division", "integer"),
        ("trial_division", "prime_sieve"),
        ("integer", "algebra"),
        ("algebra", "prime_field"),
        ("prime_field", "binary_power"),
        ("binary_power", "monoid"),
    ] {
        if modules.contains(&name) && !modules.contains(&dependency) {
            modules.insert(0, dependency);
        }
    }

    let mut source = String::new();
    for name in modules {
        let selective = matches!(name, "collection" | "grid");
        if selective {
            source.push_str("pub ");
        }
        source.push_str(&format!(
            "mod {name} {{\n#[allow(unused_imports)] use super::*;\n"
        ));
        module(&mut source, name);
        source.push_str("}\n");
        if selective {
            let lib = include_str!("../../src/lib.rs");
            let prefix = format!("pub use {name}::{{");
            let start = lib.find(&prefix).unwrap();
            let exports = lib[start..].split_once(';').unwrap().0;
            source.push_str(&format!("{exports};\n"));
        } else {
            source.push_str(&format!("pub use {name}::*;\n"));
        }
    }
    source
}

pub fn submission(id: &str, modules: &[&str]) -> String {
    let mut source = library(modules);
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
