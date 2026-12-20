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
/* Colour schemes (Options → Overlay): the surfaces, lines and text greys. Each keeps the same
   contrasts on --bg (WCAG): text about 15:1, text-2 11:1, text-3 7:1, text-4 5.5:1 (help and
   hints: 4.5:1 or more on every surface); --control 3.5:1 or more, the boundary of buttons,
   boxes and chips; --line, separators only (decorative). Slate is the default. */
/* Every scheme is dark: the browser's own controls too (drop-down boxes, number arrows). Without
   it WebKitGTK draws them light, from a light GTK theme (the AppImage's Adwaita), and the light
   text of a drop-down's chosen value can't be read. */
:root { color-scheme: dark; }
:root, [data-theme="slate"] {
  --bg: #101318;
  --bg-rgb: 16, 19, 24;
  --surface-sunken: #0c0f13;
  --surface: #171b21;
  --surface-raised: #1f242c;
  --surface-high: #2a303a;
  --line: #262b33;
  --line-strong: #363d48;
  --control: #6b7584;
  --text: #e7eaef;
  --text-2: #c5cad3;
  --text-3: #a1a9b5;
  --text-4: #8e97a4;
}
[data-theme="graphite"] {
  --bg: #121212;
  --bg-rgb: 18, 18, 18;
  --surface-sunken: #0e0e0e;
  --surface: #1b1b1b;
  --surface-raised: #242424;
  --surface-high: #303030;
  --line: #2a2a2a;
  --line-strong: #3d3d3d;
  --control: #767676;
  --text: #ececec;
  --text-2: #c9c9c9;
  --text-3: #a6a6a6;
  --text-4: #989898;
}
[data-theme="midnight"] {
  --bg: #0d1220;
  --bg-rgb: 13, 18, 32;
  --surface-sunken: #0a0e19;
  --surface: #131a2b;
  --surface-raised: #1a2337;
  --surface-high: #243049;
  --line: #1f2940;
  --line-strong: #303d58;
  --control: #6a7a9a;
  --text: #e5e9f3;
  --text-2: #c3cadb;
  --text-3: #9eaac2;
  --text-4: #8c98b2;
}
[data-theme="classic"] {
  --bg: #14110e;
  --bg-rgb: 20, 17, 14;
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
}
:root {
  /* Shared by every scheme: accents, judgements and the game's own colours. */
  --accent: #2fd6a6;
  --accent-bg: #10302a;
  --gold: #d8b36a;
  --gold-bright: #e8c477;
  /* Gold borders and backgrounds (active tabs, tier badges), mixed into the scheme's background. */
  --gold-line: color-mix(in srgb, var(--gold) 45%, var(--bg));
  --gold-bg: color-mix(in srgb, var(--gold) 14%, var(--bg));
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
