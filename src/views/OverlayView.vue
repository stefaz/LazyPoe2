<script setup lang="ts">
import { OverlayLifetime } from "../overlay-lifetime";
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow, PhysicalPosition, PhysicalSize } from "@tauri-apps/api/window";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import ItemView from "../components/ItemView.vue";
import { scoreSkipped } from "../item/item-rules";
import TradePanel from "../components/TradePanel.vue";
import ScreenReadView from "../components/ScreenReadView.vue";
import StashValueView from "../components/StashValueView.vue";
import MapCheckView from "../components/MapCheckView.vue";
import { isMapItem } from "../item/map-check";
import { profileRules, saveProfileRules } from "../profiles";
import type { MapCheck } from "../settings";
import { inList, matchNames, matchScreen, noteAnchor, unpricedRewards, type ScreenLine } from "../item/screen-read";
import { stashValue, type StashSlot, type StashValue } from "../item/stash";
import { screenFamilies } from "../item/screen-families";
import MarketView from "../components/MarketView.vue";
import { exchangeUrl, marketName } from "../item/market";
import type { ParsedItem } from "../item/parser";
import { canPriceCheck } from "../item/gem-trade";
import { readItem } from "../mod-data";
import { applyLanguage, t } from "../i18n";
import { debugState, watchDebugState } from "../debug";
import type { ItemCopyEvent } from "../events";
import { applyStrikeRemoved, applyTextColors, applyTheme, changesBetween, getSettings, saveSettings, type Settings } from "../settings";
import { priceLabel, prices, refreshPrices, resolveLeague, type PriceUnit } from "../prices";
import { modData } from "../mod-data";
import { tradeSearch, tradeUrl } from "../item/trade";
import { debugLog } from "../debug";
import { openUrl } from "../open";
import { DONATE_URL } from "../links";

type ResizeDirection = Parameters<ReturnType<typeof getCurrentWindow>["startResizeDragging"]>[0];

/** Default width of one column, in CSS pixels, at scale 1. */
const BASE_FONT_SIZE = 16;
/** 520 px at the former 15 px text: the same words per line. */
const COLUMN_WIDTH = Math.round((520 * BASE_FONT_SIZE) / 15);
/** Extra width of the currency side bar (two 2.6em columns, 0.25em apart, + 0.5em gap), at scale 1. */
const CURRENCY_BAR_WIDTH = 6 * BASE_FONT_SIZE;
const RESIZE_EDGES: ResizeDirection[] = [
  "North", "South", "East", "West", "NorthEast", "NorthWest", "SouthEast", "SouthWest",
];

const item = ref<ParsedItem | null>(null);
/** The last item copied (kept when a later copy fails): the screen read gives its tiers. */
const lastItem = ref<ParsedItem | null>(null);
/** The copied text of the item shown (saved as "my gear" on request). */
const itemText = ref("");
/** The shown item's colours (most frequent tier mark, gear score verdict), for the title bar or border. */
const frameColours = ref<{ grade?: string; score?: string }>({});
/** The colour each spot gets, as the options place them. */
const frameAt = (spot: "title" | "border") => {
  const ic = settings.value?.itemCheck;
  if (ic?.gradeFrame === spot && frameColours.value.grade) return frameColours.value.grade;
  if (ic?.scoreFrame === spot && frameColours.value.score) return frameColours.value.score;
  return undefined;
};
/** Opened with the compare shortcut: the comparison is shown at once. */
const compareNow = ref(false);
/** "This is my gear": the copied item saved in the settings, by hand only. */
async function saveGear(slot: string, text: string | null) {
  settings.value = await saveSettings({ myGear: { [slot]: text || null } });
}
// Each item shown: prices refreshed if they're over an hour old (one request at most).
watch(item, () => {
  if (settings.value?.prices) refreshPrices(settings.value.prices);
});
const error = ref<string | null>(null);
const panel = ref<HTMLElement | null>(null);
const settings = ref<Settings | null>(null);
watch(() => settings.value?.language, applyLanguage, { immediate: true });
watch(() => settings.value?.textColors, applyTextColors, { immediate: true, deep: true });
watch(() => settings.value?.overlay.strikeRemoved, applyStrikeRemoved, { immediate: true });
watch(() => settings.value?.theme, applyTheme, { immediate: true });
const columns = ref(1);
const pinned = ref(false);
/** Equipment, jewels and flasks: the items the trade search knows how to describe. */
/** Currency, essences, fragments…: priced by name (poe.ninja, the exchange), not searched by modifiers. */
const market = computed(() => (item.value ? marketName(item.value, modData, prices.snapshot?.values) : undefined));
const tradeable = computed(() => {
  const i = item.value;
  return !!i && canPriceCheck(i) && !market.value;
});
/** Set once pinned: the user owns the window's position and size until it closes. */
const detached = ref(false);
/** Size of text and columns; saved when the user resizes the overlay (pinned or not). */
const zoom = ref(1);
const dragging = ref(false);
const currencyBar = ref(false);
/** The price check is shown instead of the mods (Alt + F, or the magnifier). */
const tradeMode = ref(false);
/** A waystone or tablet: the map check shown (its tab), rather than crafting or price. */
const mapView = ref(false);
const isMap = computed(() => !!item.value && isMapItem(item.value) && settings.value?.mapCheck?.enabled !== false);
/** A screen read shown (the screen read shortcut), over the item. */
let ocrRevision = 0;
const screenRead = ref<{ lines: ScreenLine[]; error: string | null; stash?: StashPanel } | null>(null);
/** A special stash tab read on screen: its list, shown in the panel (the values are on the cells too). */
interface StashPanel { tab: string; value: StashValue | null; units: PriceUnit[]; rates: Partial<Record<PriceUnit, number>> }
/** The league searched (the one chosen at the top of the options; "" = the current one). */
const league = ref("Standard");
/** The current league was found (poe.ninja answered): else it's asked again at the next item. */
let leagueFound = false;
/** Only the latest lookup counts: a slow one mustn't overwrite a league chosen since. */
let leagueAsked = 0;
async function refreshLeague() {
  const mine = ++leagueAsked;
  try {
    const found = await resolveLeague(settings.value?.prices?.league ?? "");
    if (mine !== leagueAsked) return;
    league.value = found;
    leagueFound = true;
  } catch {
    // poe.ninja unreachable (no network yet, at startup): the last league found is kept.
    if (mine === leagueAsked) leagueFound = false;
  }
}
/** Donors don't see the "Support LazyPoe2" line at the bottom. */
const supporter = ref(true);
const refreshSupporter = async () => (supporter.value = await invoke<boolean>("supporter_status"));

