use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Deserialize;
use venda_text::g2p::inventory;
use venda_text::{G2pError, pronounce};

#[derive(Deserialize)]
struct Contract {
    language: String,
    bcp47: String,
    vowels: Vec<Entry>,
    consonants: Vec<Entry>,
    #[serde(rename = "syllabic_nasals")]
    syllabic_nasals: BTreeMap<String, String>,
    examples: Vec<Example>,
}

#[derive(Deserialize)]
struct Entry {
    letters: String,
    phonemes: Vec<String>,
}

#[derive(Deserialize)]
struct Example {
    word: String,
    syllables: Vec<String>,
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

fn load_contract() -> Contract {
    let raw = std::fs::read_to_string(
        repo_root()
            .join("data")
            .join("phonology")
            .join("tshivenda.json"),
    )
    .expect("phonology contract should be readable");
    serde_json::from_str(&raw).expect("phonology contract should be valid JSON")
}

fn phonemes(word: &str) -> Vec<String> {
    pronounce(word)
        .unwrap_or_else(|error| panic!("{word} should pronounce: {error}"))
        .phonemes
        .into_iter()
        .map(str::to_string)
        .collect()
}

#[test]
fn contract_names_the_language() {
    let contract = load_contract();
    assert_eq!(contract.language, "Tshivenda");
    assert_eq!(contract.bcp47, "ve");
}

#[test]
fn every_inventory_letter_matches_the_contract() {
    let contract = load_contract();

    for entry in &contract.vowels {
        assert_eq!(
            phonemes(&entry.letters),
            entry.phonemes,
            "vowel {} should match the contract",
            entry.letters
        );
    }

    for entry in &contract.consonants {
        let mut expected = entry.phonemes.clone();
        expected.push("a".to_string());
        assert_eq!(
            phonemes(&format!("{}a", entry.letters)),
            expected,
            "consonant {} should match the contract",
            entry.letters
        );
    }
}

#[test]
fn the_contract_covers_the_whole_inventory() {
    let contract = load_contract();
    let mut listed: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for entry in contract.vowels.iter().chain(contract.consonants.iter()) {
        assert!(
            listed
                .insert(entry.letters.clone(), entry.phonemes.clone())
                .is_none(),
            "{} is listed twice in the contract",
            entry.letters
        );
    }

    let mut shipped = 0;
    for grapheme in inventory() {
        shipped += 1;
        let expected: Vec<String> = grapheme
            .phonemes
            .iter()
            .map(|phoneme| phoneme.to_string())
            .collect();
        assert_eq!(
            listed.get(grapheme.text),
            Some(&expected),
            "{} should be in the contract with the module phonemes",
            grapheme.text
        );
    }

    assert_eq!(
        shipped,
        listed.len(),
        "contract and module should list the same letters"
    );
}

#[test]
fn the_contract_marks_the_syllabic_nasals() {
    let contract = load_contract();
    assert_eq!(
        contract.syllabic_nasals.get("m").map(String::as_str),
        Some("m̩")
    );
    assert_eq!(
        contract.syllabic_nasals.get("n").map(String::as_str),
        Some("n̩")
    );

    let pronunciation = pronounce("mme").expect("mme should pronounce");
    assert_eq!(
        pronunciation.syllables.first().map(String::as_str),
        Some("m̩")
    );
}

#[test]
fn every_example_pronounces_as_recorded() {
    let contract = load_contract();
    assert!(!contract.examples.is_empty());

    for example in &contract.examples {
        let pronunciation = pronounce(&example.word)
            .unwrap_or_else(|error| panic!("{} should pronounce: {error}", example.word));
        assert_eq!(
            pronunciation.syllables, example.syllables,
            "{} should split as recorded",
            example.word
        );
    }
}

#[test]
fn foreign_letters_are_reported() {
    let contract = load_contract();
    for entry in contract.vowels.iter().chain(contract.consonants.iter()) {
        assert!(!entry.letters.contains(['c', 'q']));
    }
    assert_eq!(pronounce("qala"), Err(G2pError::UnknownLetter('q')));
}
