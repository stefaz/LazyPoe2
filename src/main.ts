import { createApp } from "vue";
import { invoke } from "@tauri-apps/api/core";
import App from "./App.vue";
import "@fontsource-variable/arimo/wght.css";

/** An unexpected error in this window: logged and shown in the main window (crash.rs). */
function reportCrash(error: unknown) {
  const message = error instanceof Error ? `${error.name}: ${error.message}` : String(error);
  const details = error instanceof Error ? (error.stack ?? "") : "";
  invoke("report_crash", { message, details }).catch(() => {});
}

const app = createApp(App);
app.config.errorHandler = (error) => {
  console.error(error);
  reportCrash(error);
};
window.addEventListener("error", (event) => reportCrash(event.error ?? event.message));
// No browser menu on right click (Back, Reload, Print, Inspect…), except in text fields (copy, paste).
window.addEventListener("contextmenu", (event) => {
  if (!(event.target as HTMLElement).closest("input, textarea, [contenteditable]")) event.preventDefault();
});
// A failed promise is often expected (no network…): only logged.
window.addEventListener("unhandledrejection", (event) => {
  invoke("log_message", { message: `Unhandled: ${String(event.reason)}` }).catch(() => {});
});
// Something the content security policy (tauri.conf.json) kept from loading: only logged.
window.addEventListener("securitypolicyviolation", (event) => {
  invoke("log_message", { message: `Blocked by the CSP (${event.effectiveDirective}): ${event.blockedURI.split("?")[0]}` }).catch(() => {});
});
app.mount("#app");
