# Tshivenda language technology: 2026 landscape and proposed approach

*Status: desk research and first implementation, 11 December 2026. The language-platform direction is decided, and the text kernel v0 is in [`packages/venda-text`](../../packages/venda-text/README.md) ([ADR-0010](../adr/0010-venda-text-kernel.md)). Figures marked **(verify)** come from secondary sources and should be checked against primary documentation before we depend on them.*

## Why this matters to Reservoir

Reservoir's language pillar says South African languages are first-class citizens, not translations. Tshivenda is a good place to prove that. It is spoken by roughly 1.3 million people as a first language **(verify against Census 2022)**, it has a written standard and a real literary tradition, and it is still poorly served by mainstream AI.

The original vision was a plant and cultural-knowledge app. The language work is not a detour from that. Names, uses, recipes, songs and oral history are all carried in language, and a plant app that cannot say a plant's name correctly in Tshivenda is only half useful. A strong Tshivenda language layer is the foundation the rest of Reservoir stands on.

This document answers three questions:

1. What already exists for Tshivenda in 2026?
2. What is still missing?
3. What is the smallest, most credible way for Reservoir to build the missing pieces?

## Method and confidence

The findings below come from published papers, dataset cards, vendor documentation and public repositories. The strongest sources are:

- Swivuriso, the 2026 South African speech dataset paper and its Hugging Face and Zenodo releases.
- The NCHLT speech and text corpora from SADiLaR.
- Mozilla Common Voice release notes.
- The MzansiText and MzansiLM paper (LREC 2026).
- The Zabantu-XLM-R model and thesis.
- SADiLaR's technology catalogue and Google Cloud speech and translation documentation.

Where a number comes from a secondary summary rather than the dataset card or paper, it is marked **(verify)**.

## The 2026 landscape

### Speech data

| Resource | What it is | Tshivenda coverage | Licence | Notes |
|---|---|---|---|---|
| **Swivuriso / African Next Voices** | 3,000-hour multilingual South African speech corpus collected in 2025 and 2026 | **250.89 hours**, 42,402 clips, 104 speakers | CC BY 4.0 | The largest open Tshivenda speech resource. Scripted and unscripted, agriculture, health and general domains. Train, dev and devtest splits are speaker-disjoint. |
| **NCHLT Speech Corpus** | Read speech corpus for the official languages | **About 56 hours**, about 200 speakers | CC BY 3.0 | Older, scripted, controlled recording conditions. Still useful for clean read speech and for cross-corpus tests. |
| **Mozilla Common Voice** | Crowd-sourced read speech | **0.03 hours**, 25 clips, 3 speakers, 0 validated hours in release 27.0 (September 2026) | CC0 | Effectively empty. Passive crowdsourcing did not work for Tshivenda. |
| **WAXAL** | Google's open African speech corpus, 2026 | **Not included** | Open licence | The published language list covers 21 to 27 languages depending on release, but not Tshivenda. |
| **FLEURS** | Read speech benchmark | Included in the broader multilingual set **(verify exact hours)** | CC BY 4.0 | Useful as an external test set, not as training data. |

The important shift is this: Tshivenda is no longer a zero-data language for speech. There is enough open audio to train a usable recogniser and to start a text-to-speech voice. The remaining problem is quality, domain coverage and tooling, not raw hours.

### Speech models

The Swivuriso baselines are the best public reference we have:

- Fine-tuning Whisper large-v3-turbo on Tshivenda reached **13.89% word error rate at 150 hours** and **14.00% at 250 hours**. The improvement plateaued after 150 hours.
- On the Swivuriso test sets, the fine-tuned model scored **6.69% WER on scripted speech** and **15.21% on unscripted speech**.
- Zero-shot Whisper is unreliable for low-resource languages in this family. The paper documents zero-shot word error rates above 100% for some related languages, driven by hallucination and insertion errors. Fine-tuning is not optional.
- MMS-1B-all and Wav2Vec2-BERT 2.0 are viable alternatives but did not beat the fine-tuned Whisper baseline in the reported experiments.

Two conclusions follow. First, a competent Tshivenda recogniser is now a fine-tuning problem, not a research breakthrough. Second, more of the same read speech will not move the error rate much. The next gains will come from domain vocabulary, diacritics, code-switching, named entities and spontaneous speech.

