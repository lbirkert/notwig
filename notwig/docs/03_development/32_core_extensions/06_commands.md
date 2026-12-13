# Commands

Key: `CommandKey<'a>(&'a str)` · Built-in catalog: `shell/commands/catalog.rs`

Commands are the shared action vocabulary used by the top bar, help window,
settings shortcut page, command palette, and extension packs. Each command has
an id, label, category, description, and default key bindings. Extension
commands are discovered through `CommandKey` and dispatched by id.

The built-in catalog defines transport, file, project, track, clip, selection,
editor, mixer, and window actions. `ShortcutCommand::from_id` resolves built-in
ids; extension commands are emitted as `UiIntent::RunExtensionCommand`.

The command system owns command descriptors and shortcut assignments in
`AppCommandState`. It does not execute document edits itself: dispatch produces
intents that the host applies.
