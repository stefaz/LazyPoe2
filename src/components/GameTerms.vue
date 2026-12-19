<script setup lang="ts">
import { gameTermParts } from "../item/game-terms";
import { t } from "../i18n";
defineProps<{ text: string }>();
</script>
<template>
  <template v-for="(part, index) in gameTermParts(text)" :key="index">
    <span v-if="part.definition" class="game-term" tabindex="0" :title="t(part.definition)" :aria-label="`${part.text}: ${t(part.definition)}`">{{ part.text }}</span>
    <template v-else>{{ part.text }}</template>
  </template>
</template>
<style scoped>
.game-term { text-decoration: underline; text-decoration-color: currentColor; text-underline-offset: 3px; cursor: help; }
.game-term:focus-visible { outline: 1px solid var(--gold); outline-offset: 2px; border-radius: 2px; }
</style>
