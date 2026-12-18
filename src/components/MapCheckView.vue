<script setup lang="ts">
// Map check: a waystone's or tablet's modifiers, the ones the profile marks dangerous in red,
// the wanted ones in green. Clicking a modifier changes its mark (saved in the profile).
import { computed, nextTick, onMounted, watch } from "vue";
import { modData } from "../mod-data";
import { t } from "../i18n";
import type { ParsedItem } from "../item/parser";
import type { MapCheck } from "../settings";
import { activeProfile, mapLines, mapSummary, markCount, nextMark, withMark, withProfile, type MapLine } from "../item/map-check";

const props = defineProps<{ item: ParsedItem; check: MapCheck }>();
const emit = defineEmits<{ change: [check: MapCheck]; layout: [] }>();

const profile = computed(() => activeProfile(props.check));
const lines = computed(() => mapLines(props.item, profile.value, modData.fr?.toEnglish));
const bricks = computed(() => lines.value.filter((l) => l.mark === "brick").length);
const dangers = computed(() => lines.value.filter((l) => l.mark === "danger").length);
const wanted = computed(() => lines.value.filter((l) => l.mark === "wanted").length);
const summary = computed(() => mapSummary(props.item));
const noMarks = computed(() => !markCount(profile.value));

function cycle(line: MapLine) {
  emit("change", withProfile(props.check, withMark(profile.value, line.key, nextMark(line.mark))));
}

function pickProfile(index: number) {
  emit("change", { ...props.check, active: index });
}

const markTitle = (l: MapLine) =>
  l.mark === "brick"
    ? t("Brick for this profile: can't run it. Click: wanted.")
    : l.mark === "danger"
    ? t("Dangerous for this profile. Click: brick.")
    : l.mark === "wanted"
      ? t("Wanted for this profile. Click: no mark.")
      : t("Click: dangerous.");

watch([lines, () => props.check.active], () => nextTick(() => emit("layout")));
onMounted(() => nextTick(() => emit("layout")));
</script>

<template>
  <section class="map-check">
    <header>
      <h2>{{ item.name || item.baseType }}</h2>
      <label v-if="check.profiles.length > 1" class="profile">
        {{ t("Profile") }}
        <select :value="Math.min(check.active, check.profiles.length - 1)" @change="pickProfile(Number(($event.target as HTMLSelectElement).value))">
          <option v-for="(p, i) in check.profiles" :key="i" :value="i">{{ p.name }}</option>
        </select>
      </label>
    </header>

    <p v-if="bricks" class="banner brick">⛔ {{ t("Don't run this map") }} · {{ t(bricks === 1 ? "1 brick modifier" : "{n} brick modifiers", { n: bricks }) }}</p>
    <p v-if="dangers" class="banner danger">⚠ {{ t(dangers === 1 ? "1 dangerous modifier" : "{n} dangerous modifiers", { n: dangers }) }}</p>
    <p v-else-if="!noMarks && !bricks" class="banner safe">✓ {{ t("No dangerous modifier") }}</p>
    <p v-if="wanted" class="banner wanted">★ {{ t(wanted === 1 ? "1 wanted modifier" : "{n} wanted modifiers", { n: wanted }) }}</p>

    <dl v-if="summary.length" class="summary">
      <template v-for="s in summary" :key="s.label">
        <dt>{{ s.label }}</dt>
        <dd>{{ s.value }}</dd>
      </template>
    </dl>

    <ul v-if="lines.length" class="lines">
      <li v-for="(l, i) in lines" :key="i">
        <!-- A button: clicking it marks the line (the overlay's drag leaves buttons alone). -->
        <button type="button" :class="[l.mark, l.kind]" :title="markTitle(l)" @click="cycle(l)">
          <span class="icon">{{ l.mark === "brick" ? "⛔" : l.mark === "danger" ? "⚠" : l.mark === "wanted" ? "★" : "" }}</span>
          <span class="text">{{ l.text }}</span>
        </button>
      </li>
    </ul>
    <p v-else class="none">{{ t("No modifier: copy it with the mod check shortcut (advanced copy) to see them.") }}</p>
    <p v-if="item.corrupted" class="corrupted">{{ t("Corrupted") }}</p>

    <p v-if="noMarks && lines.length" class="hint">
      {{ t("Click a modifier to mark it dangerous for your build, again for brick (can't run it), again for wanted, again to clear it. Your marks are kept for every waystone.") }}
    </p>
  </section>
</template>

<style scoped>
.map-check { display: flex; flex-direction: column; gap: 0.4rem; }
header { display: flex; align-items: baseline; justify-content: space-between; gap: 0.6rem; }
h2 { margin: 0; font-size: var(--fs-lg); color: var(--gold-bright); }
.profile { display: flex; gap: 0.35rem; align-items: center; color: var(--text-4); font-size: var(--fs-sm); }
.profile select { background: var(--surface); color: var(--text); border: 1px solid var(--control); border-radius: 3px; font: inherit; }
.banner { margin: 0; padding: 0.25rem 0.5rem; border-radius: 4px; font-weight: 600; }
.banner.brick { background: rgba(170, 20, 30, 0.45); border: 1px solid #d03a44; color: #ffd0d0; }
.banner.danger { background: rgba(200, 120, 40, 0.2); border: 1px solid #a8692c; color: #f5bd80; }
.banner.safe { background: rgba(60, 140, 90, 0.18); border: 1px solid #3f7d58; color: var(--good); }
.banner.wanted { background: rgba(60, 140, 90, 0.12); border: 1px solid #335f45; color: var(--good); font-weight: 500; }
.summary { display: grid; grid-template-columns: auto 1fr; gap: 0.05rem 0.8rem; margin: 0; font-size: var(--fs-sm); }
.summary dt { color: var(--text-4); }
.summary dd { margin: 0; color: var(--text); }
.lines { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0.15rem; }
.lines button {
  display: flex; gap: 0.4rem; align-items: baseline; width: 100%; padding: 0.15rem 0.35rem; border-radius: 3px;
  cursor: pointer; color: var(--current-mods, var(--mod-magic)); border: 1px solid transparent; background: none;
  font: inherit; text-align: left;
}
.lines button:hover { border-color: var(--control); background: var(--surface); }
.lines button.implicit { color: var(--text-2); }
.lines button.brick { color: var(--danger-text); background: rgba(170, 20, 30, 0.28); font-weight: 600; }
.lines button.danger { color: var(--warn); background: rgba(200, 120, 40, 0.14); }
.lines button.wanted { color: var(--good); background: rgba(60, 140, 90, 0.12); }
.icon { width: 1em; flex: none; text-align: center; }
.none, .hint { margin: 0; color: var(--text-4); font-size: var(--fs-sm); }
.corrupted { margin: 0; color: #d2524a; }
</style>
