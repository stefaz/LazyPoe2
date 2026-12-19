<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "../open";
import { getSettings, saveSettings, type Settings } from "../settings";
import { checkForUpdate, installUpdate, updateState } from "../updates";
import { AUTHOR_HANDLE, DISCORD_URL, DONATE_URL, REPO_URL as REPO } from "../links";
import { t } from "../i18n";
import { debugReport, debugState, openDebugReport, setRecording, watchDebugState } from "../debug";

/** Opens the donor code form at once (from the donate bar's "I have a code"). */
const props = defineProps<{ startUnlock?: boolean }>();

function showWhatsNew() {
  window.dispatchEvent(new Event("show-whats-new"));
}

const version = ref("");
const settings = ref<Settings | null>(null);
const supporter = ref(true);
const message = ref("");
const showUnlock = ref(props.startUnlock ?? false);
watch(
  () => props.startUnlock,
  (start) => start && (showUnlock.value = true),
);
const donorName = ref("");
const donorCode = ref("");

async function toggleDailyCheck() {
  if (!settings.value) return;
  settings.value = await saveSettings({ checkUpdates: !settings.value.checkUpdates });
}

async function copyDiagnostic() {
  try {
    const text = await invoke<string>("diagnostic_info");
    await navigator.clipboard.writeText(text);
    message.value = t(
      "Diagnostic info copied. Paste it (Ctrl + V) in your bug report on GitHub. It has your settings and the end of the log, nothing personal: read it before posting.",
    );
  } catch (e) {
    message.value = `Couldn't copy the diagnostic info: ${e}`;
  }
}

/** Minutes left of the recording, refreshed while it runs. */
const minutesLeft = ref(0);
let countdown: number | undefined;
watch(
  () => [debugState.recording, debugState.secondsLeft] as const,
  ([recording, seconds]) => {
    window.clearInterval(countdown);
    if (!recording) return;
    const end = Date.now() + seconds * 1000;
    const tick = () => (minutesLeft.value = Math.max(1, Math.ceil((end - Date.now()) / 60000)));
    tick();
    countdown = window.setInterval(tick, 10000);
  },
  { immediate: true },
);

async function toggleRecording() {
  try {
    await setRecording(!debugState.recording);
    message.value = debugState.recording
      ? t("Recording. Now do what causes the problem, then come back here and click Stop.")
      : t("Recording stopped. Click \"Copy the report\" and paste it (Ctrl + V) on Discord or GitHub.");
  } catch (e) {
    message.value = `Couldn't change the recording: ${e}`;
  }
}

async function copyReport() {
  try {
    await navigator.clipboard.writeText(await debugReport());
    message.value = t(
      "Report copied. Paste it (Ctrl + V) on Discord or GitHub. It holds what LazyPoe2 did and the items you checked, nothing else: read it before posting.",
    );
  } catch (e) {
    message.value = `Couldn't copy the report: ${e}`;
  }
}

async function openReport() {
  try {
    await openDebugReport();
  } catch (e) {
    message.value = `Couldn't open the report: ${e}`;
  }
}

async function openLog() {
  try {
    await invoke("open_log");
  } catch (e) {
    message.value = `Couldn't open the log: ${e}`;
  }
}

async function unlock() {
  const ok = await invoke<boolean>("unlock_supporter", { name: donorName.value, code: donorCode.value });
  if (ok) {
    supporter.value = true;
    showUnlock.value = false;
    message.value = t("Donate button removed. Thanks a lot for supporting LazyPoe2!");
  } else {
    message.value = t("This code doesn't match this name or e-mail. Check both, as written in the e-mail you received.");
  }
}

let unlisten: UnlistenFn | undefined;
onMounted(async () => {
  version.value = await getVersion();
  settings.value = await getSettings();
  supporter.value = await invoke<boolean>("supporter_status");
  watchDebugState();
  unlisten = await listen<Settings>("settings-changed", ({ payload }) => (settings.value = payload));
});
onUnmounted(() => {
  unlisten?.();
  window.clearInterval(countdown);
});

/** The author's in-game name, copied to paste in a whisper or a friend request. */
const handleCopied = ref(false);
async function copyHandle() {
  await navigator.clipboard.writeText(AUTHOR_HANDLE).catch(() => {});
  handleCopied.value = true;
  window.setTimeout(() => (handleCopied.value = false), 1500);
}
</script>

