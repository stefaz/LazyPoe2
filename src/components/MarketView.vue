<script setup lang="ts">
// Currency, essences, fragments, soul cores, runes…: items traded by name.
// Alt + V: poe.ninja's price (one, the stack), its last 7 days and its volume.
// Alt + F (sellers): also the trade site's exchange offers, cheapest first, as the price check.
import { computed, nextTick, onMounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "../open";
import type { ParsedItem } from "../item/parser";
import { exchangeOffers, exchangeQuery, exchangeUrl, type Offer } from "../item/market";
import { age, currencyIcon, currencyName, errorText } from "../item/listing";
import { formatPrice, ninjaUrl, priceLabel, prices, valueLabel } from "../prices";
import { modData } from "../mod-data";
import type { TradeOptions } from "../item/trade";
import { t } from "../i18n";

const props = defineProps<{
  item: ParsedItem;
  name: string;
  units?: string[];
  league: string;
  /** Show the exchange's sellers (Alt + F, or the magnifier). */
  sellers: boolean;
  options?: Partial<TradeOptions>;
}>();
const emit = defineEmits<{ layout: [] }>();
const layout = () => nextTick(() => emit("layout"));

/** This item's page on poe.ninja, in the prices' league. */
const ninjaPage = computed(() => ninjaUrl(props.name));
const units = computed(() => (props.units?.length ? props.units : ["exalted", "divine"]));
const one = computed(() => priceLabel(props.name, units.value));
const stack = computed(() => (props.item.stackSize && props.item.stackSize > 1 ? priceLabel(props.name, units.value, props.item.stackSize) : ""));
const exchange = computed(() => exchangeUrl(props.name, modData, props.league, props.options?.saleType));

// --- Last 7 days (poe.ninja) -------------------------------------------------------------------
const trend = computed(() => prices.snapshot?.trends?.[props.name]);
/** The line: one point a day, from the first day with data. */
const sparkline = computed(() => {
  const days = trend.value?.days ?? [];
  const points = days.map((v, i) => ({ i, v })).filter((p): p is { i: number; v: number } => p.v !== null);
  if (points.length < 2) return "";
  const lo = Math.min(...points.map((p) => p.v));
  const hi = Math.max(...points.map((p) => p.v));
  const span = hi - lo || 1;
  const x = (i: number) => (i / Math.max(days.length - 1, 1)) * 60;
  const y = (v: number) => 18 - ((v - lo) / span) * 16;
  return points.map((p, k) => `${k ? "L" : "M"}${x(p.i).toFixed(1)} ${y(p.v).toFixed(1)}`).join(" ");
});
const change = computed(() => {
  const c = trend.value?.change;
  return c === undefined ? "" : `${c > 0 ? "+" : ""}${Math.round(c)}%`;
});
const volume = computed(() => (trend.value?.volume ? valueLabel(trend.value.volume, units.value) : ""));

// --- Sellers (the trade site's exchange) -------------------------------------------------------
const offers = ref<Offer[] | null>(null);
const total = ref(0);
const loading = ref(false);
const error = ref("");
const loggedIn = ref(false);
invoke<boolean>("trade_login_status").then((v) => (loggedIn.value = v), () => {});
const travelled = ref<Record<string, string>>({});
/** "Name#1234" or "Name": the user's own offers are left out. */
const own = computed(() => props.options?.account?.trim().toLowerCase() ?? "");
const isOwn = (account: string) => {
  if (!own.value) return false;
  const a = account.toLowerCase();
  return own.value.includes("#") ? a === own.value : a.replace(/#\d+$/, "") === own.value;
};

/**
 * Bumped for each currency and league: an answer for the previous one (slower than the new
 * one) is dropped, never shown under the new name, where "Travel" would go to the wrong seller.
 */
let generation = 0;

async function loadSellers() {
  const id = modData.exchange?.[props.name];
  if (!id || loading.value) return;
  const mine = generation;
  loading.value = true;
  error.value = "";
  try {
    const answer = await invoke<{ total?: number; result?: Record<string, unknown> }>("trade_exchange", {
      league: props.league,
      query: exchangeQuery(id, props.options?.saleType),
    });
    if (mine !== generation) return;
    total.value = answer.total ?? 0;
    const wanted = props.options?.listings === 20 ? 20 : 10;
    offers.value = exchangeOffers(answer).filter((o) => !isOwn(o.account)).slice(0, wanted);
  } catch (e) {
    if (mine === generation) error.value = errorText(e);
  } finally {
    if (mine === generation) {
      loading.value = false;
      layout();
    }
  }
}

/** Travel to the seller's hideout, as the trade site's button (one click, one request). */
async function travel(o: Offer) {
  if (!loggedIn.value || !o.hideoutToken) {
    error.value = loggedIn.value
      ? t("This seller can't be visited from here: open the exchange on the trade site.")
      : t("To travel to hideouts from here, add your pathofexile.com login in Options → Price check.");
    layout();
    return;
  }
  travelled.value[o.id] = "…";
  try {
    await invoke("trade_travel", { token: o.hideoutToken });
    travelled.value[o.id] = t("Travelling…");
    await invoke("hide_overlay");
  } catch (e) {
    travelled.value[o.id] = "";
    error.value = errorText(e);
    layout();
  }
}

// Sellers asked for: searched once per item and league (one request).
watch(
  () => [props.sellers, props.name, props.league] as const,
  ([sellers], old) => {
    if (old && (old[1] !== props.name || old[2] !== props.league)) {
      generation++;
      loading.value = false;
      offers.value = null;
      error.value = "";
      travelled.value = {};
    }
    if (sellers && !offers.value) loadSellers();
    layout();
  },
  { immediate: true },
);
onMounted(layout);
watch([one, stack, sparkline], layout);
</script>

<template>
  <section class="market">
    <h2>{{ item.name ?? item.baseType }}</h2>
    <p class="meta">
      {{ item.itemClassLabel ?? item.itemClass }}<span v-if="item.stackSize"> · {{ t("Stack of {n}", { n: item.stackSize }) }}</span>
    </p>

    <template v-if="one">
      <p class="price">
        <span class="label">{{ t("Price") }}</span> <b>{{ one }}</b>
      </p>
      <p v-if="stack" class="price">
        <span class="label">{{ t("The stack ({n})", { n: item.stackSize ?? 0 }) }}</span> <b>{{ stack }}</b>
      </p>
      <p v-if="trend" class="price trend">
        <span class="label">{{ t("Last 7 days") }}</span>
        <svg v-if="sparkline" viewBox="0 0 60 20" width="60" height="20" aria-hidden="true">
          <path :d="sparkline" fill="none" :stroke="trend.change < 0 ? '#e05a4f' : '#2fd6a6'" stroke-width="1.6" stroke-linejoin="round" />
        </svg>
        <b :class="{ down: trend.change < 0 }">{{ change }}</b>
      </p>
      <p v-if="volume" class="price">
        <span class="label">{{ t("Volume an hour") }}</span> <span class="volume">{{ volume }}</span>
      </p>
      <p class="source">
        <a v-if="ninjaPage" :href="ninjaPage" :title="t('Open this item on poe.ninja')" @click.prevent="openUrl(ninjaPage)"
          >{{ t("Price on poe.ninja ({league})", { league: prices.snapshot?.league ?? league }) }} ↗</a
        >
        <template v-else>{{ t("Price on poe.ninja ({league})", { league: prices.snapshot?.league ?? league }) }}</template>
      </p>
    </template>
    <p v-else class="source">{{ prices.error ? prices.error : t("No poe.ninja price for this item yet.") }}</p>

    <section v-if="sellers" class="prices">
      <p v-if="error" class="error">{{ error }}</p>
      <p v-if="loading" class="total">{{ t("Searching…") }}</p>
      <template v-else-if="offers">
        <p class="total">{{ t("{n} sellers on the exchange", { n: total.toLocaleString() }) }}</p>
        <table v-if="offers.length">
          <tr v-for="o in offers" :key="o.id">
            <td class="amount" :title="t('{pay} {currency} for {get}', { pay: o.pay, currency: currencyName(o.currency), get: o.get })">
              {{ formatPrice(o.price) }}
            </td>
            <td class="currency"><img v-if="currencyIcon(o.currency)" :src="currencyIcon(o.currency)" alt="" />{{ currencyName(o.currency) }}</td>
            <td class="stock" :title="t('In stock')">×{{ o.stock.toLocaleString() }}</td>
            <td class="age">{{ age(o.indexed) }}</td>
            <td class="seller" :title="o.seller">{{ o.seller }}</td>
            <td class="go">
              <span v-if="travelled[o.id]" class="travelled">{{ travelled[o.id] }}</span>
              <button
                v-else
                class="hideout"
                :class="{ off: !loggedIn || !o.hideoutToken }"
                :title="t(loggedIn ? 'Travel to the seller\'s hideout (with your trade-site login)' : 'Travel to the seller\'s hideout: needs your pathofexile.com login (Options → Price check)')"
                @click="travel(o)"
              >
                <svg viewBox="0 0 24 24" width="13" height="13" aria-hidden="true">
                  <path d="M3 11.5 12 4l9 7.5M5.5 9.5V20h13V9.5M10 20v-5.5h4V20" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" />
                </svg>
              </button>
            </td>
          </tr>
        </table>
      </template>
    </section>

    <div class="actions">
      <button v-if="sellers && offers && !loading" @click="loadSellers">{{ t("Search again") }}</button>
      <button v-if="exchange" @click="openUrl(exchange)">{{ t("Exchange on the trade site") }} ↗</button>
    </div>
  </section>
</template>

<style scoped>
.market { padding: 0.2rem 0 0.4rem; }
h2 { margin: 0; color: var(--text); font-size: var(--fs-lg); }
.meta { margin: 0.15rem 0 0.5rem; color: var(--text-3); }
.price { margin: 0.2rem 0; display: flex; align-items: center; gap: 0.4rem; }
.price .label { color: var(--text-3); min-width: 7.5rem; }
.price b { color: var(--accent); font-size: var(--fs-lg); }
.price b.down { color: var(--danger); }
.price .volume { color: var(--text); }
.source { margin: 0.4rem 0; color: var(--control); font-size: var(--fs-sm); }
.source a { color: inherit; text-decoration: underline dotted; cursor: pointer; }
.source a:hover { color: var(--gold); }
.actions { margin-top: 0.5rem; display: flex; gap: 0.4rem; }
.actions button {
  background: var(--surface); color: var(--text); border: 1px solid var(--control); border-radius: 4px;
  padding: 0.3rem 0.7rem; font: inherit; cursor: pointer;
}
.actions button:hover { border-color: var(--accent); }
.prices { margin-top: 0.4rem; border-top: 1px solid var(--line); padding-top: 0.3rem; }
.prices .total { margin: 0 0 0.2rem; color: var(--text-2); font-size: var(--fs-sm); }
.prices .error { margin: 0; color: var(--danger-text); font-size: var(--fs-sm); }
.prices table { width: 100%; border-collapse: collapse; font-size: var(--fs-sm); }
.prices td { padding: 0.12rem 0.25rem; border-bottom: 1px solid var(--surface); color: var(--text-2); }
.prices .amount { text-align: right; color: var(--text); font-weight: 600; width: 3.5rem; }
.prices .currency { white-space: nowrap; }
.prices .currency img { width: 1.4em; height: 1.4em; vertical-align: middle; margin-right: 0.25rem; }
.prices .stock, .prices .age { color: var(--text-4); white-space: nowrap; }
.prices .seller { max-width: 9rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--text-3); }
.prices .go { width: 2rem; text-align: right; white-space: nowrap; }
.prices .go button { background: var(--surface); color: var(--gold-bright); border: 1px solid var(--control); border-radius: 3px; cursor: pointer; padding: 0.1rem 0.3rem; line-height: 1; }
.prices .go .hideout.off { opacity: 0.45; }
.prices .travelled { color: var(--accent); }
</style>
