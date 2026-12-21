use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// 展開したライブラリ。`src/lib.rs` 直下のモジュール単位で出し入れできる。
pub struct Library {
    modules: Vec<Module>,
}

struct Module {
    name: String,
    source: String,
    exports: String,
}

impl Library {
    /// `root/src/lib.rs` を起点に読み込む。
    ///
    /// 読めないファイルや、展開できない形の記述があればエラーを返す。
    pub fn load(root: &Path) -> Result<Self, String> {
        let src = root.join("src");
        let text = read(&src.join("lib.rs"))?;
        let mut modules: Vec<Module> = Vec::new();
        let mut lines = text.lines().filter(|line| !is_doc(line));
        let mut exports = Vec::new();
        while let Some(line) = lines.next() {
            if let Some((visibility, name)) = module_declaration(line) {
                let mut source = format!("{visibility}mod {name} {{\n");
                load_file(&src, name, &mut source)?;
                source.push_str("}\n");
                modules.push(Module {
                    name: name.to_owned(),
                    source,
                    exports: String::new(),
                });
            } else if line.starts_with("pub use ") {
                let mut statement = format!("{}\n", rewrite(line));
                while !statement.trim_end().ends_with(';') {
                    let next = lines.next().ok_or("lib.rs の pub use が閉じていない")?;
                    statement.push_str(&rewrite(next));
                    statement.push('\n');
                }
                exports.push(statement);
            } else if !line.trim().is_empty() && !line.starts_with("//") {
                return Err(format!("lib.rs に展開できない行がある: {line}"));
            }
        }
        for statement in exports {
            let target = statement["pub use ".len()..].split("::").next().unwrap();
            modules
                .iter_mut()
                .find(|module| module.name == target)
                .ok_or_else(|| format!("再公開の元のモジュールがない: {statement}"))?
                .exports
                .push_str(&statement);
        }
        Ok(Self { modules })
    }

    /// `lib.rs` 直下のモジュール名を宣言順に返す。
    pub fn module_names(&self) -> BTreeSet<&str> {
        self.modules
            .iter()
            .map(|module| module.name.as_str())
            .collect()
    }

    /// `keep` のモジュールと再公開を `mod competition` にまとめる。
    pub fn render(&self, keep: &BTreeSet<&str>) -> String {
        let kept = || {
            self.modules
                .iter()
                .filter(|module| keep.contains(module.name.as_str()))
        };
        let mut output =
            String::from("#[allow(dead_code, unused_imports, unused_macros)]\nmod competition {\n");
        output.extend(kept().map(|module| module.source.as_str()));
        output.extend(kept().map(|module| module.exports.as_str()));
        output.push_str("}\n");
        output
    }

    /// `compiles` が通る範囲で、モジュールを 1 つずつ外せなくなるまで外す。
    ///
    /// 全モジュールを入れた状態で `compiles` が通ることを前提とする。
    /// `compiles` を呼ぶ回数はモジュール数の 2 乗以下。
    pub fn prune<E>(
        &self,
        mut compiles: impl FnMut(&str) -> Result<bool, E>,
        render: impl Fn(&str) -> String,
    ) -> Result<BTreeSet<&str>, E> {
        let mut keep = self.module_names();
        let mut changed = true;
        while changed {
            changed = false;
            for module in &self.modules {
                let name = module.name.as_str();
                if !keep.remove(name) {
                    continue;
                }
                if compiles(&render(&self.render(&keep)))? {
                    changed = true;
                } else {
                    keep.insert(name);
                }
            }
        }
        Ok(keep)
    }
}

/// 解答の後ろにライブラリを付けた提出ファイルを作る。
pub fn submission(header: &str, solution: &str, library: &str) -> String {
    let newline = if solution.ends_with('\n') { "" } else { "\n" };
    format!("{header}{solution}{newline}\n{library}")
}

/// 解答が `mod competition` を宣言しているかを行単位で調べる。
pub fn declares_competition(solution: &str) -> bool {
    solution.lines().any(|line| {
        let line = line.trim_start();
        let line = line.strip_prefix("pub ").unwrap_or(line);
        line.strip_prefix("mod competition")
            .is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    })
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()))
}

fn is_doc(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("///") || line.starts_with("//!")
}

fn module_declaration(line: &str) -> Option<(&'static str, &str)> {
    let (visibility, rest) = match line.strip_prefix("pub ") {
        Some(rest) => ("pub ", rest),
        None => ("", line),
    };
    Some((visibility, rest.strip_prefix("mod ")?.strip_suffix(';')?))
}

/// `$crate::` も `crate::` を含むので、1 回の置換で両方を書き換える。
fn rewrite(line: &str) -> String {
    line.replace("crate::", "crate::competition::")
}

fn load_file(src: &Path, module: &str, output: &mut String) -> Result<(), String> {
    let text = read(&src.join(format!("{module}.rs")))?;
    let mut lines = text.lines().filter(|line| !is_doc(line));
    while let Some(line) = lines.next() {
        if line.trim() == "#[cfg(test)]" {
            match lines.next().and_then(module_declaration) {
                Some(_) => continue,
                None => return Err(format!("{module}.rs: テストは別ファイルのモジュールに置く")),
            }
        }
        if let Some((visibility, child)) = module_declaration(line.trim_start()) {
            output.push_str(&format!("{visibility}mod {child} {{\n"));
            load_file(src, &format!("{module}/{child}"), output)?;
            output.push_str("}\n");
        } else {
            output.push_str(&rewrite(line));
            output.push('\n');
        }
    }
    Ok(())
}
