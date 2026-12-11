# data

Taxonomies, manifests and **synthetic** seed/example data.

> ⚠️ **No real community knowledge, personal information or audio belongs in this repository.** Real data lives only in the access-controlled production system. Local development data goes in `data/local/` (git-ignored).

- `seed/`: clearly marked examples that illustrate the schema. Anything under `seed/` is placeholder content unless a file states otherwise and cites its source and licence.
- `lexicons/`: generated word lists with a licence header and a separate provenance file per word. `wiktionary-ve.txt` is a seed lexicon of Venda lemmas from English Wiktionary (CC BY-SA 4.0), not a reviewed dictionary.
- `keymap/`: the character contract shared by keyboards and typing tools. `tshivenda.json` holds the five Tshivenda letters with their case pairs, combining marks and folded keys, and `tests/keymap_contract.rs` in `venda-text` checks it against the kernel.
- `phonology/`: the pronunciation contract. `tshivenda.json` maps every letter and digraph to IPA, records the context rules and lists example words with their syllables; `tests/phonology_contract.rs` in `venda-text` pins it to the code. Source: Poulos 1990, as cited by the Venda language article on Wikipedia.
- `scripts/`: the standard-library-only generators for files under `lexicons/`. Rerun a script instead of hand-editing its output.
- Dataset manifests (future) record source, licence and checksum for every imported dataset. See [data sources](../docs/research/data-sources.md).
