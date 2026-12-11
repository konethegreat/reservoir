# Data sources and licences

*Status: initial survey, October 2026. **Always confirm current licence and terms before ingesting.***

Rule of thumb: **taxonomy and facts about species may come from open datasets; traditional knowledge comes only from consenting people/communities or from published sources whose licence and ethics permit reuse.** Just because something is online does not mean it is ours to ingest.

## Candidate sources

| Source | What it gives | Licence / terms notes | Status |
|---|---|---|---|
| [SANBI National Plant Checklist](https://www.sanbi.org/biodiversity/foundations/biosystematics-collections/plant-checklist/) | ~21.5k South African plant taxa (indigenous, endemic, naturalised); annual release; 2025 version on Zenodo | Confirm dataset licence on the Zenodo record | Primary taxonomic backbone |
| e-Flora of South Africa / PlantZAfrica | Descriptions for ~22k taxa | **(verify)** reuse terms with SANBI | Candidate; likely needs permission |
| [GBIF](https://www.gbif.org/) | Occurrence records, species backbone | Per-dataset licences (CC0, CC BY, CC BY-NC) | Range and phenology; respect licences |
| [iNaturalist](https://www.inaturalist.org/) | Observations + photos | Per-observer licences incl. **CC BY-NC and all rights reserved**; API for apps, not bulk scraping **(verify)** | Validation and ranges; ML training use needs care |
| [Pl@ntNet](https://plantnet.org/) API | Image identification | Free tier (reported 500/day), attribution required; non-profit terms available on request **(verify)** | Candidate ID provider |
| [Wikidata](https://www.wikidata.org/) / Wikipedia | Names, identifiers, links | CC0 / CC BY-SA | Identifier linking |
| [Mozilla Common Voice](https://commonvoice.mozilla.org/) | Open speech data | CC0 for many datasets | ASR research and baselines |
| [SADiLaR](https://www.sadilar.org/) catalogue | Text, speech, annotation resources | Varies per resource; many free for research | Language research |
| Published ethnobotany literature | Documented traditional uses | Copyright applies to text; facts are not copyrightable but community interests still matter | Cite, never copy wholesale |
| Community contributions | The heart of the project | Governed by per-record consent and agreement | Core |

## Ingestion rules

1. **Record the licence and source URL on every imported row.**
2. **Never ingest CC BY-NC data into a dataset or model that will be redistributed or used commercially** without checking compatibility; keep it in a separate, labelled partition.
3. **Do not scrape.** Use official APIs/bulk exports; respect rate limits and terms.
4. **Published ethnobotanical claims are "documented, not endorsed".** They enter as claims attributed to the publication, with a safety review status of `unreviewed` until a qualified reviewer signs off.
5. **No ingestion of community knowledge from archives without the originating community's involvement.** Even where an archive permits, we ask.

## Data we generate

- **Species and claim records** — governed by their contributors' consent.
- **Open reference data** (taxonomy, safety flags, our own curation) — intended for open licence ([licensing](../legal/licensing.md)).
- **Language data** (audio, text) — only released as datasets for records with `ai_use = training_allowed`, with community approval.

## Language API survey (December 2026)

We reviewed the [public-apis](https://github.com/public-apis/public-apis) catalogue for services that could help the language layer. Only services that add a verified capability are adopted, and every adopted source keeps its licence and URL next to the data.

| Service | What we verified | Decision |
|---|---|---|
| [Wiktionary](https://en.wiktionary.org/w/api.php) | `Category:Venda lemmas` holds 403 pages; after dropping affixes (`lu-`, `ma-`) and single-letter lemmas, 382 single words remain. No key, CC BY-SA 4.0. | **Adopted** as the seed lexicon. Pipeline in `data/scripts/fetch_wiktionary_lexicon.py`, output in `data/lexicons/`. |
| [Wikidata](https://www.wikidata.org/w/api.php) | A SPARQL count returns 8 lexemes with language Venda (Q32704). CC0. | Not adopted yet. Too small, but it is the cleanest licence if it grows. |
| [iNaturalist](https://api.inaturalist.org/v1/docs/) | The API accepts `locale=ve` and returns taxa, but the payload carries only `english_common_name`; no Venda common names surfaced. Per-record photo licences vary. | Not a name source. Useful for observations and photos under their own licences. |
| [GBIF](https://www.gbif.org/developer/summary) | `/species/{key}/vernacularNames` returned no entries for the taxon we tested. Vernacular coverage is per taxon and cannot be assumed. | Check per taxon before claiming a Venda name. |
| [LibreTranslate](https://libretranslate.com/docs) | 17 languages listed, Venda not among them. Self-hostable, no key required for the public instance. | Not adopted for Venda translation. Kept as a reference for the API shape. |
| Closed translation and language-detection APIs | Paid keys, no verified Venda quality, community text would leave our infrastructure. | Rejected under [ADR-0011](../adr/0011-no-closed-critical-dependency.md). |

Regenerate the seed lexicon with `python data/scripts/fetch_wiktionary_lexicon.py`. The script is standard-library-only, follows the MediaWiki continuation token, normalizes to NFC, and writes one comment-headed lexicon plus one provenance record per word.

## Gaps to research

- Exact licence on the SANBI checklist and e-Flora
- Voucher/herbarium data integration (SANBI collections)
- Toxicology databases for safety flags (authoritative and open?)
- South African Poison Information Centre data-sharing possibilities
