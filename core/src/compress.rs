//! Four levels of detail for one file.
//!
//! | level | preset     | code                                         |
//! |-------|------------|----------------------------------------------|
//! | 1     | light      | everything, extra blank lines removed        |
//! | 2     | medium     | short functions whole, long bodies folded    |
//! | 3     | aggressive | signatures, types, documentation             |
//! | 4     | ultra      | one line per symbol, with line numbers       |

use crate::discover::{extension, FileRole};
use crate::syntax::{self, FoldOptions};
use regex::Regex;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

pub struct Compressed {
    pub text: String,
    /// What the reader is looking at: "full", "long bodies folded", "signatures", "outline", …
    pub detail: &'static str,
}

pub struct Context<'a> {
    /// Names defined in the repository, per language family.
    pub known: &'a HashMap<&'static str, HashSet<String>>,
    pub include_tests: bool,
}

pub fn compress(path: &str, content: &str, role: FileRole, level: u8, cx: &Context) -> Compressed {
    let ext = extension(path);
    if level <= 1 && role != FileRole::DataFile {
        return Compressed { text: tidy(content), detail: "full" };
    }
    let (text, detail) = match role {
        FileRole::Documentation => docs(path, content, level),
        FileRole::StyleSheet => (stylesheet(content, level), "design tokens"),
        FileRole::DataFile => (data(content, &ext, level), "shape of the data"),
        FileRole::Config => (config(content, level), "comments removed"),
        _ => code(content, &ext, level, cx),
    };
    let text = tidy(&text);
    // A stronger level must never cost more than a weaker one, whatever the file looks like.
    let weaker = if level > 1 {
        compress(path, content, role, level - 1, cx)
    } else {
        Compressed { text: tidy(content), detail: "full" }
    };
    if text.is_empty() || text.len() >= weaker.text.len() {
        return weaker;
    }
    Compressed { text, detail }
}

/// Trailing spaces off, runs of blank lines collapsed to one.
pub fn tidy(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let mut blank = true; // Swallows blank lines at the start.
    for line in content.lines().map(str::trim_end) {
        if line.is_empty() && blank {
            continue;
        }
        blank = line.is_empty();
        out.push_str(line);
        out.push('\n');
    }
    out.truncate(out.trim_end().len());
    out
}

// ─── Code ───────────────────────────────────────────────────────────────────

fn code(content: &str, ext: &str, level: u8, cx: &Context) -> (String, &'static str) {
    let detail = match level {
        2 => "long bodies folded",
        3 => "signatures",
        _ => "outline, line numbers from the original file",
    };
    let text = match ext {
        "vue" | "svelte" | "html" | "htm" | "astro" => component(content, level, cx),
        _ => script(content, ext, level, 1, cx),
    };
    (text, detail)
}

fn script(content: &str, ext: &str, level: u8, first_line: usize, cx: &Context) -> String {
    let none = HashSet::new();
    let options = FoldOptions {
        max_body_lines: if level == 2 { 12 } else { 1 },
        max_literal_lines: if level == 2 { 25 } else { 5 },
        trim_comments: level >= 3,
        squash_imports: level >= 3,
        keep_tests: cx.include_tests,
        known: cx.known.get(syntax::family(ext)).unwrap_or(&none),
    };
    if level >= 4 {
        if let Some(outline) = syntax::outline(content, ext, first_line) {
            return shorten_outline(outline);
        }
    }
    syntax::fold(content, ext, &options).unwrap_or_else(|| fold_braces(content, options.max_body_lines))
}

/// Very long outlines keep the top-level symbols first.
fn shorten_outline(outline: Vec<String>) -> String {
    const MAX: usize = 150;
    let total = outline.len();
    let mut lines = outline;
    if total > MAX {
        lines.retain(|l| !l.split_once(": ").is_some_and(|(_, symbol)| symbol.starts_with(' ')));
        lines.truncate(MAX);
        lines.push(format!("… {} more symbols", total - lines.len()));
    }
    lines.join("\n")
}

/// Fallback for brace languages without a bundled grammar (Kotlin, C#, Swift, Dart, …):
/// folds blocks that follow a parameter list.
fn fold_braces(content: &str, max_lines: usize) -> String {
    static TYPE: OnceLock<Regex> = OnceLock::new();
    let type_header = TYPE.get_or_init(|| {
        Regex::new(r"\b(class|interface|struct|enum|object|namespace|record|extension|protocol|trait|module|package)\b")
            .unwrap()
    });
    let lines: Vec<&str> = content.lines().collect();
    let depth = |l: &str| l.matches('{').count() as i32 - l.matches('}').count() as i32;
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim_end();
        let header = if line.trim() == "{" { i.checked_sub(1).map_or("", |p| lines[p]) } else { line };
        if line.ends_with('{') && header.contains(')') && !type_header.is_match(header) {
            let mut level = depth(line);
            let mut end = i;
            while level > 0 && end + 1 < lines.len() {
                end += 1;
                level += depth(lines[end]);
            }
            let hidden = end.saturating_sub(i + 1);
            if level == 0 && hidden > max_lines {
                out.push(format!("{line} … {hidden} lines {}", lines[end].trim()));
                i = end + 1;
                continue;
            }
        }
        out.push(line.to_string());
        i += 1;
    }
    out.join("\n")
}

