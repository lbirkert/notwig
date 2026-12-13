# App Shell

Point: `AppEp` · Implementation: `CoreApp`

`CoreApp` is the root extension. It receives the host `UiBuilder` and draws the
whole window in the legacy shell order:

1. app bar and top bar;
2. body row with the fixed 250 px sidebar, arranger, optional editor panel, and
   optional extension bottom panel;
3. status bar;
4. command palette, modal windows, and the F1 debug overlay.

It prepares the frame (input snapshot, shortcut dispatch, drag preview) before
drawing, then publishes the resulting UI slices back to the shared store. All
other panes are resolved through their extension points; the app shell does not
call `Core*` implementations directly.

Layout constants live in `app/layout.rs` and mirror the pre-migration app:
28 px app bar, 34 px top bar, 40 px status bar, 200 px audio/MIDI/automation
editor, 240 px device editor, 300 px extension panel.

Depends on: every shell and editor extension point, shared state, command and
shortcut handling. Owns no persistent UI state of its own.
