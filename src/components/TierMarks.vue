<script setup lang="ts">
// The item check's three marks on a modifier, as in the map check (⛔ low, ⚠ fair, ★ good), each
// with its tier range: "from" and "to" boxes (one filled = that tier only, none = every tier).
// Clicking a mark turns it on (every tier) or off. Each keystroke saves.
// Then the gear score: T1's points (lower tiers 10% less each), and the points of any tier typed
// by hand ("per tier").
import { ref, watch } from "vue";
import { autoScore, DEFAULT_T1_POINTS, GRADES, type Grade, type RuleRanges, type TierRange } from "../item/item-rules";
import { t } from "../i18n";

const props = defineProps<{ ranges?: RuleRanges; tiers: number }>();
const emit = defineEmits<{ change: [ranges: RuleRanges] }>();

const ICONS: Record<Grade, string> = { low: "⛔", fair: "⚠", good: "★" };
const TITLES: Record<Grade, string> = {
  low: "Red: tiers too low for this build",
  fair: "Orange: fair tiers",
  good: "Green: the tiers you want",
};

/** Our own copy, changed at once: a click right after typing builds on it, not on the saved rule. */
const current = ref<RuleRanges>({});
/** The boxes' text, as typed (a single tier shows in "from" only). */
const texts = ref<Record<Grade, [string, string]>>({ low: ["", ""], fair: ["", ""], good: ["", ""] });
const root = ref<HTMLElement>();
/** The points boxes, as typed: T1's, and each tier's (index 0 = T1). */
const scoreText = ref("");
const tierTexts = ref<string[]>([]);
const perTier = ref(false);
function load(r: RuleRanges | undefined) {
  current.value = { ...r };
  scoreText.value = r?.score != null ? String(r.score) : "";
  tierTexts.value = Array.from({ length: props.tiers }, (_, i) => (r?.scores?.[i] != null ? String(r.scores[i]) : ""));
  if (r?.scores?.some((s) => s != null)) perTier.value = true;
  for (const g of GRADES) {
    const range = r?.[g];
    texts.value[g] = range && range.length === 2 ? [String(range[0]), range[0] === range[1] ? "" : String(range[1])] : ["", ""];
  }
}
load(props.ranges);
// The saved rule came back (or another one is shown): reload, unless the user is typing here.
watch(
  () => props.ranges,
  (r) => {
    if (!root.value?.contains(document.activeElement)) load(r);
  },
);

function set(g: Grade, range: TierRange | null) {
  current.value = { ...current.value, [g]: range };
  emit("change", current.value);
}
function toggle(g: Grade) {
  texts.value[g] = ["", ""];
  set(g, current.value[g] ? null : []);
}
/** A box typed in (turns the mark on): one box = that tier alone, none = every tier. */
function edit(g: Grade, side: 0 | 1, value: string) {
  texts.value[g][side] = value;
  const [from, to] = texts.value[g].map((v) => Number(v.trim()) || 0);
  if (from && to) set(g, [from, to]);
  else if (from || to) set(g, [from || to, from || to]);
  else set(g, []);
}
const parse = (v: string) => {
  const n = Number(v.trim().replace(",", "."));
  return v.trim() && Number.isFinite(n) ? n : null;
};
function editScore(value: string) {
  scoreText.value = value;
  current.value = { ...current.value, score: parse(value) };
  emit("change", current.value);
}
function editTier(i: number, value: string) {
  tierTexts.value[i] = value;
  current.value = { ...current.value, scores: tierTexts.value.map(parse) };
  emit("change", current.value);
}
/** What a tier gets without a typed value. */
const autoOf = (tier: number) => String(autoScore(current.value.score ?? DEFAULT_T1_POINTS, tier));
</script>

