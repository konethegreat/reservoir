# Languages

*Status: initial survey, October 2026. Resource-availability findings come from the sources linked below; **(verify)** marks items to confirm.*

## Scope

South Africa recognises **12 official languages** — English, Afrikaans, isiZulu, isiXhosa, isiNdebele, Sesotho, Sesotho sa Leboa (Sepedi), Setswana, siSwati, Tshivenda, Xitsonga, and South African Sign Language (official since 2023) — plus the Khoi, Nama and San languages recognised in the Constitution (e.g. Khoekhoegowab, N|uu, ǃXun). Reservoir aims to cover all, in phases.

## Principle: languages are not translations

Plant names, kinship terms, ritual vocabulary and proverbs often have **no equivalent** in English. The data model stores names *per language as primary entries* (with orthography, dialect, audio and contributor), not as translations of an English field. See [data model](../architecture/data-model.md).

## Technology availability (what we found)

| Language | Notes from initial survey |
|---|---|
| **isiZulu, isiXhosa** | Supported by Lelapa AI's InkubaLM; Nguni morphological analysers/taggers from NWU/SADiLaR; covered by Sunbird's 51-language Whisper adaptation |
| **Afrikaans** | Best resourced of the group; Common Voice Scripted Speech 25.0 includes an Afrikaans dataset; Whisper trained on ~4 hours |
| **Setswana** | Common Voice 25.0 has a small Setswana dataset (~5 h, 17 speakers); covered by Sunbird Whisper adaptation |
| **Sesotho** | SADiLaR morphological annotations exist; NLP/ASR coverage appears thinner |
| **isiNdebele, siSwati** | Some NWU/SADiLaR annotation work for the Nguni languages; otherwise sparse **(verify)** |
| **Sepedi** | Still thin in the sources surveyed; the priority for data collection and for avoiding over-reliance on generic models **(verify)** |
| **Xitsonga** | The 2026 Swivuriso corpus adds about 500 hours of speech under CC BY 4.0; text and speech tooling still need work **(verify)** |
| **Tshivenda** | The 2026 Swivuriso corpus adds about 251 hours of speech under CC BY 4.0 (about 104 speakers); NCHLT adds about 56 hours; Common Voice is effectively empty; no open TTS voice was found; MzansiLM and Zabantu-XLM-R provide small text baselines. The practical gaps are orthography tooling, domain vocabulary, an open voice and a public benchmark. See [Tshivenda language technology](tshivenda-language-technology.md). |
| **SASL** | Separate modality; requires video/sign-recognition research and Deaf community leadership |
| **Khoi & San languages** | Very small speaker populations, some critically endangered; require community-led, non-extractive approaches |

Key external resources:

- [SADiLaR](https://www.sadilar.org/) — national digital language resource centre; catalogue freely available for research
- [Swivuriso / African Next Voices](https://huggingface.co/datasets/dsfsi-anv/za-african-next-voices) - 3,000-hour South African speech corpus (2026), CC BY 4.0, includes Tshivenda
- [Masakhane](https://www.masakhane.io/) — grassroots African NLP research community
- [Lelapa AI](https://lelapa.ai/) — InkubaLM (0.4B, isiZulu/isiXhosa/Swahili/Yoruba/Hausa) and Vulavula speech/text services
- [MzansiText and MzansiLM](https://arxiv.org/pdf/2603.20732) — open corpus and decoder-only model for South African languages (2026)
- [Mozilla Common Voice](https://commonvoice.mozilla.org/) — open speech datasets (coverage varies by language and release)
- [Sunbird AI Whisper adaptation](https://salt.sunbird.ai/models/asr-whisper-51-african-languages/): ASR for 51 African languages incl. Afrikaans, Tswana, Xhosa, Zulu

## Vendor and open-model assessment (December 2026)

Polytranslator was suggested as a possible translation API. Its public language endpoint ([`/api/v1/languages`](https://www.polytranslator.com/api/v1/languages)) lists `ven_Latn` as "Venda" with `low_resource: true`, so the language is genuinely offered. Text costs 1 credit per 1,000 characters on the Fast tier and 3 on Advanced, with prepaid packs from $9.99 for 300 credits.

It is still not adopted. It is a closed hosted service with no self-hosting or offline option. Its [privacy policy](https://www.polytranslator.com/privacy/) (13 October 2026) says uploaded files and translations are stored indefinitely and that deleting an account does not delete stored files, while its API documentation says files are retained for 30 days. That contradiction alone rules it out for community material. The decision is recorded in [ADR-0011](../adr/0011-no-closed-critical-dependency.md).

Open coverage, verified from the sources below:

| Option | Venda coverage | Licence | Role |
|---|---|---|---|
| NLLB-200 | No. `ven_Latn` is absent from the FLORES-200 table; `vec_Latn` is Venetian, not Venda. | CC BY-NC 4.0 (600M card) | Not covered out of the box |
| M2M-100 | No. The 100-language list has no `ven`. | Not stated on the model card | Not covered out of the box |
| MADLAD-400 | Corpus includes `ve` (about 79.4K clean sentences). Translation target support is not stated. | Apache 2.0 | Best open lead for a fine-tune |
| MzansiLM 125M | Yes, pretrained on MzansiText including `ven`. It is a base language model, not a translator. | Apache 2.0 | Open South African base model |
| InkubaLM 0.4B | No | CC BY-NC 4.0 | Not applicable |
| MMS-TTS, Piper, XTTS-v2 | No open Venda voice found | Varies | Train a voice from recorded speech |

Sources: [FLORES-200 table](https://github.com/facebookresearch/flores/blob/main/flores200/README.md), [MADLAD-400-3B](https://huggingface.co/google/madlad400-3b-mt), [MzansiLM-125M](https://huggingface.co/uctnlp/mzansilm-125m), [MMS-TTS](https://huggingface.co/facebook/mms-tts), [Piper voices](https://github.com/rhasspy/piper/blob/master/VOICES.md), [XTTS-v2](https://huggingface.co/coqui/XTTS-v2).

Translation quality for Venda is untested in every open option above. Any model output needs native-speaker review against a public benchmark before it ships.

## Implications

1. **We cannot assume a single multilingual LLM handles all languages well.** The AI layer is provider-agnostic with per-language routing and evaluation ([ADR-0006](../adr/0006-ai-layer-python-provider-agnostic.md)).
2. **Reservoir can be a data *source* as well as a consumer.** With consent, recorded names, words and phrases can become an open, ethically-collected dataset for language technology — but only for records marked `training_allowed`.
3. **Every language needs a human custodian.** No language ships as "supported" without a native-speaker reviewer ([language custodians](../community/language-custodians.md)).
4. **UI localisation is a design constraint from day one** — string externalisation, text expansion, right orthography, fonts that render clicks (ǃ ǀ ǁ ǂ) and tone/diacritic marks correctly.
5. **Audio matters.** For many users and for oral cultures, speaking is primary and typing is a barrier.

## Evaluation

Before declaring a language "supported" we require: a UI translation reviewed by a custodian, a minimum glossary of reviewed plant names, and an AI-quality evaluation set (see [AI agents](../architecture/ai-agents.md#evaluation)).
