# Publishing a release (author's checklist)

Private files, never committed (in `.gitignore`):

- `%USERPROFILE%\.tauri\lazypoe2-updater.key`: signs the installers. **Back it up**: without it, installed copies can't be updated any more.
- `src-tauri\supporter.key`: the donor code key. **Back it up** too: a new key would invalidate every code already sent.

Steps:

1. Bump the version in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `package.json`.
2. Update `CHANGELOG.md` and `RELEASE-NOTES.md` (the notes are shown in the app's update banner).
3. Run `scripts\release.ps1`: refreshes the mod data, runs the tests, builds and signs the installer, and writes `latest.json`.
4. On GitHub, create a release with the tag `vX.Y.Z`, the notes from `RELEASE-NOTES.md`, and upload the two files from `src-tauri\target\release\bundle\nsis`: `LazyPoe2_X.Y.Z_x64-setup.exe` and `latest.json`.

Installed copies check `https://github.com/andyanthoine/LazyPoe2/releases/latest/download/latest.json` once a day.

Donor codes are generated with a private tool of the author, which is not part of this repository.
