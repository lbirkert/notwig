# Platform Support

Notwig targets macOS first, with Linux and Windows using the same workspace
crates and platform adapters. The core document, editing, engine, and plugin
code stay platform-neutral; only audio devices, plugin discovery paths, native
editor windows, app directories, and packaging are platform-specific.

## 1. Support matrix

| Area | macOS | Linux | Windows 11 |
| --- | --- | --- | --- |
| App build/launch | Yes | Yes | Yes |
| Audio | CoreAudio via CPAL | ALSA/PipeWire/JACK via CPAL | WASAPI via CPAL |
| VST3 | Yes | Yes | Yes |
| CLAP | Yes | Yes | Yes |
| VST2 | Yes | Yes | Yes |
| LV2 | Opt-in (`lilv`) | Opt-in (`lilv`) | Not a target yet |
| AU v2 / AU v3 | Yes | — | — |
| Plugin editors | AppKit | X11 or Wayland via `winit` | Win32 via `winit` |
| Editor PNG capture | Yes | X11 only | GDI `PrintWindow` |
| Distribution | App bundle | AppImage | NSIS installer |

Linux editor hosting selects X11 or Wayland at runtime. Set
`EFFEKT_PLUGIN_EDITOR_BACKEND=auto|x11|wayland`, or choose a backend with
`WindowHostOptions`. Wayland passes a `wl_surface` to CLAP and uses the VST3
Wayland platform type. VST3 plugins that require the full `IWaylandFrame`
contract (parent `xdg_surface`/`xdg_toplevel`) and LV2 Wayland UIs are not fully
wired yet; those may still need X11/XWayland. PNG capture is X11-only. On
headless Linux use `xvfb-run` when testing editor windows.

The parity harness runs editor capture on macOS, X11, and Windows. It defaults to
`--no-gui` in Wayland sessions because Wayland capture is not implemented; force
XWayland with `EFFEKT_PLUGIN_EDITOR_BACKEND=x11` if you need GUI comparison.

## 2. Build and run

```sh
cargo run -p notwig-app
```

Default native features enable AU, CLAP, VST2, and VST3. AU is ignored on
non-Apple targets. Enable LV2 explicitly where `lilv` is installed:

```sh
cargo run -p notwig-app --features lv2
```

Linux build dependencies are the usual CPAL/ALSA development packages plus an
X11 runtime. Typical Debian/Ubuntu packages:

```sh
sudo apt-get install build-essential pkg-config libasound2-dev \
  libx11-dev libxkbcommon-dev libwayland-dev
```

Windows 11 builds use the MSVC Rust toolchain and Visual Studio Build Tools with
the Desktop development with C++ workload.

## 3. Plugin discovery

`PluginHost::scan(&[])` uses per-platform defaults:

- VST3: `VST3_PATH`, `~/.vst3`, `/usr/lib/vst3`, `/usr/local/lib/vst3`;
  macOS user/system VST3 folders; Windows `%LOCALAPPDATA%\Programs\Common\VST3`
  and `%CommonProgramFiles%\VST3`.
- CLAP: `CLAP_PATH`, `~/.clap`, `/usr/lib/clap`, `/usr/local/lib/clap`;
  macOS user/system CLAP folders; Windows `%LOCALAPPDATA%\Programs\Common\CLAP`
  and `%CommonProgramFiles%\CLAP`.
- VST2: `VST_PATH`, per-user and system VST/LXVST folders, and the standard
  Windows Steinberg/VST plug-in folders under `%ProgramFiles%`.
- LV2: `LV2_PATH` and the system LV2 path via `lilv`.
- AU/AU3: AudioComponent registry (macOS only).

## 4. Native editor windows

`effekt-editor` owns the outer editor window after a format wrapper opens
the plugin's embedded view.

- macOS uses `NSWindow`/`NSView` through AppKit.
- Linux and Windows use `winit` and pass an X11 window id, a Wayland
  `wl_display`/`wl_surface`, or an `HWND` through
  `effekt_core::WindowHandle`.
- `WindowHost` owns the window-system event loop and backend choice. Create it
  once per process on the main/UI thread.
- Linux `Auto` prefers Wayland when `WAYLAND_DISPLAY` is set, otherwise X11.
  `EFFEKT_PLUGIN_EDITOR_BACKEND` overrides the choice.
