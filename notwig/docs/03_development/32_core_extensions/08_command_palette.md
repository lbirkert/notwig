# Command Palette

Point: `CommandPaletteEp` · Implementation: `CoreCommandPalette`

The command palette is a centered overlay opened by the palette shortcut. It
lists enabled built-in and extension commands, filters by label/category/id,
shows the active binding labels, and supports keyboard up/down/enter plus mouse
activation. Escape closes it.

The palette view keeps its query, selection, scroll offset, and focus request in
its own state. Running a built-in command stores a pending `ShortcutCommand`;
running an extension command emits `UiIntent::RunExtensionCommand`.

Depends on: command catalog, shortcuts, document/selection context, transport,
and DSP analysis state for command enablement.