### Text and language models

| Resource | What it gives us | Tshivenda relevance | Notes |
|---|---|---|---|
| **MzansiText and MzansiLM** | Open pretraining corpus and a 125M-parameter decoder-only model for the 11 official written languages | Included | LREC 2026. Useful as a small baseline, not as a product model. Few-shot reasoning is weak at this size. |
| **Zabantu-XLM-R** | XLM-R adapted to nine South African Bantu languages | Included | About 1.4 million sentences across the nine languages. Good base for classification, named-entity recognition and embeddings. |
| **NLLB-200 and FLORES-200** | Multilingual translation model and evaluation sets | `ven_Latn` is included **(verify split quality)** | A baseline for translation. Domain terminology is still weak. |
| **SADiLaR NCHLT text services** | Tokenisers, part-of-speech taggers, named-entity recognisers, lemmatizers, OCR, language identification and chunkers | Available for the indigenous languages | Web services, not necessarily open-weight models. Need to check terms for product use. |
| **SADiLaR spelling checkers** | Spelling and hyphenation checkers | Available | Good starting point. Check the licence and the diacritic coverage. |
| **Autshumato MT** | Government machine translation | **Tshivenda is not one of the supported pairs** | English to Afrikaans, isiZulu, Sepedi, Setswana and Xitsonga only. A gap we could fill. |
| **ZulMorph** | Finite-state morphological analyser | Zulu only | Shows what a proper morph analyser looks like. Tshivenda does not have an equivalent public service. |

### Commercial and cloud coverage

- Google Cloud Speech-to-Text V2 lists **Venda (South Africa), `ve-ZA`**. So a generic cloud recogniser exists.
- Google Translate added Venda in its 2024 expansion of 110 languages. Quality is usable for gist translation, not for cultural or medical content.
- ReadSpeaker sells Tshivenda text-to-speech voices. They are commercial and closed.
- Vambo AI advertises Venda translation, text-to-speech and speech recognition. Also commercial and closed.
- Lelapa AI's Vulavula focuses on contact-centre speech-to-text and translation for languages such as isiZulu and Sesotho. Tshivenda is not prominent in its public product pages **(verify current coverage)**.

The pattern is clear: generic cloud coverage exists, but it is shallow, closed and not designed for cultural knowledge. There is no open, inspectable, community-governed Tshivenda stack.

## What is still missing

These are the gaps Reservoir can realistically own.

1. **An open Tshivenda text-to-speech voice.** No open Piper or equivalent voice was found. Commercial voices exist, but they cannot be audited, fine-tuned, embedded offline or governed by the community.
2. **Diacritic-aware text tooling.** Tshivenda uses five extra letters: `ḓ`, `ḽ`, `ṋ`, `ṱ` (circumflex below) and `ṅ` (overdot). They are not on standard keyboards. People type `d`, `l`, `n`, `t` instead. The result is inconsistent text, failed search, poor spellcheck and weak training data.
3. **A public Tshivenda benchmark.** There is no shared evaluation suite for recognition, synthesis, translation, diacritic restoration and cultural question answering. Without one, "supports Tshivenda" is a marketing claim, not a measurement.
4. **A consented, provenance-rich oral corpus.** Swivuriso is broad and open, but it is not a cultural knowledge corpus. Reservoir can collect plants, practices, recipes, songs and oral history with consent tiers and attribution attached.
5. **A pronunciation lexicon with tone.** Tshivenda is tonal, and the standard orthography does not mark tone. A text-to-speech system that guesses tone will mispronounce names and everyday words. A curated lexicon is the bridge.
6. **A domain translator.** Generic translation fails on plant names, ceremony terms and medical vocabulary. A terminology-constrained translator for Reservoir's domains would be more useful than a general one.

## The typing problem is a product opportunity

Most discussions of low-resource languages focus on models. For Tshivenda, the input layer is just as important.

