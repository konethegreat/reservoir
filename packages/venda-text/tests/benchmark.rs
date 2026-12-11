use std::fs;
use std::path::PathBuf;

use serde::Deserialize;
use venda_text::{Lexicon, fold, normalize, restore};

#[derive(Debug, Deserialize)]
struct OrthographyCase {
    id: String,
    input: String,
    normalized: String,
    folded: String,
}

#[derive(Debug, Deserialize)]
struct RestorationCase {
    id: String,
    input: String,
    restored: String,
    replaced: usize,
    ambiguous: usize,
    unknown: usize,
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("benchmarks")
        .join(name)
}

fn read_jsonl<T: for<'de> Deserialize<'de>>(name: &str) -> Vec<T> {
    let contents = fs::read_to_string(fixture(name)).expect("benchmark fixture should exist");
    contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("benchmark line should be valid JSON"))
        .collect()
}

#[test]
fn orthography_benchmark() {
    let cases: Vec<OrthographyCase> = read_jsonl("orthography.jsonl");
    assert!(!cases.is_empty());
    for case in cases {
        assert_eq!(
            normalize(&case.input),
            case.normalized,
            "normalize failed for {}",
            case.id
        );
        assert_eq!(
            fold(&case.input),
            case.folded,
            "fold failed for {}",
            case.id
        );
    }
}

#[test]
fn restoration_benchmark() {
    let lexicon = Lexicon::from_path(fixture("lexicon.tsv")).expect("lexicon should load");
    let cases: Vec<RestorationCase> = read_jsonl("restoration.jsonl");
    assert!(!cases.is_empty());
    for case in cases {
        let result = restore(&case.input, &lexicon);
        assert_eq!(result.text, case.restored, "restore failed for {}", case.id);
        assert_eq!(
            result.replaced, case.replaced,
            "replaced count failed for {}",
            case.id
        );
        assert_eq!(
            result.ambiguous.len(),
            case.ambiguous,
            "ambiguous count failed for {}",
            case.id
        );
        assert_eq!(
            result.unknown.len(),
            case.unknown,
            "unknown count failed for {}",
            case.id
        );
    }
}
