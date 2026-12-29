# Changelog

## 2026-12-27 — Upstream 0.27.0

| | |
|---|---|
| APK | `vectorcraft-0.27.0-arm64-v8a-20261227.apk` — sha256 `47f3f19141d52cd73a4fa751d2b9cdf116146b88c4775b47c04885309e77abb8` (145.3 MiB, built 2026-12-27, locally signed) |
| Upstream pin | `afcec8a0331eda50a9f2fd5063b6bf8b846bb099` — tag `v0.27.0` |
| Package | `ai.storyteller.vectorcraft` — versionName `0.27.0`, versionCode `16784128`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |
| ELF page alignment | `0x4000` (16 KB) — Android 16 compatible |

### Changed
- Re-pinned to upstream `0.27.0` (`afcec8a0331eda50a9f2fd5063b6bf8b846bb099`). Regenerated
  `patches/0001-vectorcraft-android-port.patch`: the same two upstream files (`Cargo.toml` and
  `Cargo.lock`), now pointing `winit`/`rfd` at `vendor/` and adding `vectorcraft-android`
  `0.27.0` to the lockfile. Verified to apply cleanly against a pristine `git archive` of the pin.
- No shell source changes: both critical fixes are preserved and match the `0.27.0` desktop/web
  APIs (`embed::install` in `app_creator`, `embed::before_input(ctx, |out| self.inner.frame_input(out))`
  at the end of `raw_input_hook`).
