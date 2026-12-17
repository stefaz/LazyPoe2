// The system LazyPoe2 runs on, for the few texts and options that differ (Windows' OCR or
// Tesseract, Windows or the desktop session, mouse button shortcuts…).

/** Running on Linux (WebKitGTK); otherwise Windows (WebView2). */
export const isLinux = /Linux/.test(navigator.userAgent) && !/Android/.test(navigator.userAgent);