- **Five letters are missing from ordinary keyboards.** `ḓ`, `ḽ`, `ṋ`, `ṱ` and `ṅ` require special input. Many speakers substitute plain letters or avoid the words altogether.
- **Unicode has more than one way to represent some sequences.** We need one canonical form (NFC), one folded form for search and one display form. Mixed encodings break matching, deduplication and model training.
- **Fonts are uneven.** Some fonts render the dental consonants badly or fall back to a different typeface mid-word. The app must ship and test a font that covers the full alphabet.
- **Search must be forgiving.** A user who types `Venda` should still find `Vhenḓa`. A user who types the correct diacritics should get exact results first. This means a folded index plus a diacritic-aware ranker.
- **Spellcheck must understand the language.** A generic checker will flag correct agglutinated words. A Tshivenda lexicon and affix rules are needed.

A good keyboard, a normalizer, a spellchecker and a diacritic restoration model are not glamorous. They are the highest-leverage pieces because they improve every other layer and they generate clean text as a by-product.

## Proposed approach: a Venda language kernel, then speech, then knowledge

The recommendation is to build in layers, cheapest and most reusable first. Each layer should be useful on its own, so the project ships value while the harder models mature.

```mermaid
flowchart TB
    subgraph Clients
        M[Mobile app]
        W[Web portal]
        K[Keyboard and input]
    end

    subgraph Kernel[Venda text kernel]
        N[Normalizer and fold]
        SP[Spellcheck and hyphenation]
        DR[Diacritic restoration]
        LX[Lexicon and G2P]
    end

    subgraph Speech[Speech layer]
        ASR[Speech recognition]
        TTS[Speech synthesis]
        AL[Forced alignment]
    end

    subgraph Language[Language layer]
        EMB[Embeddings and encoders]
        LLM[LLM gateway]
        MT[Translation]
    end

    subgraph Knowledge[Reservoir knowledge]
        KG[(Claims, audio, consent)]
        RAG[Retrieval and citations]
    end

    subgraph Data[Data engine]
        COL[Collection app]
        REV[Review and QA]
    end

    M --> Kernel
    W --> Kernel
    K --> Kernel
    M --> ASR
    M --> TTS
    ASR --> RAG
    TTS --> LX
    RAG --> LLM
    LLM --> M
    MT --> RAG
    COL --> REV
    REV --> KG
    KG --> RAG
    EMB --> RAG
```

### Layer 0: the Venda text kernel

This is the first thing to build. It is small, testable and useful immediately.

- **Canonical form.** Store text in NFC. Keep a folded form with diacritics removed for search. Keep the original surface form for display and training.
- **Normalization rules.** Map common ASCII substitutions and legacy encodings to the canonical form. Do not silently rewrite quoted historical text; store both.
- **Spellcheck and hyphenation.** Start from SADiLaR's checkers if the licence allows product use. Otherwise build a Hunspell dictionary and affix file from a curated lexicon.
- **Diacritic restoration.** Train a small character-level model that restores `ḓ`, `ḽ`, `ṋ`, `ṱ` and `ṅ` in typed text. A byT5-small or a small transformer is enough. Evaluate exact word accuracy, not just character accuracy. This directly fixes the "people cannot type it" problem.
- **Keyboard.** Ship a Keyman keyboard for Android, iOS and desktop, plus a web input component for the app. Long-press a base letter to get its dental or velar form. Test it on low-end Android devices.
- **Fonts.** Choose and test a font with full coverage. Noto Sans may work, but verify every letter in every weight before shipping **(verify)**.
- **Lexicon and G2P.** A curated pronunciation lexicon for common words and proper nouns, with tone where known. This feeds speech synthesis and pronunciation scoring.

Deliverables: an open-source `ven-normalize` library, a keyboard, a spellcheck dictionary, a diacritic restoration model, and a gold test set of at least 1,000 words reviewed by a native speaker.

### Layer 1: speech

**Recognition.**

- Reproduce the Swivuriso Whisper baseline on Tshivenda first. That gives us a known number and a working training pipeline.
- Fine-tune Whisper large-v3-turbo on Swivuriso plus NCHLT, then add Reservoir's own domain audio.
- Add a hotword and lexicon bias for plant names, place names and ceremony terms. This is likely to matter more than another 50 hours of generic read speech.
- Score with two metrics: strict word error rate, and a diacritic-folded word error rate. Report both. Strict scoring punishes a model for correct sounds with missing diacritics; folded scoring hides real orthography errors. We need both numbers.
- Handle code-switching. Real Venda speech mixes English and Afrikaans words. The recogniser should not collapse when it hears them.
- Distill a small model for offline use. Whisper small or base, quantized, running through whisper.cpp. Benchmark on a 2 GB Android Go phone. Use the cloud model for long recordings and the small model for quick offline capture.

