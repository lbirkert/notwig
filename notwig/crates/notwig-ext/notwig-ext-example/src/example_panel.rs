//! Example extension-defined bottom panel and the command that opens it.

use notwig_contracts::{
    BottomPanelContext, BottomPanelDescriptor, BottomPanelResponse, CommandContext,
    CommandDescriptor, CommandEffect, CommandUiRequest, ExtensionError, notwig_ext_impl,
};

/// Stable id for the example bottom panel.
pub const EXAMPLE_PANEL_ID: &str = "notwig.ext.example.notes";
/// Stable command id for opening the example bottom panel.
pub const OPEN_EXAMPLE_PANEL_COMMAND_ID: &str = "notwig.ext.example.open_panel";

/// Extension-drawn bottom panel.
#[derive(Default)]
pub struct ExampleBottomPanel {
    frames: u64,
}

impl ExampleBottomPanel {
    pub fn new() -> Self {
        Self::default()
    }
}

#[notwig_ext_impl(notwig_contracts::BottomPanelExtension)]
impl ExampleBottomPanel {
    pub fn descriptor(&self) -> BottomPanelDescriptor {
        BottomPanelDescriptor {
            id: EXAMPLE_PANEL_ID.into(),
            title: "Example Notes".into(),
            order: 50,
            extension_id: None,
        }
    }

    pub fn draw(
        &mut self,
        ui: &mut notwig_contracts::egui::Ui,
        context: &BottomPanelContext,
    ) -> BottomPanelResponse {
        self.frames = self.frames.saturating_add(1);
        ui.heading("Example Bottom Panel");
        ui.label(format!(
            "Revision {} · frame {}",
            context.revision, self.frames
        ));
        ui.label("Registered through EP_NOTWIG_BOTTOM_PANEL.");
        BottomPanelResponse::none()
    }
}

/// Command that opens the example bottom panel.
#[derive(Default)]
pub struct OpenExamplePanelCommandExtension;

#[allow(
    clippy::unnecessary_wraps,
    clippy::unused_self,
    clippy::unused_async,
    clippy::unused_async_trait_impl
)]
#[notwig_ext_impl(notwig_contracts::CommandExtension)]
impl OpenExamplePanelCommandExtension {
    #[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
    pub async fn descriptor(&self) -> Result<CommandDescriptor, ExtensionError> {
        Ok(CommandDescriptor {
            id: OPEN_EXAMPLE_PANEL_COMMAND_ID.into(),
            title: "Open Example Bottom Panel".into(),
            category: "View".into(),
            description: "Open the bottom panel contributed by the example extension.".into(),
            when: None,
            default_bindings: Vec::new(),
            extension_id: None,
        })
    }

    #[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
    pub async fn execute(&self, context: CommandContext) -> Result<CommandEffect, ExtensionError> {
        let _ = context;
        Ok(CommandEffect::Apply {
            edits: Vec::new(),
            ui: vec![CommandUiRequest::OpenBottomPanel {
                id: EXAMPLE_PANEL_ID.into(),
            }],
        })
    }
}
