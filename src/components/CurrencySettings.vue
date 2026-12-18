<script setup lang="ts">
import { gameName, t } from "../i18n";
import { onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getSettings, saveSettings, type Settings } from "../settings";
import { BASIC_CURRENCIES, AVAILABLE_CURRENCIES, type CurrencyId } from "../item/currency";

const settings = ref<Settings | null>(null);

async function save(defaultCurrencies: CurrencyId[]) {
  if (!settings.value) return;
  const next: Settings = { ...settings.value, defaultCurrencies };
  await saveSettings(next);
  settings.value = next;
}

/** One at a time: one default currency, the Exalted Orb if it was ticked (the most used), else the first. */
const oneOf = (list: CurrencyId[]): CurrencyId[] => (list.includes("exalted") ? ["exalted"] : list.slice(0, 1));

async function setMulti(currencyMulti: boolean) {
  if (!settings.value) return;
  const defaultCurrencies = currencyMulti ? settings.value.defaultCurrencies : oneOf(settings.value.defaultCurrencies);
  const next: Settings = { ...settings.value, currencyMulti, defaultCurrencies };
  await saveSettings(next);
  settings.value = next;
}

function toggle(id: CurrencyId) {
  const list = settings.value?.defaultCurrencies ?? [];
  if (list.includes(id)) save(list.filter((c) => c !== id));
  else save(settings.value?.currencyMulti ? [...list, id] : [id]);
}

let unlisten: UnlistenFn | undefined;
onMounted(async () => {
  settings.value = await getSettings();
  // Several defaults left from "several at once" (or the first start): one, as the bar takes one.
  if (!settings.value.currencyMulti && settings.value.defaultCurrencies.length > 1) await save(oneOf(settings.value.defaultCurrencies));
  unlisten = await listen<Settings>("settings-changed", ({ payload }) => (settings.value = payload));
});
onUnmounted(() => unlisten?.());
</script>

<template>
  <section v-if="settings" class="currencies">
    <h2>{{ t("Currency bar") }}</h2>
    <div class="mode">
      <label><input type="radio" :checked="!settings.currencyMulti" @change="setMulti(false)" /> {{ t("One currency at a time: clicking one unticks the other") }}</label>
      <label><input type="radio" :checked="settings.currencyMulti" @change="setMulti(true)" /> {{ t("Several at once: their lists are combined") }}</label>
    </div>
    <h2 class="next">{{ t("Default currencies") }}</h2>
    <p class="help">
      {{
        t(
          settings.currencyMulti
            ? "Ticked in the overlay's currency bar when an item is shown, if they can be used on it."
            : "Ticked in the overlay's currency bar when an item is shown, if it can be used on it: one at most, as the bar takes one at a time.",
        )
      }}
    </p>
    <div class="list">
      <button
        v-for="c in AVAILABLE_CURRENCIES"
        :key="c.id"
        class="currency"
        :class="{ active: settings.defaultCurrencies.includes(c.id) }"
        :title="`${gameName(c.name)}\n${t(c.effect)}`"
        @click="toggle(c.id)"
      >
        <img :src="c.icon" :alt="gameName(c.name)" />
        <span>{{ t(gameName(c.name)) }}</span>
      </button>
    </div>
    <button v-if="settings.currencyMulti" class="reset" @click="save([...BASIC_CURRENCIES])">{{ t("Reset to basic currencies") }}</button>
    <button v-else-if="settings.defaultCurrencies.length" class="reset" @click="save([])">{{ t("None by default") }}</button>
  </section>
</template>

<style scoped>
.currencies { margin-top: 1.2rem; }
h2 { font-size: var(--fs-lg); color: var(--gold); margin: 0 0 0.2rem; }
.help { color: var(--text-4); font-size: var(--fs-sm); margin: 0 0 0.5rem; }
.mode { display: flex; flex-direction: column; gap: 0.2rem; margin: 0 0 0.9rem; color: var(--text); }
.mode label { display: flex; align-items: center; gap: 0.4rem; cursor: pointer; }
h2.next { margin-top: 0.4rem; }
.list { display: grid; grid-template-columns: repeat(auto-fill, minmax(12rem, 1fr)); gap: 0.3rem; }
.currency {
  display: flex; align-items: center; gap: 0.5rem; padding: 0.2rem 0.5rem; cursor: pointer; text-align: left;
  background: var(--surface); color: var(--text-4); border: 1px solid var(--line); border-radius: 4px; opacity: 0.6;
}
.currency img { width: 1.8rem; height: 1.8rem; object-fit: contain; }
.currency.active { color: var(--text); border-color: var(--accent); background: var(--accent-bg); opacity: 1; }
.currency:hover { border-color: var(--control); }
.reset { margin-top: 0.5rem; background: var(--surface-high); color: var(--text); border: 1px solid var(--control); padding: 0.25rem 0.8rem; cursor: pointer; }
.reset:hover { border-color: var(--control); }
</style>
