# Crafting, exchange and desktop investigation — 2026-12-19

Follow-up: 13 Alloys, 26 Liquid Emotions and four ordinary quality currencies now have effect/restriction previews and functional tests. See `crafting-remaining-mechanics.md` for the updated, complete remaining-mechanism list and specific data limits. The initial gap description below is retained as investigation history, not the final implementation status.

User clarification: the entire display becomes black; the antivirus report is unavailable. No game launch/exit reproduction, display/driver changes or external file submission is authorised or performed. Source review has not established a causal link to the four earlier fixes. A final native window inventory again returned no LazyPoe2 window while the unique beta process remained running; visual title validation is still unavailable.

Base: beta `85dbdfd`. Sequential Codex-only investigation, no publication or cryptography changes.

## Confirmed corrections

The exchange UI preserved API object order without comparing unit prices. Returned offers are now sorted before the display limit, using positive finite conversion rates from the matching league snapshot. Unknown rates follow known prices, grouped deterministically by currency and offer ID; same-currency prices remain comparable even without a rate. Conversion uses indicative prices, not guaranteed executable exchange quotes. The entire exchange is not fetched or globally reranked. Credit: **thereallordgru**.

The crafting total already summed the orb/material and active omens, but vanished when any component lacked a price. It now states explicitly when the total cannot be calculated. No missing component is valued at zero. Selecting a discontinued omen cannot produce a genuine current-league quote.

The new-craft omen selector omits eight discontinued choices: Greater Annulment; Sinistral/Dextral Alchemy; Sinistral/Dextral Coronation; Homogenising Coronation/Exaltation; Corruption. Raw definitions and legacy application logic are preserved. Drop-disabled does not mean every existing copy was deleted.

## Inventory coverage and remaining implementation

All 15 configured public poe.ninja categories responded. The snapshots contain 684 catalogue entries, including 82 essences, 37 Ritual entries (including four Sagas), 24 Verisium entries and 17 Forgemark/Bloodvial entries. `scripts/audit-crafting.mjs` produces the per-item matrix and all 45 bundled omen descriptions in the task Assets. Presence or absence in this economic catalogue is not a definitive current-drop rule.

Price and exchange coverage is broader than crafting prediction. Existing prediction covers basic graded orbs, essences, desecration/bones, fracture, divine, vaal and reforging. Orb of Chance is deliberately disabled in the selector because the available data does not establish the chanceable unique pool. The 82 named essences match the bundled essence inventory. Forgemark materials already have a dedicated model.

Confirmed gaps remain: Alloy crafting; Liquid Emotion jewel crafting; quality/catalyst operations; augment and socket operations; several specialised Vaal/sacrifice currencies and Hinekora's Lock. Runes, soul cores and idols are priced/traded but their socket transformations are not all predicted. Gem/fragments/lineage categories also contain progression or access items rather than ordinary equipment-affix operations. **This audit does not establish complete crafting support and these gaps are not fixed by the small corrections above.** They require item-specific restrictions, consumption and output rules, not removal from the price catalogue or invented probabilities.

Non-crafting omens (recovery, death protection, shrines, strongboxes, monsters, vendors) do not belong in orb preview. Recombination has no effect in the bundled data and GGG 0.5.0 explicitly deleted its omen. It was not in the crafting selector. Waystone chaotic omens are in the raw/economy inventory but not the equipment-affix selector. Their mere catalogue presence is not taken as proof of live drops.

## Screen blinking

Source review: the 0.3.27 overlay change in `0d16954` updates saved position through the settings lock; it does not add a display-mode change or a repeated focus operation. Overlay watch closes on focus leaving game/overlay, except a user-pinned overlay. Game lookup gates OCR captures; loss of game focus returns an empty region signature. Explicit focus restoration exists for user interaction, not as a monitor power toggle. No confirmed causal defect was found. A two-day System log query for display-driver recovery event 4101 returned no events; that alone excludes neither a GPU problem nor another display transition.

No actual game-exit blinking reproduction was performed. Fullscreen/HDR/VRR transitions, graphics driver behaviour and overlay interaction remain hypotheses. A controlled reproduction needs the affected display/game configuration and the exact time, then comparison with LazyPoe2 normally exited. No speculative Rust fix or driver/settings change was made.

## Antivirus