**Synthesis.**

- Train a multi-speaker VITS or Piper model on Swivuriso's 251 hours and 104 speakers. This gives a first open Tshivenda voice quickly. Quality will be decent, not studio-grade.
- Collect 5 to 10 hours of studio-quality single-speaker audio with explicit consent for a flagship voice. This is the voice users will hear in the app.
- Use the pronunciation lexicon and G2P rules to handle names and tone. Do not expect an end-to-end model to guess tone correctly from unmarked text.
- Evaluate with native-speaker mean opinion scores and a 200-word pronunciation test that includes plant and place names.
- Do not clone an elder's voice without explicit, revocable consent. Prefer a consented voice actor or a community-owned voice. Record the consent in the same system that governs the knowledge records.

**Alignment.**

- Use forced alignment to attach audio to dictionary words. This enables the feature that matters most for a language app: tap a word, hear it pronounced by a real speaker. It also produces clean word-level data for synthesis and pronunciation scoring.

### Layer 2: language

**Corpus.**

- Assemble a Tshivenda text corpus from MzansiText, SADiLaR collections, Wikipedia, government publications and Reservoir transcripts.
- Check every source's licence before training. Keep a per-document licence and provenance record.
- Normalize and deduplicate. Remove machine-translated text that was never reviewed by a speaker.
- Measure tokenizer fertility. If a frontier tokenizer spends many tokens on common Venda words or diacritics, say so and test a model with a better tokenizer.

**Models.**

- Fine-tune Zabantu-XLM-R or a similar multilingual encoder for named-entity recognition, part-of-speech tagging and retrieval embeddings. This is cheap and immediately useful for search and metadata.
- Do not train a foundation model from scratch. MzansiLM at 125M parameters is a useful baseline, but it is not a product. A from-scratch model at a useful size would need data and compute we do not have.
- Use a strong hosted model for reasoning and drafting, grounded in Reservoir's retrieval layer. Fine-tune a 1B to 3B open model with LoRA only for narrow, well-evaluated jobs: diacritic-correct generation, terminology-aware translation and offline assistance.
- Fine-tune NLLB-200-distilled-600M on domain parallel data. Use synthetic data only when a native speaker reviews it. Constrain terminology with a glossary so plant names stay consistent.

**Evaluation.**

- Use FLORES `ven_Latn` for general translation, plus Reservoir domain test sets for plants, health, food and ceremony.
- Score translation with chrF++ and COMET, and add a human adequacy review.
- For generation, measure citation precision, refusal on unsupported claims, and cultural appropriateness. A fluent answer that invents a tradition is a failure, not a success.

### Layer 3: knowledge and retrieval

This is where Reservoir differs from a generic language model.

- The knowledge base stores claims, not unstructured documents. Each claim has a contributor, a source, a consent level and an AI-use setting.
- Retrieval is hybrid: keyword search over the folded form plus vector search over embeddings. Consent and AI-use filters run before ranking.
- Answers cite the claim, the contributor and the audio where available. If the evidence is not there, the system says so.
- The elicitor agent interviews a knowledge holder in Tshivenda, records the audio, transcribes it, proposes structured claims, and asks clarifying questions. The contributor confirms or corrects every claim.
- The librarian agent links names across languages and dialects. The verifier checks safety claims. The consent guardian checks that the proposed use matches the contributor's choices.

This layer is the reason to build the language models at all. It turns a recogniser and a synthesiser into a system that can carry knowledge, with provenance, in the speaker's own language.

### Layer 4: the data engine

Paid, structured collection works. Passive crowdsourcing did not. Common Voice has 0.03 hours of Tshivenda after years; Swivuriso collected 251 hours in a structured programme with paid contributors, screening, consent and review.

