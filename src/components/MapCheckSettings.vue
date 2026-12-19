<script setup lang="ts">
// Map check: on/off and every waystone and tablet modifier, to mark brick, dangerous or wanted
// for the active build profile (the same marks as clicking them in the overlay).
import { computed, onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { changesBetween, getSettings, saveSettings, type MapCheck, type Settings } from "../settings";
import { modData } from "../mod-data";
import { frenchModText } from "../item/french";
import { activeProfile, mapModTexts, markCount, markOf, withMark, withProfile, type Mark } from "../item/map-check";
import { language, t } from "../i18n";

const settings = ref<Settings | null>(null);
const search = ref("");
const onlyMarked = ref(false);
/** Clearing asks for a second click (no browser dialog in this window). */
const armed = ref<"clear" | null>(null);
let disarm: number | undefined;
function confirmed(action: "clear"): boolean {
  window.clearTimeout(disarm);
  if (armed.value === action) {
    armed.value = null;
    return true;
  }
  armed.value = action;
  disarm = window.setTimeout(() => (armed.value = null), 4000);
  return false;
}

const check = computed(() => settings.value!.mapCheck);
const profile = computed(() => activeProfile(check.value));
const all = computed(() => mapModTexts(modData));
const shown = (text: string) => (language.value === "fr" ? frenchModText(text, modData.fr) : text);

/** The list, filtered: the search in any word, or only the marked ones. */
const rows = computed(() => {
  const words = search.value.toLowerCase().split(/\s+/).filter(Boolean);
  return all.value
    .map((m) => ({ ...m, label: shown(m.text), mark: markOf(profile.value, m.key) }))
    .filter((m) => (!onlyMarked.value || m.mark) && words.every((w) => m.label.toLowerCase().includes(w) || m.key.includes(w)));
});
const groups = computed(() =>
  (["waystone", "tablet"] as const).map((g) => ({ id: g, title: g === "waystone" ? "Waystones" : "Tablets", rows: rows.value.filter((r) => r.group === g) })).filter((g) => g.rows.length),
);

async function save(next: MapCheck) {
  if (!settings.value) return;
  const mapCheck = changesBetween(settings.value.mapCheck, next);
  settings.value = { ...settings.value, mapCheck: next };
  await saveSettings({ mapCheck });
}

const setMark = (key: string, mark: Mark | undefined) => save(withProfile(check.value, withMark(profile.value, key, mark)));
const pick = (index: number) => save({ ...check.value, active: index });

function clearMarks() {
  if (!confirmed("clear")) return;
  save(withProfile(check.value, { ...profile.value, brick: [], danger: [], wanted: [] }));
}

let unlisten: UnlistenFn | undefined;
onMounted(async () => {
  settings.value = await getSettings();
  unlisten = await listen<Settings>("settings-changed", ({ payload }) => (settings.value = payload));
});
onUnmounted(() => unlisten?.());
</script>

<template>
  <section v-if="settings" class="map-check">
    <h2>{{ t("Map check") }}</h2>
    <label class="check">
      <input type="checkbox" :checked="check.enabled" @change="save({ ...check, enabled: !check.enabled })" />
      <span>
        <span class="name">{{ t("Show the map check for waystones and tablets") }}</span>
        <span class="help">{{
          t("With the mod check shortcut, a waystone or tablet opens on its map check: bricks (can't run it) in red, dangerous modifiers in orange, wanted ones in green. Tabs switch to crafting or price. Click a modifier in the overlay, or here, to mark it.")
        }}</span>
      </span>
    </label>

    <template v-if="check.enabled">
      <div class="row">
        <span class="label">{{ t("Profile") }}</span>
        <select :value="Math.min(check.active, check.profiles.length - 1)" @change="pick(Number(($event.target as HTMLSelectElement).value))">
          <option v-for="(p, i) in check.profiles" :key="i" :value="i">{{ p.name }}</option>
        </select>
        <span class="help inline">{{ t("Create, copy or rename profiles in Build profiles.") }}</span>
      </div>

      <div class="row">
        <input v-model="search" class="search" type="search" :placeholder="t('Search a modifier…')" />
        <label class="check small"><input v-model="onlyMarked" type="checkbox" /> {{ t("Only marked") }}</label>
        <span class="count">⛔ {{ profile.brick?.length ?? 0 }} · ⚠ {{ profile.danger.length }} · ★ {{ profile.wanted.length }}</span>
        <button :disabled="!markCount(profile)" :class="{ armed: armed === 'clear' }" @click="clearMarks">
          {{ armed === "clear" ? t("Click again to clear") : t("Clear marks") }}
        </button>
      </div>

      <div v-for="g in groups" :key="g.id" class="group">
        <h3>{{ t(g.title) }}</h3>
        <div v-for="r in g.rows" :key="r.key" class="mod" :class="r.mark">
          <span class="marks">
            <button class="brick" :class="{ on: r.mark === 'brick' }" :title="t('Brick: can\'t run it with this build')" @click="setMark(r.key, r.mark === 'brick' ? undefined : 'brick')">⛔</button>
            <button class="danger" :class="{ on: r.mark === 'danger' }" :title="t('Dangerous')" @click="setMark(r.key, r.mark === 'danger' ? undefined : 'danger')">⚠</button>
            <button class="wanted" :class="{ on: r.mark === 'wanted' }" :title="t('Wanted')" @click="setMark(r.key, r.mark === 'wanted' ? undefined : 'wanted')">★</button>
          </span>
          <span class="text">{{ r.label }}</span>
        </div>
      </div>
      <p v-if="!groups.length" class="help">{{ t("No modifier matches.") }}</p>
    </template>
  </section>
</template>

<style scoped>
.map-check { margin-top: 1.2rem; }
h2 { font-size: var(--fs-lg); color: var(--gold); margin: 0 0 0.4rem; }
h3 { font-size: 1em; color: #c9b27a; margin: 0.6rem 0 0.2rem; }
.check { display: flex; align-items: flex-start; gap: 0.5rem; cursor: pointer; color: var(--text-2); }
.check input { margin-top: 0.25rem; }
.check.small { align-items: center; }
.check.small input { margin-top: 0; }
.name { display: block; color: var(--text); }
.help.inline { display: inline; margin: 0; }
.help { display: block; color: var(--text-4); font-size: var(--fs-sm); margin: 0.2rem 0 0.4rem; }
.row { display: flex; align-items: center; gap: 0.5rem; margin: 0.5rem 0 0.2rem; flex-wrap: wrap; }
.label { color: var(--text); }
select, input.rename, input.search {
  background: var(--surface); color: var(--text); border: 1px solid var(--control); border-radius: 4px; padding: 0.2rem 0.4rem; font: inherit;
}
input.rename { width: 9rem; }
input.search { width: 16rem; }
button.armed { color: #ff9a8a; border-color: #b0453a; }
.count { color: var(--text-3); font-size: var(--fs-sm); }
.mod { display: flex; align-items: center; gap: 0.5rem; padding: 0.1rem 0.3rem; border-radius: 3px; color: #b8b0e8; }
.mod.brick { color: var(--danger-text); background: rgba(170, 20, 30, 0.3); font-weight: 600; }
.mod.danger { color: var(--warn); background: rgba(200, 120, 40, 0.12); }
.mod.wanted { color: var(--good); background: rgba(60, 140, 90, 0.1); }
.marks { display: flex; gap: 0.2rem; flex: none; }
.marks button {
  width: 1.7rem; padding: 0; background: var(--surface); color: var(--line-strong); border: 1px solid var(--control); border-radius: 3px; cursor: pointer; font: inherit;
}
/* Emojis keep their colour: the ones not chosen are dimmed. */
.marks button:not(.on) { opacity: 0.35; filter: grayscale(1); }
.marks button:not(.on):hover { opacity: 0.8; filter: none; }
.marks button.brick.on { color: var(--danger-text); border-color: #c0303a; background: rgba(170, 20, 30, 0.3); }
.marks button.danger.on { color: var(--warn); border-color: #a8692c; }
.marks button.wanted.on { color: var(--good); border-color: #3f7d58; }
</style>
