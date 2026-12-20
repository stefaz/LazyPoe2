# Catalyst, socket and augment preview batch

Sources captured 2026-12-19, RePoE 1.0.0.5.3. This batch adds local previews only; no game actions.

- Parser: preserves `Quality (Attack Modifiers): +61%` as amount plus catalyst type; reads total sockets from `Sockets: S S`. Absent socket information remains unknown. Does not equate a rune effect line with one occupied socket (one augment can have several effects).
- 26 catalysts: 13 ordinary ring/amulet and 13 refined jewel variants, including Necrotic. Current type is replaced rather than stacked; same-type quality at its known cap is rejected. Explicit `+N% to Maximum Quality` and legacy absolute caps are handled. Numerical per-use increments and stat recalculation remain unavailable; no fixed increment is asserted. French cap modifiers remain explicitly unknown rather than silently treated as a default cap.
- Artificer's Orb: current target description includes martial weapons, wands, staves and armour. Shows the copied socket count; deterministic `n → n+1` is available under an explicitly entered socket-limit assumption. Reaching that limit or a copied Bejewelled/socket-prohibition modifier rejects the operation. It does not claim to know hidden unique/base socket limits.
- Ancient Infuser: current extracted description is **tablet corruption**, not equipment socket addition. Rejects equipment and already-corrupted tablets; previews unpredictable corruption without invented outcomes or weights.
- 318 exported augment definitions: target-specific normal effects are separate from Bonded effects. Labels include plural item classes and alternative targets. Insertion consumes one empty socket in an explicitly supplied simulation state; inconsistent counts and zero empty slots are rejected. The copied input is not mutated. Replacing installed augments, Socket-Bound destruction/extraction, character-wide/unique limits and numeric recalculation are not automatically inferred. The preview states those limits and asks for explicit assumptions inside the simulator instead of silently authorising an insertion.
- Cost: one selected catalyst, Artificer's Orb, Ancient Infuser or augment per previewed use, priced in configured units. Missing prices are explicit. This is not a multi-step socket-creation-plus-insertion quote and does not perform those operations.
- A collapsed utility panel now exposes the material selector and the assumptions without changing settings. Assumptions reset when the copied item changes. It is English-only during beta as required by project policy.

## Evidence and provenance

- `node scripts/build-utility-crafting.mjs`: 1.0.0.5.3, 26 catalysts, 318 augments, zero pages without parsed target effects. Public requests use 20-second timeouts and three workers; no paid provider, account or credential.
- `npx vitest run`: 97 files / **748 tests passed**. Covers parser fields, family targets, quality replacement/caps, corrupted protection, Ancient Infuser target, socket assumptions, insertion consumption, class-alternative effects, no automatic Bonded effect, and input immutability.
- `npx vue-tsc --noEmit`: success. No Rust changed.
- Primary current extracted descriptions: https://repoe-fork.github.io/poe2/base_items.min.json . Definitions retain the source version and individual public effect-page URLs in `src/data/utility-crafting.json`.
- Item effect targets: https://poe2db.tw/us/Augment ; https://poe2db.tw/us/Iron_Rune . Example: current Iron Rune caster effect is 40% Spell Damage, distinct from its martial and armour effects.
- Historical GGG baseline: https://www.pathofexile.com/forum/view-thread/3932540 (0.5.0 introduces refined jewel quality); Necrotic was added subsequently in 0.5.2: https://www.poe2wiki.net/wiki/Version_0.5.2 (community copy).
- Current official 1.0 entry https://pathofexile2.com/community/post/683 was not readable through the research tool. Therefore the report does not claim a complete direct-official 1.0 audit. Current extracted 1.0 data, not an old 0.5 effect table, drives this batch. Released export definitions may contain legacy items; economy price absence is never treated as proof of deletion. Availability and hidden target-specific restrictions remain separate from the effect preview.

## Still not complete

Exact numerical catalyst increments/recalculation; hidden base/unique socket caps without explicit assumptions; actual installed augment identities, Slot-Bound and character state; destructive replacement/extraction; gem sockets/quality; Vaal Infusers and sacrifice operations; bench recipes; exact random weights; existing Crafted-slot interactions. See `crafting-remaining-mechanics.md` for the full broader inventory. This batch does not establish complete crafting coverage or visual UI validation.
