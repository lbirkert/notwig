# Extension Bottom Panel

Point: `ExtensionBottomPanelEp` · Implementation: `CoreExtensionBottomPanel`

The fixed-height bottom area shown when an extension opens a panel. It draws the
"Extension Panel" header with a Close button and embeds the selected panel's
guest UI through the guest leaf prefix. Panel selection is stored in
`AppShellState.extension_bottom_panel`.

Reads: `AppShellState`.
Mutates: closes the active extension panel.
