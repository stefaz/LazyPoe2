<script setup lang="ts">
// How the overlay looks: text size, background opacity and which parts of the item view it shows.
import { onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { applyChanges, DEFAULT_TEXT_COLORS, getSettings, ITEM_SECTIONS, saveSettings, THEMES, type Changes, type ItemSection, type Settings, type Theme } from "../settings";
import { t } from "../i18n";
import { resetHints } from "../hints";

const settings = ref<Settings | null>(null);
const saveError = ref("");
let revision = 0;

let saveTimer: number | undefined;
/** What changed since the last save: only that is sent. */
let pending: Changes<Settings> = {};
/** Shown at once; saved (and sent to the overlay) a moment after the last change, while dragging too. */
function save(changes: Changes<Settings>, delay = 0) {
  if (!settings.value) return;
  revision++;
  settings.value = applyChanges(settings.value, changes);
  pending = applyChanges(pending, changes as Changes<Changes<Settings>>);
  window.clearTimeout(saveTimer);
  saveTimer = window.setTimeout(() => {
    saveTimer = undefined;
    const sent = pending;
    pending = {};
    const mine = revision;
    saveSettings(sent).then((confirmed) => {
      if (mine === revision) { settings.value = confirmed; saveError.value = ""; }
    }).catch(async () => {
      saveError.value = "Settings could not be saved. Please try again.";
      try {
        const confirmed = await getSettings();
        if (mine === revision) settings.value = confirmed;
      } catch { saveError.value = "Settings could not be saved or reloaded. Reopen Options to check the saved values."; }
    });
  }, delay);
}
const update = (change: Partial<Settings["overlay"]>, delay = 0) => save({ overlay: change }, delay);

/** Text colours: shown at once while picking, saved a moment after. */
function setColor(key: keyof Settings["textColors"], e: Event) {
  save({ textColors: { [key]: (e.target as HTMLInputElement).value } }, 60);
}
function setTheme(theme: Theme) {
  save({ theme });
}
function resetColors() {
  save({ textColors: { ...DEFAULT_TEXT_COLORS } });
}
const COLOR_ROWS: { key: keyof Settings["textColors"]; name: string }[] = [
  { key: "currentMods", name: "Item's modifiers" },
  { key: "possibleMods", name: "Possible modifiers" },
  { key: "canRoll", name: '"Can roll" titles' },
  { key: "destructive", name: "Titles when a mod is lost" },
  { key: "priceBars", name: "Price check bars" },
];

/** Text size presets: a small screen (Steam Deck, 1280×800) keeps more of the game in view. */
const SIZE_PRESETS = [
  { name: "Small screen", scale: 0.85 },
  { name: "Default", scale: 1 },
  { name: "Large", scale: 1.25 },
];
const hintsReset = ref(false);
function showHintsAgain() {
  resetHints();
  hintsReset.value = true;
}
const percent = (v: number) => `${Math.round(v * 100)} %`;
const sliderValue = (e: Event) => Number((e.target as HTMLInputElement).value) / 100;

function toggleSection(id: ItemSection) {
  const hidden = settings.value!.overlay.hiddenSections;
  update({ hiddenSections: hidden.includes(id) ? hidden.filter((s) => s !== id) : [...hidden, id] });
}

let unlisten: UnlistenFn | undefined;
onMounted(async () => {
  settings.value = await getSettings();
  // While a slider is moving, an older saved value coming back mustn't make it jump.
  unlisten = await listen<Settings>("settings-changed", ({ payload }) => {
    if (saveTimer === undefined) settings.value = payload;
  });
});
onUnmounted(() => unlisten?.());
</script>

<template>
  <section v-if="settings" class="overlay-settings">
    <h2>{{ t("Overlay") }}</h2>
    <p v-if="saveError" role="alert">{{ saveError }}</p>
    <label class="slider">
      <span class="name">{{ t("Text size") }}</span>
      <input
        type="range" min="60" max="200" step="1"
        :value="Math.round(settings.overlay.scale * 100)"
        @input="update({ scale: sliderValue($event) }, 60)"
      />
      <span class="value">{{ percent(settings.overlay.scale) }}</span>
    </label>
    <div class="presets">
      <button
        v-for="p in SIZE_PRESETS"
        :key="p.name"
        :class="{ on: Math.abs(settings.overlay.scale - p.scale) < 0.005 }"
        @click="update({ scale: p.scale })"
      >
        {{ t(p.name) }} · {{ percent(p.scale) }}
      </button>
    </div>
    <label class="slider">
      <span class="name">{{ t("Background opacity") }}</span>
      <input
        type="range" min="30" max="100" step="1"
        :value="Math.round(settings.overlay.opacity * 100)"
        @input="update({ opacity: sliderValue($event) }, 60)"
      />
      <span class="value">{{ percent(settings.overlay.opacity) }}</span>
    </label>
    <p class="help">{{ t("You can also resize a pinned overlay with the mouse: the text size follows.") }}</p>

    <p class="name sections-title">{{ t("When the overlay is too tall for the game window") }}</p>
    <label class="check">
      <input type="radio" name="columns" :checked="settings.overlay.twoColumns !== false" @change="update({ twoColumns: true })" />
      {{ t("Two columns: prefixes and suffixes side by side, to see everything") }}
    </label>
    <label class="check">
      <input type="radio" name="columns" :checked="settings.overlay.twoColumns === false" @change="update({ twoColumns: false })" />
      {{ t("One column: keep the width and scroll") }}
    </label>

    <p class="name sections-title">{{ t("A new check while an overlay is pinned") }}</p>
    <label class="check">
      <input type="radio" name="pinned" :checked="settings.overlay.pinnedStays !== false" @change="update({ pinnedStays: true })" />
      {{ t("Opens another overlay: the pinned one stays, to compare items (pin the new one too to keep both)") }}
    </label>
    <label class="check">
      <input type="radio" name="pinned" :checked="settings.overlay.pinnedStays === false" @change="update({ pinnedStays: false })" />
      {{ t("Shows the new item in the pinned overlay") }}
    </label>

    <p class="name sections-title">{{ t("Colour scheme (window and overlay)") }}</p>
    <div class="themes">
      <button
        v-for="th in THEMES"
        :key="th.id"
        :class="{ on: (settings.theme ?? 'slate') === th.id }"
        :data-theme="th.id"
        class="theme"
        @click="setTheme(th.id)"
      >
        <span class="swatch" aria-hidden="true"><i /><i /><i /></span>{{ t(th.name) }}
      </button>
    </div>

    <p class="name sections-title">{{ t("Text colours") }}</p>
    <div class="colors">
      <label v-for="row in COLOR_ROWS" :key="row.key" class="color">
        <input type="color" :value="settings.textColors[row.key]" @input="setColor(row.key, $event)" />
        <span :style="{ color: settings.textColors[row.key] }">{{ t(row.name) }}</span>
      </label>
      <button class="reset" @click="resetColors">{{ t("Default colours") }}</button>
    </div>
    <label class="check strike">
      <input type="checkbox" :checked="settings.overlay.strikeRemoved !== false" @change="update({ strikeRemoved: ($event.target as HTMLInputElement).checked })" />
      {{ t("Strike through the modifiers a currency would remove") }}
    </label>
    <p class="help">{{ t("In the overlay and the main window.") }}</p>

    <p class="name sections-title">{{ t("Shown in the overlay") }}</p>
    <label v-for="s in ITEM_SECTIONS" :key="s.id" class="check">
      <input type="checkbox" :checked="!settings.overlay.hiddenSections.includes(s.id)" @change="toggleSection(s.id)" />
      {{ t(s.name) }}
    </label>
    <p class="help">{{ t("The main window always shows everything.") }}</p>
    <p class="hints">
      <button class="reset" :disabled="hintsReset" @click="showHintsAgain">{{ t("Show the explanations in full again") }}</button>
      <span class="help">{{
        hintsReset ? t("Done: they show in full the next few times.") : t("After a few times, explanations shrink to a “?”: point at it to read them.")
      }}</span>
    </p>
  </section>
</template>

<style scoped>
.overlay-settings { margin-top: 1.2rem; }
h2 { font-size: var(--fs-lg); color: var(--gold); margin: 0 0 0.4rem; }
.name { color: var(--text); }
.slider { display: grid; grid-template-columns: 11rem 1fr 4rem; align-items: center; gap: 0.6rem; max-width: 32rem; margin-bottom: 0.3rem; }
.slider input { accent-color: var(--accent); }
.value { color: var(--text-2); text-align: right; }
.help { color: var(--text-4); font-size: var(--fs-sm); margin: 0.2rem 0 0.6rem; }
.sections-title { margin: 0.4rem 0 0.2rem; }
.colors { display: flex; flex-wrap: wrap; align-items: center; gap: 1rem; }
.color { display: flex; align-items: center; gap: 0.4rem; cursor: pointer; }
.color input { width: 2rem; height: 1.5rem; padding: 0; border: 1px solid var(--control); background: none; cursor: pointer; }
.reset { background: var(--surface-high); color: var(--text); border: 1px solid var(--control); padding: 0.2rem 0.7rem; cursor: pointer; }
.check.strike { margin-top: 0.4rem; }
.themes { display: flex; flex-wrap: wrap; gap: 0.4rem; }
/* Each button in its own scheme (App.vue's tokens follow data-theme on any element). */
.theme {
  display: flex; align-items: center; gap: 0.5rem; padding: 0.3rem 0.7rem; cursor: pointer; font: inherit;
  background: var(--bg); color: var(--text); border: 1px solid var(--control); border-radius: 4px;
}
.theme.on { border-color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent); }
.swatch { display: flex; }
.swatch i { width: 0.8rem; height: 1rem; }
.swatch i:nth-child(1) { background: var(--surface-raised); }
.swatch i:nth-child(2) { background: var(--surface-high); }
.swatch i:nth-child(3) { background: var(--text-3); }
.presets { display: flex; flex-wrap: wrap; gap: 0.4rem; margin: 0 0 0.5rem 11.6rem; }
.presets button { background: var(--surface); color: var(--text-2); border: 1px solid var(--control); border-radius: 4px; padding: 0.15rem 0.6rem; cursor: pointer; font: inherit; font-size: var(--fs-sm); }
.presets button.on { color: var(--accent); border-color: var(--accent); background: var(--accent-bg); }
.hints { display: flex; flex-wrap: wrap; align-items: center; gap: 0.6rem; margin: 0.6rem 0 0; }
.hints .help { margin: 0; }
.reset:disabled { opacity: 0.6; cursor: default; }
.check { display: flex; align-items: center; gap: 0.5rem; cursor: pointer; color: var(--text-2); }
</style>
