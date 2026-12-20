<script setup lang="ts">
// Price labels over the game, at the right of each line a screen read priced (the Runeshape
// tome's runes…), or on each cell of a stash tab read. The mouse goes through. Kept while those names are still on screen: a cheap
// look at their area every 150 ms (no text read) notices at once that it changed; then, or
// every 2 s anyway, the area is read again and the labels go once the names are gone.
import { onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { applyTheme, getSettings, type Settings } from "../settings";

interface Label {
  x: number;
  y: number;
  height: number;
  text: string;
  /** A reward without a price: greyed. */
  muted?: boolean;
  /** The note while the list is read again by itself: "OCR ON", green dot. */
  live?: boolean;
  /** The most expensive line: in the chosen colour. */
  best?: boolean;
  /** On a stash cell (x, y its top left, width × height its size): at its bottom. */
  cell?: boolean;
  width?: number;
}
interface Area {
  x: number;
  y: number;
  width: number;
  height: number;
}

const labels = ref<Label[]>([]);
/** Hidden while the game isn't in front (the window stays on top of everything). */
const away = ref(false);
let enabled = false;
const bestColor = ref("#2fd6a6");
let unlisten: UnlistenFn | undefined;
let unlistenSettings: UnlistenFn | undefined;
const dpr = () => window.devicePixelRatio || 1;
const reading = ref(false);
function close() {
  labels.value = [];
  invoke("hide_labels").catch(() => {});
}

onMounted(async () => {
  document.documentElement.classList.add("labels");
  const applySettings = (s: Settings | null) => {
    enabled = s?.screenRead ?? false;
    if (!enabled) close();
    applyTheme(s?.theme);
    bestColor.value = s?.screenReadBestColor || "#2fd6a6";
  };
  applySettings(await getSettings().catch(() => null));
  unlistenSettings = await listen<Settings>("settings-changed", ({ payload }) => applySettings(payload));
  unlisten = await listen<{ labels: Label[]; watch: Area | null; names: string[] }>("labels", ({ payload }) => {
    if (!enabled) return;
    labels.value = payload.labels.map(label => ({ ...label, live: false }));
    away.value = false;
  });
});
onUnmounted(() => {
  unlisten?.();
  unlistenSettings?.();
});
</script>

<template>
  <div class="layer" :class="{ away }">
    <span
      v-for="(l, i) in labels"
      :key="i"
      class="tag"
      :class="{ muted: l.muted, best: l.best, cell: l.cell }"
      :style="l.cell
        ? { '--best': bestColor, left: `${(l.x + (l.width ?? 0) / 2) / dpr()}px`, top: `${(l.y + l.height) / dpr() - 3}px`, maxWidth: `${(l.width ?? 0) / dpr() + 6}px` }
        : { '--best': bestColor, left: `${l.x / dpr() + 10}px`, top: `${(l.y + l.height / 2) / dpr()}px` }"
      ><template v-if="l.live"><span class="dot" :class="{ reading }" aria-hidden="true"></span><b class="on">OCR ON</b> · </template>{{ l.text }}</span
    >
  </div>
</template>

<style>
html.labels, html.labels body { background: transparent !important; overflow: hidden; }
</style>

<style scoped>
.layer { position: fixed; inset: 0; pointer-events: none; }
.layer.away { visibility: hidden; }
.tag {
  position: absolute;
  transform: translateY(-50%);
  padding: 0.1rem 0.45rem;
  border-radius: 4px;
  background: rgba(var(--bg-rgb), 0.92);
  border: 1px solid var(--gold-line);
  color: var(--gold-bright);
  font-weight: 600;
  font-size: 0.95rem;
  white-space: nowrap;
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.6);
}
.dot {
  display: inline-block; width: 0.55rem; height: 0.55rem; margin-right: 0.3rem; border-radius: 50%;
  background: #3ddc84; box-shadow: 0 0 4px #3ddc84; vertical-align: 0.05rem;
  animation: pulse 2s ease-in-out infinite;
}
.dot.reading { animation-duration: 0.4s; }
@keyframes pulse { 50% { opacity: 0.35; } }
.on { color: #3ddc84; font-weight: 700; }
.tag.best { color: var(--best); border-color: var(--best); box-shadow: 0 0 8px var(--best); }
.tag.muted { color: var(--text-4); border-color: var(--line-strong); font-weight: 400; font-size: 0.85rem; }
/* A stash cell's stack value: small, at the cell's bottom, inside it. */
.tag.cell {
  transform: translate(-50%, -100%);
  padding: 0 0.25rem;
  font-size: 0.72rem;
  line-height: 1.25;
  overflow: hidden;
  text-overflow: ellipsis;
}
.tag.cell.muted { font-size: 0.68rem; }
</style>
