<script setup lang="ts">
// Currency prices (poe.ninja): on/off and the currencies they're shown in (the league is at the top of the options).
import { computed, onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getSettings, saveSettings, type Settings } from "../settings";
import { prices, PRICE_UNITS, refreshPrices, type PriceUnit } from "../prices";
import { gameName, t } from "../i18n";

const settings = ref<Settings | null>(null);
const refreshing = ref(false);

/** Fetches the prices now, without waiting for the hourly refresh. */
async function refreshNow() {
  if (!settings.value || refreshing.value) return;
  refreshing.value = true;
  try {
    await refreshPrices(settings.value.prices, true);
  } finally {
    refreshing.value = false;
  }
}

async function update(change: Partial<Settings["prices"]>) {
  if (!settings.value) return;
  const next: Settings = { ...settings.value, prices: { ...settings.value.prices, ...change } };
  settings.value = next;
  await saveSettings(next);
  refreshPrices(next.prices);
}
function toggleUnit(id: PriceUnit) {
  const units = settings.value!.prices.units;
  update({ units: units.includes(id) ? units.filter((u) => u !== id) : [...units, id] });
}

const updated = computed(() => {
  const s = prices.snapshot;
  return s ? new Date(s.fetchedAt).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }) : "";
});

let unlisten: UnlistenFn | undefined;
onMounted(async () => {
  settings.value = await getSettings();
  unlisten = await listen<Settings>("settings-changed", ({ payload }) => (settings.value = payload));
  refreshPrices(settings.value.prices);
});
onUnmounted(() => unlisten?.());
</script>

<template>
  <section v-if="settings" class="prices">
    <h2>{{ t("Prices") }}</h2>
    <label class="check">
      <input type="checkbox" :checked="settings.prices.enabled" @change="update({ enabled: !settings.prices.enabled })" />
      {{ t("Show the price of ticked currencies (poe.ninja)") }}
    </label>
    <template v-if="settings.prices.enabled">
      <div class="row">
        <span class="name">{{ t("Shown in") }}</span>
        <label v-for="u in PRICE_UNITS" :key="u.id" class="check unit">
          <input type="checkbox" :checked="settings.prices.units.includes(u.id)" @change="toggleUnit(u.id)" />
          {{ t(gameName(u.name)) }}
        </label>
      </div>
      <button class="refresh" :disabled="refreshing" @click="refreshNow">
        {{ refreshing ? t("Refreshing…") : t("Refresh prices now") }}
      </button>
      <p class="help">
        <template v-if="prices.error">{{ t("Couldn't get the prices:") }} {{ prices.error }}</template>
        <template v-else-if="prices.snapshot">{{ t("Prices of {league}, updated at {time}. Refreshed every hour.", { league: prices.snapshot.league, time: updated }) }}</template>
      </p>
    </template>
  </section>
</template>

<style scoped>
.prices { margin-top: 1.2rem; }
h2 { font-size: var(--fs-lg); color: var(--gold); margin: 0 0 0.4rem; }
.name { color: var(--text); min-width: 6rem; }
.row { display: flex; align-items: center; gap: 0.8rem; margin: 0.4rem 0; flex-wrap: wrap; }
.check { display: flex; align-items: center; gap: 0.5rem; cursor: pointer; color: var(--text-2); }
.unit { gap: 0.3rem; }
.refresh { margin: 0.3rem 0 0; }
select { background: var(--surface); color: var(--text); border: 1px solid var(--control); border-radius: 4px; padding: 0.2rem 0.4rem; }
.help { color: var(--text-4); font-size: var(--fs-sm); margin: 0.2rem 0 0.6rem; }
</style>
