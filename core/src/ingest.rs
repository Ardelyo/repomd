use crate::discover::{classify_role, calculate_cps, ScoredFile, FileRole};
use ignore::WalkBuilder;
use mime_guess::from_path;

pub fn walk_directory(path: &str) -> anyhow::Result<Vec<ScoredFile>> {
    let mut raw_entries = Vec::new();
    let walker = WalkBuilder::new(path)
        .hidden(false)
        .git_ignore(true)
        .build();

    for result in walker {
        let entry = result?;
        let path = entry.path();
        
        if path.is_file() {
            let mime = from_path(path).first_or_octet_stream();
            if mime.type_() == "text" || mime.subtype() == "xml" || mime.subtype() == "json" {
                if let Ok(content) = std::fs::read_to_string(path) {
                    let role = classify_role(path, &content);
                    raw_entries.push((path.to_path_buf(), content, role));
                }
            }
        }
    }
    
    // Phase 3: Static Import Graph (Centrality)
    let mut import_tokens: Vec<String> = Vec::new();
    for (p, content, _) in &raw_entries {
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        for line in content.lines() {
            let l = line.trim();
            if (ext == "rs" && l.starts_with("use ")) 
                || ((ext == "ts" || ext == "js" || ext == "py") && (l.starts_with("import ") || l.starts_with("from "))) {
                import_tokens.push(l.to_string());
            }
        }
    }

    let mut in_degrees = std::collections::HashMap::new();
    let mut max_in_degree = 0;
    for (p, _, _) in &raw_entries {
        if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
            if stem == "main" || stem == "lib" || stem == "index" || stem == "mod" { continue; }
            let search_str = format!("{}", stem);
            if search_str.len() < 3 { continue; } // Skip very short stems resolving to many false positives
            let mut count = 0;
            for imp in &import_tokens {
                if imp.contains(&search_str) { count += 1; }
            }
            in_degrees.insert(p.clone(), count);
            if count > max_in_degree { max_in_degree = count; }
        }
    }

    let mut entries = Vec::new();
    for (p, content, role) in raw_entries {
        let centrality = if role == FileRole::EntryPoint {
            0.9
        } else {
            let count = in_degrees.get(&p).unwrap_or(&0);
            if max_in_degree > 0 && *count > 0 {
                0.2 + 0.6 * (*count as f32 / max_in_degree as f32)
            } else {
                let components = p.components().count();
                match components { 1..=2 => 0.6, 3..=4 => 0.4, _ => 0.2 }
            }
        };
        
        let cps = calculate_cps(&role, &p, &content, centrality);
        entries.push(ScoredFile { path: p, content, role, cps, compression_level: 0 });
    }
    
    // Sort by CPS descending so most important files are prioritized
    entries.sort_by(|a, b| b.cps.partial_cmp(&a.cps).unwrap_or(std::cmp::Ordering::Equal));
    
    Ok(entries)
}