<template>
  <span ref="root" class="tier-marks" :class="{ wide: perTier }">
    <span v-for="g in GRADES" :key="g" class="mark" :class="[g, { on: current[g] }]">
      <button type="button" :title="t(TITLES[g])" @click.stop="toggle(g)">{{ ICONS[g] }}</button>
      <input type="text" inputmode="numeric" :value="texts[g][0]" :placeholder="current[g] ? t('all') : 'T'" :title="t('From tier')" @input="edit(g, 0, ($event.target as HTMLInputElement).value)" />
      <input type="text" inputmode="numeric" :value="texts[g][1]" :placeholder="current[g] ? t('all') : 'T'" :title="t('To tier')" @input="edit(g, 1, ($event.target as HTMLInputElement).value)" />
    </span>
    <span class="score" :class="{ on: current.score != null }">
      <input
        type="text"
        inputmode="decimal"
        :value="scoreText"
        :placeholder="`${DEFAULT_T1_POINTS} pts`"
        :title="t('Gear score: points of the best tier (T1), 100 when empty. Each lower tier gets 10% of them less.')"
        @input="editScore(($event.target as HTMLInputElement).value)"
      />
      <button type="button" class="per-tier" :class="{ open: perTier }" :title="t('Points of each tier, typed by hand')" @click.stop="perTier = !perTier">
        {{ t("per tier") }}
      </button>
    </span>
    <span v-if="perTier" class="tiers">
      <label v-for="(_, i) in tierTexts" :key="i">
        T{{ i + 1 }}
        <input type="text" inputmode="decimal" :value="tierTexts[i]" :placeholder="autoOf(i + 1)" @input="editTier(i, ($event.target as HTMLInputElement).value)" />
      </label>
    </span>
  </span>
</template>

<style scoped>
.tier-marks { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 0.5rem; flex: 0 1 auto; max-width: 100%; }
/* Each tier's box open: the marks take the whole row, the modifier's text goes under them. */
.tier-marks.wide { flex-basis: 100%; }
.score { display: inline-flex; align-items: center; gap: 0.15rem; }
.score input { width: 3.8em; }
.score.on input { border-color: #2f6a8a; color: var(--info); }
.per-tier {
  background: var(--surface); color: var(--text-4); border: 1px solid var(--line); border-radius: 3px; padding: 0 0.3rem;
  cursor: pointer; font: inherit; font-size: var(--fs-sm);
}
.per-tier.open { color: var(--info); border-color: #2f6a8a; }
.tiers { display: flex; flex-wrap: wrap; gap: 0.3rem; flex-basis: 100%; font-size: var(--fs-sm); color: var(--text-4); }
.tiers label { display: inline-flex; align-items: center; gap: 0.15rem; }
.tiers input { width: 2.4em; }
.score input, .tiers input {
  text-align: center; padding: 0 0.1rem; background: var(--bg); color: var(--text);
  border: 1px solid var(--control); border-radius: 3px; font: inherit; font-size: var(--fs-sm);
}
.score input::placeholder, .tiers input::placeholder { color: var(--line-strong); }
.mark { display: inline-flex; align-items: center; gap: 0.1rem; }
.mark button {
  background: var(--surface); border: 1px solid var(--control); border-radius: 3px; padding: 0 0.25rem; cursor: pointer; font: inherit; line-height: 1.3;
}
.mark:not(.on) button { opacity: 0.35; filter: grayscale(1); }
.mark:not(.on) button:hover { opacity: 0.8; filter: none; }
.mark.low.on button { color: var(--danger-text); border-color: #c0303a; background: rgba(170, 20, 30, 0.3); }
.mark.fair.on button { color: var(--warn); border-color: #a8692c; }
.mark.good.on button { color: var(--good); border-color: #3f7d58; }
.mark input {
  width: 1.9em; text-align: center; padding: 0 0.1rem; background: var(--bg); color: var(--text);
  border: 1px solid var(--control); border-radius: 3px; font: inherit; font-size: var(--fs-sm);
}
.mark:not(.on) input { opacity: 0.5; }
.mark.low.on input { border-color: #7a2a30; }
.mark.fair.on input { border-color: #6e4a26; }
.mark.good.on input { border-color: #2f5a40; }
.mark input::placeholder { color: var(--line-strong); }
</style>
