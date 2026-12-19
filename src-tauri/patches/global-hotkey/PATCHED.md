# global-hotkey 0.8.0, patched for LazyPoe2

Copy of [global-hotkey](https://github.com/tauri-apps/global-hotkey) 0.8.0 (Apache-2.0 OR MIT),
used by tauri-plugin-global-shortcut, through `[patch.crates-io]` in `src-tauri/Cargo.toml`.

One change, in `src/platform_impl/x11/mod.rs` (`unregister_hotkey`): the connection is flushed
after the keys are ungrabbed. The library left the XUngrabKey requests in x11rb's write buffer,
so on Linux a shortcut it "unregistered" stayed grabbed until its next grab, which flushed them:
after the overlay closed, Escape never reached the game. Still so in 0.11.0.

Test: `xvfb-run -a cargo test a_freed_shortcut -- --ignored` (src-tauri/src/x11.rs).
Drop this copy once the library flushes there itself.