- X11 editor capture translates the editor window into root coordinates and
  reads that rectangle through `GetImage`; keep the editor focused/unobscured.
  Wayland capture is not implemented.

X11 and Windows editor hosts support PNG capture for parity tests; Wayland does
not provide a portable readback path.

## 5. App directories

| Data | macOS | Linux | Windows |
| --- | --- | --- | --- |
| Config/logs | `~/Library/Application Support/notwig` | `$XDG_CONFIG_HOME/notwig` or `~/.config/notwig` | `%APPDATA%\notwig` |
| Cache | `~/Library/Caches/notwig` | `$XDG_CACHE_HOME/notwig` or `~/.cache/notwig` | `%LOCALAPPDATA%\notwig` |

The plugin scan cache is disposable and is invalidated by its schema version.

## 6. Cross-platform plugin tests

The parity harness is a normal Cargo test target. Default `notwig-engine`
features enable CLAP, VST3, and VST2:

```sh
cargo test -p notwig-engine --test plugin_format_parity -- --no-audio
cargo test -p notwig-engine --test plugin_format_parity -- --no-audio --no-gui
```

Add formats or filters with the normal feature and harness arguments:

```sh
cargo test -p notwig-engine --test plugin_format_parity \
  --features clap,vst3,vst2,lv2 -- --no-gui --filter=surge
```

`../effekt/scripts/test-plugin-parity.sh` is a convenience wrapper that chooses formats
per host OS, sets the platform cache path, and writes a timestamped report. It
runs on macOS, Linux, and Windows under Git Bash/MSYS/WSL. Windows PowerShell
users can run `../effekt/scripts/test-plugin-parity.ps1` instead. The harness
prints a compact `failed plugins:` list with the reason for each failed group at
the end. On macOS plugin editor windows open as non-activating background
panels that ignore mouse events, so the scan does not steal focus or the cursor.

The fixture editor suite is `cargo test -p notwig-engine --test plugin_editor`
after `scripts/test-plugins.sh` has built and staged the truce fixture. Set
`NOTWIG_PLUGIN_TEST_EDITOR=1` to actually open windows.

## 7. Packaging

Platform packaging assets live under `package/`, with one directory per target:

- `package/linux/` — `AppRun`, desktop entry, and MIME metadata for AppImage.
- `package/macos/` — `Info.plist` and signing entitlements for the app bundle.
- `package/windows/` — icon, version resource, manifest, and NSIS installer.
- `package/web/` — static browser host page and styles.

### 7.1 Linux AppImage

```sh
scripts/build-appimage.sh
```

The script builds `notwig-app --release`, stages an AppDir with the desktop
file and icon, and calls `appimagetool`. Set `APPIMAGETOOL` if it is not on
`PATH`, `NOTWIG_APPIMAGE_OUT` to change the output path, or
`NOTWIG_APPIMAGE_FEATURES=lv2` to include LV2. The resulting AppImage targets
the host architecture (`x86_64` or `aarch64`).

### 7.2 macOS app bundle

```sh
scripts/build-macos-app.sh
```

The script builds `notwig-app --release`, stages `Notwig.app` using
`package/macos/Info.plist`, generates `notwig.icns` from the brand icon, and
optionally signs the bundle when `NOTWIG_CODESIGN_IDENTITY` is set. Set
`NOTWIG_APP_OUT` to change the output path or `NOTWIG_APP_FEATURES=lv2` to
include LV2.

### 7.3 Windows installer

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-windows-installer.ps1
```

The script builds `notwig-app --release`, then compiles
`package/windows/notwig.nsi` with NSIS (`makensis`). Set `NOTWIG_MAKENSIS`, or
`NOTWIG_INSTALLER_OUT` to change the output path, or
`NOTWIG_APP_FEATURES=lv2` to include LV2. The installer registers the
`notwig.exe` executable, Start menu and desktop shortcuts, and the `.notwig`
project file association.

## 8. Self-hosted validation

For the Ubuntu and Windows 11 Proxmox VMs, validate at least:

```sh
cargo check --workspace --all-targets
cargo test --workspace
cargo test -p notwig-engine --test plugin_format_parity -- --no-audio
```

On Linux, run the editor/parity GUI path under `xvfb-run`. On Windows, run from a desktop session so winit can create windows and GDI can capture them.
