//! Project picker extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::app::{WindowRects, draw_window};
use crate::shell::intent::UiIntent;
use crate::state::{AppProjectPickerState, AppShellState, ProjectRuntimeView};
use egui::emath::vec2;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use std::sync::{Arc, Mutex};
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
#[derive(Debug, Clone, Default)]
pub struct CoreProjectPicker {
    scroll: Arc<Mutex<egui::Vec2>>,
}

impl ProjectPicker for CoreProjectPicker {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let project = cx.extension(crate::AppProjectEp).get().await?;
        let mut state = ProjectPickerUi {
            shell: cx.extension(crate::AppShellEp).get().await?,
            picker: cx.extension(crate::AppProjectPickerEp).get().await?,
        };
        self.draw_pane(&mut ui, &mut state, &project);
        cx.extension(crate::AppShellEp).set(state.shell).await?;
        cx.extension(crate::AppProjectPickerEp)
            .set(state.picker)
            .await?;
        Ok(ui)
    }
}

/// Registers the project picker point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(ProjectPickerEp);
    pack.adds(ProjectPickerEp, CoreProjectPicker::default);
}

struct ProjectPickerUi {
    shell: AppShellState,
    picker: AppProjectPickerState,
}

impl WindowRects for ProjectPickerUi {
    fn window_rects_mut(&mut self) -> &mut std::collections::BTreeMap<String, egui::Rect> {
        &mut self.shell.window_rects
    }
}

impl ProjectPickerUi {
    fn emit(&mut self, intent: UiIntent) {
        self.shell.emit(intent);
    }
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreProjectPicker {
    fn draw_pane(
        &self,
        ui: &mut UiBuilder,
        state: &mut ProjectPickerUi,
        project: &ProjectRuntimeView,
    ) {
        let theme = Theme::default();
        let screen = ui.clip_rect();
        let Some(picker) = project.project_picker.clone() else {
            return;
        };
        if picker.epoch != state.picker.epoch {
            state.picker.epoch = picker.epoch;
            state.picker.name.clone_from(&picker.suggested_name);
            state.picker.confirm_overwrite = false;
        }
        let title = match picker.action {
            crate::state::ProjectPickerAction::Open => "Open Project",
            crate::state::ProjectPickerAction::SaveAs => "Save As",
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
                    let mut scroll = *self.scroll.lock().unwrap();
                    notwig_ui::widgets::scroll_area(
                        ui,
                        "project-picker.list",
                        &mut scroll,
                        240.0,
                        |list| {
                            for name in &projects {
                                let selected = picker.action
                                    == crate::state::ProjectPickerAction::SaveAs
                                    && *name == state.picker.name;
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
                                        crate::state::ProjectPickerAction::Open => {
                                            state.emit(UiIntent::OpenProjectNamed(name.clone()));
                                        }
                                        crate::state::ProjectPickerAction::SaveAs => {
                                            state.picker.name.clone_from(name);
                                            state.picker.confirm_overwrite = false;
                                        }
                                    }
                                }
                            }
                        },
                    );
                    *self.scroll.lock().unwrap() = scroll;
                }
                if picker.action == crate::state::ProjectPickerAction::SaveAs {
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
                        &mut state.picker.name,
                    );
                    let name = state.picker.name.trim().to_owned();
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
                        if state.picker.confirm_overwrite {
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
                                state.picker.confirm_overwrite = false;
                            }
                        } else if !name.is_empty()
                            && !picker.loading
                            && ui.button_with_id("project-picker.save", "Save").pressed()
                        {
                            if exists {
                                state.picker.confirm_overwrite = true;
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
