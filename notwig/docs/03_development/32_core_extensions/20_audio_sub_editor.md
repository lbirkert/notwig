# Audio Sub-Editor

Key: `AudioSubEditorKey<'a>(&'a str)` · Trait: `AudioSubEditor`

Open-ended extension family for audio-editor surfaces supplied by packs. A
sub-editor returns a descriptor for registration and draws into a validated
panel frame using a bounded `AudioSubEditorContext`. Keys are stable strings, so
the host can enumerate all sub-editors and select one for an editor surface.

Extensions own their local view state and return host-owned edits through the
frame effect. They do not access another extension's implementation.
