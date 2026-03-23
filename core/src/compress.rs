use crate::discover::FileRole;
use regex::Regex;
use serde_json::Value;

pub fn compress_content(
    content: &str,
    role: &FileRole,
    level: u8,
    extension: Option<&str>,
) -> String {
    if level == 0 {
        return content.to_string();
    }

    match role {
        FileRole::Interface | FileRole::Schema => content.to_string(),
        FileRole::Documentation => compress_docs(content, level),
        FileRole::StyleSheet => compress_stylesheet(content),
        FileRole::DataFile => compress_data(content, extension),
        FileRole::Generated => String::new(),
        FileRole::Config => compress_config(content),
        FileRole::Test => compress_test(content, extension, level),
        FileRole::CoreLogic | FileRole::EntryPoint => compress_logic(content, extension, level),
    }
}

fn compress_docs(content: &str, level: u8) -> String {
    if level <= 2 {
        return content.to_string();
    }
    
    // Level 3-4: Strip long code examples.
    let re = Regex::new(r"(?s)```.*?\n(.*?)\n```").unwrap();
    let cleaned = re.replace_all(content, |caps: &regex::Captures| {
        let code = &caps[1];
        if code.lines().count() > 10 {
            "```\n// ... [code example > 10 lines omitted]\n```".to_string()
        } else {
            caps[0].to_string()
        }
    });

    if level == 4 {
        // Only keep headings and first paragraph. Simplified for Phase 1.
        let mut out = String::new();
        let mut keep_next = false;
        for line in cleaned.lines() {
            if line.starts_with("#") {
                out.push_str(line);
                out.push('\n');
                keep_next = true;
            } else if keep_next && !line.trim().is_empty() {
                out.push_str(line);
                out.push('\n');
                keep_next = false;
            }
        }
        return out;
    }
    
    cleaned.to_string()
}

fn compress_stylesheet(content: &str) -> String {
    let mut out = String::from("/* [StyleSheet — Design Tokens Only] */\n");
    
    // Keep `:root { ... }`
    let root_re = Regex::new(r"(?s):root\s*\{([^}]+)\}").unwrap();
    if let Some(caps) = root_re.captures(content) {
        out.push_str(":root {\n  ");
        out.push_str(caps[1].trim());
        out.push_str("\n}\n");
    }
    
    // List media query breakpoints
    let media_re = Regex::new(r"@media\s+([^{]+)").unwrap();
    let breakpoints: Vec<&str> = media_re.find_iter(content).map(|m| m.as_str().trim()).collect();
    if !breakpoints.is_empty() {
        out.push_str("/* Breakpoints found: */\n");
        for bp in breakpoints {
            out.push_str("/* ");
            out.push_str(bp);
            out.push_str(" */\n");
        }
    }
    
    if out == "/* [StyleSheet — Design Tokens Only] */\n" {
        return String::from("/* [StyleSheet — Design Tokens Only] (No tokens found) */");
    }
    out
}

fn compress_data(content: &str, extension: Option<&str>) -> String {
    if let Some("json") = extension {
        if let Ok(val) = serde_json::from_str::<Value>(content) {
            return format!("/* [DataFile Schema Extracted] */\n{}", extract_schema(&val, 0));
        }
    }
    
    // Fallback truncation
    if content.len() > 500 {
        format!("{}... \n// [{} more bytes of data omitted]", &content[0..500], content.len() - 500)
    } else {
        content.to_string()
    }
}

fn extract_schema(val: &Value, depth: usize) -> String {
    if depth > 4 { return "...".to_string(); }
    let indent = " ".repeat(depth * 2);
    
    match val {
        Value::Null => "null".to_string(),
        Value::Bool(_) => "boolean".to_string(),
        Value::Number(_) => "number".to_string(),
        Value::String(_) => "string".to_string(),
        Value::Array(arr) => {
            if arr.is_empty() {
                "[]".to_string()
            } else {
                format!("[\n  {}{},\n  {}// ... {} more items of same schema\n{}]", 
                    indent, extract_schema(&arr[0], depth + 1), indent, arr.len() - 1, indent)
            }
        },
        Value::Object(obj) => {
            if obj.is_empty() {
                "{}".to_string()
            } else {
                let mut out = String::from("{\n");
                for (k, v) in obj {
                    out.push_str(&format!("  {}\"{}\": {},\n", indent, k, extract_schema(v, depth + 1)));
                }
                out.push_str(&format!("{}}}", indent));
                out
            }
        }
    }
}