/// Vue, Svelte, Astro and HTML: scripts are handled as code, markup and styles separately.
fn component(content: &str, level: u8, cx: &Context) -> String {
    static BLOCK: OnceLock<Regex> = OnceLock::new();
    let block = BLOCK.get_or_init(|| {
        Regex::new(r"(?is)(<script\b[^>]*>)(.*?)</script>|(<style\b[^>]*>)(.*?)</style>|(<svg\b[^>]*>)(.*?)</svg>")
            .unwrap()
    });
    let mut out = String::new();
    let mut at = 0;
    for m in block.captures_iter(content) {
        let whole = m.get(0).unwrap();
        out.push_str(&markup(&content[at..whole.start()], level));
        if let (Some(tag), Some(body)) = (m.get(1), m.get(2)) {
            let ext = if tag.as_str().contains("ts") { "ts" } else { "js" };
            let first_line = content[..body.start()].matches('\n').count() + 1;
            let inner = if body.as_str().trim().is_empty() || tag.as_str().contains("json") {
                String::new()
            } else {
                format!("\n{}\n", script(body.as_str(), ext, level, first_line, cx).trim_matches('\n'))
            };
            out.push_str(&format!("{}{inner}</script>", tag.as_str()));
        } else if let (Some(tag), Some(body)) = (m.get(3), m.get(4)) {
            out.push_str(&format!("{} … {} lines </style>", tag.as_str(), body.as_str().lines().count()));
        } else {
            out.push_str("<svg … />");
        }
        at = whole.end();
    }
    out.push_str(&markup(&content[at..], level));
    out
}

fn markup(html: &str, level: u8) -> String {
    let lines = html.trim().lines().count();
    let limit = match level {
        2 => 60,
        3 => 12,
        _ => 4,
    };
    if lines <= limit {
        return html.to_string();
    }
    // The landmarks of a page: headings, elements with an id, components, forms and links to scripts.
    static LANDMARK: OnceLock<Regex> = OnceLock::new();
    let landmark = LANDMARK.get_or_init(|| {
        Regex::new(r#"(?is)<title>.*?</title>|<h[1-3]\b[^>]*>.*?</h[1-3]>|<[A-Z]\w+\b|<(?:form|section|main|nav|dialog|template|slot|router-view)\b[^>]*>|<\w+[^>]*\bid="[^"]*""#).unwrap()
    });
    let mut seen = HashSet::new();
    let marks: Vec<String> = landmark
        .find_iter(html)
        .map(|m| m.as_str().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(100).collect::<String>())
        .filter(|m| seen.insert(m.clone()))
        .take(if level == 2 { 30 } else { 12 })
        .collect();
    format!("\n<!-- {lines} lines of markup: {} -->\n", marks.join(" ").replace("--", ""))
}

// ─── Everything else ────────────────────────────────────────────────────────

fn docs(path: &str, content: &str, level: u8) -> (String, &'static str) {
    // The top-level README explains the project, so it is always one step more detailed.
    let level = if path.to_lowercase().starts_with("readme") { level - 1 } else { level };
    let max_code = match level {
        0 | 1 => return (content.to_string(), "full"),
        2 => 15,
        3 => 4,
        _ => 0,
    };
    let mut out: Vec<String> = Vec::new();
    let mut code: Option<Vec<&str>> = None;
    let mut paragraph = 0; // Paragraphs already kept under the current heading.
    let mut in_paragraph = false;
    let lines: Vec<&str> = content.lines().collect();
    for (i, line) in lines.iter().copied().enumerate() {
        // reStructuredText underlines its headings.
        let underlined = lines.get(i + 1).is_some_and(|next| is_underline(line, next));
        if line.trim_start().starts_with("```") {
            match code.take() {
                None => code = Some(vec![line]),
                Some(block) if block.len() - 1 <= max_code => {
                    out.extend(block.iter().map(|l| l.to_string()));
                    out.push(line.to_string());
                }
                Some(block) if level < 4 => out.push(format!("(… {} lines of code)", block.len() - 1)),
                Some(_) => {}
            }
        } else if let Some(block) = &mut code {
            block.push(line);
        } else if i > 0 && is_underline(lines[i - 1], line) {
            // Belongs to the heading that was just written.
        } else if line.starts_with('#') || underlined {
            out.push(if underlined { format!("# {line}") } else { line.to_string() });
            paragraph = 0;
            in_paragraph = false;
        } else if ["[![", "![", "<img"].iter().any(|p| line.trim_start().starts_with(p)) {
            // Badges and images carry nothing for a model.
        } else if level == 2 {
            out.push(line.to_string());
        } else if level == 3 {
            if line.trim().is_empty() {
                paragraph += in_paragraph as usize;
                in_paragraph = false;
                out.push(String::new());
            } else if paragraph == 0 && !line.trim_start().starts_with('<') {
                in_paragraph = true;
                out.push(line.to_string());
            }
        }
    }
    (
        out.join("\n"),
        if level >= 4 {
            "headings"
        } else if level == 3 {
            "headings and first paragraphs"
        } else {
            "long examples removed"
        },
    )
}

fn is_underline(title: &str, line: &str) -> bool {
    let line = line.trim_end();
    let mark = line.chars().next().unwrap_or(' ');
    "=-~^\"*+#".contains(mark)
        && line.len() >= 3
        && line.chars().all(|c| c == mark)
        && title.chars().next().is_some_and(char::is_alphanumeric)
        && line.len() >= title.trim_end().chars().count()
}

fn stylesheet(content: &str, level: u8) -> String {
    static VARIABLE: OnceLock<Regex> = OnceLock::new();
    let variable = VARIABLE.get_or_init(|| Regex::new(r"(?m)^\s*((?:--|\$)[\w-]+\s*:\s*[^;{}]+);").unwrap());
    let rules = content.matches('{').count();
    let mut seen = HashSet::new();
    let tokens: Vec<&str> = variable
        .captures_iter(content)
        .map(|c| c.get(1).unwrap().as_str())
        .filter(|t| seen.insert(t.split(':').next().unwrap_or("")))
        .collect();
    let shown = if level == 2 {
        60
    } else if level == 3 {
        20
    } else {
        0
    };
    let mut out = format!("/* {rules} rules, {} variables */", tokens.len());
    for token in tokens.iter().take(shown) {
        out.push_str(&format!("\n{};", token.trim()));
    }
    out
}

fn clip(text: &str, max_chars: usize) -> String {
    match text.char_indices().nth(max_chars) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_string(),
    }
}