/** Unscaled width of the content: columns, plus the currency bar when open. */
const contentWidth = () => COLUMN_WIDTH * columns.value + (currencyBar.value && !tradeMode.value ? CURRENCY_BAR_WIDTH : 0);

const savedScale = () => settings.value?.overlay.scale ?? 1;

const panelStyle = computed(() => ({
  width: detached.value ? "100vw" : `${contentWidth() * zoom.value}px`,
  height: detached.value ? "100vh" : undefined,
  fontSize: `${BASE_FONT_SIZE * zoom.value}px`,
  background: `rgba(var(--bg-rgb), ${settings.value?.overlay.opacity ?? 0.95})`,
  // Behind the sticky item name: nearly opaque, so what scrolls under it doesn't show through.
  "--panel-bg": `rgba(var(--bg-rgb), ${Math.max(settings.value?.overlay.opacity ?? 0.95, 0.97)})`,
  ...(frameAt("title") ? { "--head-tint": frameAt("title") } : {}),
  ...(frameAt("border") ? { borderColor: frameAt("border"), boxShadow: `inset 0 0 0 1px ${frameAt("border")}` } : {}),
}));

/**
 * Full height of the panel content, borders included, without scrolling. The currency bar
 * counts whole: it scrolls on its own (its max-height follows the window), so as it stands it
 * would never make a short window taller.
 */
function measure(): number {
  const el = panel.value;
  if (!el) return 200;
  const bar = el.querySelector<HTMLElement>(".currency-bar");
  if (bar) bar.style.maxHeight = "none";
  const height = Math.ceil(el.scrollHeight + (el.offsetHeight - el.clientHeight)) + 1;
  if (bar) bar.style.maxHeight = "";
  return height;
}

/** The overlay is on screen. */
const shown = ref(false);
const lifetime = new OverlayLifetime();

/** Resizes made by the app itself (fitting the content) aren't the user's: ignored until then. */
let autoResizeUntil = 0;
const markAutoResize = () => (autoResizeUntil = performance.now() + 600);
/** Where the app last put the overlay, to tell whether the user's resize moved it. */
let placedAt: { x: number; y: number } | null = null;
async function fitWindow(contentWidth: number, contentHeight: number, ticket = lifetime.ticket(), ocrSession?: number) {
  if (!lifetime.current(ticket)) return;
  markAutoResize();
  await invoke("show_overlay", { contentWidth, contentHeight, ocrSession });
  const pos = await getCurrentWindow().outerPosition();
  placedAt = { x: pos.x, y: pos.y };
}

/** keepColumns: a refit while the user works in the overlay keeps its width, so what they click stays under the cursor. */
async function show(keepColumns = false, ocrSession?: number) {
  const ticket = lifetime.open();
  shown.value = true;
  if (pinned.value) {
    // Pinned: keep the user's position, size and layout (the backend ignores the size).
    await invoke("show_overlay", { contentWidth: window.innerWidth, contentHeight: window.innerHeight, ocrSession });
    return;
  }
  detached.value = false;
  zoom.value = savedScale();
  if (!keepColumns) columns.value = 1;
  await nextTick();
  const maxHeight = await invoke<number>("overlay_max_height");
  if (!lifetime.current(ticket)) return;
  let height = measure();
  if (height > maxHeight && settings.value?.overlay.twoColumns !== false && !tradeMode.value) {
    // Too tall for the game window: prefixes and suffixes side by side.
    columns.value = 2;
    await nextTick();
    height = measure();
  }
  await fitWindow(contentWidth() * zoom.value, Math.min(height, maxHeight), ticket, ocrSession);
  // The page as laid out: text wider than its column (a wider font, a display scale) shows here.
  debugLog(() => {
    const el = panel.value;
    const widest = el ? Math.max(...[...el.querySelectorAll<HTMLElement>("*")].map((e) => e.getBoundingClientRect().right)) : 0;
    const font = el ? getComputedStyle(el).fontFamily : "";
    return `[overlay] page ${window.innerWidth}x${window.innerHeight} css px, wanted ${Math.round(contentWidth() * zoom.value)} wide, devicePixelRatio ${window.devicePixelRatio}, panel ${el?.clientWidth}/${el?.scrollWidth} wide, content reaches x=${Math.round(widest)}, Arimo loaded ${document.fonts.check('15px "Arimo Variable"')}, font ${font}`;
  });
}

/**
 * The window grew to fit the content, but WebKitGTK keeps the scrollbar it showed while the
 * window was too short: the bar narrows the text, a line wraps, and the content is a line too
 * tall for good. Laid out afresh, the bar only comes back if the content really doesn't fit.
 * Not while the user types: the box would lose the focus.
 */
function dropStaleScrollbar() {
  const el = panel.value;
  if (!el || el.scrollHeight <= el.clientHeight || document.activeElement?.matches(TYPED)) return;
  const top = el.scrollTop;
  el.style.display = "none";
  void el.offsetHeight;
  el.style.display = "";
  el.scrollTop = top;
}

let saveTimer: number | undefined;
/**
 * The window was resized. By the user (from its edges, pinned or not): the text follows the
 * width, and the size is saved once they stop. Not pinned, the height then fits the content again.
 */
