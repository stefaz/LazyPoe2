<script setup lang="ts">
// Title bar of the main window, which has no system frame (decorations: false).
// Dragging the bar moves the window; double-clicking it maximises.
import { closeOptionsWindow } from "../options-window";
import { computed, onMounted, ref } from "vue";
import { getVersion } from "@tauri-apps/api/app";
import { getCurrentWindow } from "@tauri-apps/api/window";
import icon from "../assets/app-icon.png";
import { t } from "../i18n";

defineProps<{ optionsOpen?: boolean; helpOpen?: boolean }>();
const emit = defineEmits<{ toggleOptions: []; toggleHelp: []; closing: [] }>();

const edition = __EDITION__;
const version = ref("");
/** "Beta 1.2.3" on the beta branch, "1.2.3" on main; whichever part is missing is left out. */
const release = computed(() => [edition, version.value].filter(Boolean).join(" "));
onMounted(async () => {
  try {
    version.value = await getVersion();
  } catch {
    // The browser demo has no application version.
  }
});
const showWhatsNew = () => window.dispatchEvent(new Event("show-whats-new"));
const win = () => getCurrentWindow();
/** Pinned: the window stays above the game (and every other window) until unpinned. */
const pinned = ref(false);
async function togglePin() {
  pinned.value = !pinned.value;
  await win().setAlwaysOnTop(pinned.value);
}
const minimize = () => win().minimize();
const toggleMaximize = () => win().toggleMaximize();
// Closing hides the window to the tray (handled in tray.rs): it comes back unpinned.
async function unpin() {
  if (!pinned.value) return;
  pinned.value = false;
  await win().setAlwaysOnTop(false);
}
async function close() {
  await closeOptionsWindow(() => emit("closing"), unpin, () => win().close());
}
</script>

<template>
  <header class="titlebar" data-tauri-drag-region>
    <img :src="icon" alt="" class="icon" data-tauri-drag-region />
    <span class="title" data-tauri-drag-region>LazyPoe2<template v-if="release"> - <button
      type="button"
      class="release"
      :class="{ edition }"
      :title="t('What\'s new')"
      :aria-label="t('What\'s new')"
      @click="showWhatsNew"
    >{{ release }}</button></template></span>
    <div class="buttons">
      <button
        class="help"
        :class="{ on: helpOpen }"
        :title="t(helpOpen ? 'Back' : 'Help')"
        :aria-label="t(helpOpen ? 'Back' : 'Help')"
        @click="$emit('toggleHelp')"
      >
        <svg v-if="!helpOpen" viewBox="0 0 24 24" class="big">
          <circle cx="12" cy="12" r="9" />
          <path d="M9.6 9.3a2.5 2.5 0 1 1 3.4 2.3c-.6.3-1 .8-1 1.5v.6M12 16.6v.4" />
        </svg>
        <svg v-else viewBox="0 0 12 12"><path d="M7.5 2.5 4 6l3.5 3.5" /></svg>
      </button>
      <button
        class="gear"
        :class="{ on: optionsOpen }"
        :title="t(optionsOpen ? 'Back' : 'Options')"
        :aria-label="t(optionsOpen ? 'Back' : 'Options')"
        @click="$emit('toggleOptions')"
      >
        <svg v-if="!optionsOpen" viewBox="0 0 24 24" class="big">
          <path
            d="M12 15.2a3.2 3.2 0 1 0 0-6.4 3.2 3.2 0 0 0 0 6.4Zm7.4-2.2.1-1-.1-1 2-1.6-2-3.4-2.4 1a7.4 7.4 0 0 0-1.7-1L15 3.5h-4l-.4 2.5a7.4 7.4 0 0 0-1.7 1l-2.4-1-2 3.4 2 1.6-.1 1 .1 1-2 1.6 2 3.4 2.4-1c.5.4 1.1.7 1.7 1l.4 2.5h4l.4-2.5c.6-.3 1.2-.6 1.7-1l2.4 1 2-3.4-2-1.6Z"
          />
        </svg>
        <svg v-else viewBox="0 0 12 12"><path d="M7.5 2.5 4 6l3.5 3.5" /></svg>
      </button>
      <button
        class="pin"
        :class="{ on: pinned }"
        :title="t(pinned ? 'Unpin (other windows can cover it again)' : 'Pin: keep this window above the game')"
        :aria-label="t('Pin')"
        @click="togglePin"
      >
        <svg viewBox="0 0 24 24" class="big">
          <path d="M14.5 2.5 21.5 9.5 19.4 10.3 15.6 14.1 15.9 18.7 14.1 20.5 9.9 16.3 4.6 21.6 3.2 21.6 3.2 20.2 8.5 14.9 4.3 10.7 6.1 8.9 10.7 9.2 14.5 5.4Z" />
        </svg>
      </button>
      <button :title="t('Minimize')" :aria-label="t('Minimize')" @click="minimize">
        <svg viewBox="0 0 12 12"><path d="M2 6h8" /></svg>
      </button>
      <button :title="t('Maximize')" :aria-label="t('Maximize')" @click="toggleMaximize">
        <svg viewBox="0 0 12 12"><rect x="2.5" y="2.5" width="7" height="7" /></svg>
      </button>
      <button class="close" :title="t('Close to the tray')" :aria-label="t('Close')" @click="close">
        <svg viewBox="0 0 12 12"><path d="M3 3l6 6M9 3l-6 6" /></svg>
      </button>
    </div>
  </header>
</template>

<style scoped>
button.release {
  display: inline; width: auto; height: auto; padding: 0 0.15em; margin: 0 -0.15em;
  font: inherit; letter-spacing: inherit; color: inherit; border-radius: 3px;
  white-space: nowrap;
}
button.release.edition { color: var(--accent); }
button.release:hover { background: var(--surface-high); }
button.release:focus-visible { outline: 1px solid currentColor; outline-offset: 2px; }
.titlebar {
  display: flex; align-items: center; gap: 0.5rem; height: 2.4rem; flex: none;
  padding-left: 0.7rem; background: var(--bg); border-bottom: 1px solid var(--line); user-select: none;
}
.icon { width: 1.3rem; height: 1.3rem; }
.title { flex: 1; color: var(--gold); font-weight: 600; letter-spacing: 0.02em; }
.buttons { display: flex; height: 100%; }
button {
  width: 2.9rem; height: 100%; display: flex; align-items: center; justify-content: center;
  background: none; border: none; color: var(--text-3); cursor: pointer;
}
button:hover { background: var(--surface-raised); color: var(--text); }
button.close:hover { background: #b3302a; color: #fff; }
button.gear.on, .help.on { color: var(--gold); }
button.help svg { stroke-width: 1.6; stroke-linecap: round; }
button.pin svg { stroke-width: 1.8; }
button.pin.on { color: var(--accent); }
button.pin.on svg { fill: currentColor; }
svg.big { width: 1.05rem; height: 1.05rem; }
svg { width: 0.75rem; height: 0.75rem; fill: none; stroke: currentColor; stroke-width: 1.2; }
</style>
