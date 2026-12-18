<script setup lang="ts">
// Startup and how to open the LazyPoe2 window: hot corner (the shortcut is in the Shortcuts section).
import { onMounted, onUnmounted, ref } from "vue";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getSettings, saveSettings, type Settings } from "../settings";
import { t } from "../i18n";
import { isLinux } from "../platform";

const settings = ref<Settings | null>(null);
/** Start with Windows: stored by Windows itself (Run key), not in the settings file. */
const autostart = ref(false);
/**
 * Development build: it would register its own exe (target\debug, with a console window) to start
 * with Windows. Only unticking is allowed then.
 */
const devBuild = import.meta.env.DEV;

async function toggleAutostart() {
  try {
    await (autostart.value ? disable() : enable());
  } finally {
    autostart.value = await isEnabled();
  }
}

async function setLanguage(e: Event) {
  if (!settings.value) return;
  const next: Settings = { ...settings.value, language: (e.target as HTMLSelectElement).value as Settings["language"] };
  await saveSettings(next);
  settings.value = next;
}

async function update(change: Partial<Settings["hotCorner"]>) {
  if (!settings.value) return;
  const next: Settings = { ...settings.value, hotCorner: { ...settings.value.hotCorner, ...change } };
  await saveSettings(next);
  settings.value = next;
}

function setDelay(e: Event) {
  const seconds = Number((e.target as HTMLInputElement).value);
  if (Number.isFinite(seconds)) update({ delayMs: Math.round(Math.min(10, Math.max(0.3, seconds)) * 1000) });
}

let unlisten: UnlistenFn | undefined;
onMounted(async () => {
  settings.value = await getSettings();
  autostart.value = await isEnabled().catch(() => false);
  unlisten = await listen<Settings>("settings-changed", ({ payload }) => (settings.value = payload));
});
onUnmounted(() => unlisten?.());
</script>

<template>
  <section v-if="settings" class="window-settings">
    <h2>{{ t("Language") }}</h2>
    <select class="language" :value="settings.language" @change="setLanguage">
      <option value="auto">{{ t(isLinux ? "Automatic (system language)" : "Automatic (Windows language)") }}</option>
      <option value="en">English</option>
      <option value="fr">Français</option>
    </select>
    <p class="help">{{ t("Items copied from a French game client are read too, whatever this setting.") }}</p>

    <h2 class="next">{{ t("Startup and window") }}</h2>
    <label class="check startup">
      <input type="checkbox" :checked="autostart" :disabled="devBuild && !autostart" @change="toggleAutostart" />
      <span>
        <span class="name">{{ t(isLinux ? "Start when you log in" : "Start with Windows") }}</span>
        <span class="help">{{ t("LazyPoe2 waits in the tray, ready when you start the game.") }}</span>
        <span v-if="devBuild" class="help">{{ t(isLinux ? "Development build: set it in the installed LazyPoe2, or this build would start when you log in." : "Development build: set it in the installed LazyPoe2, or this build would start with Windows.") }}</span>
      </span>
    </label>
    <label class="check">
      <input type="checkbox" :checked="settings.hotCorner.enabled" @change="update({ enabled: !settings.hotCorner.enabled })" />
      <span>
        <span class="name">{{ t("Hot corner") }}</span>
        <span class="help">{{ t("Keep the mouse in a corner of any screen to open LazyPoe2.") }}</span>
      </span>
    </label>
    <div class="options" :class="{ off: !settings.hotCorner.enabled }">
      <div class="corner">
        <button :class="{ on: settings.hotCorner.corner === 'topLeft' }" @click="update({ corner: 'topLeft' })">{{ t("↖ Top left") }}</button>
        <button :class="{ on: settings.hotCorner.corner === 'topRight' }" @click="update({ corner: 'topRight' })">{{ t("Top right ↗") }}</button>
      </div>
      <label class="delay">
        {{ t("After") }}
        <input type="number" min="0.3" max="10" step="0.1" :value="settings.hotCorner.delayMs / 1000" @change="setDelay" />
        s
      </label>
      <label class="check">
        <input type="checkbox" :checked="settings.hotCorner.inGame" @change="update({ inGame: !settings.hotCorner.inGame })" />
        <span class="help">{{ t("Also while the game is in front") }}</span>
      </label>
    </div>
    <p class="help">{{ t("You can also set a shortcut to open the window, under Shortcuts, or click the tray icon.") }}</p>
  </section>
</template>

<style scoped>
.window-settings { margin-top: 1.2rem; }
h2 { font-size: var(--fs-lg); color: var(--gold); margin: 0 0 0.4rem; }
h2.next { margin-top: 1rem; }
.language { background: var(--surface); color: var(--text); border: 1px solid var(--line); padding: 0.25rem 0.5rem; margin-bottom: 0.2rem; }
.startup { margin-bottom: 0.6rem; }
.check { display: flex; align-items: center; gap: 0.5rem; cursor: pointer; }
.name { display: block; color: var(--text); }
.help { display: block; color: var(--text-4); font-size: var(--fs-sm); }
.options { display: flex; flex-wrap: wrap; align-items: center; gap: 0.8rem; margin: 0.4rem 0 0.4rem 1.6rem; }
.options.off { opacity: 0.45; }
.corner { display: flex; }
button { background: var(--surface-high); color: var(--text); border: 1px solid var(--control); padding: 0.25rem 0.8rem; cursor: pointer; }
.corner button + button { border-left: none; }
button.on { background: var(--accent-bg); border-color: var(--accent); color: var(--accent); }
.delay { color: var(--text-2); }
.delay input { width: 4rem; background: var(--surface); color: var(--text); border: 1px solid var(--control); padding: 0.15rem 0.3rem; }
</style>
