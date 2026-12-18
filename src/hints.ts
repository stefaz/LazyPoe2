// Explanations the user reads again and again (how "my gear" works, what the values are): shown
// in full the first few times, then behind a "?" whose tooltip keeps the same text.

/** Times an explanation is shown in full (the overlay and the main window both count). */
const FULL_TIMES = 5;
const KEY = "lazypoe2.hintsShown";
/** The open/closed "can roll" lists, by group ("prefix", "suffix"), kept between items. */
const COLLAPSED_KEY = "lazypoe2.collapsedLists";

function read<T>(key: string, fallback: T): T {
  try {
    return (JSON.parse(localStorage.getItem(key) ?? "null") as T) ?? fallback;
  } catch {
    return fallback;
  }
}
function write(key: string, value: unknown) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // No storage (tests, a locked profile): the explanations just stay in full.
  }
}

/** Whether to show this explanation in full this time (and counts it). */
export function hintFull(id: string): boolean {
  const shown = read<Record<string, number>>(KEY, {});
  const n = shown[id] ?? 0;
  if (n >= FULL_TIMES) return false;
  write(KEY, { ...shown, [id]: n + 1 });
  return true;
}

/** Every explanation in full again (Options → Overlay). */
export function resetHints() {
  write(KEY, {});
}

export const collapsedLists = () => new Set(read<string[]>(COLLAPSED_KEY, []));
export function setCollapsedLists(keys: Set<string>) {
  write(COLLAPSED_KEY, [...keys]);
}
