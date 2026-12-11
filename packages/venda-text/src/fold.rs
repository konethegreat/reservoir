use crate::normalize::normalize;

const VENDA_LETTERS: [(char, char); 10] = [
    ('ḓ', 'd'),
    ('Ḓ', 'd'),
    ('ḽ', 'l'),
    ('Ḽ', 'l'),
    ('ṋ', 'n'),
    ('Ṋ', 'n'),
    ('ṱ', 't'),
    ('Ṱ', 't'),
    ('ṅ', 'n'),
    ('Ṅ', 'n'),
];

pub fn is_venda_letter(ch: char) -> bool {
    VENDA_LETTERS.iter().any(|(letter, _)| *letter == ch)
}

pub fn has_venda_letters(input: &str) -> bool {
    input.chars().any(is_venda_letter)
}

fn fold_char(ch: char) -> char {
    match ch {
        'ḓ' | 'Ḓ' => 'd',
        'ḽ' | 'Ḽ' => 'l',
        'ṋ' | 'Ṋ' | 'ṅ' | 'Ṅ' => 'n',
        'ṱ' | 'Ṱ' => 't',
        _ => ch,
    }
}

pub fn fold(input: &str) -> String {
    normalize(input)
        .chars()
        .flat_map(char::to_lowercase)
        .map(fold_char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_the_five_letters() {
        assert_eq!(fold("ḓivha"), "divha");
        assert_eq!(fold("ḽa"), "la");
        assert_eq!(fold("ṋwa"), "nwa");
        assert_eq!(fold("muṱa"), "muta");
        assert_eq!(fold("ṅwe"), "nwe");
    }

    #[test]
    fn folds_uppercase_and_decomposed_forms() {
        assert_eq!(fold("ḒIVHA"), "divha");
        assert_eq!(fold("D\u{032d}IVHA"), "divha");
    }

    #[test]
    fn lowercases_ascii_for_search() {
        assert_eq!(fold("Ndi a ni funa"), "ndi a ni funa");
    }

    #[test]
    fn detects_venda_letters() {
        assert!(has_venda_letters("muṱa"));
        assert!(!has_venda_letters("muta"));
        assert!(is_venda_letter('ṅ'));
    }
}
