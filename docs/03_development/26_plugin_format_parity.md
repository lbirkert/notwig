# Plugin Format Parity Scan

`crates/notwig-plugins/tests/plugin_format_parity.rs` is a manual desktop
harness for installed plugins. It runs on macOS, Linux (X11 or Wayland), and
Windows. It finds plugins that exist in more than one hosted
format and checks that the formats behave like the same plugin: same editor
size and content, same parameter response, and the same rendered audio.

Run it directly through Cargo; default `notwig-plugins` features enable CLAP,
VST3, and VST2:

```sh
cargo test -p notwig-plugins --test plugin_format_parity -- --no-audio
```

`scripts/test-plugin-parity.sh` is a convenience wrapper that enables the
formats available on the host OS, sets the platform cache path, and writes a
timestamped report. `cargo test --workspace` does not run it; the harness skips
itself unless `NOTWIG_PLUGIN_PARITY=1` is set.

Related: [`Testing`](05_testing.md), [`Plugin Hosting`](16_plugin_hosting.md),
and [`Crate Reference`](07_crate_reference.md).

## 1. Scan and grouping

The harness calls `PluginHost::scan(&[])`, which walks the platform's normal
plugin locations. Audio Unit and LV2 use their registries; CLAP, VST3, and VST2
use their standard filesystem paths. Descriptors are normalized by display name
and vendor (case-insensitive, punctuation and whitespace removed).

After grouping, each group runs in a fresh child process. Plugin editors are
native code; one bad plugin can panic, segfault, or hang, so a group failure is
contained to that child and the scan continues. The parent kills a worker that
exceeds `--group-timeout-seconds` (default 180) and records it as failed.

The worker records which format and phase it is currently testing. If it dies
or times out during a specific format, the parent retries the group without
that format, so the remaining formats can still be compared. The crashed
format is still reported as an error and its descriptor is kept in the report.

VST3 scanning often reports an empty vendor. If exactly one non-empty vendor
exists for a name, descriptors with the missing vendor merge into that group;
otherwise the empty-vendor descriptors remain a separate group. `--formats`
restricts the scan, and `--filter` matches a substring of name or vendor.

Only groups with at least two installed formats are tested. Within a group the
harness keeps one descriptor per format, preferring the first path/UID after a
stable sort. VST3 instrument detection uses the factory's `PClassInfo2`
subcategories (`Instrument`/`Synth`) instead of assuming every audio module is
an effect. Instruments are skipped unless `--include-instruments` is passed;
even then they must expose stereo audio input/output to enter the audio
comparison. A loaded format must report at least two audio inputs and two
outputs; otherwise it is skipped with a warning rather than failing the other
formats.

## 2. Editor comparison

For each format that advertises an editor, the harness opens a
`notwig_plugins::NativePluginWindow` (which delegates to
`notwig_rack_editor::EditorWindow`). While it pumps the UI for
`--gui-settle-ms`, it also processes a stereo probe signal through the editor's
plugin instance so meters, scopes, and other visualizers reach a live state
before capture. It then records the logical content size and captures the
content view as PNG through `NSBitmapImageRep`.

The first captured format is the reference. For every other format the harness
requires equal logical editor size and equal captured pixel dimensions, then
compares the images. If the direct comparison fails, it searches for a
translation within `--gui-shift-search` pixels. A nonzero shift is always a
failure: if the translated content matches the pixel thresholds it is reported
as "content matches after a shift" so the wrong placement is explicit. An
unshifted comparison passes when either at least
`--gui-exact-match-fraction` of pixels match exactly (default 90%, covering
format-specific labels) or the mean per-channel difference is no larger than
`--gui-mean-tolerance` and the fraction of pixels above
`--gui-pixel-threshold` is no larger than `--gui-max-fraction`.

Captures are intentionally content-view-only so host title bars do not count.
Some GPU- or layer-backed editors may not render into the offscreen bitmap; the
harness reports capture failure rather than pretending the images matched.
`--no-gui` disables this phase. Editor capture uses AppKit on macOS, X11
`GetImage` on Linux, and GDI on Windows. Wayland capture is not implemented, so
the harness defaults to `--no-gui` in Wayland sessions unless
`NOTWIG_PLUGIN_EDITOR_BACKEND=x11` forces XWayland. Headless Linux runs need an
X server (Xvfb) or `--no-gui`.

With `--no-audio`, the harness skips the audio-probe instances entirely and
loads each candidate format only once, for editor capture. This avoids the
double instantiation and warm-up processing that can crash or hang plugins with
audio-side initialization problems.

## 3. Parameter randomization

