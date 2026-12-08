//! Plain data types for notes and the matching rule. Pure: no I/O of any kind.

#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub id: u64,
    pub text: String,
    pub tags: Vec<String>,
}

impl Note {
    pub fn new(id: u64, text: String, tags: Vec<String>) -> Note {
        Note { id, text, tags }
    }

    /// True if the query occurs in the text or equals one of the tags.
    pub fn matches(&self, query: &str) -> bool {
        let q = query.to_lowercase();
        self.text.to_lowercase().contains(&q) || self.tags.iter().any(|t| t.eq_ignore_ascii_case(&q))
    }
}
