# Tshivenda text kernel

*Status: v0 implemented 11 December 2026. Decision recorded in [ADR-0010](../adr/0010-venda-text-kernel.md). Code in [`packages/venda-text`](../../packages/venda-text/README.md).*

## Why this layer exists

The five Tshivenda letters `ḓ`, `ḽ`, `ṋ`, `ṱ` and `ṅ` are missing from standard keyboards. People type `divha` for `ḓivha`, or paste a decomposed form that looks correct but is a different byte sequence. Search, spellcheck, speech scoring and translation all inherit that noise unless one layer defines the canonical form.

The kernel is that layer. It sits below every other language feature:

```mermaid
flowchart LR
    API[Core API] --> K[Text kernel]
    AG[Agents and evaluation] --> K
    KB[Keyboard and mobile input] --> K
    K --> SRCH[Search key]
    K --> LEX[Lexicon and spellcheck]
    K --> REST[Diacritic restoration]
    K --> EVAL[Normalized evaluation]
```

## Pipeline

```mermaid
flowchart LR
    IN[Input text] --> NFC[Unicode NFC]
    NFC --> WS[Trim and collapse whitespace]
    WS --> TOK[Tokenize with offsets]
    TOK --> FOLD[Fold five letters]
    TOK --> LOOK[Lexicon lookup]
    LOOK --> REST[Restore or suggest]
    FOLD --> KEY[Search key]
```

1. **NFC.** Compose decomposed sequences so `d` plus a combining circumflex below becomes `ḓ`.
2. **Whitespace.** Trim the ends and collapse runs of whitespace to one space.
3. **Tokenize.** Keep words, apostrophes and byte offsets. Punctuation and spacing stay outside the token so restoration can rebuild the original layout.
4. **Fold.** Lowercase, then map the five letters to ASCII. This is the forgiving search key.
5. **Look up.** Find lexicon candidates by folded form.
6. **Restore or suggest.** Replace a token only when the lexicon has one candidate. Report ambiguity instead of guessing.

## Letters

| Letter | Code point | Decomposed form | Folded key |
|---|---|---|---|
| `ḓ` | U+1E13 | `d` + U+032D | `d` |
| `ḽ` | U+1E3D | `l` + U+032D | `l` |
| `ṋ` | U+1E4B | `n` + U+032D | `n` |
| `ṱ` | U+1E71 | `t` + U+032D | `t` |
| `ṅ` | U+1E45 | `n` + U+0307 | `n` |

Uppercase forms (`Ḓ`, `Ḽ`, `Ṋ`, `Ṱ`, `Ṅ`) are handled by lowercasing before the fold. Folding is for search and comparison, not for display. The original spelling is preserved in the lexicon and in restored output.

## API surface

The crate exposes:

- `normalize(text)` for NFC and whitespace.
- `fold(text)` for the search key.
- `tokens(text)` and `token_spans(text)` for tokenization.
- `Lexicon::from_path` and `Lexicon::from_tsv` for a one-word-per-line lexicon.
- `Lexicon::suggest` for near matches over folded forms.
- `restore(text, lexicon)` for the lexicon baseline, with `replaced`, `ambiguous` and `unknown` counts.
- `pronounce(word)` for IPA phonemes and syllables, with `phonemes` and `syllables` vectors.

The CLI mirrors the same operations: `normalize`, `fold`, `phonemes`, `syllables`, `check`, `suggest` and `restore`.

## Restoration behaviour

The v0 baseline is deliberately conservative:

- If the token is already a lexicon entry, keep it.
- If exactly one original folds to the token, replace it and preserve the case pattern.
- If several originals fold to the token, leave it unchanged and add it to `ambiguous`.
- If nothing matches and the token has no Tshivenda letters, add it to `unknown`.
- If nothing matches but the token already has Tshivenda letters, leave it alone without calling it unknown.

This makes coverage measurable. A context-aware model can replace the lookup later without changing the interface or the benchmark.

