# effekt-editor

Native plugin editor-window hosting for Effekt.

The crate is format-agnostic. Callers load an `effekt_core::Plugin<f32>`
through any format wrapper, then hand it to `EditorWindow::open` with a
`WindowHost`, title, sample rate, and maximum block size. The window:

- activates the plugin with a stereo layout,
- embeds the plugin's `PluginEditor` view,
- pumps the editor idle callback; fixed-size editors are locked once and
  resizable editors follow debounced size changes,
- maps raw parameter ids to plugin indices in both directions,
- saves and restores state blobs,
- exposes Space-key transport toggles, and
- captures the content view as PNG for diagnostics and parity tests.

macOS windows use AppKit. Linux and Windows use `winit`; Linux passes X11
window ids or Wayland surfaces and Windows passes `HWND`. Linux backend selection
is `Auto`, `X11`, or `Wayland`, with `EFFEKT_PLUGIN_EDITOR_BACKEND` as an
environment override. PNG capture is implemented for AppKit, X11, and Win32;
Wayland capture is not available because the protocol does not expose another
client's buffers.

`WindowHost` owns the event loop. Create one per process on the main/UI thread,
pass it to each `EditorWindow::open`, and call `WindowHost::pump()` each frame.
Set `WindowHostOptions::background` to `true` for unattended/background windows:
on macOS they open as non-activating panels that ignore mouse events, stay out
of the Dock, and never activate the app or steal keyboard focus.

```rust
let mut host = WindowHost::new()?;
let mut window = EditorWindow::open(&host, plugin, "Plugin", 48_000.0, 512)?;
while window.is_open() {
    window.pump();
    host.pump();
    std::thread::sleep(std::time::Duration::from_millis(16));
}
# Ok::<(), effekt_core::Error>(())
```

Other targets compile a stub whose `open` returns an error.

This crate is re-exported by the `effekt` umbrella crate behind its
`editor` feature. A host application keeps its engine-process policy,
descriptor types, and monitor plumbing outside this crate; this crate only owns
the native window and editor lifecycle.
