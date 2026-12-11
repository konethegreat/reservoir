# Tshivenda typing and keyboards

*Status: survey, December 2026. Sources and fetch dates at the bottom. Mark anything here as unverified until you have tested it on the target device.*

Tshivenda needs five letters that a US keyboard does not produce: `ḓ`, `ḽ`, `ṋ`, `ṱ` (circumflex below) and `ṅ` (dot above), plus their capitals. Everything else in this survey follows from those five characters.

## What exists today

| Approach | What it gives | Limits |
|---|---|---|
| OS character pickers and copy-paste | Unicode code points exist and render with fonts that cover Latin Extended Additional, such as DejaVu or Gentium. [africanlanguages.com/venda](https://africanlanguages.com/venda/) documents Windows Character Map, the macOS Character Palette and OpenOffice's Insert Special Character dialog. | Inserting one letter takes several clicks. No typing flow. |
| South African Keyboard (translate.org.za) | A Windows driver from 2006 that covered all 11 official South African languages, including Venda. Still recommended by africanlanguages.com. | Last documented release is from 2006. Current maintenance and Windows 11 support are unverified. |
| [Keyman](https://keyman.com/) | Free, open source keyboard system for Windows, macOS, Linux, Android, iOS and the web. The SIL Pan Africa keyboards (positional and mnemonic, MIT licence, v1.2.1 updated 2024-12-02) target Latin-script African languages. | The Pan Africa keyboard's supported language list does not include Venda (`ven`). A Tshivenda user must remap keys or install a custom keyboard. |
| African Keyboard (Android) | Play Store app that adds special characters for African languages written in Latin script. | The store listing captured on 2026-12-11 does not name Tshivenda. Coverage is unverified. |

We did not find a published Tshivenda-specific layout in this survey. If one exists, record it here before building another.

## What is missing

1. **A reachable layer.** The five letters are never on a primary key. On phones they sit behind a long-press menu; on desktop they need a character picker or a remapped keyboard.
2. **A path from plain typing.** A typist who writes `divha` has no tool that offers `ḓivha`. The kernel can do this, but nothing exposes it while typing.
3. **One key map across surfaces.** Web, Keyman, Windows and Flutter would each invent their own mapping unless the map lives in one place.
4. **NFC discipline at the keyboard.** `ḓ` is U+1E13; a decomposed `d` plus U+032D looks the same but compares differently. A keyboard must emit the composed code points, and the kernel normalizes anyway.

## Plan

Order matters: lock the map first, then ship the smallest useful typing surface, then package native keyboards.

1. **Key map contract.** Landed in `data/keymap/tshivenda.json`: the five letters, their case pairs, combining marks and folded keys, checked against the kernel by `tests/keymap_contract.rs`. Key placement on a toggle or deadkey layer is still open.
2. **Web typing page.** Landed at [Venda typing](../tools/typing.md): a five-letter palette that inserts the composed code points, plus a note on plain typing and restoration. No install, no duplicated kernel logic.
3. **Keyman package.** Landed for Windows, macOS, Linux and web in `keyboards/keyman`: Right Alt plus the base letter for the circumflex letters, and Right Alt plus apostrophe then N for the dot above. The package builds with `@keymanapp/kmc` and ships an on-screen keyboard (`tshivenda.kvks`) so the hidden layer is discoverable. A phone touch layout is next, once typists agree on placement.
4. **Flutter keyboard.** The app keyboard reuses the same map and calls `restore`. The text kernel page already records that web and Flutter integration need a new ADR before implementation.

## Open questions

- Which keys should carry the five letters? Test with typists before deciding; frequency data from the seed lexicon and later corpora can inform, not dictate, the layout.
- Does `ṅ` belong on the same layer as the circumflex letters, or on its own deadkey? It is a different diacritic and much rarer in the current lexicon.
- Should the keyboard auto-restore while typing, or offer restoration as an explicit action? Auto-restore can surprise a user who means `tala` and gets `ṱala`.

## Sources

- [africanlanguages.com/venda](https://africanlanguages.com/venda/), page copyright 2003-2016, fetched 2026-12-11.
- [Keyman: Pan Africa Positional (SIL)](https://keyman.com/keyboards/sil_pan_africa_positional), v1.2.1, last updated 2024-12-02, fetched 2026-12-11.
- [Keyman](https://keyman.com/), free and open source, fetched 2026-12-11.
- [IOL: Keyboard caters for all 11 SA languages](https://iol.co.za/technology/2006-10-10-keyboard-caters-for-all-11-sa-languages/), 2006-10-10, fetched 2026-12-11.
- [African Keyboard on Google Play](https://play.google.com/store/apps/details?id=eu.dominicweb.africankeyboard&hl=en_ZA), fetched 2026-12-11.
