# Tshivenda keyboard for Keyman

A Keyman keyboard that adds the five Tshivenda letters to a standard keyboard. It targets Windows, macOS, Linux and the web. The characters come from the shared [key map contract](../../data/keymap/tshivenda.json).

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

On a Mac, Right Alt is the Right Option key. Rules without Right Alt are not captured, so the keyboard leaves normal typing alone.

The package includes an on-screen keyboard. Open it from the Keyman menu and hold Right Alt (Right Option on a Mac) to see the letter layer, so new typists can find the five letters without memorising the table.

## Build

Requires Node.js and the Keyman compiler. Tested with `@keymanapp/kmc` 18.0.255. Run the build from this folder so the project can find its `source/` files:

```sh
npx --yes @keymanapp/kmc build tshivenda.kpj
```

`build/tshivenda.kmp` is the installable package. `build/tshivenda.js` is the KeymanWeb build and `build/tshivenda.kvk` is the on-screen keyboard. All land in the git-ignored `build/` folder. The `.kpj` must sit next to `source/`, not inside it, or the compiler cannot find the package file.

## Install

Open `build/tshivenda.kmp` with Keyman, or share it with a Keyman user. The package associates the keyboard with the Tshivenda language tag `ve`.

## Scope

- Desktop and web targets only for now. A phone touch layout is a separate unit, because key placement and long-press behaviour need typist testing first. The on-screen keyboard covers desktop users.
- The keyboard inserts characters. It does not restore plain spellings; that stays with the `restore` command in `venda-text`.

`packages/venda-text/tests/keyman_keyboard.rs` checks every output in `source/tshivenda.kmn` and every key in `source/tshivenda.kvks` against `data/keymap/tshivenda.json`, so the keyboard, the on-screen keyboard and the kernel cannot drift apart without a failing test.
