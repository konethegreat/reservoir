use crate::fold::is_venda_letter;
use crate::lexicon::Lexicon;
use crate::normalize::normalize;
use crate::tokenize::token_spans;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Restoration {
    pub text: String,
    pub replaced: usize,
    pub ambiguous: Vec<String>,
    pub unknown: Vec<String>,
}

pub fn restore(input: &str, lexicon: &Lexicon) -> Restoration {
    let normalized = normalize(input);
    let mut result = Restoration {
        text: String::with_capacity(normalized.len()),
        ..Restoration::default()
    };
    let mut last = 0;

    for (start, end) in token_spans(&normalized) {
        result.text.push_str(&normalized[last..start]);
        restore_token(&normalized[start..end], lexicon, &mut result);
        last = end;
    }
    result.text.push_str(&normalized[last..]);
    result
}

fn restore_token(token: &str, lexicon: &Lexicon, result: &mut Restoration) {
    if !token.chars().any(char::is_alphabetic) {
        result.text.push_str(token);
        return;
    }

    let candidates = lexicon.candidates(token);
    if candidates.iter().any(|candidate| candidate == token) {
        result.text.push_str(token);
        return;
    }

    match candidates {
        [candidate] => {
            let replacement = match_case(token, candidate);
            if replacement == token {
                result.text.push_str(token);
            } else {
                result.text.push_str(&replacement);
                result.replaced += 1;
            }
        }
        [] => {
            result.text.push_str(token);
            if !token.chars().any(is_venda_letter) {
                result.unknown.push(token.to_string());
            }
        }
        _ => {
            result.text.push_str(token);
            result.ambiguous.push(token.to_string());
        }
    }
}

fn match_case(pattern: &str, replacement: &str) -> String {
    let letters: Vec<char> = pattern.chars().filter(|ch| ch.is_alphabetic()).collect();
    if letters.is_empty() {
        return replacement.to_string();
    }
    if letters.iter().all(|ch| ch.is_uppercase()) {
        return replacement.to_uppercase();
    }

    let mut chars = pattern.chars();
    let is_title = match chars.next() {
        Some(first) => {
            first.is_uppercase() && chars.all(|ch| !ch.is_alphabetic() || ch.is_lowercase())
        }
        None => false,
    };
    if is_title {
        let mut out = String::with_capacity(replacement.len());
        let mut replacement_chars = replacement.chars();
        if let Some(replacement_first) = replacement_chars.next() {
            out.extend(replacement_first.to_uppercase());
            out.push_str(replacement_chars.as_str());
        }
        return out;
    }

    replacement.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lexicon() -> Lexicon {
        Lexicon::from_tsv("ḓivha\nḽa\nṋwa\nmuṱa\nṅwe\nndi\na\nni\nfuna\nvho\n").unwrap()
    }

    #[test]
    fn restores_a_single_word() {
        let result = restore("divha", &lexicon());
        assert_eq!(result.text, "ḓivha");
        assert_eq!(result.replaced, 1);
    }

    #[test]
    fn restores_a_sentence_and_keeps_punctuation() {
        let result = restore("Ndi a divha, vho-vho!", &lexicon());
        assert_eq!(result.text, "Ndi a ḓivha, vho-vho!");
        assert_eq!(result.replaced, 1);
        assert!(result.unknown.is_empty());
    }

    #[test]
    fn preserves_case() {
        assert_eq!(restore("DIVHA", &lexicon()).text, "ḒIVHA");
        assert_eq!(restore("Divha", &lexicon()).text, "Ḓivha");
    }

    #[test]
    fn leaves_ambiguous_words_alone() {
        let lexicon = Lexicon::from_tsv("na\nṋa\n").unwrap();
        let result = restore("NA", &lexicon);
        assert_eq!(result.text, "NA");
        assert_eq!(result.ambiguous, vec!["NA".to_string()]);
    }

    #[test]
    fn reports_unknown_ascii_words() {
        let result = restore("xyz", &lexicon());
        assert_eq!(result.text, "xyz");
        assert_eq!(result.unknown, vec!["xyz".to_string()]);
    }
}
