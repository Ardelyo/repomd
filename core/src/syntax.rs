//! Syntax-aware folding and outlining, built on tree-sitter.
//!
//! Folding replaces the inside of long functions with a note such as
//! `{ … 42 lines; calls loadUser, hashPassword }`. Outlining keeps one line per symbol.

use std::collections::HashSet;
use tree_sitter::{Language, Node, Parser, Tree};

/// Guards against stack overflow on pathological input such as `1+1+1+…`.
const MAX_DEPTH: usize = 180;
const MAX_SIGNATURE: usize = 200;

/// Method names of standard libraries. A repository function with such a name cannot be told apart from them.
const GENERIC_CALLS: &[&str] = &[
    "append", "apply", "build", "call", "clear", "clone", "close", "contains", "copy", "count", "create", "delete",
    "filter", "find", "flush", "format", "insert", "join", "next", "open", "parse", "push", "read", "remove",
    "replace", "reset", "send", "split", "start", "stop", "test", "update", "write",
];

pub struct FoldOptions<'a> {
    pub max_body_lines: usize,
    pub max_literal_lines: usize,
    /// Drop comments that are not documentation, and shorten long documentation.
    pub trim_comments: bool,
    /// Replace the import block with one line of module names.
    pub squash_imports: bool,
    /// Keep in-file test modules (`#[cfg(test)]`).
    pub keep_tests: bool,
    /// Names defined in this repository; only calls to these are worth mentioning.
    pub known: &'a HashSet<String>,
}

fn grammar(ext: &str) -> Option<Language> {
    Some(match ext {
        "rs" => tree_sitter_rust::LANGUAGE.into(),
        "py" | "pyi" => tree_sitter_python::LANGUAGE.into(),
        "js" | "jsx" | "mjs" | "cjs" => tree_sitter_javascript::LANGUAGE.into(),
        "ts" | "mts" | "cts" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        "go" => tree_sitter_go::LANGUAGE.into(),
        "java" => tree_sitter_java::LANGUAGE.into(),
        "php" => tree_sitter_php::LANGUAGE_PHP.into(),
        "rb" => tree_sitter_ruby::LANGUAGE.into(),
        "c" | "h" => tree_sitter_c::LANGUAGE.into(),
        "cpp" | "cc" | "cxx" | "hpp" | "hh" => tree_sitter_cpp::LANGUAGE.into(),
        _ => return None,
    })
}

/// Languages that can call each other's functions.
pub fn family(ext: &str) -> &'static str {
    match ext {
        "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "mts" | "cts" | "vue" | "svelte" | "astro" | "html" | "htm" => {
            "js"
        }
        "c" | "h" | "cpp" | "cc" | "cxx" | "hpp" | "hh" => "c",
        "py" | "pyi" => "py",
        "rs" => "rs",
        "go" => "go",
        "java" => "java",
        "php" => "php",
        "rb" => "rb",
        _ => "",
    }
}

fn parse(content: &str, ext: &str) -> Option<Tree> {
    let mut parser = Parser::new();
    parser.set_language(&grammar(ext)?).ok()?;
    parser.parse(content, None)
}

fn hash_comments(ext: &str) -> bool {
    matches!(ext, "py" | "pyi" | "rb")
}

fn is_function(node: &Node) -> bool {
    node.is_named()
        && matches!(
            node.kind(),
            "function_item"
                | "function_definition"
                | "function_declaration"
                | "generator_function_declaration"
                | "generator_function"
                | "method_definition"
                | "function_expression"
                | "arrow_function"
                | "method_declaration"
                | "constructor_declaration"
                | "compact_constructor_declaration"
                | "func_literal"
                | "closure_expression"
                | "method"
                | "singleton_method"
                | "lambda_expression"
                | "anonymous_function"
                | "static_initializer"
        )
}

fn is_anonymous(node: &Node) -> bool {
    matches!(
        node.kind(),
        "function_expression"
            | "arrow_function"
            | "func_literal"
            | "closure_expression"
            | "lambda_expression"
            | "anonymous_function"
    )
}

