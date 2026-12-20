# 0.3.28 fixes

- Named copied gems can use gem-aware trade queries. Runeshape Skill/Support rewards without variant-aware prices show an explicit unavailable quote, including gem-only lists, without using homonymous Rune prices. Thanks Niou7.
- Instant Buyout-only search results are classified from their search context rather than missing whisper messages. Thanks Far0n.
- Search-only listing currency filters support server currency selection and explicit local exclusions such as Chance, with excluded counts and bounded partial results. Thanks shoko131 and NigelvanDuijvendijk.

- Flux and Runeforging previews identify resistance-type branches, granted-skill level upgrades and verified non-Unique base recipes with material-count pricing. Bench unlocks and unresolved numerical equivalences are explicit.

- Specialised currency previews distinguish corrupted equipment versus gems, possible destruction, Mirror copy flags, delayed Siphoner completion and unknown enchantment/extraction state. Random weights and hidden outcomes are not invented.

- Preview gem support sockets, Prism quality and Vaal Infuser limits with explicit random-result uncertainty. Reject invalid empty-socket assumptions and prevent “All Equipment” from accepting unknown or non-equipment classes.

- Crafting: a utility preview for ordinary/refined catalysts, sockets, tablet corruption and target-specific augment effects. Socket/character assumptions are explicit and reset for each copied item. No game action is performed, and exact numerical/random results are not invented.

- Crafting: separate Alloy and Liquid Emotion previews, with guaranteed modifiers for the selected item class/jewel base, Ancient/Time-Lost separation and Crystallisation restrictions. Their per-material totals include selected applicable omens; a missing price is explicit.
- Quality: Whetstone, Scrap, Etcher and Bauble previews enforce target classes and the ordinary 20% ceiling. They do not invent a per-use increment or add affix rolls.

- Currency exchange: compare the unit cost of returned offers using exchange rates from the selected league before limiting the displayed list. Unknown rates follow known prices; ties have a deterministic order. Thanks to **thereallordgru** for reporting the incorrect order. This sorts returned offers, not the entire live exchange; conversion uses indicative poe.ninja rates.
- Crafting: show an explicit unavailable-total message when any selected component has no price, instead of silently hiding the total. Missing prices never count as zero.
- Crafting omens: omit discontinued choices from new crafts, retaining legacy definitions. GGG 0.3.0: Greater Annulment, Sinistral/Dextral Alchemy and Coronation; 0.4.0: Homogenising Coronation/Exaltation; 0.5.0: Corruption. Existing functional legacy items are not claimed deleted.

Sources: https://www.pathofexile.com/forum/view-thread/3826682 ; https://www.pathofexile.com/forum/view-thread/3883495 ; https://www.pathofexile.com/forum/view-thread/3932540 .

- Economy: retain complete same-league prices on partial refresh failure, clear quotes when changing leagues, and reject invalid/zero prices and conversion rates instead of showing misleading totals.

- Overlay lifecycle: dismiss current and pinned overlays when the game disappears, invalidate pending layout/tooltip/resize work after hiding, and reject stale capture restoration. Defensive correction for the reported display flashing sequence; the user confirmed a stable run of the reported scenario on their machine.

- Window behaviour: returning to the game closes Options through the same path as the close button, clearing its temporary navigation state without reopening an overlay. All LazyPoe2 windows stay out of the Windows taskbar; notification-area access remains available.

- Closing: clicking outside the main window uses the close-button path, while owned dialogs remain usable. OCR labels now dismiss after a sustained visual change in the manually read region or loss of game focus; stale sessions cannot reopen labels or the OCR panel. There is no automatic OCR recognition. Similar-looking pages may evade the visual threshold; tooltips can dismiss labels early.

- Thanks **mschoenbein** (Markus Schönbein) for the brightness-only label-dismissal idea in PR #7, selectively reimplemented here without automatic OCR.
