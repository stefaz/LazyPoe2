<script setup lang="ts">
// A special stash tab read on screen (Alt + B): every stack priced, the most valuable first,
// and what was left out of the total. The values are on the cells too (the labels).
import { computed, nextTick, onMounted } from "vue";
import { t } from "../i18n";
import type { PriceUnit } from "../prices";
import { compactValue, type StashValue } from "../item/stash";

const props = defineProps<{
  /** The tab's name, translated. */
  tab: string;
  /** Null: no prices (none loaded, or no unit chosen). */
  value: StashValue | null;
  units: PriceUnit[];
  rates: Partial<Record<PriceUnit, number>>;
  /** An item checked before: "Back to the item" rather than "Close". */
  hasItem: boolean;
}>();
const emit = defineEmits<{ back: []; layout: [] }>();

const money = (v: number) => compactValue(v, props.units, props.rates) || "–";
/** "~21.6K": a rounded count as the game shows it. */
const count = (n: number, approx: boolean) => (approx ? `~${n >= 1000 ? `${+(n / 1000).toFixed(1)}K` : n}` : String(n));
const total = computed(() => (props.value?.total ? `${props.value.approx ? "~" : ""}${money(props.value.total)}` : ""));
const left = computed(() => {
  const v = props.value;
  return !!v && (v.unreadableRows.length > 0 || v.unpricedRows.length > 0 || v.unnamedCounts.length > 0);
});

onMounted(() => nextTick(() => emit("layout")));
</script>

<template>
  <section class="stash">
    <h2>
      {{ tab }}<span v-if="total" class="total">{{ total }}</span>
    </h2>
    <p class="experimental">{{ t("Experimental: a count may be misread") }}</p>
    <p v-if="!value" class="warn">{{ t("no prices (Options → Prices)") }}</p>
    <template v-else>
      <table v-if="value.rows.length" class="rows">
        <thead>
          <tr>
            <th class="num">{{ t("Count") }}</th>
            <th>{{ t("Item") }}</th>
            <th class="num">{{ t("Each") }}</th>
            <th class="num">{{ t("Stack") }}</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="(r, i) in value.rows" :key="r.name" :class="{ top: i === 0 && value.rows.length > 1 }">
            <td class="num count">{{ count(r.count, r.approx) }}</td>
            <td class="name">{{ r.name }}</td>
            <td class="num each">{{ money(r.price) }}</td>
            <td class="num stack">{{ r.approx ? "~" : "" }}{{ money(r.value) }}</td>
          </tr>
        </tbody>
        <tfoot>
          <tr>
            <td></td>
            <td>{{ t("Total") }}</td>
            <td></td>
            <td class="num stack">{{ total }}</td>
          </tr>
        </tfoot>
      </table>
      <p v-else class="none">{{ t("nothing priced") }}</p>

      <div v-if="left" class="left">
        <h3>{{ t("Not counted") }}</h3>
        <p v-if="value.unreadableRows.length">
          <span class="why">{{ t("Count not read:") }}</span>
          {{ value.unreadableRows.map((r) => (r.price ? `${r.name} (${money(r.price)})` : r.name)).join(", ") }}
        </p>
        <p v-if="value.unpricedRows.length">
          <span class="why">{{ t("No price:") }}</span>
          {{ value.unpricedRows.map((r) => `${r.count} × ${r.name}`).join(", ") }}
        </p>
        <p v-if="value.unnamedCounts.length">
          <span class="why">{{ t("Free cells, item not known:") }}</span>
          {{ t("{n} stacks", { n: value.unnamedCounts.length }) }} ({{ value.unnamedCounts.join(", ") }})
        </p>
      </div>
    </template>

    <footer class="actions">
      <button @click="emit('back')">{{ t(hasItem ? "Back to the item" : "Close") }}</button>
    </footer>
  </section>
</template>

<style scoped>
.stash { display: flex; flex-direction: column; gap: 0.35rem; }
h2 { margin: 0; padding-right: 8.4rem; font-size: var(--fs-lg); color: var(--gold-bright); }
h2 .total { margin-left: 0.6rem; color: var(--text); font-weight: 600; }
h3 { margin: 0; font-size: var(--fs-sm); color: var(--text-3); font-weight: 600; }
.experimental { color: var(--text-4); font-size: var(--fs-sm); margin: -0.2rem 0 0.2rem; }
.warn { margin: 0; color: var(--gold); font-size: var(--fs-sm); }
.none { margin: 0; color: var(--text-3); font-size: var(--fs-sm); }
.rows { border-collapse: collapse; width: 100%; font-variant-numeric: tabular-nums; }
.rows th { color: var(--text-4); font-size: var(--fs-sm); font-weight: 400; text-align: left; padding: 0 0.4rem 0.15rem 0; }
.rows td { padding: 0.1rem 0.4rem 0.1rem 0; vertical-align: baseline; }
.rows th:last-child, .rows td:last-child { padding-right: 0; }
.rows .num { text-align: right; white-space: nowrap; }
.rows .count { color: var(--text-3); }
.rows .name { color: var(--text-2); width: 100%; }
.rows .each { color: var(--text-4); font-size: var(--fs-sm); }
.rows .stack { color: var(--text); font-weight: 600; }
.rows tbody tr:nth-child(even) td { background: rgba(255, 255, 255, 0.025); }
.rows tr.top .name, .rows tr.top .stack { color: var(--gold-bright); }
.rows tfoot td { border-top: 1px solid var(--control); padding-top: 0.25rem; color: var(--text-2); font-weight: 600; }
.left { display: flex; flex-direction: column; gap: 0.15rem; margin-top: 0.2rem; }
.left p { margin: 0; color: var(--text-3); font-size: var(--fs-sm); }
.left .why { color: var(--text-4); }
.actions { display: flex; gap: 0.4rem; margin-top: 0.3rem; }
.actions button {
  background: var(--surface);
  color: var(--text-2);
  border: 1px solid var(--control);
  border-radius: 3px;
  padding: 0.15rem 0.6rem;
  font: inherit;
  cursor: pointer;
}
</style>
