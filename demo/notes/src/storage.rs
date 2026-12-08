//! Reads and appends the notes file, one note per line.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use crate::model::Note;

#[derive(Debug)]
pub enum StorageError {
    Io(std::io::Error),
    Corrupt { line: usize, reason: String },
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageError::Io(e) => write!(f, "i/o error: {e}"),
            StorageError::Corrupt { line, reason } => write!(f, "notes file line {line}: {reason}"),
        }
    }
}

/// All notes in the file, oldest first. A missing file means no notes yet.
pub fn load(path: &Path) -> Result<Vec<Note>, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(StorageError::Io(e)),
    };
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| parse_line(l).map_err(|reason| StorageError::Corrupt { line: i + 1, reason }))
        .collect()
}

/// Add one note at the end of the file, creating the file if needed.
pub fn append(path: &Path, note: &Note) -> Result<(), StorageError> {
    let mut file = OpenOptions::new().create(true).append(true).open(path).map_err(StorageError::Io)?;
    writeln!(file, "{}", format_line(note)).map_err(StorageError::Io)
}

fn format_line(note: &Note) -> String {
    format!("{}\t{}\t{}", note.id, note.tags.join(","), note.text.replace('\n', " "))
}

fn parse_line(line: &str) -> Result<Note, String> {
    let mut parts = line.splitn(3, '\t');
    let id = parts.next().ok_or("missing id")?.parse::<u64>().map_err(|e| format!("bad id: {e}"))?;
    let tags = parts.next().ok_or("missing tags")?.split(',').filter(|t| !t.is_empty()).map(str::to_string).collect();
    let text = parts.next().ok_or("missing text")?.to_string();
    Ok(Note::new(id, text, tags))
}

/// Delete the note with `id`. Returns whether it existed.
pub fn remove(path: &Path, id: u64) -> Result<bool, StorageError> {
    let notes = load(path)?;
    let kept: Vec<String> = notes.iter().filter(|n| n.id != id).map(format_line).collect();
    if kept.len() == notes.len() {
        return Ok(false);
    }
    let body = if kept.is_empty() { String::new() } else { kept.join("\n") + "\n" };
    fs::write(path, body).map_err(StorageError::Io)?;
    Ok(true)
}

