//! Parses arguments and runs commands. All user-facing output happens here.

use std::path::PathBuf;

use crate::model::Note;
use crate::storage::{self, StorageError};

#[derive(Debug, PartialEq)]
pub enum Command {
    Add { text: String, tags: Vec<String> },
    List,
    Search { query: String },
}

/// `add <words..> [#tag..]`, `list`, or `search <query>`.
pub fn parse(args: &[String]) -> Result<Command, String> {
    match args.first().map(String::as_str) {
        Some("add") => {
            let (mut words, mut tags) = (Vec::new(), Vec::new());
            for a in &args[1..] {
                match a.strip_prefix('#') {
                    Some(t) if !t.is_empty() => tags.push(t.to_string()),
                    _ => words.push(a.clone()),
                }
            }
            if words.is_empty() {
                return Err("usage: notes add <text..> [#tag..]".into());
            }
            Ok(Command::Add { text: words.join(" "), tags })
        }
        Some("list") => Ok(Command::List),
        Some("search") => match args.get(1) {
            Some(q) => Ok(Command::Search { query: q.clone() }),
            None => Err("usage: notes search <query>".into()),
        },
        _ => Err("usage: notes <add|list|search> ..".into()),
    }
}

/// Execute a command against the notes file ($NOTES_FILE, default notes.txt).
pub fn run(cmd: Command) -> Result<(), StorageError> {
    let path = notes_path();
    let notes = storage::load(&path)?;
    match cmd {
        Command::Add { text, tags } => {
            let id = notes.iter().map(|n| n.id).max().unwrap_or(0) + 1;
            storage::append(&path, &Note::new(id, text, tags))?;
            println!("added note #{id}");
        }
        Command::List => notes.iter().for_each(print_note),
        Command::Search { query } => {
            let hits: Vec<&Note> = notes.iter().filter(|n| n.matches(&query)).collect();
            if hits.is_empty() {
                eprintln!("no notes match {query:?}");
            }
            hits.into_iter().for_each(print_note);
        }
    }
    Ok(())
}

fn notes_path() -> PathBuf {
    std::env::var("NOTES_FILE").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("notes.txt"))
}

fn print_note(note: &Note) {
    if note.tags.is_empty() {
        println!("#{:<3} {}", note.id, note.text);
    } else {
        println!("#{:<3} {}  [{}]", note.id, note.text, note.tags.join(", "));
    }
}
