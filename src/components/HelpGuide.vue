<script setup lang="ts">
// Main window's help: what LazyPoe2 does, each feature with its shortcut (as set in the options).
import { computed } from "vue";
import { t } from "../i18n";
import { isLinux } from "../platform";
import type { Binding, Settings } from "../settings";

const props = defineProps<{ settings: Settings | null }>();
const emit = defineEmits<{ openOptions: []; openHelp: [] }>();

interface Feature {
  icon: string;
  name: string;
  text: string;
  key?: Binding;
  /** Feature without a shortcut of its own: no key shown. */
  noKey?: boolean;
}

const features = computed<Feature[]>(() => {
  const s = props.settings;
  const keys = s?.shortcuts;
  const list: (Feature | false)[] = [
    {
      icon: "🔍",
      name: "Mod check",
      key: keys?.modCheck,
      text: "Hover an item in game and press it: its modifiers' tiers, what each currency can still add (click one in the bar), your tier rules in colour.",
    },
    {
      icon: "💰",
      name: "Price check",
      key: keys?.tradeSearch,
      text: "The item's price on the trade site, with its search editable in the overlay.",
    },
    {
      icon: "🌐",
      name: "Trade site",
      key: keys?.tradeSite,
      text: "Opens the item's search on the trade site, in your browser.",
    },
    {
      icon: "🗺️",
      name: "Map check",
      noKey: true,
      text: "A waystone or tablet copied with the mod check: mark its modifiers brick, dangerous or wanted for your build.",
    },
    !!s?.screenRead && {
      icon: "👁",
      name: "Screen read",
      key: keys?.screenRead,
      text: isLinux
        ? "On the Runeshape tome, each rune's price. At the Well of Souls, the tier of each option. Experimental: it reads the screen (Tesseract OCR) and may miss or misread a line."
        : "On the Runeshape tome, each rune's price. At the Well of Souls, the tier of each option. Experimental: it reads the screen (Windows OCR) and may miss or misread a line.",
    },
    !!s?.chatCommands && {
      icon: "🏠",
      name: "Go to hideout",
      key: keys?.hideout,
      text: "Types /hideout in the game chat.",
    },
  ];
  return list.filter((f): f is Feature => !!f);
});
const isSet = (b?: Binding) => !!b?.code;
</script>

<template>
  <section class="guide">
    <ul>
      <li v-for="f in features" :key="f.name">
        <span class="icon">{{ f.icon }}</span>
        <span class="name">{{ t(f.name) }}</span>
        <span class="key">
          <kbd v-if="!f.noKey && isSet(f.key)">{{ f.key!.label }}</kbd>
          <button v-else-if="!f.noKey" class="unset" :title="t('Set a key in the Options')" @click="emit('openOptions')">
            {{ t("no key") }}
          </button>
        </span>
        <span class="text">{{ t(f.text) }}</span>
      </li>
      <li>
        <span class="icon">⚙️</span>
        <button class="name link" @click="emit('openOptions')">{{ t("Options") }}</button>
        <span class="key"></span>
        <span class="text">{{ t("Shortcuts, build profiles, item and map rules, prices, backup of your settings.") }}</span>
      </li>
    </ul>
    <p class="detailed"><button class="link" @click="emit('openHelp')">{{ t("Detailed help: how to use each feature") }} →</button></p>
    <details class="closing">
      <summary>{{ t("How the overlay closes") }}</summary>
      <p>
        {{
          t(
            "Hover an item in Path of Exile 2 and press the mod check shortcut. The overlay closes when you click next to it, move the mouse away (hold the keep-open key or the shortcut to prevent it), use the close shortcut, or leave the game. With the “stays open” mod check, moving the mouse away doesn't close it. Pin it to keep it open, move it and resize it.",
          )
        }}
      </p>
    </details>
  </section>
</template>

<style scoped>
.guide { color: var(--text-3); }
ul { list-style: none; padding: 0; margin: 0 0 0.6rem; display: grid; grid-template-columns: auto auto auto 1fr; gap: 0.45rem 0.6rem; align-items: baseline; }
li { display: contents; }
.icon { text-align: center; }
.name { color: var(--text); font-weight: 600; white-space: nowrap; }
kbd {
  font-family: inherit; font-size: var(--fs-sm); white-space: nowrap; color: var(--gold);
  border: 1px solid var(--control); border-bottom-width: 2px; border-radius: 4px; padding: 0 0.4em; background: var(--surface);
}
.unset { font-size: var(--fs-sm); white-space: nowrap; background: none; color: #e07a5f; border: 1px dashed var(--control); border-radius: 4px; padding: 0 0.4em; cursor: pointer; }
.link { background: none; border: none; padding: 0; cursor: pointer; text-align: left; font-size: inherit; }
.link:hover { color: var(--gold); text-decoration: underline; }
.closing summary { cursor: pointer; }
.detailed { margin: 0 0 0.5rem; }
.detailed .link { color: var(--gold); }
.closing p { margin: 0.4rem 0 0 1rem; }
</style>
