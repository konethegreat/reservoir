# venda-text

Rust library and CLI for Tshivenda text handling. This is the first layer of the Reservoir language platform: one definition of correct spelling that the API, the agents, the keyboard and the evaluation harness can all share.

## What it does

- Normalizes text to Unicode NFC, trims it and collapses whitespace.
- Folds the five Tshivenda letters to ASCII for forgiving search: `ḓ` to `d`, `ḽ` to `l`, `ṋ` and `ṅ` to `n`, `ṱ` to `t`.
- Tokenizes words while keeping punctuation and byte offsets.
- Loads a one-word-per-line lexicon and suggests near matches.
- Restores the five letters from a folded form when the lexicon has one unambiguous candidate, preserving lowercase, title case and uppercase.

## What it does not do yet

- Context-aware diacritic restoration. The current baseline is lexicon lookup only, and ambiguous words are left unchanged and reported.
- Speech, translation or text generation.
- A reviewed production vocabulary. `benchmarks/` and `../../data/lexicons/` are a test fixture and a Wiktionary seed respectively.

## Seed lexicon

`data/lexicons/wiktionary-ve.txt` contains 382 Venda lemmas fetched from English Wiktionary under CC BY-SA 4.0, with per-word provenance in the matching `.provenance.jsonl` file. Regenerate it with:

```sh
python data/scripts/fetch_wiktionary_lexicon.py
```

## Usage

```sh
cargo run -- normalize "ḓivha"
cargo run -- fold "Muṱa"
cargo run -- check --lexicon benchmarks/lexicon.tsv "ḓivha"
cargo run -- suggest --lexicon benchmarks/lexicon.tsv "divha"
cargo run -- restore --lexicon benchmarks/lexicon.tsv "Ndi a divha"
```

Commands read from stdin when no text argument is given:

```sh
echo "Ndi a divha" | cargo run -- restore --lexicon benchmarks/lexicon.tsv
```

## Testing

```sh
cargo test
```

The integration tests run the JSONL benchmark under `benchmarks/` and fail on any mismatch.

## Design

The decision and its boundaries are recorded in [ADR-0010](../../docs/adr/0010-venda-text-kernel.md). The architecture is described in [the text kernel page](../../docs/architecture/text-kernel.md).

## Licence

Apache-2.0, matching the rest of the repository.