fn is_type(node: &Node) -> bool {
    node.is_named()
        && matches!(
            node.kind(),
            "struct_item"
                | "enum_item"
                | "trait_item"
                | "union_item"
                | "type_item"
                | "impl_item"
                | "mod_item"
                | "macro_definition"
                | "class_definition"
                | "class_declaration"
                | "abstract_class_declaration"
                | "interface_declaration"
                | "enum_declaration"
                | "type_alias_declaration"
                | "type_spec"
                | "record_declaration"
                | "struct_specifier"
                | "class_specifier"
                | "enum_specifier"
                | "namespace_definition"
                | "trait_declaration"
                | "class"
                | "module"
        )
        && node.parent().is_some()
}

fn is_comment(node: &Node) -> bool {
    matches!(node.kind(), "comment" | "line_comment" | "block_comment")
}

fn text<'a>(node: &Node, src: &'a str) -> &'a str {
    src.get(node.start_byte()..node.end_byte()).unwrap_or("")
}

fn children<'a>(node: &Node<'a>) -> Vec<Node<'a>> {
    let mut cursor = node.walk();
    node.children(&mut cursor).collect()
}

fn line_count(s: &str) -> usize {
    s.lines().count().max(1)
}

/// Lines of code inside a body, not counting the lines that only hold its braces.
fn inner_lines(body: &str) -> usize {
    let n = line_count(body);
    if body.starts_with('{') && n > 2 {
        n - 2
    } else {
        n
    }
}

/// `describe('…', () => { … })` and friends only group other tests.
fn is_suite_call(node: &Node, src: &str) -> bool {
    node.kind() == "call_expression"
        && node
            .child_by_field_name("function")
            .is_some_and(|f| matches!(text(&f, src).split('.').next_back(), Some("describe" | "context" | "suite")))
}

fn function_argument<'a>(call: &Node<'a>) -> Option<Node<'a>> {
    let args = call.child_by_field_name("arguments")?;
    children(&args).into_iter().find(is_function)
}

/// A callback or immediately-invoked function that wraps most of the file.
fn is_file_wrapper(node: &Node, src: &str) -> bool {
    is_anonymous(node)
        && (node.end_byte() - node.start_byte()) * 2 > src.len()
        && node.parent().is_some_and(|p| {
            matches!(p.kind(), "arguments" | "parenthesized_expression" | "call_expression" | "unary_expression")
        })
}

fn is_test_module(node: &Node, src: &str) -> bool {
    let mut previous = node.prev_named_sibling();
    while let Some(p) = previous.filter(|p| p.kind() == "attribute_item") {
        if text(&p, src).contains("cfg(test)") {
            return true;
        }
        previous = p.prev_named_sibling();
    }
    false
}

fn contains_function(node: &Node, depth: usize) -> bool {
    depth < MAX_DEPTH && children(node).iter().any(|c| is_function(c) || contains_function(c, depth + 1))
}

// ─── Folding ────────────────────────────────────────────────────────────────

struct Folder<'a> {
    src: &'a str,
    ext: &'a str,
    opts: &'a FoldOptions<'a>,
    edits: Vec<(usize, usize, String)>,
}

pub fn fold(content: &str, ext: &str, opts: &FoldOptions) -> Option<String> {
    let tree = parse(content, ext)?;
    let mut folder = Folder { src: content, ext, opts, edits: Vec::new() };
    let root = tree.root_node();
    if opts.squash_imports {
        folder.squash_imports(&root);
    }
    folder.visit(&root, 0);

    let mut edits = folder.edits;
    edits.sort_by_key(|e| (e.0, std::cmp::Reverse(e.1)));
    let mut out = String::with_capacity(content.len());
    let mut at = 0;
    for (start, end, replacement) in edits {
        if start < at {
            continue; // Inside a region that was already replaced.
        }
        out.push_str(content.get(at..start)?);
        out.push_str(&replacement);
        at = end;
    }
    out.push_str(content.get(at..)?);
    Some(out)
}

impl<'a> Folder<'a> {
    fn replace(&mut self, start: usize, end: usize, with: String) {
        if with.len() < end - start {
            self.edits.push((start, end, with));
        }
    }

