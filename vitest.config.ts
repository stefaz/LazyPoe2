import { configDefaults, defineConfig, mergeConfig } from "vitest/config";
import viteConfig from "./vite.config.ts";

// Cezar worktrees live below .ai in this checkout. Only test this checkout's sources,
// not sibling branches reached through the local junction.
export default defineConfig(async (env) => mergeConfig(await viteConfig(env), {
  test: {
    include: ["**/*.{test,spec}.{js,mjs,cjs,ts,mts,cts,jsx,tsx}"],
    exclude: [...configDefaults.exclude, "**/.ai/**", "**/private/**"],
  },
}));
