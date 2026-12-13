# Recovery

Point: `RecoveryEp` · Implementation: `CoreRecovery`

Draws the crash-recovery dialog. When the host reports recovery candidates, it
lists recovered projects and offers restore or discard actions. The window is
part of the modal `WindowsEp` stack but remains replaceable independently.

Reads: `ProjectRuntimeView.recovery`.
Emits: recovery intents.
