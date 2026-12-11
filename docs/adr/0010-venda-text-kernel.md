# ADR-0010: Tshivenda text kernel in Rust

- **Status:** Accepted
- **Date:** 2026-12-11
- **Deciders:** @konethegreat

## Context

Tshivenda writes five letters that most keyboards do not have: `ḓ`, `ḽ`, `ṋ`, `ṱ` (circumflex below) and `ṅ` (dot above). People type them inconsistently or drop them entirely. The same word can arrive as `ḓivha`, `divha`, `d̤ivha` or a decomposed sequence, and every search, model and dataset inherits the noise.

The 2026 speech research makes the priority clearer. A fine-tuned Whisper model plateaus after about 150 hours of Tshivenda speech, and the remaining errors are dominated by spelling, names, code-switching and domain vocabulary. More read audio will not fix those. A shared definition of correct spelling, a lexicon and an evaluation set will.

Every layer needs this definition:

- Search needs a folded key so `divha` finds `ḓivha`.
- A keyboard needs to emit the right code points.
- Diacritic restoration needs a lexicon and a target.
- Speech and translation evaluation need one normalization before scoring.
- The API, the agents and the mobile app must agree, or the data drifts.

[ADR-0003](0003-polyglot-stack.md) places the core in Rust and forbids shared in-process FFI between areas without a new decision. The kernel must respect that boundary.

## Options considered

1. **Python prototype only.** Fastest to write and fits the ML lane, but every parser and CLI would then be rewritten in Rust for the core, and the two implementations would drift.
2. **TypeScript web-first.** A quick browser demo, but it does not serve the offline mobile app or the Rust core, and it puts the language contract in the wrong lane.
3. **Rust library and CLI in `packages/venda-text`.** Portable, fast, testable, and in the core's lane. Web and mobile can call it later through WASM or FFI, but only after an ADR justifies that boundary.
4. **Ad hoc normalization in each consumer.** Cheapest today, most expensive later. This is the failure mode the kernel exists to prevent.

## Decision

Build a standalone Rust crate and CLI in [`packages/venda-text`](../../packages/venda-text/README.md):

- Normalize to Unicode NFC, trim and collapse whitespace.
- Fold `ḓ` to `d`, `ḽ` to `l`, `ṋ` and `ṅ` to `n`, `ṱ` to `t` for search. Lowercase first so uppercase and title case fold correctly.
- Tokenize with byte offsets so punctuation and spacing survive restoration.
- Load a one-word-per-line lexicon that rejects non-NFC and multi-word entries.
- Suggest near matches with Levenshtein distance over folded forms.
- Restore the five letters from a folded form when the lexicon has exactly one candidate. Leave ambiguous words unchanged and report them. Preserve lowercase, title case and uppercase.

The first benchmark is a JSONL fixture for orthography and restoration. It is a test harness, not a linguistic authority. A reviewed benchmark and a production lexicon come from NCHLT and Swivuriso with licence and review metadata.

Consumers integrate in one of two ways:

- Rust code links the crate directly.
- Python agents and other services call the `venda-text` CLI. This is a process boundary, not FFI.

WASM for the web or FFI for Flutter requires a separate ADR.

## Consequences

Good:

- One definition of Tshivenda spelling for search, keyboards, agents and evaluation.
- Normalization and folding are cheap, deterministic and testable without a model.
- The benchmark makes every later model comparable.
- The crate compiles to a small binary and has one dependency.

Bad:

- The project takes on a Rust package and its maintenance cost.
- Lexicon-based restoration cannot resolve words that are missing from the lexicon or genuinely ambiguous in context. That limitation is visible in the output instead of being hidden.
- A real lexicon requires a data pipeline, licence checks and custodian review.

Neutral:

- The CLI is a temporary integration surface for non-Rust consumers. An API endpoint or a WASM build can replace it later without changing the normalization rules.

## Validation

- Unit tests cover NFC composition, whitespace, folding, tokenization, lexicon validation, suggestions, case preservation and ambiguity.
- The benchmark runs in CI on every push that touches the package.
- Target for v0: every orthography fixture passes, every restoration fixture matches its expected text and counts, and no ambiguous word is silently changed.

Revisit when the first context-aware restoration model lands, when a WASM or FFI boundary is proposed, or when the reviewed lexicon replaces the test fixture.
