# Bottom Panel API

Status: implemented. Extensions can contribute arbitrary editor bottom panels
through the single `EP_NOTWIG_BOTTOM_PANEL` / `notwig.bottom_panel` extension
point. The shell keeps at most one bottom panel open at a time.

## Registration

Implement the typed `BottomPanelExtension` interface and register it directly.
`#[notwig_ext_impl]` recognizes the UI-style `draw` method and owns the egui
context for you:

```rust
use notwig_ext_api::{
    BottomPanelContext, BottomPanelDescriptor, BottomPanelExtension, BottomPanelResponse,
    EP_NOTWIG_BOTTOM_PANEL, ExtensionBuilder, notwig_ext, notwig_ext_impl,
};

pub const PANEL_ID: &str = "com.example.notes";

#[derive(Default)]
struct NotesPanel {
    frames: u64,
}

#[notwig_ext_impl(notwig_ext_api::BottomPanelExtension)]
impl NotesPanel {
    fn descriptor(&self) -> BottomPanelDescriptor {
        BottomPanelDescriptor {
            id: PANEL_ID.into(),
            title: "Notes".into(),
            order: 50,
            extension_id: None,
        }
    }

    fn draw(
        &mut self,
        ui: &mut egui::Ui,
        context: &BottomPanelContext,
    ) -> BottomPanelResponse {
        self.frames = self.frames.saturating_add(1);
        ui.heading("Notes");
        ui.label(format!("Revision {}", context.revision));
        BottomPanelResponse::none()
    }
}

#[notwig_ext(load)]
pub fn load(extension: &mut ExtensionBuilder) {
    extension
        .register_extension(EP_NOTWIG_BOTTOM_PANEL, NotesPanel::default())
        .expect("matching bottom-panel trait");
}
```

The manifest must include the `bottom_panel` capability. The host queries the
panel id and title from the typed `descriptor` method after load.

## Opening a panel

Commands can open a registered panel with
`CommandUiRequest::OpenBottomPanel`:

```rust
fn execute(
    &self,
    _context: &ExtensionContext<'_>,
    _command: CommandContext,
) -> Result<CommandEffect, ExtensionError> {
    Ok(CommandEffect::Apply {
        edits: Vec::new(),
        ui: vec![CommandUiRequest::OpenBottomPanel {
            id: PANEL_ID.into(),
        }],
    })
}
```

Opening a package panel closes the active built-in editor panel. Opening a
built-in editor closes the active package panel.

## Context

`BottomPanelContext` is a bounded snapshot containing the panel id, document
revision, panel input, and theme. The registered implementation owns its private egui context and returns a
validated `BottomPanelFrame`; host actions are validated before use.

Built-in panels use the same extension point and are owned by the fixed,
non-uninstallable `notwig.core` / `Notwig Core` extension.
