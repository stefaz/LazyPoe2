<script setup lang="ts">
// Chat commands (F5 = /hideout), like Exiled Exchange. They break GGG's one-action-per-key-press
// rule, so they are off until the user turns them on, after reading the warning.
import { onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getSettings, saveSettings, type Settings } from "../settings";
import { t } from "../i18n";
import ShortcutSettings from "./ShortcutSettings.vue";

const settings = ref<Settings | null>(null);

async function setEnabled(enabled: boolean) {
  const next: Settings = { ...(await getSettings()), chatCommands: enabled };
  settings.value = next;
  await saveSettings(next);
}

let unlisten: UnlistenFn | undefined;
onMounted(async () => {
  settings.value = await getSettings();
  unlisten = await listen<Settings>("settings-changed", ({ payload }) => (settings.value = payload));
});
onUnmounted(() => unlisten?.());
</script>

<template>
  <section v-if="settings" class="chat">
    <h2>{{ t("Chat commands") }}</h2>
    <div class="danger">
      <p class="rule">⚠ {{ t("GGG's rule: one key press may do only one action in the game.") }}</p>
      <p>
        {{ t("A chat command does several: it opens the chat, pastes the command and sends it. That goes against GGG's rules. Use it at your own risk: your account could be sanctioned or banned, and LazyPoe2 can't be held responsible.") }}
      </p>
      <p>{{ t("Off by default. Everything else in LazyPoe2 keeps to the rule.") }}</p>
    </div>
    <label class="check">
      <input type="checkbox" :checked="settings.chatCommands" @change="setEnabled(!settings.chatCommands)" />
      {{ t("Turn on chat commands: I understand it's against GGG's rules and at my own risk") }}
    </label>
    <div :class="{ off: !settings.chatCommands }">
      <ShortcutSettings section="chat" />
    </div>
  </section>
</template>

<style scoped>
h2 { font-size: var(--fs-lg); color: var(--gold); margin: 0 0 0.4rem; }
.danger { border: 1px solid #a8433a; background: #2a1512; border-radius: 4px; padding: 0.4rem 0.7rem; color: #e8c8c0; font-size: var(--fs-sm); }
.danger p { margin: 0.25rem 0; }
.rule { color: var(--danger-text); font-weight: 600; }
.check { display: flex; align-items: center; gap: 0.5rem; cursor: pointer; color: var(--text); margin: 0.6rem 0 0.3rem; }
.off { opacity: 0.45; }
</style>