    fn visit(&mut self, node: &Node, depth: usize) {
        if depth > MAX_DEPTH {
            return;
        }
        if is_comment(node) {
            return self.comment(node);
        }
        if is_function(node) {
            if let Some(body) = node.child_by_field_name("body") {
                if is_file_wrapper(node, self.src) {
                    return self.visit_children(&body, depth);
                }
                return self.body(&body);
            }
        }
        if is_suite_call(node, self.src) {
            if let Some(body) = function_argument(node).and_then(|f| f.child_by_field_name("body")) {
                return self.visit_children(&body, depth);
            }
        }
        if node.kind() == "mod_item" && !self.opts.keep_tests && is_test_module(node, self.src) {
            if let Some(body) = node.child_by_field_name("body") {
                let lines = inner_lines(text(&body, self.src));
                return self.replace(body.start_byte(), body.end_byte(), format!("{{ … {lines} lines of tests }}"));
            }
        }
        if self.literal(node) {
            return;
        }
        self.visit_children(node, depth);
    }

    fn visit_children(&mut self, node: &Node, depth: usize) {
        for child in children(node) {
            self.visit(&child, depth + 1);
        }
    }

    fn body(&mut self, body: &Node) {
        let whole = text(body, self.src);
        let doc = if self.ext.starts_with("py") { docstring(body, self.src) } else { None };
        let doc_lines = doc.map_or(0, line_count);
        let lines = inner_lines(whole).saturating_sub(doc_lines);
        if lines <= self.opts.max_body_lines {
            if let Some(doc) = doc.filter(|_| self.opts.trim_comments) {
                self.replace(body.start_byte(), body.start_byte() + doc.len(), shorten_doc(doc));
            }
            return;
        }
        let calls = self.calls(body);
        let calls = if calls.is_empty() { String::new() } else { format!("; calls {}", calls.join(", ")) };
        let note = format!("… {lines} lines{calls}");
        let folded = if whole.starts_with('{') {
            format!("{{ {note} }}")
        } else if let Some(doc) = doc {
            let indent = " ".repeat(body.start_position().column);
            format!("{}\n{indent}{note}", shorten_doc(doc))
        } else {
            note
        };
        self.replace(body.start_byte(), body.end_byte(), folded);
    }

