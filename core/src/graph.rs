//! Which file imports which. Used to rank files and to say "used by N files".

use crate::discover::extension;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

struct Patterns {
    js: Regex,
    py_from: Regex,
    py_import: Regex,
    rs_mod: Regex,
    rs_path: Regex,
    go: Regex,
    dotted: Regex,
    include: Regex,
}

fn patterns() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| {
        let re = |s: &str| Regex::new(s).unwrap();
        Patterns {
            js: re(r#"(?:\bfrom\s*|\bimport\s*\(?\s*|\brequire\s*\(\s*)["']([^"'\n]+)["']"#),
            py_from: re(r"(?m)^\s*from\s+([.\w]+)\s+import\s+(\([^)]*\)|[^\n#]+)"),
            py_import: re(r"(?m)^\s*import\s+([\w., ]+)"),
            rs_mod: re(r"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;"),
            rs_path: re(r"\b(?:crate|super|self)::([\w:]+)"),
            go: re(r#"(?m)^\s*(?:import\s+)?(?:[\w.]+\s+)?"([\w./-]+/[\w.-]+)"\s*$"#),
            dotted: re(r"(?m)^\s*(?:import|use)\s+(?:static\s+)?([\w.\\]+)"),
            include: re(r#"(?m)^\s*#\s*include\s*"([^"]+)""#),
        }
    })
}

/// Index of repository paths by "module path": no extension, `index`/`__init__`/`mod` folded into the folder.
struct Index {
    exact: HashMap<String, usize>,
    by_last: HashMap<String, Vec<(String, usize)>>,
    by_dir: HashMap<String, Vec<usize>>,
}

fn module_path(path: &str) -> String {
    let no_ext = match path.rfind('.') {
        Some(dot) if dot > path.rfind('/').map_or(0, |s| s + 1) => &path[..dot],
        _ => path,
    };
    for tail in ["/index", "/__init__", "/mod"] {
        if let Some(dir) = no_ext.strip_suffix(tail) {
            return dir.to_string();
        }
    }
    no_ext.to_string()
}

fn normalize(base_dir: &str, relative: &str) -> String {
    let mut parts: Vec<&str> = base_dir.split('/').filter(|p| !p.is_empty()).collect();
    for part in relative.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    parts.join("/")
}

fn parent(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..i])
}

impl Index {
    fn new(paths: &[&str]) -> Self {
        let mut index = Index { exact: HashMap::new(), by_last: HashMap::new(), by_dir: HashMap::new() };
        for (i, path) in paths.iter().enumerate() {
            let module = module_path(path);
            let last = module.rsplit('/').next().unwrap_or("").to_string();
            index.by_last.entry(last).or_default().push((module.clone(), i));
            index.by_dir.entry(parent(path).to_string()).or_default().push(i);
            index.exact.insert(path.to_string(), i);
            index.exact.entry(module).or_insert(i);
        }
        index
    }

    fn exact(&self, path: &str) -> Option<usize> {
        self.exact.get(path).or_else(|| self.exact.get(&module_path(path))).copied()
    }

    /// A file whose module path ends with `suffix` on a folder boundary, if there is exactly one.
    fn suffix(&self, suffix: &str) -> Option<usize> {
        let suffix = module_path(suffix);
        let candidates = self.by_last.get(suffix.rsplit('/').next()?)?;
        let mut hits = candidates.iter().filter(|(m, _)| *m == suffix || m.ends_with(&format!("/{suffix}")));
        let first = hits.next()?.1;
        hits.next().is_none().then_some(first)
    }
}

/// `result[i]` lists the files that file `i` imports.
pub fn imports(files: &[(&str, &str)]) -> Vec<Vec<usize>> {
    let paths: Vec<&str> = files.iter().map(|f| f.0).collect();
    let index = Index::new(&paths);
    files
        .iter()
        .enumerate()
        .map(|(i, (path, content))| {
            let mut found: HashSet<usize> = HashSet::new();
            resolve(path, content, &index, &mut found);
            found.remove(&i);
            let mut found: Vec<usize> = found.into_iter().collect();
            found.sort_unstable();
            found
        })
        .collect()
}

