# App Bar

Point: `AppBarEp` · Implementation: `CoreAppBar`

The app bar draws the project identity strip: project name, unsaved `*` marker,
project card with path tooltip, and the close-project control. On macOS it
leaves the leading strip free for native window buttons.

The current implementation is a `UiBuilder` port of the old app bar. The
full-bar drag area starts a native window drag through
`UiViewportCommand::StartDrag`; double-clicking toggles the native maximized
state through `UiViewportCommand::SetMaximized`. On wasm both actions are
no-ops. The project card still owns its own click and close interaction, so an
auto-generated drag id yields to explicitly named child widgets.

Reads: `ProjectDoc`, `ProjectRuntimeView`, `AppShellState`, platform, viewport
maximized state.
Emits: `UiIntent::CloseProject`, `UiViewportCommand::StartDrag`,
`UiViewportCommand::SetMaximized`.