    /// Repository functions called from a body that is about to be hidden.
    fn calls(&self, body: &Node) -> Vec<String> {
        fn walk(node: &Node, folder: &Folder, out: &mut Vec<String>, depth: usize) {
            if depth > MAX_DEPTH || out.len() >= 6 {
                return;
            }
            let callee = match node.kind() {
                "call_expression" | "call" | "function_call_expression" => {
                    node.child_by_field_name("function").or_else(|| node.child_by_field_name("method"))
                }
                "method_invocation" | "member_call_expression" | "scoped_call_expression" => {
                    node.child_by_field_name("name")
                }
                "new_expression" => node.child_by_field_name("constructor"),
                // `<Navbar/>` is a component of the project, `<label>` is HTML.
                "jsx_opening_element" | "jsx_self_closing_element" => node
                    .child_by_field_name("name")
                    .filter(|n| text(n, folder.src).starts_with(|c: char| c.is_uppercase())),
                _ => None,
            };
            if let Some(callee) = callee {
                let full = text(&callee, folder.src);
                let full = full.split("::<").next().unwrap_or(full);
                let name = full.rsplit(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("");
                if folder.opts.known.contains(name) && !GENERIC_CALLS.contains(&name) && !out.iter().any(|n| n == name)
                {
                    out.push(name.to_string());
                }
            }
            for child in children(node) {
                walk(&child, folder, out, depth + 1);
            }
        }
        let mut out = Vec::new();
        walk(body, self, &mut out, 0);
        out
    }

    fn literal(&mut self, node: &Node) -> bool {
        let quoted = matches!(
            node.kind(),
            "string" | "template_string" | "raw_string_literal" | "string_literal" | "heredoc" | "macro_definition"
        );
        let bracketed = matches!(
            node.kind(),
            "array"
                | "object"
                | "array_expression"
                | "list"
                | "dictionary"
                | "tuple"
                | "set"
                | "literal_value"
                | "array_creation_expression"
                | "array_initializer"
                | "initializer_list"
                | "hash"
                | "token_tree"
        );
        if !node.is_named() || !(quoted || bracketed) {
            return false;
        }
        let whole = text(node, self.src);
        let lines = line_count(whole);
        if self.opts.trim_comments
            && node.kind() == "string"
            && node.parent().is_some_and(|p| p.kind() == "expression_statement")
        {
            // A module or class docstring.
            self.replace(node.start_byte(), node.end_byte(), shorten_doc(whole));
            return true;
        }
        if lines <= self.opts.max_literal_lines || (bracketed && contains_function(node, 0)) {
            return false;
        }
        let first = whole.lines().next().unwrap_or("").trim_end();
        let folded = if quoted {
            format!("{} … {} more lines", first.chars().take(120).collect::<String>(), lines - 1)
        } else {
            let close = whole.chars().next_back().unwrap_or(' ');
            let open = if first.chars().count() <= 60 {
                first
            } else {
                &whole[..whole.chars().next().map_or(0, char::len_utf8)]
            };
            format!("{open} … {lines} lines {close}")
        };
        self.replace(node.start_byte(), node.end_byte(), folded);
        true
    }

    fn comment(&mut self, node: &Node) {
        let whole = text(node, self.src);
        let lines = line_count(whole);
        let header = node.start_position().row < 5 && {
            let lower = whole.to_lowercase();
            lower.contains("copyright") || lower.contains("license")
        };
        if header {
            return self.replace(node.start_byte(), node.end_byte(), String::new());
        }
        if !self.opts.trim_comments {
            return;
        }
        let documented_by_syntax =
            matches!(self.ext, "rs" | "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "mts" | "cts" | "java" | "php");
        let is_doc = if documented_by_syntax {
            ["///", "//!", "/**", "/*!"].iter().any(|p| whole.starts_with(p))
        } else if hash_comments(self.ext) && self.ext != "rb" {
            false
        } else {
            // Go, C and Ruby document a declaration with the plain comment directly above it.
            let mut next = node.next_named_sibling();
            let mut row = node.end_position().row;
            while let Some(n) = next.filter(|n| is_comment(n) && n.start_position().row <= row + 1) {
                row = n.end_position().row;
                next = n.next_named_sibling();
            }
            next.is_some_and(|n| n.start_position().row <= row + 1 && !n.kind().contains("statement"))
        };
        if !is_doc {
            self.replace(node.start_byte(), node.end_byte(), String::new());
        } else if lines > 4 {
            let kept: Vec<&str> = whole.lines().take(3).collect();
            self.replace(node.start_byte(), node.end_byte(), format!("{} … */", kept.join("\n")));
        }
    }

    fn squash_imports(&mut self, root: &Node) {
        let mut modules: Vec<String> = Vec::new();
        let mut spans: Vec<(usize, usize)> = Vec::new();
        for node in children(root) {
            let raw = text(&node, self.src);
            let found: Vec<String> = match node.kind() {
                "import_statement"
                | "import_from_statement"
                | "import_declaration"
                | "use_declaration"
                | "namespace_use_declaration"
                | "preproc_include" => import_names(raw, node.kind(), self.ext),
                _ => continue,
            };
            // `pub use` is part of the public interface, not just a dependency.
            if raw.starts_with("pub ") || found.is_empty() {
                continue;
            }
            for module in found {
                if !modules.contains(&module) {
                    modules.push(module);
                }
            }
            spans.push((node.start_byte(), node.end_byte()));
        }
        let old: usize = spans.iter().map(|(a, b)| b - a).sum();
        let mark = if hash_comments(self.ext) { "#" } else { "//" };
        let summary = format!("{mark} imports: {}", modules.join(", "));
        if spans.is_empty() || summary.len() >= old {
            return;
        }
        for (i, (start, end)) in spans.into_iter().enumerate() {
            self.edits.push((start, end, if i == 0 { summary.clone() } else { String::new() }));
        }
    }
}

fn import_names(raw: &str, kind: &str, ext: &str) -> Vec<String> {
    let quoted = || -> Vec<String> { raw.split(['"', '\'']).skip(1).step_by(2).map(String::from).collect() };
    let first_word = |s: &str| s.split_whitespace().next().unwrap_or("").trim_matches([',', ';', '(', ')']).to_string();
    match (ext, kind) {
        ("py" | "pyi", "import_from_statement") => vec![first_word(raw.trim_start_matches("from"))],
        ("py" | "pyi", _) => raw.trim_start_matches("import").split(',').map(first_word).collect(),
        ("rs", _) => {
            let path = raw.trim_start_matches("use").trim().trim_end_matches(';');
            let path = path.split('{').next().unwrap_or(path).trim_end_matches("::");
            vec![first_word(path)]
        }
        ("java", _) => vec![first_word(raw.trim_start_matches("import").trim_start().trim_start_matches("static "))],
        ("php", _) => vec![first_word(raw.trim_start_matches("use"))],
        ("c" | "h" | "cpp" | "cc" | "cxx" | "hpp" | "hh", _) => {
            vec![raw.trim_start_matches("#include").trim().trim_matches(['"', '<', '>']).to_string()]
        }
        // JavaScript, TypeScript and Go name modules in quotes; the last quoted text is the module.
        ("go", _) => quoted(),
        _ => quoted().pop().into_iter().collect(),
    }
}

fn docstring<'a>(body: &Node, src: &'a str) -> Option<&'a str> {
    let first = body.named_child(0)?;
    let string = if first.kind() == "expression_statement" { first.named_child(0)? } else { first };
    (string.kind() == "string" && string.start_byte() == body.start_byte()).then(|| text(&string, src))
}

