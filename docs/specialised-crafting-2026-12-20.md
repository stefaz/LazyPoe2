# Specialised currency preview batch

Current research covers 90 Currency/Verisium/Expedition catalogue entries. Seven level-specific Thaumaturgic Flux pages failed; those errors are preserved rather than replaced by guessed rules. The raw page collector can include related-item descriptions: only descriptions cross-checked against the current RePoE item were used for the implemented operations.

Twelve selected currencies now have structured local previews, class/corruption/rarity gates, per-use price and explicit uncertainty. These are not game actions or exact roll predictors.

- Architect's Orb targets Corrupted equipment/jewels, **not maps/tablets**. Crystallised Corruption targets Corrupted Skill Gems, not supports. Both expose possible destruction.
- Core Destabiliser targets identified Soul Cores and exposes destruction risk; a Rune is not accepted just because both share a broad exported class.
- Mirror rejects Unique, Corrupted, Mirrored and Sanctified equipment; projects the separate copy's Mirrored state while leaving the original intact. Unknown retained Socket-Bound augments are not fabricated.
- Hinekora's Lock represents enabling a game-only preview, not revealing or calculating its hidden random result. Existing Lock state cannot be read here, so eligibility remains conditional.
- Orb of Extraction represents destroying the equipment, but does not fabricate a returned augment list from `S` socket markers. Unknown installed contents make eligibility/results conditional; zero sockets and non-equipment are rejected.
- Vaal Siphoner targets Corrupted Rare jewellery and projects a pending kill-completion stage. It is **not an immediate random modifier deletion**: the current keyword says a random modifier tier is downgraded after the threshold, while other numeric values improve. Existing progress/threshold and exact values are not known, so this remains conditional.
- Four Sacrifice Orbs check their Rare/Corrupted target families and represent upgrading a Corruption Enchantment plus removing one random modifier. Enchantment identity/ceiling and removable-mod rules are not established from this copy; the UI says conditional rather than claiming this item is eligible.
- Vaal Cultivation requires a Unique target and distinguishes the Corrupted Vaal Unique modifier-replacement branch from the other-Unique conversion branch. Culture identity is absent from the copied model, so no branch is guessed.

Sources: current 1.0.0.5.3 descriptions and directions from https://repoe-fork.github.io/poe2/base_items.min.json (saved as `specialised-current-descriptions.json` in Assets); https://poe2db.tw/us/Vaal_Siphoner for kill completion; https://www.poe2wiki.net/wiki/Mirror_of_Kalandra for current copy/augment restrictions; individual item URLs in `other-craft-public-research.json`. Direct official 1.0 patch text remains unavailable through the research tool, as documented in the earlier batch. None of the researched random outcomes have assigned probabilities.

Validation: `npx vitest run` — **99 files, 760 tests passed**; `npx vue-tsc --noEmit` — success; `git diff --check` — success. Tests check destruction flags, class/rareness/corruption gates, immutable targets, unchanged input, deferred Siphoner completion, unsupported enchantments and unknown recovered contents. No Rust modified, no restart, no secret/generator read and no visual validation claimed.

Remaining independent work: Flux/Runeforging/bench recipe state and costs; exact already-Crafted replacement handling; actual augment identity/replacement/extraction state; conditional eligibility above; numerical quality/skill recalculation and random distributions. None is declared complete by merely adding a selectable description.
