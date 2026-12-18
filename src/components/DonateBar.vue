<script setup lang="ts">
// "Support LazyPoe2" bar, fixed at the bottom of the main window; hidden for donors.
import { ref } from "vue";
import { openUrl } from "../open";
import { DONATE_URL } from "../links";
import { t } from "../i18n";

defineEmits<{ enterCode: [] }>();

const open = ref(false);
</script>

<template>
  <footer class="donate-bar">
    <div v-if="open" class="panel">
      <h3><span class="heart">♥</span> {{ t("Support LazyPoe2") }}</h3>
      <p>
        {{ t("LazyPoe2 is free. If it helps you, a small donation of any amount keeps it going, and removes this bar for good:") }}
      </p>
      <ol>
        <li>{{ t("Donate with PayPal (any amount).") }}</li>
        <li>{{ t("You'll receive a personal code by e-mail, at the address of your PayPal account.") }}</li>
        <li>{{ t('Click "I have a code" and enter that e-mail and the code.') }}</li>
      </ol>
      <p>{{ t("Thank you!") }} <span class="heart">♥</span></p>
      <div class="buttons">
        <button class="primary" @click="openUrl(DONATE_URL)"><span class="heart white">♥</span> {{ t("Donate") }}</button>
        <button @click="open = false; $emit('enterCode')">{{ t("I have a code") }}</button>
        <button @click="open = false">{{ t("Close") }}</button>
      </div>
    </div>
    <button class="support" @click="open = !open">
      <svg viewBox="0 0 24 24" class="heart-icon" aria-hidden="true">
        <path d="M12 21s-7.5-4.6-9.6-9.2C.9 8.4 2.9 4.5 6.7 4.5c2.2 0 3.6 1.2 5.3 3.1 1.7-1.9 3.1-3.1 5.3-3.1 3.8 0 5.8 3.9 4.3 7.3C19.5 16.4 12 21 12 21Z" />
      </svg>
      {{ t("Support LazyPoe2") }}
    </button>
  </footer>
</template>

<style scoped>
.donate-bar { flex: none; padding: 0.5rem 1.5rem 0.7rem; border-top: 1px solid var(--line); background: var(--bg); }
.support {
  display: flex; align-items: center; gap: 0.6rem; width: 100%; padding: 0.55rem 0.8rem;
  background: var(--surface); color: var(--text); border: 1px solid var(--line); border-radius: 6px; cursor: pointer; text-align: left;
}
.support:hover { border-color: var(--control); background: var(--surface); }
.heart-icon { width: 1.25rem; height: 1.25rem; fill: #ff6e8c; flex: none; }
.panel { margin-bottom: 0.5rem; padding: 0.7rem 0.9rem; border: 1px solid var(--line); border-radius: 6px; background: var(--surface-sunken); color: var(--text-2); }
.panel h3 { margin: 0 0 0.4rem; color: var(--text); font-size: var(--fs-lg); }
.panel p, .panel ol { margin: 0 0 0.4rem; font-size: var(--fs-sm); }
.panel ol { padding-left: 1.3rem; }
.heart { color: #ff6e8c; }
.heart.white { color: #fff; }
.buttons { display: flex; gap: 0.5rem; margin-top: 0.5rem; }
.buttons button {
  flex: 1; padding: 0.4rem 0.6rem; background: var(--surface-raised); color: var(--text); border: 1px solid var(--control); border-radius: 4px; cursor: pointer;
}
.buttons button:hover { border-color: var(--control); }
.buttons button.primary { background: #ff6e8c; border-color: #ff6e8c; color: #fff; font-weight: 600; }
.buttons button.primary:hover { background: #ff8aa2; }
</style>
