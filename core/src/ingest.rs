//! Walks a repository and decides, by content, which files are readable text.

use crate::discover::{classify_role, is_asset, is_generated_path, score, FileRole, ScoredFile};
use crate::{graph, secrets, Omission, OmitReason};
use ignore::WalkBuilder;
use rayon::prelude::*;
use std::path::Path;

/// Bigger files are almost always data dumps; they are reported, not read.
const MAX_FILE_BYTES: u64 = 1_000_000;

pub struct Scan {
    /// Readable files, most important first.
    pub files: Vec<ScoredFile>,
    /// Files that were left out while scanning, with the reason.
    pub omitted: Vec<Omission>,
    /// For each file in `files`, the indexes of the files it imports.
    pub imports: Vec<Vec<usize>>,
}

/// Decodes text, or returns `None` for binary content. The extension is not consulted:
/// `.ts` is a video type to MIME tables, and `.go` or `.vue` are unknown to them.
pub fn decode_text(bytes: &[u8]) -> Option<String> {
    let utf16 = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = rest.chunks_exact(2).map(|c| unit([c[0], c[1]])).collect();
        String::from_utf16(&units).ok()
    };
    match bytes {
        [0xEF, 0xBB, 0xBF, rest @ ..] => return decode_text(rest),
        [0xFF, 0xFE, rest @ ..] => return utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => return utf16(rest, u16::from_be_bytes),
        _ => {}
    }
    if bytes.contains(&0) {
        return None;
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => Some(text.to_string()),
        Err(_) => {
            // Legacy encodings still read fine with a few replaced characters; binary data does not.
            let text = String::from_utf8_lossy(bytes);
            let bad = text.chars().filter(|c| *c == '\u{FFFD}').count();
            (bad * 20 < text.chars().count()).then(|| text.into_owned())
        }
    }
}

fn read(full: &Path, path: &str) -> Result<ScoredFile, OmitReason> {
    if secrets::is_sensitive_file(path) {
        return Err(OmitReason::Sensitive);
    }
    if is_asset(path) {
        return Err(OmitReason::Binary);
    }
    if is_generated_path(path) {
        return Err(OmitReason::Generated);
    }
    if std::fs::metadata(full).map_or(false, |m| m.len() > MAX_FILE_BYTES) {
        return Err(OmitReason::TooLarge);
    }
    let bytes = std::fs::read(full).map_err(|_| OmitReason::Unreadable)?;
    let text = decode_text(&bytes).ok_or(OmitReason::Binary)?;
    if text.trim().is_empty() {
        return Err(OmitReason::Empty);
    }
    if crate::render::is_own_output(&text) {
        return Err(OmitReason::OwnOutput);
    }
    let role = classify_role(path, &text);
    if role == FileRole::Generated {
        return Err(OmitReason::Generated);
    }
    let (content, redacted) = secrets::redact(text.replace("\r\n", "\n"));
    Ok(ScoredFile { path: path.to_string(), content, role, score: 0.0, used_by: 0, focused: false, redacted })
}

pub fn scan(root: &Path) -> anyhow::Result<Scan> {
    if !root.exists() {
        anyhow::bail!("Source not found: {}", root.display());
    }
    let walker = WalkBuilder::new(root)
        .hidden(false)
        .require_git(false)
        .filter_entry(|e| {
            // Never worth walking, even when the repository has no .gitignore.
            !matches!(
                e.file_name().to_string_lossy().as_ref(),
                ".git" | "node_modules" | "__pycache__" | ".venv" | ".next"
            )
        })
        .build();

    // Entries that cannot be read (permissions, broken links) must not abort the whole run.
    let entries: Vec<(std::path::PathBuf, String)> = walker
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()))
        .map(|e| {
            let full = e.into_path();
            let relative = full.strip_prefix(root).unwrap_or(&full);
            let relative = if relative.as_os_str().is_empty() {
                full.file_name().map(Path::new).unwrap_or(relative)
            } else {
                relative
            };
            let path = relative.to_string_lossy().replace('\\', "/");
            (full, path)
        })
        .collect();

    let mut files = Vec::new();
    let mut omitted = Vec::new();
    let read: Vec<_> = entries.par_iter().map(|(full, path)| (path, read(full, path))).collect();
    for (path, result) in read {
        match result {
            Ok(file) => files.push(file),
            Err(reason) => omitted.push(Omission { path: path.clone(), reason }),
        }
    }

    let pairs: Vec<(&str, &str)> = files.iter().map(|f| (f.path.as_str(), f.content.as_str())).collect();
    let imports = graph::imports(&pairs);
    let mut used_by = vec![0usize; files.len()];
    for (from, targets) in imports.iter().enumerate() {
        // A test importing a file says little about how central it is.
        if files[from].role != FileRole::Test {
            targets.iter().for_each(|t| used_by[*t] += 1);
        }
    }
    let most = used_by.iter().copied().max().unwrap_or(0).max(1) as f32;
    for (file, used) in files.iter_mut().zip(&used_by) {
        file.used_by = *used;
        file.score = score(&file.path, &file.content, file.role, *used as f32 / most);
    }

    // Sort by importance and keep the import graph pointing at the right files.
    let mut order: Vec<usize> = (0..files.len()).collect();
    order.sort_by(|a, b| files[*b].score.total_cmp(&files[*a].score).then_with(|| files[*a].path.cmp(&files[*b].path)));
    let mut position = vec![0usize; files.len()];
    order.iter().enumerate().for_each(|(new, old)| position[*old] = new);
    let imports = order.iter().map(|old| imports[*old].iter().map(|t| position[*t]).collect()).collect();
    let mut slots: Vec<Option<ScoredFile>> = files.into_iter().map(Some).collect();
    let files = order.iter().filter_map(|old| slots[*old].take()).collect();
    omitted.sort_by(|a, b| a.path.cmp(&b.path));

    Ok(Scan { files, omitted, imports })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_utf8_utf16_and_legacy_text_but_not_binary() {
        assert_eq!(decode_text(b"\xEF\xBB\xBFhalo").as_deref(), Some("halo"));
        assert_eq!(decode_text(b"\xFF\xFEh\0i\0").as_deref(), Some("hi"));
        assert!(decode_text(b"caf\xe9 au lait, a longer line of text").is_some());
        assert!(decode_text(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR").is_none());
        assert!(decode_text(&[0xff, 0xd8, 0xff, 0xe0, 0x91, 0x82]).is_none());
    }
}
