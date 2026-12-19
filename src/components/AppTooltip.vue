<script setup lang="ts">
// Tooltips in the app's style for every element with a title attribute. The browser's own
// tooltips are cut past about 1000 characters and can't be styled: the title is moved to
// data-tip while hovered, so the native one never shows.
//
// A line starting with TOOLTIP_HIGHLIGHT is highlighted (the item's own base or tier).
// When the tooltip is taller than the window, it asks for room with a "tooltip-space" event
// (the overlay grows its window); only if there is still not enough height does it switch
// to columns, then to smaller text.
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from "vue";
import { TOOLTIP_DIM, TOOLTIP_HIGHLIGHT } from "../tooltip";

const text = ref("");
const style = ref<Record<string, string>>({});
const box = ref<HTMLElement>();
let target: HTMLElement | null = null;
/** Ancestors' titles, put away while a child's tooltip shows (else the browser shows theirs). */
let parked: HTMLElement[] = [];
function park(el: HTMLElement) {
  for (let p = el.parentElement; p; p = p.parentElement) {
    const title = p.getAttribute("title");
    if (title === null) continue;
    p.setAttribute("data-tip-parked", title);
    p.removeAttribute("title");
    parked.push(p);
  }
}
function unpark() {
  for (const p of parked) {
    const title = p.getAttribute("data-tip-parked");
    if (title !== null && p.getAttribute("title") === null) p.setAttribute("title", title);
    p.removeAttribute("data-tip-parked");
  }
  parked = [];
}
let timer: number | undefined;
let mouse = { x: 0, y: 0 };
let grown = false;

const MARGIN = 8;
const OFFSET = 16;

const lines = computed(() =>
  text.value.split("\n").map((line) => {
    const highlight = line.startsWith(TOOLTIP_HIGHLIGHT);
    const dim = line.startsWith(TOOLTIP_DIM);
    return { text: highlight || dim ? line.slice(1) : line, highlight, dim };
  }),
);

function tipOf(el: HTMLElement): string {
  const title = el.getAttribute("title");
  if (title !== null) {
    el.setAttribute("data-tip", title);
    el.removeAttribute("title");
  }
  return el.getAttribute("data-tip") ?? "";
}

/** Asks the window for this height (0: back to normal) and waits for it. */
function askForHeight(height: number): Promise<void> {
  return new Promise((resolve) => {
    const before = window.innerHeight;
    window.dispatchEvent(new CustomEvent("tooltip-space", { detail: { height } }));
    const started = Date.now();
    const wait = () => (window.innerHeight !== before || Date.now() - started > 250 ? resolve() : requestAnimationFrame(wait));
    requestAnimationFrame(wait);
  });
}

async function place(el: HTMLElement, fontSize: string) {
  style.value = { left: "0px", top: "0px", visibility: "hidden", fontSize };
  await nextTick();
  const tip = box.value;
  if (!tip || target !== el) return;
  const needed = tip.offsetHeight + 2 * MARGIN;
  if (needed > window.innerHeight) {
    grown = true;
    await askForHeight(needed);
    if (target !== el || !box.value) return;
  }
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  // Under the hovered element, or above it: never over its own text. When it fits on neither
  // side, the side with more room, with columns, then smaller text, to fit there.
  const rect = el.getBoundingClientRect();
  const below = vh - MARGIN - (rect.bottom + 4);
  const above = rect.top - 4 - MARGIN;
  const fits = (room: number) => tip.offsetHeight <= room;
  const side: "below" | "above" = fits(below) || (!fits(above) && below >= above) ? "below" : "above";
  const room = side === "below" ? below : above;
  // A side too small to be of use: the whole height (over the mouse then, as before).
  const limit = room > 6 * MARGIN ? room : vh - 2 * MARGIN;
  for (let columns = 2; columns <= 3 && tip.offsetHeight > limit; columns++) {
    style.value = { ...style.value, columnCount: String(columns), maxWidth: `${vw - 2 * MARGIN}px` };
    await nextTick();
  }
  for (let size = parseFloat(fontSize); tip.offsetHeight > limit && size > 9; ) {
    size *= 0.9;
    style.value = { ...style.value, fontSize: `${size}px` };
    await nextTick();
  }
  const w = tip.offsetWidth;
  const h = tip.offsetHeight;
  let x = mouse.x + OFFSET;
  if (x + w > vw - MARGIN) x = Math.max(MARGIN, mouse.x - OFFSET - w);
  let y = side === "below" ? rect.bottom + 4 : rect.top - 4 - h;
  if (y < MARGIN || y + h > vh - MARGIN) {
    // Too big even so: under or over the mouse, as close as it can.
    y = mouse.y + OFFSET;
    if (y + h > vh - MARGIN) y = Math.max(MARGIN, mouse.y - OFFSET - h);
  }
  if (x + w > vw - MARGIN) x = Math.max(MARGIN, vw - MARGIN - w);
  if (y + h > vh - MARGIN) y = Math.max(MARGIN, vh - MARGIN - h);
  style.value = { ...style.value, left: `${x}px`, top: `${y}px`, visibility: "visible" };
}

