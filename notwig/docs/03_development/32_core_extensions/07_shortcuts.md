# Shortcuts

Dispatcher: `shortcuts.rs` · Bindings: `shell/commands/{catalog,bindings,chord}.rs`

Shortcut handling consumes the `UiInput` snapshot from `UiBuilder`; it never
reads egui state directly. A `KeyChord` combines a key with the platform
modifiers, and `Shortcuts` stores all bindings per command, including multiple
bindings and extension command ids.

Dispatch runs once per frame after input preparation. It handles clipboard,
transport, save/open, settings, loop, undo/redo, track and clip creation,
selection/join/group, duplicate/delete, zoom, import, render, editor toggles,
cancel, quit, and extension commands. Text-focused editors suppress editing
shortcuts where the old app did.

The shortcut editor is part of the Settings window: capture a chord, add or
remove bindings, filter commands, and reset defaults.
