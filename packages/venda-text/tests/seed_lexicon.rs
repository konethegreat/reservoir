use std::path::PathBuf;

use venda_text::{Lexicon, restore};

fn seed_lexicon_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("data")
        .join("lexicons")
        .join("wiktionary-ve.txt")
}

#[test]
fn seed_lexicon_loads() {
    let lexicon = Lexicon::from_path(seed_lexicon_path()).expect("seed lexicon should load");
    assert!(
        lexicon.len() >= 300,
        "expected at least 300 seed words, found {}",
        lexicon.len()
    );
    assert!(lexicon.contains("ḓivha"));
    assert!(lexicon.contains("muṱa"));
}

#[test]
fn seed_lexicon_restores_known_words() {
    let lexicon = Lexicon::from_path(seed_lexicon_path()).expect("seed lexicon should load");
    let result = restore("Ndi a divha", &lexicon);
    assert_eq!(result.text, "Ndi a ḓivha");
    assert_eq!(result.replaced, 1);
}

#[test]
fn seed_lexicon_keeps_ambiguity_visible() {
    let lexicon = Lexicon::from_path(seed_lexicon_path()).expect("seed lexicon should load");
    let candidates = lexicon.candidates("tala");
    assert!(candidates.iter().any(|word| word == "ṱala"));
    assert!(candidates.iter().any(|word| word == "tala"));
}
