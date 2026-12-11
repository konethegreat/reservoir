# ADR-0012: Rule-based segmental pronunciation for Tshivenda

- **Status:** Accepted
- **Date:** 2026-12-11
- **Deciders:** @konethegreat

## Context

Pronunciation of Venda names and words is the owner's first priority for the language platform. Text to speech, name lookup, speech scoring and translation prompting all need one answer to "how does this spelling sound" before any model, voice or product can be trusted.

The orthography is regular enough to answer that question with rules. Each letter or digraph maps to a consonant or vowel, with three context rules on top: a nasal takes the place of the consonant that follows it, `m` and `n` can be syllabic, and `h` softens before `e`. The plain stops `p`, `t`, `k`, `ts`, `tsh` and `ṱ` are ejective, and the digraphs `ph`, `th`, `kh`, `ths`, `thsh`, `pfh` and `ṱh` are aspirated. The dental letters `ṱ`, `ḓ`, `ḽ` and `ṋ` and the bilabial `vh` are easy to lose with an English-trained voice, and they matter for names.

The writing system leaves two things unmarked: tone, which is lexical, and the close or open value of `e` and `o`. A segmental module can still be correct about what it claims and state what it omits.

## Options considered

1. **Train a neural grapheme-to-phoneme model.** Needs a parallel spelling and phoneme corpus that does not exist for Tshivenda today. Expensive to build, hard to inspect, and premature before a reviewed benchmark exists.
2. **Call a closed pronunciation API.** Rejected by [ADR-0011](0011-no-closed-critical-dependency.md): the critical path stays own code.
3. **A rule table and syllabifier in `venda-text`.** Deterministic, inspectable, zero new dependencies, and testable against a public inventory. Ambiguities stay explicit.
4. **Ship nothing until a speech model is trained.** Leaves the keyboard and the kernel without a pronunciation layer and blocks name work behind a large data effort.

## Decision

Add a segmental grapheme-to-phoneme module to `venda-text`:

- The inventory comes from Poulos 1990 as reproduced by the Venda language article on Wikipedia, with every letter, digraph and phoneme listed in `data/phonology/tshivenda.json`.
- The module emits IPA tokens, splits words into syllables using maximal onsets, applies homorganic nasal assimilation and syllabic `m` and `n`, and reads `h` as [h] before `e`.
- The contract file is pinned to the code by `tests/phonology_contract.rs` in both directions, so the table and the module cannot drift.
- `e` and `o` emit the open values [ɛ] and [ɔ] because the writing does not distinguish the close variants.
- Tone is out of scope and stays out of the output rather than guessing.
- The CLI exposes `phonemes` and `syllables` so the Python and shell layers can use it at the process boundary.

## Consequences

Good: the pronunciation answer is deterministic, free, inspectable and independent of any vendor. Names and dictionary words share one analysis. The JSON contract gives TTS and benchmark work a stable input.

Harder: the module has no tone, no morphological conditioning and no way to settle the close or open `e` and `o` from spelling alone. Homorganic assimilation covers the common prefixes but is not a full morphophonology. Custodians must review the examples before this is called authoritative.

Watch: keep the inventory sourced. A new letter or digraph needs a citation and a contract test, not a hunch.

## Validation

- `cargo test` pins every letter in the contract and ten example words.
- The examples avoid personal data and come from public names and dictionary words.
- A custodian review of the IPA and syllabification is the gate before any voice or scoring feature depends on it.