- Build a collection app with scripted and unscripted prompts, dialect tags, speaker metadata and consent tiers.
- Cover domains that matter to Reservoir: plants, food, health, crafts, oral history, everyday conversation and place names.
- Pay contributors fairly. Budget for recording, transcription and review, not just storage.
- Use native transcribers and double review on a sample. Keep gold sets for evaluation.
- Partner with the University of Venda, SADiLaR, DSFSI at the University of Pretoria, Lelapa AI, SANBI, community radio stations, churches and cultural organisations.
- Use open licences where the community agrees, such as CC BY 4.0. Use a community-owned licence, in the spirit of the Esethu framework, where the knowledge should not be freely commercialised. Attach Local Contexts TK labels where appropriate.

## Model strategy: build the data and the evaluation, rent the frontier

A practical split:

| Job | Approach | Why |
|---|---|---|
| Text normalization, spellcheck, diacritic restoration | Build small, own the model | Cheap, unique to Tshivenda, improves everything else |
| Speech recognition | Fine-tune Whisper, distill a small offline model | Strong open baseline, manageable compute |
| Speech synthesis | Train VITS or Piper on open and collected audio | No open voice exists; this is a real gap |
| Embeddings and named-entity recognition | Fine-tune Zabantu-XLM-R or a similar encoder | Small, fast, useful for search and metadata |
| Translation | Fine-tune NLLB plus a domain glossary | Generic translation fails on cultural terms |
| Open-ended reasoning | Hosted frontier model plus retrieval | Best quality per rand; do not pretend a small model is a chatbot |
| Offline assistance | LoRA on a 1B to 3B open model | Works without data; quality is lower; be honest about it |
| Plant identification | Use an existing provider first, fine-tune later | Not the language bottleneck |

The principle is simple: own the data, the evaluation and the narrow models that encode Tshivenda-specific knowledge. Rent the general intelligence until an open model is clearly good enough.

## What success looks like

| Area | Metric | Target for the first public release |
|---|---|---|
| Recognition | Diacritic-folded word error rate, read speech | Under 10% |
| Recognition | Word error rate, spontaneous speech | Under 15% |
| Recognition | Plant and place name accuracy | Over 90% on a 200-item test set |
| Synthesis | Native-speaker mean opinion score | 4.0 out of 5 or better |
| Synthesis | Correct pronunciation on the 200-word list | 95% or better |
| Diacritic restoration | Exact word accuracy | 98% overall, 99.5% on the top 5,000 words |
| Translation | COMET against a Google Translate baseline on the domain test set | At least 5 points better |
| Question answering | Citation precision | 95% or better |
| Question answering | Unsupported-claim refusal | 95% or better |
| Search | Folded-form recall | 99% or better |
| Data | Consented audio with dialect and speaker metadata | 100 hours in the first year |

These are starting targets, not promises. They should be revised after the first benchmark run.

## First 90 days

**Days 1 to 30: foundation and baseline.**

- Download Swivuriso and NCHLT. Verify licences, splits and audio quality.
- Build the normalizer and folded search index. Write the orthography test set.
- Reproduce the Swivuriso Whisper baseline for Tshivenda. Record strict and folded word error rates.
- Define the public benchmark: recognition, synthesis, diacritic restoration, translation and question answering.
- Prototype the Keyman keyboard and test it on Android.
- Start partnership conversations with the University of Venda, SADiLaR and DSFSI.

**Days 31 to 60: first models.**

- Fine-tune Whisper with Reservoir's domain vocabulary and hotword bias.
- Train the diacritic restoration model and evaluate it on the gold set.
- Train a multi-speaker Piper or VITS voice on Swivuriso.
- Build a retrieval prototype over 100 to 500 curated entries with citations.
- Record a small studio voice pilot with a consented speaker.

**Days 61 to 90: integration and proof.**

- Build a mobile prototype: record, transcribe, search, hear a word, ask a question with citations.
- Benchmark the small offline recogniser and the voice on a low-end Android phone.
- Publish the benchmark, the models and the datasets that can be shared.
- Run a small paid collection pilot with 20 to 50 speakers.
- Write the evaluation report and decide what to scale.

## Risks and anti-goals