fn compress_config(content: &str) -> String {
    // Basic cleanup: remove simple full-line comments 
    let re_comments = Regex::new(r"(?m)^\s*(#|//).*$").unwrap();
    let re_blank_lines = Regex::new(r"(?m)^\s*\n").unwrap();
    let cleaned = re_comments.replace_all(content, "");
    re_blank_lines.replace_all(&cleaned, "\n").to_string()
}

fn compress_logic(content: &str, extension: Option<&str>, level: u8) -> String {
    // Level 1-2: preserve logic & comments, strip excessive blank lines
    let re_blank_lines = Regex::new(r"(?m)^\s*\n").unwrap();
    let cleaned = re_blank_lines.replace_all(content, "\n");
    
    if level <= 2 {
        return cleaned.to_string();
    }
    
    // Level 3-4: signatures + docstrings
    // Use Tree-sitter for high-fidelity extraction on supported languages if Level 4 (Ultra)
    if level == 4 {
        if let Some(semantic) = tree_sitter_compress(content, extension) {
            return format!("// [Semantic Summary]\n{}", semantic);
        }
    }

    let mut signatures = Vec::new();
    let ext = extension.unwrap_or("");
    
    let re_rs = Regex::new(r"^(///\s*.*$|pub\s+)?(fn|struct|enum|trait|impl|use)\s+[^{;]+").unwrap();
    let re_ts = Regex::new(r"^(/\*\*[\s\S]*?\*/|export\s+)?(import|function|class|interface|type|const\s+\w+\s*=\s*(?:async\s*)?\([^)]*\)\s*=>)\s*").unwrap();
    let re_py = Regex::new(r"^(async\s+)?(def|class|import|from\s+[\w.]+\s+import)\s+[^(:]+").unwrap();
    
    for line in content.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("///") || trimmed.starts_with("//!") {
            signatures.push(line.to_string());
        } else {
            match ext {
                "rs" => {
                    if let Some(m) = re_rs.find(line) { signatures.push(format!("{} ...", m.as_str())); }
                }
                "ts" | "js" | "jsx" | "tsx" => {
                    if let Some(m) = re_ts.find(line) { signatures.push(format!("{} ...", m.as_str())); }
                }
                "py" => {
                    if let Some(m) = re_py.find(line) { signatures.push(format!("{} ...", m.as_str())); }
                }
                _ => {}
            }
        }
    }
    
    if signatures.is_empty() { return cleaned.to_string(); }
    
    if level == 4 {
        format!("// [Semantic Summary to be generated in v2.1]\n{}", signatures.join("\n"))
    } else {
        signatures.join("\n")
    }
}

fn compress_test(content: &str, extension: Option<&str>, level: u8) -> String {
    if level <= 1 {
        return compress_logic(content, extension, level);
    }
    
    let mut signatures = Vec::new();
    let mut first_test_lines = Vec::new();
    let mut in_first_test = false;
    let mut tests_found: usize = 0;
    let ext = extension.unwrap_or("");
    
    let re_test = Regex::new(r"^(#\[test\]|#\[tokio::test\]|def\s+test_|test\(|it\()").unwrap();
    let mut brace_depth = 0;
    let mut py_indent = 0;
    
    for line in content.lines() {
        let trimmed = line.trim_start();
        
        if re_test.is_match(trimmed) {
            tests_found += 1;
            signatures.push(line.to_string());
            if tests_found == 1 {
                in_first_test = true;
                py_indent = line.chars().take_while(|c| c.is_whitespace()).count();
                brace_depth = 0;
            }
        }
        
        if in_first_test {
            first_test_lines.push(line.to_string());
            if ext != "py" {
                brace_depth += line.chars().filter(|&c| c == '{').count() as i32;
                brace_depth -= line.chars().filter(|&c| c == '}').count() as i32;
                if tests_found > 0 && brace_depth <= 0 && line.contains("}") {
                    in_first_test = false;
                }
            } else {
                if trimmed.len() > 0 && tests_found > 0 && first_test_lines.len() > 1 {
                    let indent = line.chars().take_while(|c| c.is_whitespace()).count();
                    if indent <= py_indent {
                        in_first_test = false;
                        first_test_lines.pop(); // Remove from test body
                        if trimmed.starts_with("def ") || trimmed.starts_with("class ") {
                            signatures.push(line.to_string());
                        }
                    }
                }
            }
        } else if !re_test.is_match(trimmed) {
            let is_sig = trimmed.starts_with("///") || trimmed.starts_with("pub fn ") 
                || trimmed.starts_with("fn ") || trimmed.starts_with("class ") || trimmed.starts_with("def ");
            if is_sig {
                signatures.push(format!("{} ...", line.trim_end()));
            }
        }
    }
    
    let remaining = tests_found.saturating_sub(1);
    let mut out = String::from("// [Test Context Compressed]\n");
    if tests_found > 0 {
        out.push_str("// First test body preserved verbatim:\n");
        out.push_str(&first_test_lines.join("\n"));
        out.push_str("\n\n");
    }
    if remaining > 0 {
        out.push_str(&format!("// ... and {} more tests\n", remaining));
        out.push_str("// Other signatures:\n");
    }
    let mut other_sigs = Vec::new();
    let mut past_first = false;
    for sig in signatures {
        if re_test.is_match(sig.trim_start()) {
            if past_first { other_sigs.push(sig); }
            past_first = true;
        } else {
            other_sigs.push(sig);
        }
    }
    
    out.push_str(&other_sigs.join("\n"));
    out
}

