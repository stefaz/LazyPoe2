# Flux and verified base Runeforging

## Authoritative validation correction

Earlier test totals in this task included nested Cezar worktrees through `.ai`. A later mixed-discovery run timed out on three sibling-checkout tests. The batch was committed before that result was collected, which was a validation-order error. `vitest.config.ts` now restricts discovery to this checkout's `src/**/*.test.ts`, while preserving Vite configuration. The complete current-checkout suite passes **28 files / 214 tests**, and `vue-tsc --noEmit` succeeds. Historical 7xx counts are aggregate discovery totals, not this beta checkout's own test count. This correction supersedes their interpretation in the earlier reports.

The four resistance Fluxes now identify simple explicit elemental-resistance modifier candidates on uncorrupted Magic/Rare items. They project the resistance type of each possible branch without choosing one or assigning probabilities. Fractured mods are excluded; hybrid, translated and special modifiers remain conditional. Numerical values are not copied into the new element: current Void Flux and Blazing Flux equivalence tables differ on some Chaos rows. The preview states that exact equivalence, duplicate-mod eligibility and ranges are unestablished.

Perfect Flux uses dedicated parsed granted-skill identities/levels. It projects recognised sub-20 skill levels to 20, rejects loose gems and corrupted/immutable items, and refuses to separate augmented/above-20 copied values into invented base levels. Skill-specific numeric effects are not recomputed. This uses the current metadata `CurrencyUpgradeInherentTo20`, not a guessed gem-upgrade rule.

The public Runeforging table was joined with current extracted base definitions, yielding **466 verified base transformations**, with three unmatched rows excluded. A copied base must have one unambiguous recipe and the class must match. Duplicate recipe rows remain conditional rather than picking one arbitrarily. Only the supported non-Unique, uncorrupted base workflow is enabled. The output is a base-name transformation and a material-count quote. Bench unlock is an explicit local assumption; without it, eligibility remains conditional. Final values with existing modifiers/quality and unique upgrades are not asserted.

Example tested: Rusted Cuirass → Runeforged Rusted Cuirass; 20 Verisium. A price quote multiplies the selected league's Verisium unit price by 20. Missing currency price remains explicit. Perfect/resistance Flux costs one selected Flux per use. No game action or state mutation occurs.

## Provenance

- Current RePoE base properties and currency text: https://repoe-fork.github.io/poe2/base_items.min.json ; version 1.0.0.5.3.
- Recipe source: https://poe2db.tw/us/Verisium (Runeforging section only; the page also includes unrelated MTX listings which are deliberately not used).
- Resistance equivalence sources: https://poe2db.tw/us/Void_Flux and https://poe2db.tw/us/Blazing_Flux . Do not treat conflicting rows as a consistent roll table.
- Perfect Flux: https://poe2db.tw/us/Perfect_Flux plus current extracted description/directions.
- Raw source artifacts: `runeforging-source.html`, `flux-bench-current-descriptions.json`, `other-craft-public-research.json` in task Assets. Seven level-specific Thaumaturgic Flux pages returned 404; level-up behaviour for those variants is not inferred solely from their names.

Functional tests cover resistance branch type without copying Chaos values; Magic/Rare/corruption gates; parsed granted-skill projection and unchanged input; class-matched base transformation; exact 20-material count; unknown base, Unique and corrupted restrictions; and observed item state versus assumed bench unlock. Full validation results are recorded separately in `validation-flux-runeforging.txt` after completion.

Still incomplete: Thaumaturgic Flux level variants, special ore/crest/Exceptional Verisium recipes, unique upgrade branches, full output-stat recomputation, translated/special Flux modifiers and conflicting numerical equivalences. These are explicit data/rule limits, not presented as complete support.
