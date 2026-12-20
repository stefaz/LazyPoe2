# GitHub issues 15, 12 and 2 — beta investigation

Read-only `gh issue view` captured each issue and all comments. All public attached images were downloaded and inspected. No GitHub write, comment, issue closure or external PR merge.

## Issue 15 / Runeshape screenshot — partial resolution, explicit quote limit

The public screenshot shows OCR reward-list labels for named Skill/Support rewards, not a copied-gem item-search failure. The user's additional image shows six gem-only rows and a separate Animus Exchange tooltip at level 16. It proves visible names/one tooltip, not that Windows OCR extracted every word or that all rewards share level 16. Existing `unpricedRewards` recognised prefixes but pricing needed a priced row to enter the label path. That prevented an all-unquoted gem list from receiving honest status labels. The condition and visibility tracking now include unquoted rewards.

Name matching now keeps prefixed Skill/Support rewards separate from untyped economy names: a homonymous Rune or an unresolved gem variant is not used as a quote. A tooltip level elsewhere on screen cannot supply the row's level. The label says **no economy quote**, never zero. Public probes returned no items/lines for SkillGems, SupportGems, Gems and KalguuranGems; the item SkillGem endpoint returned 404. This does not establish that the gems are untradeable or absent from the game. Adding empty categories would not fix pricing. No automatic trade search is made for each OCR row.

A second confirmed gap existed for copied gems: the Price-check gate excluded rarity Gem and did not construct gem-level/socket/quality filters. Copied recognised skill/support gems now use item trade, not currency exchange. Query uses exact copied gem level, minimum quality/support sockets, same corruption state and exact base name, with official `misc_filters.gem_level`, `misc_filters.gem_sockets` and `type_filters.quality` IDs. Windows UI locale is not consulted by these pure matching/query helpers. OCR engine source already selects the requested game language first, only falling back to Windows profile languages if unavailable. No proof attributes this screenshot to Windows French, and no OS OCR invocation was performed here.

Status: copied-gem query and all-gem reward status defects corrected. Automatic exact reward-list gem valuations remain unavailable without a variant-aware price source and sufficient level/quality/tier information. Regression tests derive text-level inputs from the displayed game names; they do not claim pixel OCR or an in-game visual test. No private screenshot is committed.

## Issue 12 — Instant Buyout classification corrected

The old mapper inferred Instant Buyout from `!listing.whisper`. The screenshot shows mixed badges despite an Instant Buyout-only search. The mapper now uses the immutable saved query context of that result set: `query.status.option === securable` establishes Instant Buyout regardless of message presence. For mixed/online/any searches, it remains unverified; neither missing whisper nor a guessed new API field is used as proof. Link text is neutral. A missing travel ticket is distinguished from missing login. No credentials were accessed and no travel action was sent.

## Issue 2 — listing currency controls, distinct from crafting display conversion

Official public filter metadata confirms a server `trade_filters.price.option` with a single currency or `exalted_divine`. It does not advertise Chance or an arbitrary exclusion list. The panel now offers a server currency selector and local exclusion checkboxes including Chance. These are explicitly **this-search controls**, not persistent application settings. No Rust settings schema or native startup/import behaviour is changed.

Controls change the next explicit Search prices action; they do not trigger hidden refreshes. Local exclusions preserve server order, count excluded fetched offers and explain that the filtered market total is unavailable. Refill stays sequential and bounded by the existing three batches of at most ten IDs. Tests prove all-excluded results stop at 30 IDs and cancelled/satisfied searches do not fetch more. Existing backend cooldown logic is unchanged. The browser link applies only the supported server filter; local exclusions cannot be promised on the official site. Missing/invalid fetched prices are omitted and counted instead of being rendered as zero.

## Attribution and evidence

Thanks to **Niou7** (15), **Far0n** (12), **shoko131** and **NigelvanDuijvendijk** (2, clarified request). Existing thereallordgru attribution for exchange sorting remains intact.

Public sources: https://github.com/andyanthoine/LazyPoe2/issues/15 ; https://github.com/andyanthoine/LazyPoe2/issues/12 ; https://github.com/andyanthoine/LazyPoe2/issues/2 ; https://www.pathofexile.com/api/trade2/data/filters . Public JSON/images and API probe results are preserved in task Assets.

Functional validation covers copied gem filters/routing, prefixed reward isolation, tooltip-level isolation, visibility tracking names, search-context classification, valid-price checks, server filter preservation, local currency counts/order, sequential cap and cancellation. Native/UI/game or authenticated travel validation is not claimed. No persistent settings changed, no Rust modified, no automatic game action or new visual-control loop.