function onResize() {
  if (performance.now() < autoResizeUntil) dropStaleScrollbar();
  // Only the user resizes a shown overlay: a hidden one (at startup…) is never saved.
  if (!shown.value || (!detached.value && performance.now() < autoResizeUntil)) return;
  zoom.value = window.innerWidth / contentWidth();
  window.clearTimeout(saveTimer);
  const ticket = lifetime.ticket();
  saveTimer = window.setTimeout(async () => {
    if (!lifetime.current(ticket)) return;
    const fresh = await getSettings();
    if (!lifetime.current(ticket)) return;
    if (Number.isFinite(zoom.value) && Math.abs(fresh.overlay.scale - zoom.value) > 0.01) {
      settings.value = await saveSettings({ overlay: { scale: zoom.value } });
    }
    // Resizing from the top or left edges moves the window too.
    const pos = await getCurrentWindow().outerPosition();
    if (!lifetime.current(ticket)) return;
    if (detached.value || !placedAt || pos.x !== placedAt.x || pos.y !== placedAt.y) await invoke("remember_overlay_position");
    if (!detached.value && shown.value) await show();
  }, 400);
}

// Dragging the overlay (from anywhere except its buttons). Done by hand so the
// "move" cursor only shows while the mouse button is down.
let dragStart = { x: 0, y: 0, left: 0, top: 0 };
let dragMoved = false;
async function onPointerDown(e: PointerEvent) {
  // Controls keep their own drag (sliders, number boxes, checkboxes…): only the rest moves the window.
  if (e.button !== 0 || (e.target as HTMLElement).closest("button, input, select, textarea, label, a, .rule-click")) return;
  panel.value?.setPointerCapture(e.pointerId);
  dragging.value = true;
  dragMoved = false;
  const pos = await getCurrentWindow().outerPosition();
  dragStart = { x: e.screenX, y: e.screenY, left: pos.x, top: pos.y };
}
let moveFrame = 0;
function onPointerMove(e: PointerEvent) {
  if (!dragging.value) return;
  dragMoved = true;
  const ratio = window.devicePixelRatio;
  const x = Math.round(dragStart.left + (e.screenX - dragStart.x) * ratio);
  const y = Math.round(dragStart.top + (e.screenY - dragStart.y) * ratio);
  cancelAnimationFrame(moveFrame);
  moveFrame = requestAnimationFrame(() => getCurrentWindow().setPosition(new PhysicalPosition(x, y)));
}
function onPointerUp(e: PointerEvent) {
  if (!dragging.value) return;
  dragging.value = false;
  panel.value?.releasePointerCapture(e.pointerId);
  // Remember where the user put it, once the last move has been applied.
  if (dragMoved) requestAnimationFrame(() => setTimeout(() => invoke("remember_overlay_position"), 50));
}

function startResize(direction: ResizeDirection) {
  getCurrentWindow().startResizeDragging(direction);
}

function invalidateWindowWork() {
  lifetime.close();
  shown.value = false;
  window.clearTimeout(saveTimer);
}
const hide = () => { invalidateWindowWork(); return invoke("hide_overlay"); };
/** Hidden for the labels a screen read put over the game: they stay. */
const hideKeepingLabels = () => { invalidateWindowWork(); return invoke("hide_overlay", { keepLabels: true }); };
/** "?" button: closes the overlay and opens the help in the main window. */
async function openHelp() {
  await hide();
  await invoke("open_help");
}
/** Gear button: closes the overlay and opens the options in the main window. */
async function openOptions(search?: string) {
  await hide();
  await invoke("open_options", { search: search ?? null });
}

async function toggleCurrencyBar() {
  currencyBar.value = !currencyBar.value;
  settings.value = await saveSettings({ overlay: { currencyBar: currencyBar.value } });
  if (detached.value) {
    // Keep the text size: widen or narrow the window by the bar's width.
    markAutoResize();
    // In screen pixels from the page's own ratio (on Linux, Tauri's logical pixels can differ).
    const ratio = window.devicePixelRatio;
    await getCurrentWindow().setSize(new PhysicalSize(Math.round(contentWidth() * zoom.value * ratio), Math.round(window.innerHeight * ratio)));
  }
}

/** Height of the content alone, even when the window is taller (pinned: the panel fills it). */
function naturalHeight(): number {
  const el = panel.value;
  if (!el) return window.innerHeight;
  const height = el.style.height;
  el.style.height = "auto";
  const natural = measure();
  el.style.height = height;
  return natural;
}

/**
 * The content changed size (currency bar, picked currency): fit the window again. Pinned, only
 * its height follows, as far as the game window allows; its place and width stay the user's.
 */
async function onLayout() {
  // Measured once the change is drawn: a view can tell before it redraws (a list folded).
  await nextTick();
  // Closed (Escape, a click outside): a search answering late doesn't bring it back.
  if (!shown.value || !item.value) return;
  if (!detached.value) return show(true);
  markAutoResize();
  await invoke("fit_overlay_height", { contentHeight: naturalHeight() });
}

/** A tooltip taller than the window: grow it (down to the game's height), then back. */
async function onTooltipSpace(event: Event) {
  if (!shown.value || detached.value || !item.value) return;
  const ticket = lifetime.ticket();
  const wanted = (event as CustomEvent<{ height: number }>).detail.height;
  const maxHeight = await invoke<number>("overlay_max_height");
  if (!lifetime.current(ticket)) return;
  const height = Math.min(Math.max(measure(), wanted), maxHeight);
  if (Math.abs(height - window.innerHeight) < 2) return;
  await fitWindow(window.innerWidth, height, ticket);
}
/**
 * Typing in the overlay (a value in the price check, a tier…): it never takes the keyboard (the
 * game keeps it), except while a box to type in has the focus. Then the game gets it back.
 */
const TYPED = "input:not([type=checkbox]):not([type=radio]):not([type=range]), textarea";
let typing = false;
let unlistenReopen: (() => void) | undefined;
/** Our own giving back of the keyboard makes the window lose the focus: not a click in the game. */
let releasedAt = 0;
/** A click in a box to type in: the window isn't active yet, so this comes before any focus. */
function onPointerDownType(e: PointerEvent) {
  if (typing || !(e.target as Element | null)?.closest?.(TYPED)) return;
  typing = true;
  invoke("overlay_keyboard", { on: true }).catch(() => {});
}
function onFocusIn(e: FocusEvent) {
  if (typing || !(e.target as Element | null)?.matches?.(TYPED)) return;
  typing = true;
  invoke("overlay_keyboard", { on: true }).catch(() => {});
}
function onFocusOut(e: FocusEvent) {
  if (!typing || (e.relatedTarget as Element | null)?.matches?.(TYPED)) return;
  typing = false;
  releasedAt = performance.now();
  invoke("overlay_keyboard", { on: false }).catch(() => {});
}
// Clicking back into the game closes the overlay, unless it is pinned.
const onBlur = () => {
  if (typing) {
    // Focus taken by the game while typing (a click in it): the overlay goes back to not taking it.
    typing = false;
    invoke("overlay_keyboard", { on: false }).catch(() => {});
  }
  if (performance.now() - releasedAt < 500) return;
  if (!pinned.value) hide();
};

