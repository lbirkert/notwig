//! Project picker extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::app::draw_window;
use crate::shell::intent::UiIntent;
use crate::state::AppStateData;
use egui::emath::vec2;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use teilbar::prelude::*;
use teilbar_ui::UiBuilder;

/// Draws the project picker.
#[teilbar_ext_trait]
pub trait ProjectPicker {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the project picker. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, ProjectPicker, count = 1)]
pub struct ProjectPickerEp;

/// Default host implementation of the project picker.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreProjectPicker;

impl ProjectPicker for CoreProjectPicker {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let runtime = cx.extension(crate::AppRuntimeEp).get().await?;
        let ui_state = cx.extension(crate::AppUiStateEp).get().await?;
        let mut state = crate::state::AppStateData::with_ui_runtime(ui_state, runtime);
        self.draw_pane(&mut ui, &mut state);
        cx.extension(crate::AppUiStateEp).set(state.ui).await?;
        Ok(ui)
    }
}

/// Registers the project picker point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(ProjectPickerEp);
    pack.adds(ProjectPickerEp, || CoreProjectPicker);
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreProjectPicker {
    fn draw_pane(&self, ui: &mut UiBuilder, state: &mut AppStateData) {
        let theme = Theme::default();
        let screen = ui.clip_rect();
        let Some(picker) = state.runtime.project_picker.clone() else {
            return;
        };
        if picker.epoch != state.project_picker_epoch {
            state.project_picker_epoch = picker.epoch;
            state.project_picker_name.clone_from(&picker.suggested_name);
            state.project_picker_confirm_overwrite = false;
        }
        let title = match picker.action {
            crate::shell::runtime::ProjectPickerAction::Open => "Open Project",
            crate::shell::runtime::ProjectPickerAction::SaveAs => "Save As",
        };
        let projects = picker.projects.clone();
        let closed = draw_window(
            ui,
            state,
            "project-picker",
            title,
            egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 190.0, screen.top() + 100.0),
                vec2(380.0, 300.0),
            ),
            true,
            |ui, state| {
                if picker.loading {
                    ui.label_with_style(
                        "Loading projects…",
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: theme.text_muted,
                        },
                    );
                }
                if let Some(error) = &picker.error {
                    ui.label_with_style(
                        error.clone(),
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: UiColor::rgb(240, 120, 110),
                        },
                    );
                }
                if projects.is_empty() {
                    if !picker.loading && picker.error.is_none() {
                        ui.label_with_style(
                            "No saved browser projects yet.",
                            UiTextStyle {
                                font: UiFont::proportional(12.0),
                                color: theme.text_muted,
                            },
                        );
                    }
                } else {
                    ui.label_with_style(
                        "Projects",
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: theme.text_muted,
                        },
                    );
                    let mut scroll = state.project_picker_scroll;
                    notwig_ui::widgets::scroll_area(
                        ui,
                        "project-picker.list",
                        &mut scroll,
                        240.0,
                        |list| {
                            for name in &projects {
                                let selected = picker.action
                                    == crate::shell::runtime::ProjectPickerAction::SaveAs
                                    && *name == state.project_picker_name;
                                let label = if selected {
                                    format!("> {name}")
                                } else {
                                    name.clone()
                                };
                                if list
                                    .button_with_id(format!("project-picker.project.{name}"), label)
                                    .pressed()
                                {
                                    match picker.action {
                                        crate::shell::runtime::ProjectPickerAction::Open => {
                                            state.emit(UiIntent::OpenProjectNamed(name.clone()));
                                        }
                                        crate::shell::runtime::ProjectPickerAction::SaveAs => {
                                            state.project_picker_name.clone_from(name);
                                            state.project_picker_confirm_overwrite = false;
                                        }
                                    }
                                }
                            }
                        },
                    );
                    state.project_picker_scroll = scroll;
                }
                if picker.action == crate::shell::runtime::ProjectPickerAction::SaveAs {
                    ui.separator();
                    ui.label_with_style(
                        "Project name",
                        UiTextStyle {
                            font: UiFont::proportional(12.0),
                            color: theme.text,
                        },
                    );
                    notwig_ui::widgets::text_edit(
                        ui,
                        "project-picker.name",
                        &mut state.project_picker_name,
                    );
                    let name = state.project_picker_name.trim().to_owned();
                    let exists = projects.iter().any(|project| project == &name);
                    if exists {
                        ui.label_with_style(
                            "A project with this name already exists.",
                            UiTextStyle {
                                font: UiFont::proportional(11.0),
                                color: theme.accent,
                            },
                        );
                    }
                    ui_scope!(ui.row(6.0, Padding::ZERO), {
                        if state.project_picker_confirm_overwrite {
                            if ui
                                .button_with_id("project-picker.overwrite", "Overwrite")
                                .pressed()
                            {
                                state.emit(UiIntent::SaveProjectNamed(name.clone()));
                            }
                            if ui
                                .button_with_id("project-picker.cancel-overwrite", "Cancel")
                                .pressed()
                            {
                                state.project_picker_confirm_overwrite = false;
                            }
                        } else if !name.is_empty()
                            && !picker.loading
                            && ui.button_with_id("project-picker.save", "Save").pressed()
                        {
                            if exists {
                                state.project_picker_confirm_overwrite = true;
                            } else {
                                state.emit(UiIntent::SaveProjectNamed(name.clone()));
                            }
                        }
                    });
                }
                if ui
                    .button_with_id("project-picker.cancel", "Cancel")
                    .pressed()
                {
                    state.emit(UiIntent::CancelProjectPicker);
                }
            },
        );
        if closed {
            state.emit(UiIntent::CancelProjectPicker);
        }
    }
}