fn data(content: &str, ext: &str, level: u8) -> String {
    let small = match level {
        1 => 4_000,
        2 => 1_000,
        _ => 200,
    };
    if content.len() <= small {
        return content.to_string();
    }
    if ext == "json" {
        if let Ok(value) = serde_json::from_str::<Value>(content) {
            return shape(&value, 0, if level >= 4 { 1 } else { 5 - level as usize });
        }
    }
    let total = content.lines().count();
    let shown = if level <= 2 { 5 } else { 2 };
    let mut lines: Vec<String> = content.lines().take(shown).map(|l| clip(l, 300)).collect();
    if total > shown {
        lines.push(format!("… {} more lines", total - shown));
    }
    lines.join("\n")
}

/// `{ "users": [{ "id": number, "name": string }, … 41 more] }`
fn shape(value: &Value, depth: usize, max_depth: usize) -> String {
    match value {
        Value::Null => "null".into(),
        Value::Bool(_) => "boolean".into(),
        Value::Number(_) => "number".into(),
        Value::String(_) => "string".into(),
        Value::Array(items) if items.is_empty() => "[]".into(),
        Value::Array(items) => {
            let more = if items.len() > 1 { format!(", … {} more", items.len() - 1) } else { String::new() };
            let first = if depth >= max_depth { "…".into() } else { shape(&items[0], depth + 1, max_depth) };
            format!("[{first}{more}]")
        }
        Value::Object(map) if map.is_empty() => "{}".into(),
        Value::Object(map) if depth >= max_depth => format!("{{ {} keys }}", map.len()),
        Value::Object(map) => {
            let pad = "  ".repeat(depth + 1);
            let mut out = String::from("{\n");
            for (key, item) in map.iter().take(20) {
                out.push_str(&format!("{pad}\"{}\": {},\n", clip(key, 80), shape(item, depth + 1, max_depth)));
            }
            if map.len() > 20 {
                out.push_str(&format!("{pad}… {} more keys\n", map.len() - 20));
            }
            out + &"  ".repeat(depth) + "}"
        }
    }
}

fn config(content: &str, level: u8) -> String {
    let limit = match level {
        2 => usize::MAX,
        3 => 60,
        _ => 20,
    };
    let lines: Vec<&str> = content
        .lines()
        .filter(|l| {
            let l = l.trim_start();
            !(l.is_empty() || l.starts_with("# ") || l == "#" || l.starts_with("//"))
        })
        .collect();
    let mut out: Vec<String> = lines.iter().take(limit).map(|l| clip(l, 300)).collect();
    if lines.len() > limit {
        out.push(format!("… {} more lines", lines.len() - limit));
    }
    out.join("\n")
}
