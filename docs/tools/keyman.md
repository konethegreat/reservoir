# Venda keyboard for Keyman

[Keyman](https://keyman.com/) is a free, open source keyboard system for Windows, macOS, Linux, Android, iOS and the web. This package adds the five Tshivenda letters to your current keyboard without replacing it.

## Install

1. Build the package from `keyboards/keyman` with the commands in `keyboards/keyman/README.md`, or use a package someone shares with you.
2. Open `build/tshivenda.kmp` with Keyman on Windows or macOS.
3. Select Tshivenda from the Keyman menu.

The package is associated with the Tshivenda language tag `ve`.

## Keys

| Letter | Keys |
|---|---|
| ḓ | Right Alt + D |
| Ḓ | Right Alt + Shift + D |
| ḽ | Right Alt + L |
| Ḽ | Right Alt + Shift + L |
| ṋ | Right Alt + N |
| Ṋ | Right Alt + Shift + N |
| ṱ | Right Alt + T |
| Ṱ | Right Alt + Shift + T |
| ṅ | Right Alt + ' then N |
| Ṅ | Right Alt + ' then Shift + N |

On a Mac, Right Alt is the Right Option key. Every other key types normally. Each rule inserts the composed Unicode character, so the output is already NFC-normalized.

The package ships an on-screen keyboard. Open it from the Keyman menu and hold Right Alt to see where the five letters sit, so you do not have to memorise the table.

## What it does not do

- It does not restore a plain spelling. Typing `divha` stays `divha`; the [text kernel](../architecture/text-kernel.md) offers `restore` separately.
- It does not include a phone touch layout yet. The five letters sit behind Right Alt, which a phone keyboard needs a dedicated layout for.

## For contributors

The keyboard source is `keyboards/keyman/source/tshivenda.kmn` and the on-screen keyboard is `keyboards/keyman/source/tshivenda.kvks`. Their outputs must match the shared [key map contract](../architecture/text-kernel.md#key-map-contract) in `data/keymap/tshivenda.json`; `packages/venda-text/tests/keyman_keyboard.rs` fails if they drift. Windows, macOS, Linux and web are compiled; a mobile touch layout and typist testing for key placement come next, as the [keyboard survey](../research/keyboards.md) records.
