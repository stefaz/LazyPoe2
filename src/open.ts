// Opens a web page in the user's browser, through the backend (external.rs): on Linux it runs
// the launcher with the desktop's environment, not LazyPoe2's (AppImage libraries, GDK_BACKEND).

import { invoke } from "@tauri-apps/api/core";

export const openUrl = (url: string): Promise<void> => invoke("open_url", { url });
