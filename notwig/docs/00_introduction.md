# Introduction

Notwig is an open-source digital audio workstation for arranging, editing, and
mixing MIDI and audio. It is intentionally small: a focused set of features
designed to be learned quickly, extended safely, and kept correct in real time.

Notwig runs on macOS, Linux, and Windows, and also builds for the browser with a
reduced feature set. Linux plugin editors use X11 or Wayland; Wayland support
still depends on the plugin format/plugin, and editor capture is X11-only. It is not a Bitwig clone, a drop-in replacement, or a
feature-parity project. Bitwig is a reference for interaction and workflow
ideas.

## Current scope

Notwig can:

- create, save, and reopen directory-based project bundles;
- import WAV, AIFF, MP3, FLAC, and OGG audio, then arrange audio and MIDI clips;
- edit audio clip events, MIDI notes, and time selections;
- host stock Tool, EQ, and Chain devices plus VST3, VST2, CLAP, LV2, and AU
  plugins and WASM/native extension devices;
- mix tracks with volume, pan, mute, and solo, with latency compensation;
- record and monitor linear audio from per-track inputs;
- loop playback and render an offline mixdown to several audio formats.

Notwig cannot record MIDI, use automation write/touch/latch modes or automation
clips, warp audio, or use take lanes or comping yet. Automation read playback and
input monitoring are implemented. The [Roadmap](03_development/06_roadmap.md)
records the exact status of every feature.

## Documentation paths

This book has three audiences. Read the path that matches what you want to do.

### Using Notwig

Start with [Getting Started](01_users/00_getting_started.md). The user guide
covers the workspace, projects, tracks and mixing, the arranger, audio and MIDI
editing, devices, rendering, and settings. It explains what the application
does without assuming knowledge of the Rust code.

### Building an extension

Start with the [Extension Overview](02_extensions/00_overview.md) and the
[Quickstart](02_extensions/01_quickstart.md). Extensions are Rust crates
written against `notwig-ext-api` and built as WebAssembly modules or native
shared libraries. They add devices and their DSP, device panels, commands,
audio sub-editors, and bottom panels. The guide covers the package format,
device and panel APIs, async typed interfaces, host limits, testing, and
distribution.

### Developing Notwig

Start with [Architecture](03_development/00_architecture.md), then the
[Extension System](03_development/19_extension_system.md),
[Task Runtime](03_development/30_task_runtime.md),
[Audio Processing](03_development/02_audio_processing.md), and
[Plugins](03_development/16_plugins.md) pages. The development section is a
small set of core system references: layering, extension registration and
calls, real-time audio, plugin/extension hosting, logging, and the roadmap.
These pages are the design contract for the codebase; when a design changes,
update the page that describes it.

## Documentation rules

- Keep pages task-focused. A user page explains how to use a feature; a
  development page explains why the code is shaped the way it is.
- Prefer concrete behavior over aspiration. Mark planned work as planned.
- Update the relevant page in the same change that alters behavior, a public
  API, or a boundary between crates.
- Keep links relative to the current page and register new pages in
  [`SUMMARY.md`](SUMMARY.md).
