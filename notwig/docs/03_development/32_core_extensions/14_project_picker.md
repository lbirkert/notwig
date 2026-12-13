# Project Picker

Point: `ProjectPickerEp` · Implementation: `CoreProjectPicker`

Modal picker for opening a saved project or choosing a Save As name. It lists
available projects with loading/error/empty states, supports selecting an
existing name, and asks for confirmation before overwriting. The extension owns
its scroll offset and the local name draft; the host drives the request through
`ProjectRuntimeView.project_picker`.

Reads: `ProjectRuntimeView`.
Emits: `OpenProjectNamed`, `SaveProjectAs`, and related project intents.