The supplied capture shows a Defender quarantine affecting the installed executable and its installation/startup records. It does not show a precise detection name, hash or executable version. It is insufficient to classify the detection as a false positive.

Local installed executable: file version 0.3.27, Authenticode `NotSigned`, SHA-256 `9D68009A76E0C50D8EF51430ADF2B9C8CC6CBAC8C8B23AFDF874A4C59C422065`. Defender enabled, real-time protection enabled; signature timestamp 2026-12-19 01:47:21 +11:00. A custom `MpCmdRun -Scan -ScanType 3 -File <installed executable> -DisableRemediation` completed, exit 0, explicitly reporting no threats. Output is in Assets. This result applies to this exact local file and scanner state, not every user's copy or every antivirus.

Recommended next action: obtain the exact detection name and SHA-256 of the affected release, compare with the distributed artifact, then submit that release binary as a software developer to Microsoft for analysis. No file was uploaded. Consistent Authenticode signing can improve provenance; the Tauri updater signature serves a different purpose. No purchase, exclusion, security disabling or quarantine restoration was performed.

## Relative gearscore proposal — no implementation

Display quality and completeness separately. Quality = weighted mean of the normalised quality of each recognised explicit affix actually present; weights are the user's build preferences. Completeness = occupied affix slots / legal slots for this item. Two T1 affixes can therefore read “excellent quality, 2/6 slots”, without being equated to a complete excellent rare. Report unknown affixes/tiers separately and show coverage. Hybrid affixes count once, implicit/enchant/augment effects are separate, and uniques need their own roll-range score. Avoid a single score that silently treats empty slots as either perfect or worthless.

## Spanish UI estimate — no translation implementation

Measured existing FR dictionary inventory: 808 UI keys, 36,016 English characters, about 6,351 words (regex inventory, not a tokenizer). Allow roughly 9–12k source tokens and 11–16k Spanish output tokens; approximately 25–45k total tokens for one translation pass plus context, interpolation checks and review. A second extensive review can increase that range. Dynamic English messages not already represented in the dictionary and visual testing add work. GGG game-data translation is a separate integration task; it does not translate the app's explanatory UI.

There is no defensible percentage of a five-hour subscription allowance: no fixed token budget for that window was supplied, and usage accounting depends on the model, context and product limits. These are planning estimates, not measured account consumption.

## Exposed generator — defensive recommendation only

Do not tweak a private algorithm. For a future authorised migration, use standard signed entitlements through a maintained library: private signing key only on the issuer, public verification key in the app, explicit version/key ID and a documented revocation/expiry policy. Rotate/revoke exposed issuer secrets and reissue affected entitlements with a planned legacy sunset. Existing public Git history needs separate authorised remediation; moving a file does not erase history. No generator, private key or credential was read, no existing code was attacked, and no cryptography was changed.

## Desktop validation

Settings backed up privately before relaunch. Relaunched only via Desktop `LazyPoe2 beta.lnk`, after verifying no rustc build was active. Log: dev build finished in 9.97s, application 0.3.27 started, settings loaded. Exactly one native beta executable observed (PID 14152); cargo processes were its launcher parents, not concurrent compilation instances. Installed binary version/signature/hash were checked, but no installed startup/settings migration fix was attempted or claimed validated.

Native Computer Use returned no targetable LazyPoe2 window after relaunch. Therefore the requested visual proof of “Beta 0.3.27”, colour and button is **not obtained**. `TitleBar.vue`/`vite.config.ts` were preserved; source shows edition followed by dynamic Tauri version. Source review and process presence do not substitute for a screenshot.

## Sources

- GGG 0.3.0: https://www.pathofexile.com/forum/view-thread/3826682
- GGG 0.4.0: https://www.pathofexile.com/forum/view-thread/3883495
- GGG 0.5.0: https://www.pathofexile.com/forum/view-thread/3932540
- Public economy: https://poe.ninja/poe2/economy/conquerorsofwraeclast and its public `poe2/api/economy/exchange/current/overview` endpoints, snapshotted per category.
- Microsoft analysis: https://learn.microsoft.com/defender-xdr/submission-guide
- Microsoft scanner semantics: https://learn.microsoft.com/en-us/defender-endpoint/command-line-arguments-microsoft-defender-antivirus
- Microsoft developer FAQ: https://learn.microsoft.com/uk-ua/defender-xdr/developer-faq?view=o365-worldwide