/// First paragraph of a docstring, at most four lines.
fn shorten_doc(doc: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    for (i, line) in doc.lines().enumerate() {
        if i >= 4
            || (i > 0
                && line.trim().is_empty()
                && kept.iter().any(|l| l.trim().trim_matches(['"', '\'', 'r']).len() > 1))
        {
            break;
        }
        kept.push(line.trim_end());
    }
    if kept.len() >= line_count(doc) {
        return doc.to_string();
    }
    let quote = if doc.contains("'''") && !doc.contains("\"\"\"") { "'''" } else { "\"\"\"" };
    format!("{} …{quote}", kept.join("\n"))
}

// ─── Outline ────────────────────────────────────────────────────────────────

struct Outline<'a> {
    src: &'a str,
    first_line: usize,
    out: Vec<String>,
}

/// One line per function, type and route: `12: export async function loadUser(id: string)`.
/// `first_line` is the line number of the start of `content` in its file.
pub fn outline(content: &str, ext: &str, first_line: usize) -> Option<Vec<String>> {
    let tree = parse(content, ext)?;
    let mut o = Outline { src: content, first_line, out: Vec::new() };
    o.visit(&tree.root_node(), 0, 0);
    (!o.out.is_empty()).then_some(o.out)
}

impl Outline<'_> {
    fn emit(&mut self, start: &Node, end_byte: usize, indent: usize, prefix: &str) {
        let raw = self.src.get(start.start_byte()..end_byte).unwrap_or("");
        let flat = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        let flat = flat.trim_end_matches(['{', ' ', ',', '(', ':', '=']).trim_end_matches("=>").trim_end();
        if flat.is_empty() {
            return;
        }
        let mut line: String = flat.chars().take(MAX_SIGNATURE).collect();
        if flat.chars().count() > MAX_SIGNATURE {
            line.push('…');
        }
        let number = start.start_position().row + self.first_line;
        self.out.push(format!("{number}: {}{prefix}{line}", "  ".repeat(indent)));
    }

    fn visit_children(&mut self, node: &Node, indent: usize, depth: usize) {
        for child in children(node) {
            self.visit(&child, indent, depth + 1);
        }
    }

    fn visit(&mut self, node: &Node, indent: usize, depth: usize) {
        if depth > MAX_DEPTH {
            return;
        }
        let start = node.parent().filter(|p| p.kind() == "export_statement").unwrap_or(*node);

        if is_function(node) {
            let body = node.child_by_field_name("body");
            if is_anonymous(node) {
                if let Some(body) = body.filter(|_| is_file_wrapper(node, self.src)) {
                    self.visit_children(&body, indent, depth);
                }
            } else {
                let end = body.map_or(node.end_byte(), |b| b.start_byte());
                self.emit(&start, end, indent, "");
            }
            return;
        }
        match node.kind() {
            "function_signature_item" | "function_signature" | "abstract_method_signature" => {
                return self.emit(&start, node.end_byte(), indent, "");
            }
            "lexical_declaration" | "variable_declaration" => {
                for declarator in children(node).iter().filter(|c| c.kind() == "variable_declarator") {
                    let Some(value) = declarator.child_by_field_name("value") else { continue };
                    if let Some(function) = first_function(&value, 0) {
                        let end = function.child_by_field_name("body").map_or(function.end_byte(), |b| b.start_byte());
                        self.emit(&start, end, indent, "");
                    } else if start.kind() == "export_statement" {
                        self.emit(
                            &start,
                            declarator.child_by_field_name("name").map_or(declarator.end_byte(), |n| n.end_byte()),
                            indent,
                            "",
                        );
                    }
                }
                return;
            }
            // `app.listen = function () {…}` and `{ onClick: () => … }`
            "assignment_expression" | "pair" => {
                let value = node.child_by_field_name("right").or_else(|| node.child_by_field_name("value"));
                if let Some(function) = value.and_then(|v| first_function(&v, 0)) {
                    let end = function.child_by_field_name("body").map_or(function.end_byte(), |b| b.start_byte());
                    return self.emit(node, end, indent, "");
                }
            }
            "call_expression" => {
                if let Some(function) = function_argument(node) {
                    if is_file_wrapper(&function, self.src) && !is_suite_call(node, self.src) {
                        return self.visit(&function, indent, depth + 1);
                    }
                    // `app.get('/users', …)` and `it('works', …)` are named; `items.map(…)` is just code.
                    let args = node.child_by_field_name("arguments");
                    let named = args.and_then(|a| a.named_child(0)).filter(|a| a.kind().contains("string"));
                    if let Some(name) = named {
                        self.emit(node, name.end_byte(), indent, "");
                        if let Some(last) = self.out.last_mut() {
                            last.push(')');
                        }
                    }
                    if let Some(body) = function.child_by_field_name("body").filter(|_| is_suite_call(node, self.src)) {
                        self.visit_children(&body, indent + 1, depth);
                    }
                    return;
                }
            }
            _ => {}
        }
        if is_type(node) {
            if node.kind() == "mod_item" && is_test_module(node, self.src) {
                return;
            }
            let body = node.child_by_field_name("body");
            if node.kind().ends_with("_specifier") && body.is_none() {
                return; // `struct foo *x` mentions a type, it does not define one.
            }
            let first_line_end = node.start_byte() + text(node, self.src).lines().next().map_or(0, str::len);
            let end = body.map_or(first_line_end, |b| b.start_byte());
            self.emit(&start, end, indent, if node.kind() == "type_spec" { "type " } else { "" });
            if let Some(body) = body {
                self.visit_children(&body, indent + 1, depth);
            }
            return;
        }
        self.visit_children(node, indent, depth);
    }
}