<template>
  <section v-if="settings" class="about">
    <h2>{{ t("About") }}</h2>
    <p class="line">
      <strong>LazyPoe2 {{ version }}</strong>
      <span class="muted">{{ t(" · free and open source (GPL-3.0) · it only reads the clipboard, Client.txt and public APIs") }}</span>
    </p>

    <div class="row">
      <button :disabled="updateState.checking" @click="checkForUpdate(true)">
        {{ t(updateState.checking ? "Checking…" : "Check for updates") }}
      </button>
      <label class="check">
        <input type="checkbox" :checked="settings.checkUpdates" @change="toggleDailyCheck" />
        {{ t("Check once a day") }}
      </label>
      <span v-if="updateState.message" class="muted">{{ t(updateState.message) }}</span>
      <button v-if="updateState.available && updateState.progress === null" class="primary" @click="installUpdate">
        {{ t("Install {version} and restart", { version: updateState.available.version }) }}
      </button>
      <span v-if="updateState.progress !== null" class="muted">{{ t("Downloading… {percent}%", { percent: updateState.progress }) }}</span>
    </div>

    <div class="row">
      <button @click="showWhatsNew">{{ t("What's new") }}</button>
      <button @click="openUrl(REPO)">{{ t("GitHub page") }}</button>
      <button @click="openUrl(DISCORD_URL)">{{ t("Discord server") }}</button>
      <button @click="openUrl(`${REPO}/issues`)">{{ t("Send feedback") }}</button>
      <button @click="copyDiagnostic">{{ t("Copy diagnostic info") }}</button>
      <button @click="openLog">{{ t("Open the log") }}</button>
    </div>

    <p class="line contact">
      {{ t("The author in game:") }} <strong class="handle">{{ AUTHOR_HANDLE }}</strong>
      <button class="small" @click="copyHandle">{{ t(handleCopied ? "Copied" : "Copy") }}</button>
    </p>

    <div class="record" :class="{ on: debugState.recording }">
      <p>
        <strong>{{ t("Record a problem") }}</strong>
        <span class="muted">
          {{
            t(
              " · something goes wrong? Start a recording, do it again, stop, and send the report. It notes what LazyPoe2 does (shortcuts, the game window, the items you check, what the overlay shows), never what you type.",
            )
          }}
        </span>
      </p>
      <div class="row">
        <button :class="debugState.recording ? 'stop' : 'primary'" @click="toggleRecording">
          <span v-if="debugState.recording" class="dot" />
          {{ debugState.recording ? t("Stop the recording") : t("Start recording") }}
        </button>
        <button :disabled="debugState.recording || !debugState.lines" @click="copyReport">{{ t("Copy the report") }}</button>
        <button :disabled="!debugState.lines" @click="openReport">{{ t("Open the report") }}</button>
        <span v-if="debugState.recording" class="muted">{{ t("Stops by itself in {minutes} min.", { minutes: minutesLeft }) }}</span>
      </div>
    </div>

    <div v-if="!supporter" class="donate">
      <p>
        {{
          t(
            "LazyPoe2 is free. If it saves you time, a small donation of any amount helps keep it going, and gets you a code that removes this button.",
          )
        }}
      </p>
      <div class="row">
        <button class="primary" @click="openUrl(DONATE_URL)">{{ t("Donate with PayPal") }}</button>
        <button @click="showUnlock = !showUnlock">{{ t("I donated: remove the button") }}</button>
      </div>
      <div v-if="showUnlock" class="unlock">
        <input v-model="donorName" :placeholder="t('Name or e-mail used for the donation')" />
        <input v-model="donorCode" placeholder="XXXX-XXXX-XXXX-XXXX" />
        <button @click="unlock">{{ t("Remove the button") }}</button>
      </div>
    </div>
    <p v-if="message" class="message">{{ message }}</p>
  </section>
</template>

<style scoped>
.about { margin-top: 1.2rem; }
h2 { font-size: var(--fs-lg); color: var(--gold); margin: 0 0 0.4rem; }
.line { margin: 0 0 0.5rem; }
.muted { color: var(--text-4); font-size: var(--fs-sm); }
.row { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem; margin: 0.4rem 0; }
button {
  background: var(--surface-high); color: var(--text); border: 1px solid var(--control); padding: 0.25rem 0.8rem; cursor: pointer;
}
button:hover { border-color: var(--control); }
button:disabled { opacity: 0.6; cursor: default; }
button.primary { background: var(--accent-bg); border-color: var(--accent); color: var(--accent); }
.contact { margin-top: 0.6rem; color: var(--text-2); }
.handle { color: var(--gold); user-select: all; margin: 0 0.3rem; }
button.small { padding: 0.05rem 0.5rem; font-size: var(--fs-sm); }
.check { display: flex; align-items: center; gap: 0.3rem; color: var(--text-2); }
.record { margin-top: 0.8rem; padding: 0.5rem 0.7rem; border: 1px solid var(--line); border-radius: 4px; }
.record.on { border-color: #c0392b; }
.record p { margin: 0 0 0.3rem; color: var(--text-2); }
button.stop { background: #3a1512; border-color: var(--danger); color: var(--danger-text); }
.dot { display: inline-block; width: 0.55em; height: 0.55em; border-radius: 50%; background: var(--danger); margin-right: 0.3em; animation: blink 1.2s infinite; }
@keyframes blink { 50% { opacity: 0.25; } }
.donate { margin-top: 0.8rem; padding: 0.5rem 0.7rem; border: 1px solid var(--line); border-radius: 4px; }
.donate p { margin: 0 0 0.3rem; color: var(--text-2); }
.unlock { display: flex; flex-wrap: wrap; gap: 0.4rem; margin-top: 0.4rem; }
.unlock input { flex: 1; min-width: 12rem; background: var(--surface); color: var(--text); border: 1px solid var(--control); padding: 0.25rem 0.5rem; }
.message { color: var(--text-3); font-size: var(--fs-sm); }
</style>
