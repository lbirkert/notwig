//! Help-window shortcut labels.

use crate::shell::commands::{ShortcutCommand, Shortcuts};

pub(super) fn binding_label(shortcuts: &Shortcuts, command: ShortcutCommand) -> String {
    let bindings = shortcuts.bindings(command);
    if bindings.is_empty() {
        "Unassigned".to_owned()
    } else {
        bindings
            .iter()
            .map(|chord| chord.label())
            .collect::<Vec<_>>()
            .join(" / ")
    }
}