/// The function in `() => …`, `memo(() => …)` or `forwardRef(function () {…})`.
fn first_function<'a>(value: &Node<'a>, depth: usize) -> Option<Node<'a>> {
    if is_function(value) {
        return Some(*value);
    }
    if value.kind() == "call_expression" && depth < 4 && !is_method_call(value) {
        return children(&value.child_by_field_name("arguments")?).iter().find_map(|a| first_function(a, depth + 1));
    }
    None
}

/// `items.map(x => …)` produces data, unlike `memo(() => …)`, which produces a component.
fn is_method_call(call: &Node) -> bool {
    call.child_by_field_name("function").is_some_and(|f| f.kind() == "member_expression")
}

// ─── Definitions ────────────────────────────────────────────────────────────

/// Names of the functions and types a file defines.
pub fn definitions(content: &str, ext: &str) -> Vec<String> {
    fn walk(node: &Node, src: &str, out: &mut Vec<String>, depth: usize) {
        if depth > MAX_DEPTH {
            return;
        }
        if node.kind() == "assignment_expression" {
            // `app.listen = function () {…}` defines `listen`.
            let function = node.child_by_field_name("right").is_some_and(|r| is_function(&r));
            let left = node.child_by_field_name("left").map_or("", |l| text(&l, src));
            let name = left.rsplit('.').next().unwrap_or("");
            if function && !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                out.push(name.to_string());
            }
        }
        let defines = is_function(node)
            || is_type(node)
            || (node.kind() == "variable_declarator"
                && node.child_by_field_name("value").is_some_and(|v| first_function(&v, 0).is_some()));
        if defines {
            let mut name = node.child_by_field_name("name");
            let mut declarator = node.child_by_field_name("declarator");
            while let Some(d) = declarator {
                name = Some(d);
                declarator = d.child_by_field_name("declarator");
            }
            if let Some(name) = name {
                let name = text(&name, src).rsplit("::").next().unwrap_or("").to_string();
                if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$') {
                    out.push(name);
                }
            }
        }
        for child in children(node) {
            walk(&child, src, out, depth + 1);
        }
    }
    let mut out = Vec::new();
    if let Some(tree) = parse(content, ext) {
        walk(&tree.root_node(), content, &mut out, 0);
    }
    out
}