## Evaluation

The package ships two JSONL benchmarks:

- `orthography.jsonl` checks normalization and folding, including decomposed input, uppercase and whitespace.
- `restoration.jsonl` checks restored text and the replaced, ambiguous and unknown counts.

Both run in CI. The fixture is a test harness, not a dictionary. The first reviewed benchmark will come from NCHLT and Swivuriso text with an explicit licence and a custodian review record.

## Seed lexicon

`data/lexicons/wiktionary-ve.txt` holds 382 Tshivenda lemmas fetched from the English Wiktionary category `Category:Venda lemmas`, with one word per line and CC BY-SA 4.0 attribution in the header. Each word has a record in `wiktionary-ve.provenance.jsonl` with its source page, licence and fetch date. `tests/seed_lexicon.rs` loads the file through the same parser the service uses and checks that known words restore and that ambiguity stays visible.

Regenerate it with Python 3 and the standard library only:

```sh
python data/scripts/fetch_wiktionary_lexicon.py
```

The script drops multi-word entries, affixes and single-letter lemmas and reports what it skipped. This is a seed, not a reviewed lexicon: Wiktionary senses vary in quality, so the file is useful for coverage and spellcheck experiments, not for authority.

## Key map contract

`data/keymap/tshivenda.json` is the single source for the five letters across every typing surface. Each entry records the lowercase and uppercase character, its base letter and combining mark, and the folded key the kernel uses:

| Lower | Upper | Base and mark | Folded key |
|---|---|---|---|
| `ḓ` | `Ḓ` | `d` + U+032D | `d` |
| `ḽ` | `Ḽ` | `l` + U+032D | `l` |
| `ṋ` | `Ṋ` | `n` + U+032D | `n` |
| `ṱ` | `Ṱ` | `t` + U+032D | `t` |
| `ṅ` | `Ṅ` | `n` + U+0307 | `n` |

`tests/keymap_contract.rs` loads the file and checks it against the kernel: every character is a single NFC code point, the uppercase form is the code point one lower, the decomposed form is the base letter plus the recorded mark, and `fold` agrees with the file for both cases. A keyboard that reads this map and a kernel that folds the same characters cannot drift apart without a test failing.

The web palette at [Venda typing](../tools/typing.md) and the [Keyman package](../tools/keyman.md) insert the same characters directly. The [typing and keyboard survey](../research/keyboards.md) records the remaining keyboard steps that consume the contract.

## Pronunciation

`pronounce(word)` maps the orthography to IPA phonemes and syllables. The inventory comes from Poulos 1990, is stored in `data/phonology/tshivenda.json` and is pinned to the code by tests. It covers syllabic nasals, homorganic nasal assimilation and the `h` rule, but not tone or the close and open value of `e` and `o`. Details and examples are on the [pronunciation page](phonology.md); the decision is [ADR-0012](../adr/0012-rule-based-segmental-pronunciation.md).

## Integration boundaries

- **Rust core and services** link the crate.
- **Python agents and evaluation** call the CLI. This is a process boundary, not in-process FFI, so it respects [ADR-0003](../adr/0003-polyglot-stack.md).
- **Web** will need a WASM build. **Flutter** will need FFI or a small native binding. Both require a new ADR before implementation.

## Out of scope for v0

- Context-aware diacritic restoration.
- A production lexicon or spellchecker.
- Speech recognition, synthesis and translation.
- A phone touch keyboard. The key map contract above is fixed and tested and the desktop Keyman keyboard consumes it; the touch layout and the Flutter keyboard follow once typists agree on placement.

## Related

- [ADR-0010](../adr/0010-venda-text-kernel.md)
- [ADR-0012](../adr/0012-rule-based-segmental-pronunciation.md)
- [Pronunciation and syllables](phonology.md)
- [Tshivenda language technology research](../research/tshivenda-language-technology.md)
- [AI agents](ai-agents.md)
- [Data model](data-model.md)