- `crates/cut/` (`Cargo.toml`, `src/device.rs`): dropped Android from the `nusb` target lists.
  `nusb` 0.2.9 has no Android backend (`nusb::list_devices` is cfg'd out for Android), so the crate
  did not compile for `aarch64-linux-android`. Android now takes the crate's existing "no USB
  support" path (`vectorcraft_cut::device::USB == false`); serial, network and file cut ports are
  unaffected.

## 2026-12-05 — Command catalog installed (tool icons and command labels)

| | |
|---|---|
| APK | `vectorcraft-0.25.1-arm64-v8a-20261205.apk` — sha256 `d6ce7503f43e671fd4eec89ba8487b7ccdfed87c34ffa26741eecfead8ab034d` (built 2026-12-05, locally signed) |
| Upstream pin | `89be1ce0f3f7` — tag `v0.25.1` (unchanged) |
| Package | `ai.storyteller.vectorcraft` — versionName `0.25.1`, versionCode `16783617`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |
| ELF page alignment | `0x4000` (16 KB) — Android 16 compatible |

### Fixed
- **Every tool-rail button painted the "more" ellipsis, and command rows showed raw ids.**
  The desktop and browser shells call `craft::ui::shell::embed::before_input(ctx, |out|
  app.frame_input(out))` immediately after their own input hook. That call is what pushes the
  frame's `FrameInput` — including the `AppCatalog` that gives every command its label and its
  icon — into the craft-ui runtime, where `commands::set_input` is the only thing that assigns
  `board.app`. The Android shell called `inner.raw_input` and stopped there, so the runtime
  stayed on its defaults. The `tool:*` commands still ran (a rail flyout row goes through
  `RailEvent::Select`, not the command board), but they resolved from their bare id: the
  flyout listed `tool:lasso`, `tool:enclosingLasso`, … and every rail button fell back to
  `IconId::new("more")`. The shell now makes the same call after its own hook.
- Verified on the tablet: the rail shows each tool's icon, the app menu bar (File … Help) is
  restored, and the flyout reads "Direct Selection Tool (A)" / "Group Selection Tool".

## 2026-12-04 — Touch input fix (same upstream 0.25.1)

| | |
|---|---|
| APK | `vectorcraft-0.25.1-arm64-v8a-20261204.apk` — sha256 `f03464c03d59817d235157576cd4b26ba4640f42c07968159bd3353eb6daefdb` (built 2026-12-04, locally signed) |
| Upstream pin | `89be1ce0f3f7` — tag `v0.25.1` (unchanged) |
| Package | `ai.storyteller.vectorcraft` — versionName `0.25.1`, versionCode `16783617`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |
| ELF page alignment | `0x4000` (16 KB) — Android 16 compatible |

### Fixed
- **The interface ignored every tap.** VectorCraft hosts the craft-ui runtime through
  `craft::ui::shell::embed`, and the desktop shell calls `embed::install` once in its
  `app_creator` before the app feeds the runtime from `raw_input_hook`/`ui`. The Android shell
  built `VectorcraftApp` but never installed the runtime, so the window painted from default
  state and every click fired a command nothing handled. The shell now installs it, with the
  app's own `app_id` and the same `ShellInfo`/`SystemWindows` pair the sibling ports use.
- The same fix, verified by hand on the tablet in PdfCraft (menu, file picker, folder chips), is
  in `pdfcraft-android` v2026.12.04.

## 2026-12-02 — Upstream 0.25.1

| | |
|---|---|
| APK | `vectorcraft-0.25.1-arm64-v8a-20261202.apk` — sha256 `d4f9787924a544f5fa034f28f096db241bab009f7db8ebd148061224bad59fde` (built 2026-12-02, locally signed) |
| Upstream pin | `89be1ce0f3f7` — tag `v0.25.1` |
| Package | `ai.storyteller.vectorcraft` — versionName `0.25.1`, versionCode `16783617`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |
| ELF page alignment | `0x4000` (16 KB) — Android 16 compatible |

### Changed
- Re-ported to upstream `0.25.1`. File dialogs now go through `craft::host::Files`: the port
  supplies `src/files.rs` over its in-app egui picker (listings, readable-root probing and
  "Show all files" kept), because `rfd` has no Android backend. The system clipboard carries
  plain text through `craft::platform::clipboard::ClipboardBackend`. Share intents, text
  input/IME, mouse buttons and the vendored `winit`/`rfd` trees are unchanged.

## 2026-11-28 — Rebuilt and republished (physical-mouse right-click round)

| | |
|---|---|
| APK | `vectorcraft-0.24.1-arm64-v8a-20261128.apk` — sha256 `10dddbd70427386e4455150383c12807dd7fcfcc6bb11917e1ac973d4ccfe713` (built 2026-11-28, locally signed) |
| Upstream pin | `68b68a30acad9b3d8a72802b35f43b82e2bd7d3a` (upstream `0.18.0`) — was `2ac3ba2` (`0.9.0`) |
| Package | `ai.storyteller.vectorcraft` — versionName `0.24.1`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |
| ELF page alignment | `0x4000` (16 KB) — Android 16 compatible |

### Changed
- Rebuilt and republished so the current binary is easy to identify by date. No upstream
  version change and no port source change: this APK is byte-identical to the previous build
  and carries the same code, including the physical-mouse fix (an external mouse's right
  button is a real secondary click; long-press-to-menu no longer applies to a mouse).

## 2026-11-18 — Physical mouse: real secondary click

| | |
|---|---|
| APK | `vectorcraft-0.24.1-arm64-v8a-20261118.apk` — sha256 `10dddbd70427386e4455150383c12807dd7fcfcc6bb11917e1ac973d4ccfe713` |
| Package | `ai.storyteller.vectorcraft` — versionName `0.24.1`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |

### Changed
- Shared `vendor/winit` fix: a physical mouse's right button is a real secondary click, and
  long-press-to-context-menu no longer applies to a mouse. Finger input is unchanged.
- Same upstream version and pin as 2026-11-12 (`f4922aa7`, v0.24.1); no upstream update this round.
- Port patch unchanged (still only `Cargo.toml` + `Cargo.lock`, winit → `vendor/winit`) and applied cleanly.

## 2026-11-12 — Upstream v0.24.1

| | |
|---|---|
| APK | `vectorcraft-0.24.1-arm64-v8a-20261112.apk` — sha256 `2669cfde9f4987b2fc0a6167dd9a9d6b41e72820644863ce2f7a06c6cc84093f` |
| Package | `ai.storyteller.vectorcraft` — versionName `0.24.1`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |

### Changed
- Updated port to upstream v0.24.1 (pin `f4922aa7`).
- Port patch applied cleanly; only `Cargo.lock` + `Cargo.toml` (winit → `vendor/winit`) tracked changes.

## 2026-11-09 — Upstream v0.23.0

| | |
|---|---|
| APK | `vectorcraft-0.23.0-arm64-v8a-20261109.apk` — sha256 `934c05e61c1f31d222486403ed41fb62f85bcee9cc9a4d88cb29da46e68b3e05` |
| Package | `ai.storyteller.vectorcraft` — versionName `0.23.0`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |

### Changed
- Updated port to upstream v0.23.0 (pin `5d0e892e`).
- Port patch applied cleanly; only `Cargo.lock` + `Cargo.toml` (winit → `vendor/winit`) tracked changes.

## 2026-11-07 — Upstream v0.22.0

| | |
|---|---|
| APK | `vectorcraft-0.22.0-arm64-v8a-20261107.apk` — sha256 `92e690e2333ec536d8c54e2bd050e353ce5b6b0c5db924b3b491d7f9eb4e1ea3` |
| Package | `ai.storyteller.vectorcraft` — versionName `0.22.0`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |

### Changed
- Updated port to upstream v0.22.0 (pin `654749c1`).


## 2026-11-04 — Upstream v0.21.0

| | |
|---|---|
| APK | `vectorcraft-0.21.0-arm64-v8a-20261104.apk` — sha256 `5efd4e34b0d1f24daac8517eab8553231a05eca4278b2acbc7d77fc6ba5e801c` |
| Package | `ai.storyteller.vectorcraft` — versionName `0.21.0`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |

### Changed
- Updated port to upstream v0.21.0 (pin `11862f61`).

## 2026-10-30 — The system clipboard (text)

| | |
|---|---|
| APK | `vectorcraft-0.18.0-arm64-v8a-20261030.apk` — sha256 in `SHA256SUMS.txt` beside the build |
| Package | `ai.storyteller.vectorcraft` — versionName `0.18.0`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |

### Changed
- **The system clipboard works for text (`src/clipboard.rs`).** Ctrl+C/X/V now produce
  `Event::Copy`/`Cut`/`Paste` (the Android backend never reports modifiers, so `egui-winit` never
  did), Paste reads `ClipboardManager` through JNI, and `OutputCommand::CopyText` is written back
  with `ClipData.newPlainText`.
- **`Services::clipboard_read` and `Services::system_clipboard` are wired**, the latter as a
  text-only `SystemClipboard`: the TEXT flavour is written and read, Paste's enablement answers for
  text, and a copy with no text flavour (a shape, with Copy as SVG off) writes nothing and is not an
  error. SVG/PDF/PNG copies still live only on VectorCraft's own clipboard.

## Unreleased — re-pinned to upstream 0.18.0, Android 16 (16 KB page size)

| | |
|---|---|
| Upstream pin | `68b68a30acad9b3d8a72802b35f43b82e2bd7d3a` (upstream `0.18.0`) — was `2ac3ba2` (`0.9.0`) |
| Package | `ai.storyteller.vectorcraft` — versionName `0.18.0`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |
| ELF page alignment | `0x4000` (16 KB) — Android 16 compatible |

### Changed
- **The upstream pin moved from 0.9.0 to 0.18.0.** Still no upstream file is changed; the whole
  port is the shell crate.
- **Android 16 page-size compatibility.** The native library is linked with
  `-Wl,-z,max-page-size=16384`, so every `LOAD` segment is 16 KB aligned.

### Fixed
- **`FilePick::filters` changed shape upstream** — from borrowed `&[(&str, &[&str])]` to an owned
  `Vec<FileFilter>`. The picker reads both shapes now.
- **`SheetApp::raw_input_hook` takes the context** upstream; the shell forwards it.


## v0.1.1 — 2026-10-13 (scrolling, modifiers, fonts, picker wording)

| | |
|---|---|
| APK | `vectorcraft-0.9.0-arm64-v8a-20261013.apk` (29.6 MB) — supersedes the v0.1.0 asset, same signing key |
| sha256 | `c7848549067eb1192e7935f45cdbf91490f3366ccfdd73c5d44ce1236f219aa6` |
| Built from | upstream `storytold/vectorcraft` @ `2ac3ba2b866ad9d34b2252dd8024f73e34f4b2b8` + this repository at the commit that released it |
| Package | `ai.storyteller.vectorcraft` — versionName `0.9.0`, versionCode `16779520`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |

### Changed
- **Modifier keys work.** `src/modifiers.rs` is now part of this port: the shell tracks Ctrl/Shift/Alt
  from the key events the platform does send (winit's Android backend never emits `ModifiersChanged`,
  which is the only source egui reads) and re-injects the state onto every key and pointer event, once
  per frame. Ctrl+A, Ctrl+S, Ctrl+Z and Shift-click work; this closes the gap v0.1.0 was published
  with.

### Notes
The build was made from exactly the source in this repository (upstream pin + the patch + the port
crate) and signed with the same local test key as v0.1.0, so it installs over it.


## v0.1.0 — first published port (VectorCraft 0.9.0)

| | |
|---|---|
| APK | `vectorcraft-0.9.0-arm64-v8a-fonts.apk` (29.6 MB) |
| sha256 | `f4fa64a2506e1fe8f61c4714c9756527020020790cb15f47fa1bc3e7ed2e9438` |
| Built from | upstream `storytold/vectorcraft` @ `2ac3ba2b866ad9d34b2252dd8024f73e34f4b2b8` + `apps/vectorcraft-android/` |
| Package | `ai.storyteller.vectorcraft` — versionName `0.9.0`, minSdk 26, targetSdk 35 |
| ABI | `arm64-v8a` only |
| Signature | throwaway local test key, not an official key |

### In this release
- Android shell crate: NativeActivity entry point, `Services` implementation, file logger, single
  window, quit that really quits (the stale-close problem described in the notes).
- In-app file picker via `Services::start_pick`, with cached listings, readable-root probing, "Show all
  files" and hidden-file count.
- Platform fonts from `/system/fonts` and VectorCraft's own **USB-visible** *Fonts* folder, via
  `set_platform_font_files` / `set_app_font_dir`.
- The desktop title bar is not drawn on Android (`custom_titlebar` off, and the `system_title_bar`
  preference pinned off so the brand mark survives).
- Launcher icon, label, storage permissions, edge-to-edge theme variant.


### Known issues
See *Known gaps* in the [README](README.md) and [`docs/PORT-NOTES.md`](docs/PORT-NOTES.md).
