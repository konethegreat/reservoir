# ADR-0011: No closed dependency in the language critical path

- **Status:** Accepted
- **Date:** 2026-12-11
- **Deciders:** @konethegreat

## Context

The language layer is the foundation of Reservoir. If a paid, closed API sits at its center, four things follow: community recordings and documents leave our control, pricing and terms can change without notice, the service can disappear, and the project cannot honestly claim to own the path that turns Tshivenda text into search, spelling, speech or translation.

A paid document translation API, Polytranslator, was suggested during review. Its developer page describes a 475-language document API sold in prepaid credits, with no subscription. It does list Venda (`ven_Latn`), but it is closed, it is not self-hostable, and every document sent to it leaves our infrastructure. Its privacy policy also says uploads are stored indefinitely while its API documentation says 30 days. Even where the output is good, that shape is wrong for a project whose first principle is that knowledge belongs to its holders.

At the same time, "no dependency" cannot mean writing every layer from scratch. The text kernel already depends on the Rust standard library and `unicode-normalization`. The rule cannot be zero libraries. It has to be zero closed control over the core capability.

## Options considered

1. **Build every layer in-house, including translation and speech models.** Highest control, highest cost. Competitive machine translation needs millions of parallel sentences and compute the project does not have. This is not realistic as a starting point.
2. **Use a closed API for language tasks and build the product around it.** Fastest to a demo, but the core capability, the data flow and the price are controlled by a third party. Rejected.
3. **Own the data, the evaluation and the interfaces; use open-weight models behind replaceable adapters; write the small, high-value rules ourselves.** Practical, and consistent with the provider-agnostic AI layer and the polyglot stack.

## Decision

No closed service may sit in the critical path of a language capability. Concretely:

- Orthography, normalization, tokenization and spelling rules are ours and remain open source under Apache-2.0.
- Benchmarks and evaluation sets are ours and public, so a model can be replaced without redefining correctness.
- External language models may be used only when their weights are downloadable and their licence permits our use. Each one sits behind an interface in our code, is chosen at runtime, and has at least one open alternative documented.
- Closed APIs may be used for non-critical convenience, such as a one-off document conversion during desk research, only with an explicit note in the pull request and no route for community data through them.
- A vendor is not adopted because it lists a language. It is adopted only after we verify the exact language code, the licence, the data handling and an exit path.

Polytranslator is recorded as assessed and not adopted. It remains a reference for API design, not a component.

## Clarification (2026-12-11)

This ADR rules out closed control, not dependencies. The owner confirmed on the same day that any library or service which measurably reduces work is allowed, including the existing `unicode-normalization` dependency and future open-weight models. The tests in the Decision section stay: the core capability, its evaluation and its data path must remain open and replaceable. A dependency is a problem only when removing it would mean losing the capability, the benchmark or the licence to use our own data.

## Consequences

Easier: models can change without changing the product; community data stays under our governance; the benchmark is the contract between the language layer and every future model.

Harder: we own more work and more evaluation; open weights may be weaker than the best closed model on some tasks; model licences need tracking, especially non-commercial terms.

Watch: an open-weight model is still a dependency if switching is expensive. Keep adapters thin, keep preprocessing and prompts in this repository, and measure every model on the same benchmark.

## Validation

- Every language capability has a named benchmark and at least one open-weight or in-house implementation.
- No community record is sent to a closed service without recorded consent and a documented exception.
- A model swap can be done by changing configuration, not product code.