function hide() {
  window.clearTimeout(timer);
  if (target) {
    // Give the title back, so a later Vue update of it is not lost.
    const tip = target.getAttribute("data-tip");
    if (tip !== null && target.getAttribute("title") === null) target.setAttribute("title", tip);
    target.removeAttribute("data-tip");
  }
  target = null;
  unpark();
  text.value = "";
  if (grown) {
    grown = false;
    window.dispatchEvent(new CustomEvent("tooltip-space", { detail: { height: 0 } }));
  }
}

/**
 * A click hides the tooltip but keeps the element's title put away until the mouse leaves it:
 * given back at once, the browser would show its own (unstyled, clipped) tooltip over it.
 */
function hideOnClick() {
  window.clearTimeout(timer);
  text.value = "";
  // The click may change the element's title (Vue puts it back): put it away again once updated.
  const el = target;
  requestAnimationFrame(() =>
    requestAnimationFrame(() => {
      const title = el?.getAttribute("title");
      if (el && el === target && title !== null && title !== undefined) {
        el.setAttribute("data-tip", title);
        el.removeAttribute("title");
      }
    }),
  );
  if (grown) {
    grown = false;
    window.dispatchEvent(new CustomEvent("tooltip-space", { detail: { height: 0 } }));
  }
}

function onOver(event: MouseEvent | FocusEvent) {
  const find = () => (event.target as HTMLElement | null)?.closest?.<HTMLElement>("[title], [data-tip]");
  if (find() === target) return;
  hide();
  // Found again: an ancestor's title, put away for the last tooltip, is back.
  const el = find();
  if (!el) return;
  target = el;
  park(el);
  if (!tipOf(el).trim()) return;
  timer = window.setTimeout(() => {
    if (target !== el) return;
    // A game term inside a modifier: its definition, then the modifier's own tooltip (tiers).
    const around = el.classList.contains("game-term") ? parked.map((p) => p.getAttribute("data-tip-parked") ?? "") : [];
    text.value = [tipOf(el), ...around].filter((s) => s.trim()).join("\n\n");
    // Follows the text size of the item view (the overlay's text size setting).
    const base = el.closest<HTMLElement>(".layout, .panel, main") ?? document.body;
    place(el, `${parseFloat(getComputedStyle(base).fontSize) * 0.85}px`);
  }, 350);
}

function onMove(event: MouseEvent) {
  mouse = { x: event.clientX, y: event.clientY };
}

function onFocus(event: FocusEvent) {
  const rect = (event.target as HTMLElement)?.getBoundingClientRect();
  if (rect) mouse = { x: rect.left, y: rect.bottom };
  onOver(event);
}
function onKey(event: KeyboardEvent) { if (event.key === "Escape") hide(); }
onMounted(() => {
  document.addEventListener("mouseover", onOver);
  document.addEventListener("focusin", onFocus);
  document.addEventListener("focusout", hide);
  document.addEventListener("keydown", onKey);
  document.addEventListener("mousemove", onMove, { passive: true });
  document.addEventListener("mousedown", hideOnClick);
  document.documentElement.addEventListener("mouseleave", hide);
  window.addEventListener("blur", hide);
});
onBeforeUnmount(() => {
  document.removeEventListener("mouseover", onOver);
  document.removeEventListener("focusin", onFocus);
  document.removeEventListener("focusout", hide);
  document.removeEventListener("keydown", onKey);
  document.removeEventListener("mousemove", onMove);
  document.removeEventListener("mousedown", hideOnClick);
  document.documentElement.removeEventListener("mouseleave", hide);
  window.removeEventListener("blur", hide);
});
</script>

<template>
  <div v-if="text" ref="box" class="app-tooltip" :style="style">
    <div v-for="(line, i) in lines" :key="i" :class="{ highlight: line.highlight, dim: line.dim }">{{ line.text || " " }}</div>
  </div>
</template>

<style scoped>
.app-tooltip {
  position: fixed;
  z-index: 1000;
  max-width: min(46em, calc(100vw - 16px));
  padding: 0.45em 0.65em;
  background: var(--surface);
  color: var(--text);
  border: 1px solid var(--control);
  border-radius: 5px;
  box-shadow: 0 4px 14px rgba(0, 0, 0, 0.6);
  line-height: 1.4;
  white-space: pre-wrap;
  pointer-events: none;
  font-variant-numeric: tabular-nums;
  column-gap: 1.5em;
}
.app-tooltip > div { break-inside: avoid; }
.dim { color: var(--text-4); }
.highlight {
  color: #e3b457;
  font-weight: 600;
  background: rgba(227, 180, 87, 0.12);
  margin: 0 -0.4em;
  padding: 0 0.4em;
  border-radius: 3px;
}
</style>