`--include-instruments` (or the script's `--instruments`) keeps zero-input
instrument formats for GUI-only comparison; they are excluded from the audio
matrix. Each format's `describe_parameters()` output is mapped by normalized parameter
name. Names inside parentheses are ignored, so `Gain (dB)` and `Gain` match.
Only visible, automatable names present in every format are randomized; bypass,
mute, power, enable, and active controls are left at their defaults so the audio
comparison does not collapse to silence by accident.

For each round the harness derives one seed from `--seed`, the group key, and
the round number, then generates the same normalized `[0, 1)` value per shared
name. Each format converts that normalized value through its own `ParamSpec`
(`value_from_norm`), so native-unit formats and normalized VST3/VST2 adapters
receive the value their wrapper expects. Parameters that exist in only some
formats are reported as warnings; the intersection is still compared.

Every round calls `prepare` again before setting parameters so each format
starts from the same reset processing state.

## 4. Audio comparison

The harness generates a deterministic stereo signal (two sine tones plus seeded
noise) and renders `--seconds` worth of audio through each format with
`--sample-rate`/`--block-size` (default 48 kHz, 512 frames). Each format's
reported latency is read after preparation, and outputs are compared after
dropping each side's reported latency samples. The first format is the
reference.

A comparison passes when the RMS difference is within `--audio-tolerance`, the
maximum absolute difference is within `--audio-max-tolerance`, and the reported
latencies match. Passing
`--ignore-latency` tolerates latency differences but still aligns by the
reported values. This matters because CLAP latency is not wired through
`notwig-rack` yet and reports zero; a latent plugin will therefore fail a CLAP
versus VST3/AU/LV2 comparison unless latency differences are ignored.

## 5. Report and artifacts

The JSON report is written atomically after every group, so a later plugin
crash does not discard earlier results. On Linux and Windows, plugin audio and
window hosting use the native CPAL/winit backends. Linux editor windows use X11
or Wayland; GUI capture is X11-only. Each group records:

- descriptor metadata and capabilities per format,
- parameter count, reported latency, and parameter read-back mismatches,
- per-round audio RMS and all comparison metrics,
- editor sizes, capture dimensions, and GUI comparison metrics,
- warnings, errors, and overall `pass`/`fail`/`error`/`skip` status.

If a group worker crashes or times out before writing its own report, the
parent still records the group's scanned descriptors, so the failed formats and
paths are visible without another scan.

By default, screenshots and WAVs are saved only for failed groups, under
`--artifacts/<group>/`. Passing groups keep metrics in JSON only. Use
`--keep-all-artifacts` to retain everything. The script defaults the report to
`target/plugin-parity/run-<timestamp>/report.json`; override it with
`NOTWIG_PLUGIN_PARITY_DIR`, `NOTWIG_PLUGIN_PARITY_REPORT`, or the harness
`--report`/`--artifacts` flags.

The process exits non-zero when any group fails, errors, or when no group
matches. `error` means the group worker crashed or timed out before it could
produce a parity comparison; `fail` means the comparisons themselves failed. A
skip is not a failure: it means fewer than two usable formats or editors
remained after filtering.

## 6. Faster reruns

Plugin discovery is cacheable with `--scan-cache=PATH`. If the cache exists the
harness skips filesystem/registry scanning; if it does not, the harness scans
once and writes the cache for the next run. `--refresh-scan-cache` forces a new
scan. The script uses `~/Library/Caches/notwig/plugin-cache.json` when present,
otherwise `target/plugin-parity/plugin-cache.json`.

Groups are independent child processes, so `--jobs=N` runs several concurrently.
The script defaults to four jobs. `--quick` reduces each group to one audio
round, 0.5 seconds of audio, and a 250 ms GUI settle, and lowers the group
timeout. Use `--jobs=1` when debugging a single plugin or when plugin windows
interfere with each other.

## 7. Current limits

- Each plugin group runs in a child process, but the initial metadata scan still
  runs in the parent. A scanner crash ends the run; the JSON report up to the
  previous group remains.
- Editor capture uses AppKit bitmap rendering on macOS, X11 `GetImage` on
  Linux, and GDI `PrintWindow` on Windows, not a screen-recording API. Plugins
  that draw exclusively through GPU layers may produce blank captures. On
  Linux, overlapping windows can affect a root-window capture; keep the editor
  focused and unobscured. Headless Linux runs need Xvfb or `--no-gui`.
- Grouping is heuristic. Plugins whose display names or vendors differ between
  formats will not be compared automatically; use `--filter` to inspect and
  extend the grouping rule if that becomes common.
- Parameter matching is name-based. Formats that expose completely different
  parameter names still render audio with default state for the unmatched
  controls and report the mismatch as a warning.
