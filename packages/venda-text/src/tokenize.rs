use crate::fold::is_venda_letter;

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || is_venda_letter(ch) || ch == '\'' || ch == '’'
}

pub fn token_spans(input: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut start = None;

    for (index, ch) in input.char_indices() {
        if is_word_char(ch) {
            start.get_or_insert(index);
        } else if let Some(begin) = start.take() {
            spans.push((begin, index));
        }
    }

    if let Some(begin) = start {
        spans.push((begin, input.len()));
    }

    spans
}

pub fn tokens(input: &str) -> impl Iterator<Item = &str> {
    token_spans(input)
        .into_iter()
        .map(move |(start, end)| &input[start..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_words_and_skips_punctuation() {
        let found: Vec<&str> = tokens("Ndi a ni funa, vho-vho!").collect();
        assert_eq!(found, vec!["Ndi", "a", "ni", "funa", "vho", "vho"]);
    }

    #[test]
    fn keeps_apostrophes_inside_words() {
        let found: Vec<&str> = tokens("vho'a").collect();
        assert_eq!(found, vec!["vho'a"]);
    }

    #[test]
    fn handles_venda_letters() {
        let found: Vec<&str> = tokens("muṱa, ḓivha.").collect();
        assert_eq!(found, vec!["muṱa", "ḓivha"]);
    }

    #[test]
    fn handles_edges_and_offsets() {
        assert!(token_spans("...").is_empty());
        assert_eq!(token_spans("abc"), vec![(0, 3)]);
        assert_eq!(token_spans("a b"), vec![(0, 1), (2, 3)]);
    }
}
