# Pronunciation and syllables

*Implemented 11 December 2026 in `packages/venda-text` as the `g2p` module. Decision recorded in [ADR-0012](../adr/0012-rule-based-segmental-pronunciation.md).*

The pronunciation module turns written Tshivenda into IPA phonemes and syllables. It is the base layer for reading names, prompting text to speech and scoring speech: every later feature starts from the same answer to "how does this spelling sound".

```sh
cargo run -q -- phonemes Tshivenḓa
# tʃʼ i v ɛ n̪ d̪ a
cargo run -q -- syllables Tshivenḓa
# tʃʼi-vɛ-n̪d̪a
```

## What it returns

- `phonemes`: the IPA tokens in order, one token per sound.
- `syllables`: the same tokens grouped into syllables, joined as strings.

Words are normalized to NFC first, so decomposed input gives the same answer as composed input. Case does not change the result. Input that is not one word, is empty, or uses a foreign letter is an error rather than a guess.

## Rules

1. **Table lookup.** Each letter or digraph maps to one or more IPA tokens. The longest match wins, so `thsh` is read as one sound before `ths`, `th` or `t` can match.
2. **Homorganic nasals.** In a syllable onset, a nasal takes the place of the consonant after it: [m] before labials, [n̪] before the dental letters, [ŋ] before velars, [ɲ] before palatals, [ɱ] before labiodentals, and [n] otherwise. This is why `nḓa` is [n̪d̪a] and `nka` is [ŋkʼa].
3. **Syllabic nasals.** `m` and `n` form their own syllable when the next syllable starts with the same letter: `mme` is [m̩-mɛ] and `nnḓu` is [n̩-n̪d̪u].
4. **`h` before `e`.** `h` is [h] before `e` and [ɦ] elsewhere.
5. **Maximal onsets.** Consonants between two vowels start the next syllable unless they are a nasal plus consonant, which stay together. Adjacent vowels are separate syllables.

The plain stops are ejective: `p` [pʼ], `t` [tʼ], `k` [kʼ], `ts` [tsʼ], `tsh` [tʃʼ] and `ṱ` [t̪ʼ]. The same letters with `h` are aspirated: `ph` [pʰ], `th` [tʰ], `kh` [kʰ], `ths` [tsʰ], `thsh` [tʃʰ], `pfh` [p̪fʰ] and `ṱh` [t̪ʰ]. This is the part most English-trained voices miss on Venda names.

## Letters

Vowels. The writing uses five letters for seven vowel qualities; `e` and `o` cover a close and an open vowel each, and this module emits the open value.

| Letter | IPA | Note |
|---|---|---|
| a | [a] | |
| e | [ɛ] | also [e] |
| i | [i] | |
| o | [ɔ] | also [o] |
| u | [u] | |

Consonants.

| Letters | IPA | Note |
|---|---|---|
| b | [b] | |
| bv | [b̪v] | |
| bw | [bɣʷ] | also [bj] by dialect |
| d | [d] | |
| dz | [dz] | |
| dzh | [dʒ] | |
| dzw | [dzʷ] | |
| ḓ | [d̪] | dental |
| f | [f] | |
| fh | [ɸ] | |
| g | [ɡ] | |
| h | [ɦ] | [h] before e |
| hw | [hʷ] | also [ɣʷ] |
| j | [j] | foreign words and names |
| k | [kʼ] | ejective |
| kh | [kʰ] | aspirated |
| khw | [kʷʰ] | |
| l | [l] | heard as [l] or [ɺ] |
| ḽ | [l̪] | dental |
| m | [m] | syllabic [m̩] before m |
| n | [n] | syllabic [n̩] before n |
| ng | [ŋɡ] | |
| ny | [ɲ] | |
| nz | [ndz] | |
| ṋ | [n̪] | dental |
| ṅ | [ŋ] | |
| ṅw | [ŋʷ] | |
| p | [pʼ] | ejective |
| ph | [pʰ] | aspirated |
| pf | [p̪f] | |
| pfh | [p̪fʰ] | |
| r | [ɾ] | |
| s | [s] | |
| sh | [ʃ] | |
| sw | [ʂ] | |
| t | [tʼ] | ejective |
| th | [tʰ] | aspirated |
| ths | [tsʰ] | |
| thsh | [tʃʰ] | |
| ts | [tsʼ] | ejective |
| tsh | [tʃʼ] | ejective |
| tsw | [tsʷ] | |
| ty | [c] | |
| ṱ | [t̪ʼ] | dental, ejective |
| ṱh | [t̪ʰ] | dental, aspirated |
| v | [v] | |
| vh | [β] | bilabial |
| w | [w] | |
| x | [x] | |
| xw | [xʷ] | |
| y | [j] | |
| z | [z] | |
| zh | [ʒ] | |
| zw | [ʐ] | |

## Examples

| Word | Syllables |
|---|---|
| Tshivenḓa | tʃʼi-vɛ-n̪d̪a |
| Vhavenda | βa-vɛ-nda |
| ḓivha | d̪i-βa |
| muṱa | mu-t̪ʼa |
| mme | m̩-mɛ |
| nnḓu | n̩-n̪d̪u |
| ṅwe | ŋʷɛ |
| muthu | mu-tʰu |
| vhathu | βa-tʰu |
| Makhado | ma-kʰa-dɔ |

## What it does not do

- **Tone.** Tshivenda tone is lexical and the orthography does not mark it. The output has no tone, and the module does not guess one.
- **Close and open mid vowels.** Spelling does not distinguish [e] from [ɛ] or [o] from [ɔ], so the module always emits the open value.
- **Full morphophonology.** Homorganic assimilation covers the common cases, but consonant changes caused by prefixes and suffixes are not modelled.
- **Audio.** No recordings are stored or generated; this is a text analysis.

## Contract and tests

`data/phonology/tshivenda.json` holds the inventory, the rules, the syllabic nasal marks and the example words. `packages/venda-text/tests/phonology_contract.rs` checks that the table and the code agree in both directions and that every example splits as recorded. A new letter or digraph needs a source and a contract entry, not a guess.

## Sources

- Poulos 1990, *A linguistic analysis of Venda*, as cited by the [Venda language](https://en.wikipedia.org/wiki/Venda_language) article on Wikipedia, fetched 2026-12-11.
- The example words are public place names and dictionary words. The module stores no personal data.