fn resolve(path: &str, content: &str, index: &Index, found: &mut HashSet<usize>) {
    let p = patterns();
    let dir = parent(path);
    match extension(path).as_str() {
        "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "mts" | "cts" | "vue" | "svelte" | "astro" | "html" => {
            for cap in p.js.captures_iter(content) {
                let spec = &cap[1];
                if spec.starts_with('.') {
                    found.extend(index.exact(&normalize(dir, spec)));
                } else if let Some(rest) =
                    spec.strip_prefix("@/").or_else(|| spec.strip_prefix("~/")).or_else(|| spec.strip_prefix("$lib/"))
                {
                    found.extend(index.suffix(rest));
                }
            }
        }
        "py" | "pyi" => {
            let mut dotted = |module: &str| -> bool {
                let dots = module.chars().take_while(|c| *c == '.').count();
                let tail = module[dots..].replace('.', "/");
                let hit = if dots > 0 {
                    let up = "../".repeat(dots - 1);
                    index.exact(&normalize(dir, &format!("{up}{tail}")))
                } else if tail.contains('/') {
                    index.exact(&tail).or_else(|| index.suffix(&tail))
                } else {
                    // `import json` inside a package means the standard library, not a neighbour called json.py.
                    let in_package = index.exact.contains_key(&normalize(dir, "__init__.py"));
                    index
                        .exact(&tail)
                        .or_else(|| index.exact(&format!("src/{tail}")))
                        .or_else(|| (!in_package).then(|| index.exact(&normalize(dir, &tail))).flatten())
                };
                found.extend(hit);
                hit.is_some()
            };
            for cap in p.py_from.captures_iter(content) {
                let module = &cap[1];
                let mut any = false;
                for name in cap[2].trim_matches(['(', ')']).split(',') {
                    let name = name.split_whitespace().next().unwrap_or("");
                    let sep = if module.ends_with('.') { "" } else { "." };
                    if !name.is_empty() && name != "*" {
                        any |= dotted(&format!("{module}{sep}{name}"));
                    }
                }
                if !any {
                    dotted(module);
                }
            }
            for cap in p.py_import.captures_iter(content) {
                for module in cap[1].split(',') {
                    dotted(module.split_whitespace().next().unwrap_or(""));
                }
            }
        }
        "rs" => {
            let own = module_path(path);
            for cap in p.rs_mod.captures_iter(content) {
                found.extend(
                    index.exact(&normalize(dir, &cap[1])).or_else(|| index.exact(&format!("{own}/{}", &cap[1]))),
                );
            }
            for cap in p.rs_path.captures_iter(content) {
                for segment in cap[1].split("::").take(2) {
                    found.extend(index.exact(&normalize(dir, segment)).or_else(|| index.suffix(segment)));
                }
            }
        }
        "go" => {
            for cap in p.go.captures_iter(content) {
                // An import names a package, which is a folder of files.
                let import = &cap[1];
                let hit = index
                    .by_dir
                    .iter()
                    .filter(|(d, _)| !d.is_empty() && import.ends_with(&format!("/{d}")))
                    .max_by_key(|(d, _)| d.len());
                if let Some((_, members)) = hit {
                    found.extend(members.iter().copied());
                }
            }
        }
        "java" | "kt" | "php" | "scala" | "cs" => {
            for cap in p.dotted.captures_iter(content) {
                found.extend(index.suffix(&cap[1].replace(['.', '\\'], "/")));
            }
        }
        "c" | "h" | "cpp" | "cc" | "cxx" | "hpp" | "hh" => {
            for cap in p.include.captures_iter(content) {
                let local = normalize(dir, &cap[1]);
                found.extend(index.exact.get(&local).copied().or_else(|| index.suffix(&cap[1])));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edges(files: &[(&str, &str)]) -> Vec<(String, String)> {
        imports(files)
            .iter()
            .enumerate()
            .flat_map(|(i, to)| to.iter().map(move |t| (files[i].0.to_string(), files[*t].0.to_string())))
            .collect()
    }

    fn has(edges: &[(String, String)], from: &str, to: &str) -> bool {
        edges.iter().any(|(a, b)| a == from && b == to)
    }

    #[test]
    fn resolves_typescript_relative_and_alias_imports() {
        let e = edges(&[
            (
                "src/app/page.tsx",
                "import { a } from '../lib/db';\nimport x from '@/components/Nav';\nimport React from 'react';",
            ),
            ("src/lib/db.ts", ""),
            ("src/components/Nav.tsx", ""),
            ("old/lib/db.ts", ""),
        ]);
        assert!(has(&e, "src/app/page.tsx", "src/lib/db.ts"));
        assert!(has(&e, "src/app/page.tsx", "src/components/Nav.tsx"));
        assert_eq!(e.len(), 2, "{e:?}");
    }

    #[test]
    fn standard_library_imports_do_not_match_files_with_the_same_name() {
        let e = edges(&[
            ("src/app/views.py", "import typing as t\nimport json\nfrom logging import getLogger"),
            ("src/app/__init__.py", ""),
            ("src/app/typing.py", ""),
            ("src/app/json/__init__.py", ""),
            ("src/app/logging.py", ""),
            ("tools/run.py", "import helper"),
            ("tools/helper.py", ""),
        ]);
        assert_eq!(e, [("tools/run.py".to_string(), "tools/helper.py".to_string())]);
    }

    #[test]
    fn resolves_python_rust_and_go() {
        let e = edges(&[
            ("pkg/api.py", "from .store import load\nfrom pkg import util\nimport os"),
            ("pkg/store.py", ""),
            ("pkg/util.py", ""),
            ("src/lib.rs", "mod parser;\nuse crate::lexer::Token;"),
            ("src/parser.rs", ""),
            ("src/lexer.rs", ""),
            ("main.go", "import (\n\t\"fmt\"\n\t\"example.com/app/internal/auth\"\n)"),
            ("internal/auth/auth.go", ""),
        ]);
        for (from, to) in [
            ("pkg/api.py", "pkg/store.py"),
            ("pkg/api.py", "pkg/util.py"),
            ("src/lib.rs", "src/parser.rs"),
            ("src/lib.rs", "src/lexer.rs"),
            ("main.go", "internal/auth/auth.go"),
        ] {
            assert!(has(&e, from, to), "{from} -> {to} missing in {e:?}");
        }
    }
}
