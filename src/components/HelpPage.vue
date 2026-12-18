<script setup lang="ts">
// Help page of the main window ("?" in the title bar): each feature, its shortcut (as set in the
// options) and how to use it, in a few steps.
import { computed } from "vue";
import { t } from "../i18n";
import { isLinux } from "../platform";
import type { Binding, Settings } from "../settings";

const props = defineProps<{ settings: Settings | null }>();
const emit = defineEmits<{ openOptions: [] }>();

interface Section {
  icon: string;
  title: string;
  /** The feature's shortcut, if it has one. */
  key?: Binding;
  steps: string[];
}

/** "Alt + V", or a placeholder when the shortcut isn't set. */
const keyLabel = (b?: Binding) => (b?.code ? b.label : t("(no key set)"));

const sections = computed<Section[]>(() => {
  const s = props.settings;
  const k = s?.shortcuts;
  const mod = keyLabel(k?.modCheck);
  const list: (Section | false)[] = [
    {
      icon: "🔍",
      title: "Mod check",
      key: k?.modCheck,
      steps: [
        "In game, hover an item and press {key}: the overlay shows its prefixes and suffixes with their tiers, and every modifier that can still roll.",
        "Click a currency in the bar on the right (Exalted, Chaos, essences, Abyssal bones…) to see what it can add or remove. Some have versions (Greater, Perfect) and omens.",
        "Your tier rules colour the modifiers: click a modifier to mark its tiers ★ good, ⚠ fair or ⛔ low, for every item or only this item type.",
      ].map((step) => t(step, { key: mod })),
    },
    {
      icon: "⚒️",
      title: "Reforging (Forgemarks, Bloodvials)",
      steps: [
        "In the mod check, click the Reforging icon in the currency bar: only the materials your item can use show.",
        "Pick Forgemark, Greater, Perfect, Upgrading or Bloodmark: the modifiers you can mark are struck through, and the lists show what reforging can turn them into.",
      ].map((step) => t(step)),
    },
    {
      icon: "💰",
      title: "Price check",
      key: k?.tradeSearch,
      steps: [
        "Hover an item and press {key}: its modifiers show as rows, the best ones already ticked.",
        "Untick a row, move a slider or type a value, then search: the cheapest offers show in the overlay.",
        "Currency, runes, essences, fragments…: their poe.ninja price with the last 7 days, and the exchange's sellers.",
      ].map((step) => t(step, { key: keyLabel(k?.tradeSearch) })),
    },
    {
      icon: "🌐",
      title: "Trade site",
      key: k?.tradeSite,
      steps: [t("Hover an item and press {key}: the same search opens on the official trade site, in your browser.", { key: keyLabel(k?.tradeSite) })],
    },
    {
      icon: "🗺️",
      title: "Map check",
      key: k?.modCheck,
      steps: [
        "Hover a waystone or a tablet and press {key}: it opens on its map check.",
        "Click a modifier to mark it ⛔ brick (your build can't run it), ⚠ dangerous or ★ wanted: the banner then tells you at a glance if the map is safe.",
      ].map((step) => t(step, { key: mod })),
    },
    {
      icon: "👤",
      title: "Build profiles and backup",
      steps: [
        "Options → Build profiles: one profile per character, each with its own map marks and tier rules.",
        "Options → Backup: export your settings, or only your profiles to share them with a friend. Your trade login is left out unless you choose otherwise.",
      ].map((step) => t(step)),
    },
    !!s?.screenRead && {
      icon: "👁",
      title: "Screen read (experimental)",
      key: k?.screenRead,
      steps: [
        "Runeshape tome: open it and press {key}: each reward's price shows beside its line, until the tome closes.",
        "Well of Souls: check your item first ({mod}), then press {key} on the options offered: each one's tier shows.",
        isLinux
          ? "It reads the screen with Tesseract OCR, only when you press the key: a line may now and then be missed or misread."
          : "It reads the screen with Windows OCR, only when you press the key: a line may now and then be missed or misread.",
      ].map((step) => t(step, { key: keyLabel(k?.screenRead), mod })),
    },
    !!s?.chatCommands && {
      icon: "🏠",
      title: "Go to hideout",
      key: k?.hideout,
      steps: [t("Press {key}: /hideout is typed in the game chat.", { key: keyLabel(k?.hideout) })],
    },
    {
      icon: "🪟",
      title: "The overlay",
      steps: [
        "It closes when you click next to it, move the mouse away (hold {keep} to keep it), press {close} or leave the game.",
        "The pin keeps it open: then move it and resize it from its edges.",
        "Every shortcut can be changed in Options → Shortcuts, with a key or a mouse button.",
      ].map((step) => t(step, { keep: keyLabel(k?.keepOpen), close: keyLabel(k?.closeOverlay) })),
    },
  ];
  return list.filter((x): x is Section => !!x);
});
</script>

<template>
  <section class="help-page">
    <h1>{{ t("Help") }}</h1>
    <article v-for="sec in sections" :key="sec.title">
      <h2>
        <span class="icon">{{ sec.icon }}</span> {{ t(sec.title) }}
        <kbd v-if="sec.key?.code">{{ sec.key.label }}</kbd>
      </h2>
      <ol>
        <li v-for="(step, i) in sec.steps" :key="i">{{ step }}</li>
      </ol>
    </article>
    <p class="more">
      <button class="link" @click="emit('openOptions')">{{ t("Open the options") }}</button>
    </p>
  </section>
</template>

<style scoped>
.help-page { color: var(--text-3); }
h1 { font-size: var(--fs-lg); color: var(--gold); margin: 0 0 0.6rem; }
article { margin-bottom: 0.9rem; }
h2 { display: flex; align-items: center; gap: 0.45rem; font-size: var(--fs-lg); color: var(--text); margin: 0 0 0.3rem; }
.icon { width: 1.4em; text-align: center; }
kbd {
  font-family: inherit; font-size: var(--fs-sm); font-weight: 600; color: var(--gold);
  border: 1px solid var(--control); border-bottom-width: 2px; border-radius: 4px; padding: 0 0.4em; background: var(--surface);
}
ol { margin: 0; padding-left: 2.6rem; }
li { margin: 0.15rem 0; line-height: 1.4; }
.link { background: none; border: none; padding: 0; color: var(--gold); cursor: pointer; font-size: inherit; }
.link:hover { text-decoration: underline; }
</style>
