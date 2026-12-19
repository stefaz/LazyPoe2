<script setup lang="ts">
// Build profiles: one per character or build, each with its map marks and its item rules. The
// active one is used by the map check and the item check (and can be switched there too).
import { computed, onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { changesBetween, getSettings, saveSettings, type MapCheck, type MapProfile, type Settings } from "../settings";
import { activeProfile, withProfile } from "../item/map-check";
import { NO_RULES } from "../item/item-rules";
import { t } from "../i18n";

const settings = ref<Settings | null>(null);
/** Delete asks for a second click (no browser dialog in this window). */
const armed = ref(false);
let disarm: number | undefined;

const check = computed(() => settings.value!.mapCheck);
const profile = computed(() => activeProfile(check.value));
const summary = (p: MapProfile) => {
  const marks = (p.brick?.length ?? 0) + p.danger.length + p.wanted.length;
  return t("{marks} map marks · {rules} item rules", { marks, rules: p.items?.rules.length ?? 0 });
};

async function save(next: MapCheck) {
  if (!settings.value) return;
  const mapCheck = changesBetween(settings.value.mapCheck, next);
  settings.value = { ...settings.value, mapCheck: next };
  await saveSettings({ mapCheck });
}

const pick = (index: number) => save({ ...check.value, active: index });

function addProfile(copy: boolean) {
  const name = t("Profile {n}", { n: check.value.profiles.length + 1 });
  const p = profile.value;
  const fresh: MapProfile = copy
    ? { name, brick: [...(p.brick ?? [])], danger: [...p.danger], wanted: [...p.wanted], items: { ...(p.items ?? NO_RULES), rules: [...(p.items?.rules ?? [])] } }
    : { name, brick: [], danger: [], wanted: [], items: { ...NO_RULES, rules: [] } };
  save({ ...check.value, profiles: [...check.value.profiles, fresh], active: check.value.profiles.length });
}
function rename(name: string) {
  const trimmed = name.trim();
  if (trimmed) save(withProfile(check.value, { ...profile.value, name: trimmed }));
}
function removeProfile() {
  if (check.value.profiles.length < 2) return;
  window.clearTimeout(disarm);
  if (!armed.value) {
    armed.value = true;
    disarm = window.setTimeout(() => (armed.value = false), 4000);
    return;
  }
  armed.value = false;
  const index = Math.min(check.value.active, check.value.profiles.length - 1);
  save({ ...check.value, profiles: check.value.profiles.filter((_, i) => i !== index), active: 0 });
}

let unlisten: UnlistenFn | undefined;
onMounted(async () => {
  settings.value = await getSettings();
  unlisten = await listen<Settings>("settings-changed", ({ payload }) => (settings.value = payload));
});
onUnmounted(() => unlisten?.());
</script>

<template>
  <section v-if="settings" class="profiles">
    <h2>{{ t("Build profiles") }}</h2>
    <p class="help">
      {{ t("One profile per build: what's dangerous or good for one character may not be for another. Each profile has its own map marks and item rules; the map check and the item check use the active one.") }}
    </p>
    <div class="row">
      <span class="label">{{ t("Active profile") }}</span>
      <select :value="Math.min(check.active, check.profiles.length - 1)" @change="pick(Number(($event.target as HTMLSelectElement).value))">
        <option v-for="(p, i) in check.profiles" :key="i" :value="i">{{ p.name }}</option>
      </select>
      <input class="rename" :value="profile.name" :title="t('Name of this profile')" @change="rename(($event.target as HTMLInputElement).value)" />
      <button @click="addProfile(false)">{{ t("New") }}</button>
      <button :title="t('A new profile with the same marks and rules')" @click="addProfile(true)">{{ t("Copy") }}</button>
      <button :disabled="check.profiles.length < 2" :class="{ armed }" @click="removeProfile">
        {{ armed ? t("Click again to delete") : t("Delete") }}
      </button>
    </div>
    <p class="help">{{ summary(profile) }}</p>
  </section>
</template>

<style scoped>
.profiles { margin-top: 1.2rem; }
h2 { font-size: var(--fs-lg); color: var(--gold); margin: 0 0 0.4rem; }
.help { color: var(--text-4); font-size: var(--fs-sm); margin: 0.2rem 0 0.4rem; }
.row { display: flex; align-items: center; gap: 0.5rem; margin: 0.5rem 0 0.2rem; flex-wrap: wrap; }
.label { color: var(--text); }
select, input.rename {
  background: var(--surface); color: var(--text); border: 1px solid var(--control); border-radius: 4px; padding: 0.2rem 0.4rem; font: inherit;
}
input.rename { width: 9rem; }
button.armed { color: #ff9a8a; border-color: #b0453a; }
</style>
