# Help

Point: `HelpEp` · Implementation: `CoreHelp`

The help window documents the active command catalog and its shortcut bindings.
It groups commands by category, shows bindings in an accent monospace column, and
follows the command list with the mouse and workflow reference. The window owns
its scroll offset.

Reads: `AppCommandState` (catalog and bindings).