- **Orthography drift.** If we do not fix normalization early, every dataset and model inherits the noise. Fix it first.
- **Licence surprises.** Check every source before training. Keep provenance. Do not assume that "on the web" means "usable".
- **Voice rights.** A voice is personal information. Get explicit, revocable consent. Do not clone an elder because the technology allows it.
- **Dialect politics.** Standard written Tshivenda is not the only way people speak. Use the standard for writing and tagging, collect multiple dialects for speech, and let speakers choose. Do not erase variation.
- **Hallucinated culture.** A fluent model can invent a tradition. Ground every cultural claim in a record with a source and a human review.
- **Compute cost.** Fine-tuning is affordable; training from scratch is not. Stay with fine-tuning and distillation.
- **Scope creep.** The language platform can absorb unlimited effort. Ship the text kernel, the recogniser and the voice before building a general assistant.
- **Community trust.** If the first collection feels extractive, there will not be a second. Pay people, show them the terms, and let them withdraw.

## Decisions needed

These are product decisions, not engineering details:

1. **Is Reservoir becoming a language platform with a knowledge app, or a knowledge app with language features?** Decided 2026-12-11: the language platform comes first, and the plant and culture app is the flagship use case.
2. **Standard Tshivenda or dialects?** The recommendation is standard orthography for text and a multi-dialect approach for audio, with dialect tags on every recording.
3. **Build or partner?** The recommendation is to own the data, the evaluation and the narrow models, use open baselines, and partner for distribution and collection.
4. **Who funds paid collection?** This is the largest real cost. A university partnership, a grant or a community fund is needed before a serious corpus programme.
5. **Whose voice is the flagship?** The recommendation is a consented voice actor or a community-owned voice, governed by the same consent system as the knowledge records.

## Sources

- Swivuriso: The South African Next Voices Multilingual Speech Dataset, arXiv 2512.02201, 2026. [Paper](https://arxiv.org/html/2512.02201v3), [dataset on Hugging Face](https://huggingface.co/datasets/dsfsi-anv/za-african-next-voices), [project page](https://www.dsfsi.co.za/za-african-next-voices/).
- NCHLT Tshivenda Speech Corpus, SADiLaR repository. [Record](https://repo.sadilar.org/items/06a6df23-fd00-4c95-b696-c5d99b564e88).
- The NCHLT Speech Corpus of the South African languages, Barnard et al., 2014. [Paper](https://www.isca-archive.org/sltu_2014/barnard14_sltu.pdf).
- Common Voice Scripted Speech 27.0, Tshivenda. [Dataset card](https://mozilladatacollective.com/datasets/cmu5o2nw200w7mh07w14e1qws).
- WAXAL, Google Research Africa, 2026. [Announcement](https://blog.google/intl/en-africa/company-news/outreach-and-initiatives/introducing-waxal-a-new-open-dataset-for-african-speech-technology/), [paper](https://arxiv.org/html/2602.02734v3).
- MzansiText and MzansiLM, LREC 2026. [Paper](https://arxiv.org/abs/2603.20732), [ACL anthology](https://aclanthology.org/2026.lrec-1.109/).
- Zabantu-XLM-R, University of Pretoria and DSFSI. [Model card](https://huggingface.co/dsfsi/zabantu-xlm-roberta), [thesis record](https://repository.up.ac.za/items/dd836cbb-f44a-453d-a04c-6a286053aa2a).
- SADiLaR technologies and text services. [Catalogue](https://sadilar.org/en/technologies/), [spelling checkers](https://sadilar.org/en/spelling-checkers/).
- Google Cloud Speech-to-Text supported languages, including Venda. [Documentation](https://docs.cloud.google.com/speech-to-text/docs/speech-to-text-supported-languages).
- Google Translate 2024 language expansion. [Announcement](https://blog.google/products-and-platforms/products/translate/google-translate-new-languages-2024/).
- ReadSpeaker Tshivenda voices. [Product page](https://www.readspeaker.com/languages-voices/tshivenda/).
- Vambo AI Venda. [Product page](https://vambo.ai/languages/venda).
- Tshivenda orthography and the five extra letters. [African Languages](https://africanlanguages.com/venda/), [Department of Basic Education presentation](https://www.education.gov.za/Portals/0/Documents/Reports/Benchmarks/PRESENTATIONS%20FOR%20SHARING-%20Nov%202023/4.%20Nethengwe_Tshivenda%20Language%20Features.pdf).
- Keyman keyboards for African languages. [Keyman](https://keyman.com/).
