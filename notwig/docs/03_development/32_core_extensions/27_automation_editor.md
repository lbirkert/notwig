# Automation Editor

Point: `AutomationEditorEp` · Implementation: `CoreAutomationEditor`

The automation editor draws automation lanes and curves for track and device
parameters. It supports selecting a lane, adding/moving/deleting points,
dragging curve segments, and the automation ruler. Drag scratch is owned by the
editor state; committed edits are emitted as intents.

Reads: `ProjectDoc`, `AppShellState`, `AppEditorState`, `AutomationEditorState`.
Emits: automation point and selection intents.
