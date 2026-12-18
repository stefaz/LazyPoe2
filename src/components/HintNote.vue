<script setup lang="ts">
// An explanation in full the first few times, then a "?" with the same text as its tooltip.
// The slot (a line that always stays, such as the data source) follows it either way.
import { ref, watch } from "vue";
import { hintFull } from "../hints";

const props = defineProps<{
  id: string;
  text: string;
  /** What it is shown for (the item): counted once each. */
  subject?: unknown;
}>();

const full = ref(true);
watch(() => props.subject, () => (full.value = hintFull(props.id)), { immediate: true });
</script>

<template>
  <span class="hint-note" :class="{ full }">
    <template v-if="full">{{ text }}</template>
    <span v-else class="hint-chip" :title="text" :aria-label="text">?</span>
    <template v-if="$slots.default">{{ " " }}<slot /></template>
  </span>
</template>

<style scoped>
.hint-chip {
  display: inline-flex; align-items: center; justify-content: center;
  width: 1.25em; height: 1.25em; border-radius: 50%; vertical-align: middle;
  border: 1px solid var(--control); color: var(--text-3); font-weight: 600; line-height: 1;
  cursor: help;
}
.hint-chip:hover { color: var(--text); border-color: var(--text-3); }
</style>
