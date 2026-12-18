<script setup lang="ts">
import AppTooltip from "./components/AppTooltip.vue";
import MainView from "./views/MainView.vue";
import OverlayView from "./views/OverlayView.vue";
import LabelsView from "./views/LabelsView.vue";

// The overlay window loads index.html?view=overlay, the price labels index.html?view=labels.
const view = new URLSearchParams(window.location.search).get("view");
const isOverlay = view === "overlay";
</script>

<template>
  <LabelsView v-if="view === 'labels'" />
  <OverlayView v-else-if="isOverlay" />
  <MainView v-else />
  <AppTooltip />
</template>

<style>
:root {
  /* Design tokens: every colour of the interface comes from here. Contrast on --bg (WCAG):
     text 14.5:1, text-2 10.6:1, text-3 7:1, text-4 5.7:1 (help and hints: 4.5:1 or more on
     every surface); --control 3.8:1, the boundary of buttons, boxes and chips (3:1 or more);
     --line, separators only (decorative). */
  --bg: #14110e;
  --surface-sunken: #17140f;
  --surface: #1e1a15;
  --surface-raised: #2a251e;
  --surface-high: #3a342a;
  --line: #3a342a;
  --line-strong: #4a4234;
  --control: #7a6f5a;
  --text: #e8e2d0;
  --text-2: #c9c2ad;
  --text-3: #a59d8a;
  --text-4: #968c78;
  --accent: #2fd6a6;
  --accent-bg: #10302a;
  --gold: #d8b36a;
  --gold-bright: #e8c477;
  --good: #8fd6a8;
  --warn: #f0a65a;
  --danger: #e05a4f;
  --danger-text: #ff8a7e;
  --info: #8fc8e8;
  --mod-magic: #8888ff;

  /* Three text sizes: body (1em), secondary (hints, tiers, labels) and titles. Relative to where
     they are used, so the overlay's text size setting scales them all. */
  --fs-sm: 0.85em;
  --fs-lg: 1.15em;

  /* Arimo (bundled) has Arial's letter widths: where Arial is missing (Linux), the overlay's
     fixed-width columns still fit their text. */
  font-family: Inter, Avenir, Helvetica, Arial, "Arimo Variable", sans-serif;
  font-size: 16px;
  color: var(--text);
  background-color: var(--bg);
}
body { margin: 0; }

/* Checkboxes, radio buttons and sliders in the app's colour, not the system's blue. */
input { accent-color: var(--accent); }
/* Digits of equal width: tiers, chances, points and prices line up in their columns. */
body { font-variant-numeric: tabular-nums; }
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { transition-duration: 0s !important; animation-duration: 0s !important; }
}

/* Scrollbars in the app's colours. */
::-webkit-scrollbar { width: 10px; height: 10px; }
::-webkit-scrollbar-track { background: var(--bg); }
::-webkit-scrollbar-thumb { background: var(--surface-high); border-radius: 5px; border: 2px solid var(--bg); }
::-webkit-scrollbar-thumb:hover { background: var(--control); }
::-webkit-scrollbar-corner { background: var(--bg); }
</style>