async function togglePin() {
  pinned.value = !pinned.value;
  if (pinned.value) detached.value = true;
  await invoke("set_overlay_pinned", { pinned: pinned.value });
}

/** Several overlay windows can be open (pinned ones stay): each event says which one it is for. */
const myLabel = (() => {
  try {
    return getCurrentWindow().label;
  } catch {
    return "overlay";
  }
})();
const forMe = (target?: string | null) => !target || target === myLabel;

const tradePanel = ref<InstanceType<typeof TradePanel> | null>(null);
/** Magnifier: opens the price check; once in it, searches the ticked rows on the trade site. */
async function onMagnifier() {
  if (tradeMode.value && market.value) return openExchange();
  if (tradeMode.value && tradePanel.value) return tradePanel.value.search();
  await toggleTrade();
}

const unlisteners: UnlistenFn[] = [];
onMounted(async () => {
  watchDebugState();
  document.documentElement.classList.add("overlay");
  window.addEventListener("blur", onBlur);
  window.addEventListener("focusin", onFocusIn);
  // Back from the options or help opened with the gear or "?": the same item, as it was.
  listen("reopen-overlay", () => item.value && show(true)).then((u) => (unlistenReopen = u));
  window.addEventListener("pointerdown", onPointerDownType, true);
  window.addEventListener("focusout", onFocusOut);
  window.addEventListener("resize", onResize);
  window.addEventListener("tooltip-space", onTooltipSpace);
  settings.value = await getSettings();
  refreshLeague();
  currencyBar.value = settings.value.overlay.currencyBar !== false;
  await refreshSupporter();
  refreshPrices(settings.value.prices);
  unlisteners.push(
    await listen<Settings>("settings-changed", ({ payload }) => {
      settings.value = payload;
      refreshLeague();
      currencyBar.value = payload.overlay.currencyBar !== false;
      refreshSupporter();
      refreshPrices(payload.prices);
    }),
  );
  unlisteners.push(
    await listen<string | null>("overlay-hidden", ({ payload }) => {
      if (!forMe(payload)) return;
      invalidateWindowWork();
      pinned.value = false;
      detached.value = false;
      dragging.value = false;
    }),
  );
  unlisteners.push(await listen("ocr-cancelled", () => {
    ocrRevision++;
    // A stash tab's list goes with its labels (the stash closed): the whole overlay, not back to
    // an item checked earlier.
    if (screenRead.value?.stash && shown.value) {
      screenRead.value = null;
      hide();
      return;
    }
    // A read's panel left on screen goes with it: not an empty overlay.
    if (screenRead.value && shown.value) closeScreenRead();
    else screenRead.value = null;
  }));
  unlisteners.push(
    await listen<{ lines: ScreenLine[]; error: string | null; window: string; auto: boolean; session: number }>("screen-read", async ({ payload }) => {
      if (!forMe(payload.window)) return;
      const revision = ocrRevision;
      // Read again by itself (the page changed): new labels, or none; never the panel.
      if (payload.auto) {
        if (!(await showPriceLabels(payload.lines, true, payload.session)) && !(await showTierLabels(payload.lines, payload.session))) invoke("hide_labels").catch(() => {});
        return;
      }
      // Priced items on screen (the Runeshape tome's runes…): their prices beside each line,
      // over the game, instead of this panel.
      // A previous read's panel still on screen ("Check the item first…") goes once labels are up.
      if (await showPriceLabels(payload.lines, false, payload.session)) return closeScreenRead(true);
      // The Well of Souls' options: the tier of each, beside its line on screen.
      if (await showTierLabels(payload.lines, payload.session)) return closeScreenRead(true);
      if (revision !== ocrRevision) return;
      screenRead.value = { lines: payload.lines, error: payload.error };
      tradeMode.value = false;
      error.value = null;
      show(false, payload.session);
    }),
  );
  unlisteners.push(
    // A special stash tab on screen (Alt + B): each stack's value on its cell, and the tab's list
    // in the panel.
    await listen<{ session: number; tab: string; slots: StashSlot[]; window: string }>("stash-read", async ({ payload }) => {
      if (!forMe(payload.window)) return;
      const revision = ++ocrRevision;
      const stash = await showStashLabels(payload.tab, payload.slots, payload.session);
      if (!stash || revision !== ocrRevision) return;
      screenRead.value = { lines: [], error: null, stash };
      tradeMode.value = false;
      error.value = null;
      show(false, payload.session);
    }),
  );
  unlisteners.push(
    await listen<ItemCopyEvent>("item-copy", ({ payload }) => {
      if (!forMe(payload.window)) return;
      screenRead.value = null;
      // The current league wasn't found yet (no network at startup): asked again. The price
      // panels search again once it's known.
      if (!leagueFound) refreshLeague();
      if (payload.status === "copied") {
        item.value = readItem(payload.text);
        if (item.value) lastItem.value = item.value;
        itemText.value = payload.text;
        error.value = item.value ? null : t("This text is not a Path of Exile 2 item.");
        tradeMode.value = payload.trade === "panel" && !!item.value && (tradeable.value || !!market.value);
        // A waystone or tablet copied with the mod check: the map check first.
        mapView.value = isMap.value && payload.trade !== "panel" && payload.trade !== "site";
        compareNow.value = payload.trade === "compare";
        if (payload.trade === "site" && item.value && tradeable.value) searchTrade();
        if (payload.trade === "site" && market.value) openExchange();
      } else if (item.value && shown.value) {
        // A failed copy while an item is shown (the cursor left the item): keep it.
        return;
      } else {
        item.value = null;
        error.value = payload.error;
      }
      show();
    }),
  );
  // The page's pixel ratio first: the backend sizes this window with it (see page_scale).
  await reportPixelRatio();
  // Listening: checks can be sent to this window.
  invoke("overlay_ready").catch(() => {});
});

