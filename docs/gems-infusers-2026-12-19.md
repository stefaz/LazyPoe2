# Gem and Infuser preview batch

Two reviewed defects fixed first: `All Equipment` cannot bypass the known-equipment class gate; empty-socket assumptions must be finite positive integers even when copied total sockets are unknown. Tests include unknown/non-equipment classes, NaN, infinities, negatives, zero and fractional values.

The parser now has dedicated gem state (`kind`, level and support sockets). Clipboard `Sockets: G G` belongs to a Skill Gem and does not become equipment augment sockets. A public Meta Gem copy lacking Item Class is recognised only with its explicit Gem rarity and Meta Gem insertion instruction. Support/uncut gems are not treated as craftable active gems.

Gemcutter's Prism projects +5% quality capped at 20%; corrupted gems and supports are rejected. Jeweller's Orbs set 3/4/5 support sockets respectively when the copied current count is lower, not only when an earlier orb tier was used. Unknown current sockets remain conditional. Every operation costs one selected currency; the utility panel shows configured-unit price or an explicit missing-price message. Skill-specific quality bonuses are not numerically recalculated.

The four Vaal Infusers enforce their current target classes and the current instruction **at or above maximum quality** (not a hardcoded 20% for every item). Existing Corrupted, Mirrored and Sanctified states are rejected. The maximum excess is 10 percentage points. Preview range `[current+1, maximum+10]` is deliberately conservative; it is not a per-use roll table. Corruption is possible, but no probability or guaranteed exact outcome is asserted. Unknown copied quality or translated maximum-quality modifiers remain conditional. Inputs are never changed and nothing is sent to the game.

## Sources

- Current descriptions/directions captured from RePoE 1.0.0.5.3: https://repoe-fork.github.io/poe2/base_items.min.json . Artifact `gem-infuser-current-descriptions.json` preserves them. PoE1 leftover Tainted Jeweller's Orb is not enabled by merely matching a name.
- Primary GGG confirmation of Prism +5%: https://www.pathofexile.com/forum/view-thread/3611705 (currency changes). Current extracted description retains the Skill Gem target; no later change was established by this investigation.
- Public real Meta Gem clipboard format: https://github.com/Kvan7/Exiled-Exchange-2/issues/836 . Tests use a reduced, attributed text fixture, not a private player clipboard.
- GGG 0.5.0 Infuser split/targets: https://www.pathofexile.com/forum/view-thread/3932540 . Current 1.0 descriptions drive maximum-quality restrictions rather than assuming an old fixed threshold.

Validation: `npx vitest run` — **98 files, 753 tests passed**; `npx vue-tsc --noEmit` — success. No Rust modified. No restart or visual validation attempted. No secrets read, no publication or game action.

Remaining: granted skills on equipment are not interchangeable with gem items (some named unique exceptions need separate verified rules); exact per-use Infuser increment/corruption distributions and numerical gem skill quality effects are not simulated. The overall crafting task remains incomplete; follow-up continues with the specialised remaining currencies.
