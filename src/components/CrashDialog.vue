<script setup lang="ts">
// Shown in the main window after an unexpected error (see src-tauri/src/crash.rs): the user
// can report it, with the diagnostic info already copied. Nothing is sent by itself.
import { onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "../open";
import { REPO_URL } from "../links";
import { t } from "../i18n";

const error = ref<string | null>(null);
const note = ref("");

async function takePending() {
  const pending = await invoke<string | null>("take_pending_crash").catch(() => null);
  if (pending) {
    error.value = pending;
    note.value = "";
  }
}

async function copyDiagnostic(): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(await invoke<string>("diagnostic_info"));
    return true;
  } catch {
    return false;
  }
}

async function report() {
  const copied = await copyDiagnostic();
  await openUrl(`${REPO_URL}/issues/new?template=bug_report.yml`);
  note.value = copied
    ? t("The diagnostic info is copied: paste it (Ctrl + V) in the report.")
    : t("Couldn't copy the diagnostic info.");
}

async function copy() {
  note.value = (await copyDiagnostic())
    ? t(
        "Diagnostic info copied. Paste it (Ctrl + V) in your bug report on GitHub. It has your settings and the end of the log, nothing personal: read it before posting.",
      )
    : t("Couldn't copy the diagnostic info.");
}

let unlisten: UnlistenFn | undefined;
onMounted(async () => {
  unlisten = await listen("app-crash", takePending);
  await takePending(); // An error from the last session (one that closed the app).
});
onUnmounted(() => unlisten?.());
</script>

<template>
  <div v-if="error" class="backdrop" @click.self="error = null">
    <div class="dialog" role="alertdialog">
      <h2><span class="glyph">⚠</span> {{ t("Something went wrong") }}</h2>
      <p>{{ t("LazyPoe2 hit an unexpected error. The details were saved in the log. Reporting it helps fix it for everyone.") }}</p>
      <pre>{{ error }}</pre>
      <p v-if="note" class="note">{{ note }}</p>
      <div class="buttons">
        <button class="accent" @click="report">{{ t("Report the bug") }}</button>
        <button @click="copy">{{ t("Copy diagnostic info") }}</button>
        <button @click="error = null">OK</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.backdrop {
  position: fixed;
  inset: 0;
  z-index: 900;
  background: rgba(0, 0, 0, 0.55);
  display: flex;
  align-items: center;
  justify-content: center;
}
.dialog {
  width: min(34em, calc(100vw - 2em));
  background: var(--surface);
  border: 1px solid var(--danger);
  border-radius: 6px;
  padding: 1em 1.2em;
  box-shadow: 0 8px 30px rgba(0, 0, 0, 0.7);
}
h2 { margin: 0 0 0.5em; font-size: var(--fs-lg); color: var(--danger); }
.glyph { margin-right: 0.2em; }
p { margin: 0.4em 0; color: var(--text-2); }
pre {
  margin: 0.6em 0;
  padding: 0.5em 0.6em;
  background: var(--bg);
  border: 1px solid var(--line);
  border-radius: 4px;
  color: var(--text);
  font-size: var(--fs-sm);
  white-space: pre-wrap;
  word-break: break-word;
  max-height: 10em;
  overflow: auto;
}
.note { color: var(--good); font-size: var(--fs-sm); }
.buttons { display: flex; gap: 0.5em; justify-content: flex-end; margin-top: 0.8em; }
button {
  background: var(--surface-raised);
  color: var(--text);
  border: 1px solid var(--control);
  border-radius: 4px;
  padding: 0.35em 0.9em;
  font: inherit;
  cursor: pointer;
}
button:hover { border-color: var(--control); }
button.accent { background: var(--accent-bg); border-color: var(--accent); color: var(--accent); }
</style>