fn tree_sitter_compress(content: &str, extension: Option<&str>) -> Option<String> {
    let ext = extension.unwrap_or("");
    let mut parser = tree_sitter::Parser::new();
    
    let (lang, items, blocks) = match ext {
        "rs" => (
            tree_sitter_rust::language(),
            vec!["function_item", "struct_item", "enum_item", "trait_item", "impl_item"],
            vec!["block", "declaration_list", "enum_variant_list", "field_declaration_list"]
        ),
        "py" => (
            tree_sitter_python::language(),
            vec!["function_definition", "class_definition"],
            vec!["block"]
        ),
        "js" | "jsx" => (
            tree_sitter_javascript::language(),
            vec!["function_declaration", "class_declaration", "method_definition", "arrow_function"],
            vec!["statement_block", "class_body"]
        ),
        "go" => (
            tree_sitter_go::language(),
            vec!["function_declaration", "method_declaration", "type_declaration"],
            vec!["block", "type_spec_list", "interface_type", "struct_type"]
        ),
        _ => {
            // println!("Unsupported extension for semantic: {}", ext);
            return None;
        },
    };
    
    parser.set_language(lang).ok()?;
    let tree = parser.parse(content, None)?;
    let mut out = Vec::new();
    
    fn walk<'a>(node: tree_sitter::Node<'a>, content: &'a str, items: &[&str], blocks: &[&str], out: &mut Vec<String>, ext: &str) {
        let kind = node.kind();
        
        // Preserve standard top-level comments
        if kind == "line_comment" || kind == "block_comment" || kind == "comment" {
            out.push(content[node.start_byte()..node.end_byte()].to_string());
        } else if items.contains(&kind) {
            let mut block = None;
            let mut docstring = None;
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if blocks.contains(&child.kind()) {
                    block = Some(child);
                    // For Python, find the docstring inside the block
                    if ext == "py" {
                        let mut b_cursor = child.walk();
                        for grandchild in child.children(&mut b_cursor) {
                            if grandchild.kind() == "expression_statement" {
                                let mut g_cur = grandchild.walk();
                                for gg in grandchild.children(&mut g_cur) {
                                    if gg.kind() == "string" {
                                        docstring = Some(content[grandchild.start_byte()..grandchild.end_byte()].to_string());
                                    }
                                }
                            }
                            break; // only first statement
                        }
                    }
                    break;
                }
            }
            
            if let Some(b) = block {
                let sig = &content[node.start_byte()..b.start_byte()];
                out.push(format!("{} {{ ... }}", sig.trim()));
                if let Some(doc) = docstring {
                    out.push(format!("    {}", doc));
                }
            } else {
                out.push(content[node.start_byte()..node.end_byte()].trim().to_string());
            }
        } else {
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                walk(child, content, items, blocks, out, ext);
            }
        }
    }
    
    walk(tree.root_node(), content, &items, &blocks, &mut out, ext);
    if out.is_empty() { return None; }
    Some(out.join("\n"))
}
