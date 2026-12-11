# Type Tshivenda

Tshivenda uses five letters that most keyboards do not produce: `ḓ`, `ḽ`, `ṋ`, `ṱ` and `ṅ`. Type in the box below and use the palette to insert them. The palette inserts the composed Unicode character, not a base letter with a combining mark, so the text stays NFC-normalized.

<div class="venda-typing" id="venda-typing">
  <label for="venda-typing-input">Your text</label>
  <textarea id="venda-typing-input" placeholder="Ndi a ..." spellcheck="false"></textarea>
  <div class="keys" role="group" aria-label="Lowercase Tshivenda letters">
    <button type="button" data-letter="ḓ">ḓ</button>
    <button type="button" data-letter="ḽ">ḽ</button>
    <button type="button" data-letter="ṋ">ṋ</button>
    <button type="button" data-letter="ṱ">ṱ</button>
    <button type="button" data-letter="ṅ">ṅ</button>
  </div>
  <div class="keys" role="group" aria-label="Uppercase Tshivenda letters">
    <button type="button" data-letter="Ḓ">Ḓ</button>
    <button type="button" data-letter="Ḽ">Ḽ</button>
    <button type="button" data-letter="Ṋ">Ṋ</button>
    <button type="button" data-letter="Ṱ">Ṱ</button>
    <button type="button" data-letter="Ṅ">Ṅ</button>
  </div>
  <button type="button" data-copy>Copy text</button>
  <p data-status aria-live="polite"></p>
</div>

## Code points

| Letter | Code point | Character |
|---|---|---|
| ḓ | U+1E13 | LATIN SMALL LETTER D WITH CIRCUMFLEX BELOW |
| ḽ | U+1E3D | LATIN SMALL LETTER L WITH CIRCUMFLEX BELOW |
| ṋ | U+1E4B | LATIN SMALL LETTER N WITH CIRCUMFLEX BELOW |
| ṱ | U+1E71 | LATIN SMALL LETTER T WITH CIRCUMFLEX BELOW |
| ṅ | U+1E45 | LATIN SMALL LETTER N WITH DOT ABOVE |

The capitals are the same letters with the code point one lower: Ḓ U+1E12, Ḽ U+1E3C, Ṋ U+1E4A, Ṱ U+1E70, Ṅ U+1E44.

## Typing without the palette

If you type `divha`, `luga`, `nwa` or `tala` with a plain keyboard, the text kernel can restore the intended Tshivenda spelling when the word is unambiguous in its lexicon. That is the `restore` command today, and it is the behaviour the keyboard work will build on. Ambiguous words such as `tala` and `ṱala` stay unchanged and are reported, not guessed.

See the [text kernel](../architecture/text-kernel.md) for the rules, including the shared [key map contract](../architecture/text-kernel.md#key-map-contract) this palette follows, and the [typing and keyboard survey](../research/keyboards.md) for what exists on Windows, Android and Keyman today. If you want the letters on a desktop keyboard instead of this page, the [Keyman package](keyman.md) adds them with Right Alt.
