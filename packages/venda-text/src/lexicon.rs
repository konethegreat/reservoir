use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::path::Path;

use crate::fold::fold;
use crate::normalize::normalize;

#[derive(Debug)]
pub enum LexiconError {
    Io(std::io::Error),
    InvalidLine { line: usize, reason: String },
}

impl fmt::Display for LexiconError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "could not read lexicon: {error}"),
            Self::InvalidLine { line, reason } => {
                write!(f, "invalid lexicon line {line}: {reason}")
            }
        }
    }
}

impl std::error::Error for LexiconError {}

#[derive(Debug, Default)]
pub struct Lexicon {
    originals: HashSet<String>,
    by_folded: HashMap<String, Vec<String>>,
}

impl Lexicon {
    pub fn from_tsv(input: &str) -> Result<Self, LexiconError> {
        let mut lexicon = Self::default();
        for (index, raw) in input.lines().enumerate() {
            let line_number = index + 1;
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            lexicon.insert(line.to_string(), line_number)?;
        }
        Ok(lexicon)
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, LexiconError> {
        let input = fs::read_to_string(path).map_err(LexiconError::Io)?;
        Self::from_tsv(&input)
    }

    fn insert(&mut self, word: String, line: usize) -> Result<(), LexiconError> {
        let normalized = normalize(&word);
        if normalized != word {
            return Err(LexiconError::InvalidLine {
                line,
                reason: "word is not NFC-normalized or has surrounding whitespace".to_string(),
            });
        }
        if word.chars().any(char::is_whitespace) {
            return Err(LexiconError::InvalidLine {
                line,
                reason: "lexicon entries must be single words".to_string(),
            });
        }
        if word.chars().all(|ch| !ch.is_alphabetic()) {
            return Err(LexiconError::InvalidLine {
                line,
                reason: "lexicon entries must contain a letter".to_string(),
            });
        }

        self.originals.insert(word.clone());
        let folded = fold(&word);
        let entries = self.by_folded.entry(folded).or_default();
        if !entries.contains(&word) {
            entries.push(word);
        }
        Ok(())
    }

    pub fn contains(&self, word: &str) -> bool {
        self.originals.contains(&normalize(word))
    }

    pub fn candidates(&self, word: &str) -> &[String] {
        self.by_folded
            .get(&fold(word))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn len(&self) -> usize {
        self.originals.len()
    }

    pub fn is_empty(&self) -> bool {
        self.originals.is_empty()
    }

    pub fn suggest(&self, word: &str, max_distance: usize) -> Vec<(usize, String)> {
        let folded = fold(word);
        let length = folded.chars().count();
        let mut suggestions: Vec<(usize, String)> = self
            .originals
            .iter()
            .filter_map(|candidate| {
                let candidate_folded = fold(candidate);
                let candidate_length = candidate_folded.chars().count();
                if candidate_length.abs_diff(length) > max_distance {
                    return None;
                }
                let distance = levenshtein(&folded, &candidate_folded);
                if distance <= max_distance {
                    Some((distance, candidate.clone()))
                } else {
                    None
                }
            })
            .collect();
        suggestions.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
        suggestions.truncate(10);
        suggestions
    }
}

fn levenshtein(left: &str, right: &str) -> usize {
    let right_chars: Vec<char> = right.chars().collect();
    let mut previous: Vec<usize> = (0..=right_chars.len()).collect();
    let mut current = vec![0; right_chars.len() + 1];

    for (row, left_char) in left.chars().enumerate() {
        current[0] = row + 1;
        for (column, right_char) in right_chars.iter().enumerate() {
            let cost = if left_char == *right_char { 0 } else { 1 };
            current[column + 1] = (previous[column] + cost)
                .min(previous[column + 1] + 1)
                .min(current[column] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }

    previous[right_chars.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_words_and_ignores_comments() {
        let lexicon = Lexicon::from_tsv("# test\nḓivha\n\nḽa\n").unwrap();
        assert_eq!(lexicon.len(), 2);
        assert!(lexicon.contains("ḓivha"));
        assert_eq!(
            lexicon.candidates("divha").to_vec(),
            vec!["ḓivha".to_string()]
        );
    }

    #[test]
    fn rejects_whitespace() {
        let error = Lexicon::from_tsv("mu ṱa\n").unwrap_err();
        assert!(matches!(error, LexiconError::InvalidLine { .. }));
    }

    #[test]
    fn rejects_decomposed_input() {
        let error = Lexicon::from_tsv("d\u{032d}ivha\n").unwrap_err();
        assert!(matches!(error, LexiconError::InvalidLine { .. }));
    }

    #[test]
    fn suggests_near_matches() {
        let lexicon = Lexicon::from_tsv("ḓivha\nḽa\nṋwa\n").unwrap();
        let suggestions = lexicon.suggest("divha", 1);
        assert_eq!(
            suggestions.first().map(|(_, word)| word.as_str()),
            Some("ḓivha")
        );
    }

    #[test]
    fn keeps_ambiguity_visible() {
        let lexicon = Lexicon::from_tsv("na\nṋa\n").unwrap();
        assert_eq!(
            lexicon.candidates("na").to_vec(),
            vec!["na".to_string(), "ṋa".to_string()]
        );
    }
}
