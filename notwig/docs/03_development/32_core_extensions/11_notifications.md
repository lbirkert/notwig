# Notifications

Point: `NotificationsEp` · Implementation: `CoreNotifications`

Draws the notifications modal. It lists queued messages or an empty-state label
and provides a Clear action. Closing the window hides it; notifications remain
owned by `AppShellState` so the host can add them from any subsystem.

Reads: `AppShellState.notifications`, visibility flag.
Emits: `UiIntent::ClearNotifications`.
