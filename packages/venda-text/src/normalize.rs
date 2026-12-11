use unicode_normalization::UnicodeNormalization;

pub fn normalize(input: &str) -> String {
    let nfc: String = input.nfc().collect();
    let mut out = String::with_capacity(nfc.len());
    let mut pending_space = false;

    for ch in nfc.chars() {
        if ch.is_whitespace() {
            pending_space = !out.is_empty();
        } else {
            if pending_space {
                out.push(' ');
                pending_space = false;
            }
            out.push(ch);
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_decomposed_venda_letters() {
        assert_eq!(normalize("d\u{032d}ivha"), "ḓivha");
        assert_eq!(normalize("l\u{032d}a"), "ḽa");
        assert_eq!(normalize("n\u{032d}wa"), "ṋwa");
        assert_eq!(normalize("mut\u{032d}a"), "muṱa");
        assert_eq!(normalize("n\u{0307}we"), "ṅwe");
    }

    #[test]
    fn collapses_whitespace_and_trims() {
        assert_eq!(normalize("  Ndi \t a \n ni  funa "), "Ndi a ni funa");
    }

    #[test]
    fn preserves_case_and_punctuation() {
        assert_eq!(
            normalize("Vho-vho, ndi a ni funa!"),
            "Vho-vho, ndi a ni funa!"
        );
    }

    #[test]
    fn leaves_nfc_input_unchanged() {
        assert_eq!(normalize("Ḓivha"), "Ḓivha");
    }
}
