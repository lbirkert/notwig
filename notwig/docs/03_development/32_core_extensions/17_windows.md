# Windows

Point: `WindowsEp` · Implementation: `CoreWindows`

`CoreWindows` is the modal window compositor. It draws, in order:

1. recovery;
2. device browser;
3. notifications;
4. help;
5. DSP load;
6. render;
7. settings;
8. project picker.

Each child is resolved through its own extension point, so packs can replace or
decorate individual dialogs without replacing the compositor. The app shell
draws `WindowsEp` last so windows sit above the workspace.

Depends on: all window and dialog extension points.
