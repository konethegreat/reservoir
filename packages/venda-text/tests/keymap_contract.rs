use std::path::PathBuf;

use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;
use venda_text::{fold, has_venda_letters, is_venda_letter};

#[derive(Deserialize)]
struct KeyMap {
    language: String,
    bcp47: String,
    script: String,
    normalization: String,
    letters: Vec<Letter>,
}

#[derive(Deserialize)]
struct Letter {
    lower: String,
    upper: String,
    fold: String,
    base: String,
    mark: String,
    mark_name: String,
}

fn keymap_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("data")
        .join("keymap")
        .join("tshivenda.json")
}

fn load_keymap() -> KeyMap {
    let raw = std::fs::read_to_string(keymap_path()).expect("key map should be readable");
    serde_json::from_str(&raw).expect("key map should be valid JSON")
}

fn only_char(value: &str) -> char {
    let mut chars = value.chars();
    let ch = chars.next().expect("value should hold one character");
    assert!(
        chars.next().is_none(),
        "value should hold exactly one character: {value}"
    );
    ch
}

#[test]
fn keymap_header_matches_the_project() {
    let map = load_keymap();
    assert_eq!(map.language, "Tshivenda");
    assert_eq!(map.bcp47, "ve");
    assert_eq!(map.script, "Latn");
    assert_eq!(map.normalization, "NFC");
    assert_eq!(map.letters.len(), 5);
}

#[test]
fn keymap_letters_agree_with_the_kernel() {
    let map = load_keymap();
    for letter in &map.letters {
        let lower = only_char(&letter.lower);
        let upper = only_char(&letter.upper);

        assert_eq!(
            lower.to_uppercase().to_string(),
            letter.upper,
            "uppercase form of {} should match the map",
            letter.lower
        );
        assert_eq!(
            lower as u32 - 1,
            upper as u32,
            "uppercase {} should be one code point below {}",
            letter.upper,
            letter.lower
        );

        assert_eq!(
            letter.lower.nfc().collect::<String>(),
            letter.lower,
            "{} should already be NFC",
            letter.lower
        );
        assert_eq!(
            letter.upper.nfc().collect::<String>(),
            letter.upper,
            "{} should already be NFC",
            letter.upper
        );

        assert!(
            is_venda_letter(lower),
            "{} should be a Venda letter",
            letter.lower
        );
        assert!(
            is_venda_letter(upper),
            "{} should be a Venda letter",
            letter.upper
        );
        assert!(has_venda_letters(&letter.lower));
        assert_eq!(fold(&letter.lower), letter.fold);
        assert_eq!(fold(&letter.upper), letter.fold);

        let decomposed: String = letter.lower.nfd().collect();
        let expected = format!("{}{}", letter.base, letter.mark);
        assert_eq!(
            decomposed, expected,
            "{} should decompose to its base letter plus mark",
            letter.lower
        );
        assert_eq!(letter.mark.chars().count(), 1);
        assert!(!letter.mark_name.is_empty());
    }
}

#[test]
fn keymap_has_five_distinct_letters_and_one_dot_above() {
    let map = load_keymap();
    let mut lowers: Vec<char> = map
        .letters
        .iter()
        .map(|letter| only_char(&letter.lower))
        .collect();
    lowers.sort_unstable();
    lowers.dedup();
    assert_eq!(lowers.len(), 5, "letters should be distinct");

    let dot_above = map
        .letters
        .iter()
        .filter(|letter| letter.mark_name == "COMBINING DOT ABOVE")
        .count();
    assert_eq!(dot_above, 1, "only ṅ carries the dot above");
}
