<script setup lang="ts">
// "What's new": once, the first time an updated version starts. The main window opens for it.
// It lists the last 10 releases, the ones new since the last time marked as such.
import { onMounted, onUnmounted, ref } from "vue";
import { openUrl } from "../open";
import { getVersion } from "@tauri-apps/api/app";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { getSettings, saveSettings } from "../settings";
import { RELEASES_URL, recentNotes, unseenNotes, type ReleaseNotes, type Text } from "../whats-new";
import { language, t } from "../i18n";

const notes = ref<ReleaseNotes[]>([]);
/** Versions new since the last time the app ran. */
const unseen = ref<Set<string>>(new Set());
let version = "";

const say = (text: Text) => (language.value === "fr" ? text.fr : text.en);

/** Remembers this version as seen. */
async function markSeen() {
  const settings = await getSettings();
  if (settings.lastSeenVersion !== version) await saveSettings({ lastSeenVersion: version });
}

async function close() {
  notes.value = [];
  await markSeen();
}

async function openManually() {
  try {
    version = await getVersion();
    const settings = await getSettings();
    unseen.value = new Set(unseenNotes(settings.lastSeenVersion, version).map((n) => n.version));
    notes.value = recentNotes(version);
  } catch {
    // Keep the options usable if release notes cannot be loaded.
  }
}

onUnmounted(() => window.removeEventListener("show-whats-new", openManually));
onMounted(async () => {
  window.addEventListener("show-whats-new", openManually);
  try {
    version = await getVersion();
    const settings = await getSettings();
    if (settings.lastSeenVersion === version) return;
    const fresh = unseenNotes(settings.lastSeenVersion, version);
    if (!fresh.length) {
      await markSeen();
      return;
    }
    unseen.value = new Set(fresh.map((n) => n.version));
    notes.value = recentNotes(version);
    const window = getCurrentWindow();
    await window.unminimize();
    await window.show();
    await window.setFocus();
  } catch {
    // Never in the way: without it, the app works as before.
  }
});
</script>

<template>
  <div v-if="notes.length" class="backdrop" @click.self="close">
    <div class="dialog" role="dialog">
      <article v-for="n in notes" :key="n.version" :class="{ seen: !unseen.has(n.version) }">
        <p class="kind" :class="n.kind">
          {{ n.kind === "features" ? t("New features") : t("Bug fixes") }} · {{ n.version }}
          <span v-if="unseen.has(n.version)" class="new">{{ t("New") }}</span>
        </p>
        <h2>{{ say(n.title) }}</h2>
        <p v-if="n.intro" class="intro">{{ say(n.intro) }}</p>
        <section v-for="(s, i) in n.sections" :key="i">
          <h3 v-if="s.heading">{{ say(s.heading) }}</h3>
          <ul>
            <li v-for="(item, j) in s.items" :key="j">{{ say(item) }}</li>
          </ul>
        </section>
      </article>
      <div class="buttons">
        <a class="all" href="#" @click.prevent="openUrl(RELEASES_URL)">{{ t("Every update on GitHub") }} ↗</a>
        <button class="accent" @click="close">{{ t("Got it") }}</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.backdrop {
  position: fixed;
  inset: 0;
  z-index: 890;
  background: rgba(0, 0, 0, 0.55);
  display: flex;
  align-items: center;
  justify-content: center;
}
.dialog {
  width: min(38em, calc(100vw - 2em));
  max-height: calc(100vh - 3em);
  overflow: auto;
  background: var(--surface);
  border: 1px solid var(--accent);
  border-radius: 6px;
  padding: 1em 1.3em;
  box-shadow: 0 8px 30px rgba(0, 0, 0, 0.7);
}
article + article { margin-top: 1.2em; padding-top: 1em; border-top: 1px solid var(--line); }
.kind { margin: 0; font-size: var(--fs-sm); text-transform: uppercase; letter-spacing: 0.06em; }
.kind.features { color: var(--accent); }
.kind.fixes { color: #e0b44f; }
.kind .new {
  margin-left: 0.4em;
  padding: 0 0.35em;
  border-radius: 3px;
  background: var(--accent);
  color: #10201b;
  font-weight: 700;
}
/* Releases seen before: listed for reference, a little quieter. */
article.seen h2 { font-size: var(--fs-lg); color: #c9b27a; }
article.seen li { color: var(--text-3); }
h2 { margin: 0.2em 0 0.4em; font-size: var(--fs-lg); color: #e8c77a; }
h3 { margin: 0.9em 0 0.3em; font-size: 1em; color: var(--text); }
.intro { margin: 0 0 0.3em; color: var(--text); }
ul { margin: 0; padding-left: 1.2em; }
li { margin: 0.25em 0; color: var(--text-2); line-height: 1.4; }
/* Always in view at the bottom, however long the list. */
.buttons {
  position: sticky;
  bottom: -1em;
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 1em;
  margin: 1em -1.3em -1em;
  padding: 0.7em 1.3em;
  background: var(--surface);
  border-top: 1px solid var(--line);
}
.buttons .all { color: var(--accent); font-size: var(--fs-sm); text-decoration: none; }
.buttons .all:hover { text-decoration: underline; }
button {
  background: var(--accent-bg);
  color: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 4px;
  padding: 0.35em 1.2em;
  font: inherit;
  cursor: pointer;
}
button:hover { background: #154038; }
</style>
