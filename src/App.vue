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
  /* Arimo (bundled) has Arial's letter widths: where Arial is missing (Linux), the overlay's
     fixed-width columns still fit their text. */
  font-family: Inter, Avenir, Helvetica, Arial, "Arimo Variable", sans-serif;
  font-size: 15px;
  color: #e8e2d0;
  background-color: #14110e;
}
body { margin: 0; }

/* Scrollbars in the app's colours. */
::-webkit-scrollbar { width: 10px; height: 10px; }
::-webkit-scrollbar-track { background: #14110e; }
::-webkit-scrollbar-thumb { background: #3a342a; border-radius: 5px; border: 2px solid #14110e; }
::-webkit-scrollbar-thumb:hover { background: #6b604c; }
::-webkit-scrollbar-corner { background: #14110e; }
</style>