/** Tells the backend this page's pixel ratio, now and whenever it changes (another screen, scale). */
async function reportPixelRatio() {
  await invoke("page_scale", { ratio: window.devicePixelRatio }).catch(() => {});
  matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`).addEventListener("change", () => reportPixelRatio(), { once: true });
}
onUnmounted(() => {
  invalidateWindowWork();
  unlisteners.forEach((unlisten) => unlisten());
  window.removeEventListener("blur", onBlur);
  window.removeEventListener("focusin", onFocusIn);
  unlistenReopen?.();
  window.removeEventListener("pointerdown", onPointerDownType, true);
  window.removeEventListener("focusout", onFocusOut);
  window.removeEventListener("resize", onResize);
  window.removeEventListener("tooltip-space", onTooltipSpace);
});
/**
 * Price labels beside the priced items a screen read found, over the game (labels window).
 * False when there's none: the screen read panel shows the modifiers instead.
 */
type PriceTag = { x: number; y: number; height: number; text: string; muted: boolean; key: string; value?: number };
/** The labels last put (without the note), to keep a line one read misses (read again: same page). */
let lastTags: PriceTag[] = [];
async function showPriceLabels(lines: ScreenLine[], again = false, session?: number): Promise<boolean> {
  const units = settings.value?.prices?.enabled ? settings.value.prices.units : [];
  const values = prices.snapshot?.values;
  if (!values || !units.length) return false;
  const matched = matchNames(lines, Object.keys(values));
  const rewards = unpricedRewards(lines, matched);
  if (!matched.length && !rewards.length) return false;
  // The list's lines only: not a name read elsewhere on screen (the minimap…).
  const kept = new Set<object>(inList<{ x: number; y: number; width: number; height: number }>([...matched, ...rewards]));
  const found = matched.filter((m) => kept.has(m));
  const unpriced = rewards.filter((l) => kept.has(l));
  if (!found.length && !unpriced.length) return false;
  const tags: PriceTag[] = [
    ...found.map((m) => ({ x: m.x + m.width, y: m.y, height: m.height, text: priceLabel(m.name, units, m.count) || "?", muted: false, key: m.name, value: values[m.name] === undefined ? undefined : values[m.name] * m.count })),
    // Rewards poe.ninja has no price for (named skill and support gems…): said so, greyed.
    ...unpriced.map((l) => ({ x: l.x + l.width, y: l.y, height: l.height, text: /^(skill|support)\s*[:;]/i.test(l.text.trim()) ? "no economy quote" : t("no price"), muted: true, key: l.text })),
  ];
  // Read again on the same page (most lines found again): a line this read missed keeps its
  // label, so it doesn't blink on and off from one read to the next.
  const keys = new Set(tags.map((tag) => tag.key));
  if (again && lastTags.filter((tag) => keys.has(tag.key)).length * 2 >= lastTags.length) {
    for (const old of lastTags) {
      if (!tags.some((tag) => Math.abs(tag.y - old.y) < old.height)) tags.push(old);
    }
  }
  lastTags = tags;
  // The most expensive line stands out (Options → Experimental), when there are several.
  const priced = tags.filter((tag) => tag.value !== undefined);
  const highest = settings.value?.screenReadBest && priced.length > 1 ? Math.max(...priced.map((tag) => tag.value!)) : undefined;
  const labels: { x: number; y: number; height: number; text: string; muted: boolean; live?: boolean; best?: boolean }[] = tags.map(({ x, y, height, text, muted, value }) => ({
    x, y, height, text, muted, best: highest !== undefined && value === highest,
  }));
  // Above the first line: the prices come from an experimental screen read.
  // Of all the labels, kept ones included.
  const first = noteAnchor(tags.map((tag) => ({ ...tag, width: 0 })))!;
  labels.push({
    x: first.x,
    y: Math.round(first.y - first.height * 1.4),
    height: first.height,
    text: t("Experimental OCR: a line may be missed or misread"),
    muted: true,
    // Read again by itself (Options → Experimental): "OCR ON" with a green dot while it runs.
    live: !!settings.value?.screenReadFollow,
  });
  // The lines' area, a little wider, to check they're still on screen.
  const all = [...found, ...unpriced];
  const left = Math.min(...all.map((m) => m.x)) - 10;
  const top = Math.min(...all.map((m) => m.y)) - 10;
  const right = Math.max(...all.map((m) => m.x + m.width)) + 10;
  const bottom = Math.max(...all.map((m) => m.y + m.height)) + 10;
  try {
    await invoke("show_labels", { session, labels, watch: { x: left, y: top, width: right - left, height: bottom - top }, names: [...found.map((m) => m.name), ...unpriced.map(l=>l.text)] });
    return true;
  } catch {
    // A rejected label session must never fall back to reopening the OCR panel.
    return true;
  }
}

/** The special stash tabs' names, by layout. */
const STASH_TABS: Record<string, string> = {
  currency: "Currency", fragments: "Fragments", abyss: "Abyss", ritual: "Ritual", essence: "Essences", breach: "Breach",
  expedition: "Expedition", delirium: "Delirium", socketables_runes: "Runes", socketables_kalguuran: "Kalguuran runes",
  socketables_augments: "Augments", socketables_soulcores: "Soul cores", socketables_idols: "Idols",
};

/** A stash tab read on screen: each stack's value on its cell. Returns the tab's list, for the panel. */
async function showStashLabels(tab: string, slots: StashSlot[], session: number): Promise<StashPanel | null> {
  if (!slots.length) return null;
  const snapshot = prices.snapshot;
  const units = settings.value?.prices?.enabled ? settings.value.prices.units : [];
  const name = t(STASH_TABS[tab] ?? "Stash tab");
  const value = snapshot && units.length ? stashValue(slots, snapshot.values, units, snapshot.units, !!settings.value?.screenReadBest) : null;
  const labels = value?.labels ?? [];
  debugLog(`stash: ${tab}, ${slots.length} cells, ${labels.length} labels`);
  // Kept while this tab stays open (checked by the backend). With nothing to put on the cells,
  // none: the list in the panel still goes once the stash closes.
  const left = Math.min(...slots.map((s) => s.x));
  const top = Math.min(...slots.map((s) => s.y));
  const watch = { x: left, y: top, width: Math.max(...slots.map((s) => s.x + s.size)) - left, height: Math.max(...slots.map((s) => s.y + s.size)) - top };
  await invoke("show_labels", { session, labels, watch, names: [] }).catch(() => {});
  return { tab: name, value, units, rates: snapshot?.units ?? {} };
}

/**
 * Modifiers read on screen (the Well of Souls' options): "T2/5" beside each, over the game, for
 * the last item checked or the base named on screen. False when none was recognised.
 */
async function showTierLabels(lines: ScreenLine[], session?: number): Promise<boolean> {
  // The item's tooltip may be on screen too: only the lines under its "Well of Souls" note.
  const note = lines.find((l) => /well of souls to reveal|puits des [âa]mes pour r[ée]v[ée]ler/i.test(l.text));
  const found = matchScreen(lines, screenFamilies(item.value ?? lastItem.value, lines, modData)).filter((m) => m.rank && (!note || m.y > note.y));
  if (!found.length) return false;
  const tierCount = (m: (typeof found)[number]) => m.family.allTiers.length || m.family.tiers.length;
  const labels: { x: number; y: number; height: number; text: string; muted: boolean; live?: boolean; best?: boolean }[] = found.map((m) => ({
    x: m.x + m.width,
    y: m.y,
    height: m.height,
    text: `T${m.rank}/${tierCount(m)}${m.roll !== undefined ? ` · ${Math.round(m.roll * 100)}%` : ""}${m.family.abyssal ? " ◆" : ""}`,
    muted: false,
    best: found.length > 1 && m.rank === Math.min(...found.map((x) => x.rank!)),
  }));
  const first = noteAnchor(found)!;
  labels.push({ x: first.x, y: Math.round(first.y - first.height * 1.4), height: first.height, text: t("Experimental OCR: a line may be missed or misread"), muted: true });
  const left = Math.min(...found.map((m) => m.x)) - 10;
  const top = Math.min(...found.map((m) => m.y)) - 10;
  const right = Math.max(...found.map((m) => m.x + m.width)) + 10;
  const bottom = Math.max(...found.map((m) => m.y + m.height)) + 10;
  try {
    await invoke("show_labels", { session, labels, watch: { x: left, y: top, width: right - left, height: bottom - top }, names: found.map((m) => m.text) });
    return true;
  } catch {
    // A rejected label session must never fall back to reopening the OCR panel.
    return true;
  }
}

/** Back from a screen read: the item again, or nothing to show. keepLabels: the read's labels stay. */
async function closeScreenRead(keepLabels = false) {
  if (keepLabels && !screenRead.value) return;
  screenRead.value = null;
  if (!item.value) return keepLabels ? hideKeepingLabels() : hide();
  await nextTick();
  onLayout();
}

/** The tabs of a waystone or tablet: map check, crafting (the mods view) or price. */
async function showTab(tab: "map" | "craft" | "price") {
  mapView.value = tab === "map";
  tradeMode.value = tab === "price";
  await nextTick();
  onLayout();
}

/** A mark or the profile changed in the map check. */
async function saveMapCheck(check: MapCheck) {
  if (!settings.value) return;
  const mapCheck = changesBetween(settings.value.mapCheck, check);
  settings.value = { ...settings.value, mapCheck: check };
  await saveSettings({ mapCheck });
}

/** Magnifier: the price check instead of the mods, and back. */
async function toggleTrade() {
  tradeMode.value = !tradeMode.value;
  mapView.value = false;
  await nextTick();
  onLayout();
}

/** Opens the item's search on the official trade site with the usual ticks (Alt + T). */
async function openExchange() {
  if (!market.value) return;
  await refreshLeague();
  const url = exchangeUrl(market.value, modData, league.value, settings.value?.trade?.saleType);
  if (url) await openUrl(url);
}

async function searchTrade() {
  if (!item.value) return;
  await refreshLeague();
  const search = tradeSearch(item.value, modData, settings.value?.trade);
  const unknown = search.found.unknown;
  debugLog(`trade search in ${league.value}: ${JSON.stringify(search.query)}${unknown.length ? ` (not on the trade site: ${unknown.join(" | ")})` : ""}`);
  await openUrl(tradeUrl(search.query, league.value));
}
</script>

<template>
  <div
    ref="panel"
    class="panel"
    :class="{ pinned, detached, dragging }"
    :style="panelStyle"
    @pointerdown="onPointerDown"
    @pointermove="onPointerMove"
    @pointerup="onPointerUp"
    @pointercancel="onPointerUp"
  >
    <span v-if="debugState.recording" class="recording" :title="t('Recording a problem')"></span>
    <div class="actions">
      <button
        v-if="item && !tradeMode"
        class="icon currency-toggle"
        :class="{ active: currencyBar }"
        :title="t(currencyBar ? 'Hide currencies' : 'Currencies: see what each one can add')"
        @click="toggleCurrencyBar"
      >
        <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
          <!-- A coin: a dollar sign in a circle -->
          <g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <circle cx="12" cy="12" r="9.5" />
            <path d="M15 8.5c-.5-.9-1.6-1.5-3-1.5c-1.9 0-3 .9-3 2.3c0 3 6 1.6 6 4.6c0 1.4-1.2 2.4-3 2.4c-1.5 0-2.6-.6-3.1-1.6M12 5.5v13" />
          </g>
        </svg>
      </button>
      <button
        v-if="item && (tradeable || market)"
        class="icon trade"
        :class="{ active: tradeMode }"
        :title="t(tradeMode ? 'Search on the trade site (opens your browser)' : 'Price check: tick what to search on the trade site')"
        :aria-label="t(tradeMode ? 'Search on the trade site (opens your browser)' : 'Price check')"
        @click="onMagnifier"
      >
        <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
          <!-- A magnifying glass -->
          <g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
            <circle cx="10.5" cy="10.5" r="6" />
            <path d="M15 15 20.5 20.5" />
          </g>
        </svg>
      </button>
      <button class="icon help" :title="t('Help')" :aria-label="t('Help')" @click="openHelp">
        <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
          <g fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round">
            <circle cx="12" cy="12" r="9" />
            <path d="M9.6 9.3a2.5 2.5 0 1 1 3.4 2.3c-.6.3-1 .8-1 1.5v.6M12 16.6v.4" />
          </g>
        </svg>
      </button>
      <button class="icon gear" :title="t('Options')" :aria-label="t('Options')" @click="openOptions()">
        <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
          <!-- Same outline gear as the main window's title bar. -->
          <path
            fill="none"
            stroke="currentColor"
            stroke-width="1.2"
            d="M12 15.2a3.2 3.2 0 1 0 0-6.4 3.2 3.2 0 0 0 0 6.4Zm7.4-2.2.1-1-.1-1 2-1.6-2-3.4-2.4 1a7.4 7.4 0 0 0-1.7-1L15 3.5h-4l-.4 2.5a7.4 7.4 0 0 0-1.7 1l-2.4-1-2 3.4 2 1.6-.1 1 .1 1-2 1.6 2 3.4 2.4-1c.5.4 1.1.7 1.7 1l.4 2.5h4l.4-2.5c.6-.3 1.2-.6 1.7-1l2.4 1 2-3.4-2-1.6Z"
          />
        </svg>
      </button>
      <button
        class="icon pin"
        :class="{ active: pinned }"
        :title="t(pinned ? 'Unpin (close automatically again)' : 'Pin: keep this window open')"
        @click="togglePin"
      >
        <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
          <path fill="currentColor" d="M14.5 2.5 21.5 9.5 19.4 10.3 15.6 14.1 15.9 18.7 14.1 20.5 9.9 16.3 4.6 21.6 3.2 21.6 3.2 20.2 8.5 14.9 4.3 10.7 6.1 8.9 10.7 9.2 14.5 5.4Z" />
        </svg>
      </button>
      <button v-if="pinned" class="icon close" :title="t('Close')" @click="hide">
        <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
          <path stroke="currentColor" stroke-width="2.5" stroke-linecap="round" d="M6 6 18 18M18 6 6 18" />
        </svg>
      </button>
    </div>
    <p v-if="error" class="error">{{ error }}</p>
    <nav v-if="isMap && !screenRead" class="tabs">
      <button :class="{ active: mapView }" @click="showTab('map')">{{ t("Map check") }}</button>
      <button :class="{ active: !mapView && !tradeMode }" @click="showTab('craft')">{{ t("Crafting") }}</button>
      <button v-if="tradeable" :class="{ active: !mapView && tradeMode }" @click="showTab('price')">{{ t("Price") }}</button>
    </nav>
    <StashValueView
      v-if="screenRead?.stash"
      :tab="screenRead.stash.tab"
      :value="screenRead.stash.value"
      :units="screenRead.stash.units"
      :rates="screenRead.stash.rates"
      :has-item="!!item"
      @back="closeScreenRead"
      @layout="onLayout"
    />
    <ScreenReadView
      v-else-if="screenRead"
      :lines="screenRead.lines"
      :error="screenRead.error"
      :item="item ?? lastItem"
      @back="closeScreenRead"
      @layout="onLayout"
    />
    <MapCheckView
      v-else-if="item && isMap && mapView && settings"
      :item="item"
      :check="settings.mapCheck"
      @change="saveMapCheck"
      @layout="onLayout"
    />
    <MarketView
      v-else-if="item && market"
      :item="item"
      :name="market"
      :units="settings?.prices?.units"
      :league="league"
      :sellers="tradeMode"
      :options="settings?.trade"
      @layout="onLayout"
    />
    <TradePanel
      v-else-if="item && tradeMode"
      ref="tradePanel"
      :item="item"
      :options="settings?.trade"
      :league="league"
      :rules="settings?.itemCheck?.showScore && !scoreSkipped(item, settings.itemCheck.tradeSkip) ? profileRules(settings) : undefined"
      :grade-rules="profileRules(settings)"
      :own-levels="settings?.itemCheck?.showScore && !scoreSkipped(item, settings.itemCheck.scoreSkip) ? settings?.itemCheck?.levels : undefined"
      @frame="(c) => (frameColours = c)"
      :score-levels="settings?.itemCheck?.tradeVerdicts !== false ? settings?.itemCheck?.levels : undefined"
      @back="toggleTrade"
      @layout="onLayout"
    />
    <ItemView v-else-if="item" :item="item" :columns="columns" :currency-bar="currencyBar"
      :default-currencies="settings?.defaultCurrencies"
      :multi-currency="settings?.currencyMulti"
      :price-units="settings?.prices?.enabled ? settings.prices.units : []"
      :hidden="settings?.overlay.hiddenSections"
      :show-chances="settings?.showChances"
      :rules="profileRules(settings)"
      :score-levels="settings?.itemCheck?.showScore && !scoreSkipped(item, settings.itemCheck.scoreSkip) ? settings?.itemCheck?.levels : undefined"
      :my-gear="settings?.myGear"
      :item-text="itemText"
      :compare-now="compareNow"
      :compare="settings?.itemCheck?.compare !== false"
      @rules="async (r) => (settings = await saveProfileRules(r))"
      @save-gear="saveGear"
      :weapon-sets="settings?.itemCheck?.weaponSets"
      :active-set="settings?.itemCheck?.activeSet"
      @frame="(c) => (frameColours = c)"
      @open-option="openOptions"
      @layout="onLayout"
    />
    <!-- Kept at the bottom while the overlay scrolls; hidden for donors. -->
    <footer v-if="!supporter" class="donate">
      <button :title="t('LazyPoe2 is free. If it helps you, a small donation of any amount keeps it going.')" @click="openUrl(DONATE_URL)">
        <span class="heart">♥</span> {{ t("Support LazyPoe2") }}
      </button>
    </footer>
  </div>
  <!-- Resize edges, pinned or not; the corner grip only when pinned. -->
  <div
    v-for="edge in RESIZE_EDGES"
    :key="edge"
    :class="['resize', edge]"
    @mousedown.prevent="startResize(edge)"
  ></div>
  <div v-if="pinned" class="grip" aria-hidden="true"></div>
</template>

<style>
html.overlay, html.overlay body { background: transparent; overflow: hidden; }
</style>

<style scoped>
.panel {
  box-sizing: border-box;
  max-height: 100vh;
  overflow-y: auto;
  padding: 0.6rem 0.8rem;
  background: rgba(var(--bg-rgb), 0.94);
  border: 1px solid var(--control);
  border-radius: 4px;
}
.panel.detached { max-height: none; }
.panel { user-select: none; }
.panel.dragging { cursor: move; }
.error { color: #e07a5f; margin: 0; padding-right: 8.4rem; }
.tabs { display: flex; gap: 0.3rem; margin: 0 8.4rem 0.5rem 0; }
.tabs button {
  background: var(--surface); color: var(--text-3); border: 1px solid var(--control); border-radius: 4px;
  padding: 0.15rem 0.6rem; font: inherit; font-size: var(--fs-sm); cursor: pointer;
}
.tabs button.active { color: var(--gold-bright); border-color: var(--gold-line); background: var(--surface-raised); }
.tabs button:hover { color: var(--text); }
.panel { position: relative; min-height: 2.8rem; }
.recording {
  position: absolute; top: 4px; left: 4px; z-index: 5; width: 8px; height: 8px; border-radius: 50%;
  background: var(--danger); pointer-events: none; animation: blink 1.2s infinite;
}
@keyframes blink { 50% { opacity: 0.25; } }
.panel :deep(h2) { padding-right: 10.2rem; }
/* Buttons stay at the top right while the overlay scrolls: a zero-height sticky row, first in the panel. */
.actions {
  position: sticky; top: -0.15rem; z-index: 3; height: 0;
  margin: -0.15rem -0.3rem 0 0; display: flex; justify-content: flex-end; gap: 0.3rem;
}
/* "Support LazyPoe2", bottom left (away from the resize corner), kept at the bottom edge (sticky offsets count from inside the 0.6rem padding). */
.donate {
  position: sticky; bottom: -0.6rem; z-index: 2;
  margin: 0.4rem -0.8rem -0.6rem; padding: 0.25rem 0.8rem 0.35rem;
  background: var(--panel-bg); border-top: 1px solid var(--line); text-align: left;
}
.donate button {
  font: inherit; font-size: var(--fs-sm); padding: 0.1rem 0.5rem; cursor: pointer;
  color: var(--text-3); background: none; border: 1px solid transparent; border-radius: 4px;
}
.donate button:hover { color: var(--text); border-color: var(--control); }
.donate .heart { color: #ff6e8c; }
/* The currency icons stay where they are while the content scrolls (same spot as unscrolled:
   2.2em below the top, under the buttons). Too tall for the window: they scroll on their own. */
.panel :deep(.currency-bar) {
  position: sticky; top: 2.2em; z-index: 1; align-self: flex-start;
  max-height: calc(100vh - 4.5em); overflow-y: auto; scrollbar-width: none;
}
/* The item's name and base stay at the top too, over what scrolls under them. */
.panel :deep(.item-head) {
  /* Sticky offsets count from inside the panel's padding (0.6rem): up to its very top edge. */
  position: sticky; top: -0.6rem; z-index: 2;
  margin-top: -0.45rem; padding-top: 0.45rem; padding-bottom: 0.3rem; margin-bottom: -0.15rem;
  /* A soft edge, so a line half under it reads as scrolled away. */
  box-shadow: 0 0.35rem 0.35rem -0.2rem var(--panel-bg);
  background: var(--panel-bg);
}
/* The title bar in the item's colour (Options → Item check): a tint behind the name. */
/* The tint reaches both edges of the panel (a wide shadow, clipped to the bar's own height). */
.panel[style*="--head-tint"] :deep(.item-head) {
  --tint: color-mix(in srgb, var(--head-tint) 32%, var(--bg));
  background: var(--tint);
  box-shadow: 0 0 0 100vmax var(--tint);
  clip-path: inset(0 -100vmax);
}
/* The currency bar starts under the coloured title bar. */
.panel[style*="--head-tint"] :deep(.currency-bar) {
  margin-top: calc(var(--head-h) + 0.3em);
  top: calc(var(--head-h) - 0.3rem);
}
.icon {
  display: flex; align-items: center; justify-content: center;
  width: 28px; height: 28px; padding: 0;
  background: var(--surface); border: 1px solid var(--line-strong); border-radius: 4px;
  color: var(--text-4); cursor: pointer;
}
.icon:hover { border-color: var(--control); color: var(--text-2); }
.currency-toggle.active, .pin.active { color: var(--accent); border-color: var(--accent); background: var(--accent-bg); }
.close:hover { color: #e07a5f; border-color: #e07a5f; }
.resize { position: fixed; z-index: 10; }
.North, .South { left: 8px; right: 8px; height: 6px; cursor: ns-resize; }
.East, .West { top: 8px; bottom: 8px; width: 6px; cursor: ew-resize; }
.North { top: 0; } .South { bottom: 0; } .East { right: 0; } .West { left: 0; }
.NorthEast, .NorthWest, .SouthEast, .SouthWest { width: 14px; height: 14px; }
.NorthEast { top: 0; right: 0; cursor: nesw-resize; }
.SouthWest { bottom: 0; left: 0; cursor: nesw-resize; }
.NorthWest { top: 0; left: 0; cursor: nwse-resize; }
.SouthEast { bottom: 0; right: 0; cursor: nwse-resize; }
.grip {
  position: fixed; right: 3px; bottom: 3px; width: 10px; height: 10px; pointer-events: none;
  border-right: 2px solid var(--accent); border-bottom: 2px solid var(--accent); opacity: 0.7;
}
</style>
