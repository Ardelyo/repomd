//! `--focus "login session"`: the files that matter for the task stay whole, the rest shrinks.

use crate::discover::extension;
use crate::ingest::Scan;
use crate::syntax;
use rayon::prelude::*;

const MAX_FOCUS_FILES: usize = 12;

fn terms(query: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in query.split(|c: char| !c.is_alphanumeric()) {
        let word = word.to_lowercase();
        // "sessions" should find "session"; "class" must stay "class".
        let word = match word.strip_suffix('s') {
            Some(stem) if stem.len() > 3 && !stem.ends_with('s') => stem.to_string(),
            _ => word,
        };
        if word.chars().count() >= 2 && !out.contains(&word) {
            out.push(word);
        }
    }
    out
}

/// Marks the best matches as focused and moves them, then their direct neighbours, to the front.
pub fn apply(scan: &mut Scan, query: &str) -> anyhow::Result<()> {
    let terms = terms(query);
    if terms.is_empty() {
        anyhow::bail!("Nothing to focus on in \"{query}\", use words such as \"login session\"");
    }
    // Per file and term: a name in the path or a definition counts more than a mention in the text.
    let hits: Vec<Vec<f32>> = scan
        .files
        .par_iter()
        .map(|f| {
            let path = f.path.to_lowercase();
            let text = f.content.to_lowercase();
            let defined = syntax::definitions(&f.content, &extension(&f.path)).join(" ").to_lowercase();
            terms
                .iter()
                .map(|t| {
                    3.0 * path.contains(t.as_str()) as u8 as f32
                        + 2.0 * defined.contains(t.as_str()) as u8 as f32
                        + 1.5 * (text.matches(t.as_str()).count().min(10) as f32 / 10.0)
                })
                .collect()
        })
        .collect();
    let total = scan.files.len() as f32;
    let rarity: Vec<f32> = (0..terms.len())
        .map(|t| (1.0 + total / hits.iter().filter(|h| h[t] > 0.0).count().max(1) as f32).ln())
        .collect();
    let relevance: Vec<f32> = hits.iter().map(|h| h.iter().zip(&rarity).map(|(x, r)| x * r).sum()).collect();
    let best = relevance.iter().copied().fold(0.0, f32::max);
    if best == 0.0 {
        anyhow::bail!("No file matches the focus \"{query}\"");
    }

    let mut ranked: Vec<usize> = (0..scan.files.len()).filter(|i| relevance[*i] >= best * 0.4).collect();
    ranked.sort_by(|a, b| relevance[*b].total_cmp(&relevance[*a]).then(a.cmp(b)));
    ranked.truncate(MAX_FOCUS_FILES);
    for i in &ranked {
        scan.files[*i].focused = true;
    }
    let focused = |i: usize| ranked.contains(&i);
    let neighbour: Vec<bool> = (0..scan.files.len())
        .map(|i| scan.imports[i].iter().any(|t| focused(*t)) || ranked.iter().any(|f| scan.imports[*f].contains(&i)))
        .collect();
    for (i, file) in scan.files.iter_mut().enumerate() {
        if file.focused {
            file.score = 2.0 + relevance[i] / best;
        } else if neighbour[i] {
            file.score += 1.0;
        }
    }
    // The import graph has done its work; after this only the order matters.
    scan.imports.clear();
    scan.files.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.path.cmp(&b.path)));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::terms;

    #[test]
    fn query_words_are_normalised() {
        assert_eq!(terms("Login sessions, login & class"), ["login", "session", "class"]);
    }
}
