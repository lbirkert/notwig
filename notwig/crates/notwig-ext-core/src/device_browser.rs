//! Device browser extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::shell::intent::UiIntent;
use crate::state::ui_state::CoreUiState;
use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};
use teilbar::prelude::*;

/// Draws the device browser.
#[teilbar_ext_trait]
pub trait DeviceBrowser {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the device browser. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, DeviceBrowser, count = 1)]
pub struct DeviceBrowserEp;

/// Default host implementation of the device browser.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreDeviceBrowser;

impl DeviceBrowser for CoreDeviceBrowser {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut app_data = cx.extension(crate::AppStateEp).get().await?;
        let host = cx
            .state::<crate::HostUiContext>()
            .ok_or_else(|| crate::ExtensionError::new("host UI context missing"))?;
        let result = host
            .with_frame(|frame| -> Result<_, crate::ExtensionError> {
                let mut state = crate::state::CoreUiState {
                    ui: &mut app_data,
                    doc: &frame.doc,
                    runtime: &frame.runtime,
                    ctx: &frame.ctx,
                };
                draw_device_browser(&mut ui, &mut state);
                Ok(ui)
            })
            .ok_or_else(|| crate::ExtensionError::new("host UI frame missing"))??;
        cx.extension(crate::AppStateEp).set(app_data).await?;
        Ok(result)
    }
}

/// Registers the device browser point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DeviceBrowserEp);
    pack.adds(DeviceBrowserEp, || CoreDeviceBrowser);
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum BrowserCategory {
    Stock,
    Extension,
    Plugin,
}

#[derive(Clone)]
struct BrowserChoice {
    name: String,
    type_id: String,
    version: notwig_core::SchemaVersion,
    kind: notwig_core::DeviceKind,
    category: BrowserCategory,
}

fn browser_row(
    ui: &mut UiBuilder,
    id: String,
    label: &str,
    selected: bool,
    theme: Theme,
) -> Response {
    let mut item = ui.stack(Padding::ZERO);
    let size = vec2(220.0, 24.0);
    item.paint_rect(
        Rect::from_min_size(Pos2::ZERO, size),
        Some(if selected {
            theme.grid_strong
        } else {
            theme.panel
        }),
        Some((theme.grid, 1.0)),
        3.0,
    );
    item.label_centered(
        label.to_owned(),
        UiTextStyle {
            font: UiFont::proportional(12.0),
            color: if selected {
                theme.text
            } else {
                theme.text_muted
            },
        },
        size,
    );
    item.set_min_size(size);
    ui.add_with_response(item, id)
}

pub(crate) fn draw_device_browser(ui: &mut UiBuilder, state: &mut CoreUiState<'_>) {
    let Some(mut browser) = state.ui.device_browser.take() else {
        return;
    };
    let stock = [
        (
            "Tool",
            notwig_core::dsp::stock::TOOL_TYPE_ID,
            notwig_core::DeviceKind::AudioFx,
        ),
        (
            "EQ",
            notwig_core::dsp::stock::EQ_TYPE_ID,
            notwig_core::DeviceKind::AudioFx,
        ),
        (
            "Chain",
            notwig_core::dsp::stock::CHAIN_TYPE_ID,
            notwig_core::DeviceKind::Container,
        ),
    ]
    .into_iter()
    .map(|(name, type_id, kind)| BrowserChoice {
        name: name.to_owned(),
        type_id: type_id.to_owned(),
        version: notwig_core::SchemaVersion::V0,
        kind,
        category: BrowserCategory::Stock,
    })
    .collect::<Vec<_>>();
    let extensions = state
        .ui
        .registry
        .iter()
        .filter(|spec| {
            spec.type_id != notwig_core::dsp::stock::TOOL_TYPE_ID
                && spec.type_id != notwig_core::dsp::stock::EQ_TYPE_ID
                && spec.type_id != notwig_core::dsp::stock::CHAIN_TYPE_ID
        })
        .map(|spec| BrowserChoice {
            name: spec.name.clone(),
            type_id: spec.type_id.clone(),
            version: spec.version,
            kind: spec.kind,
            category: BrowserCategory::Extension,
        })
        .collect::<Vec<_>>();
    let plugins = state
        .runtime
        .plugins
        .iter()
        .map(|plugin| BrowserChoice {
            name: plugin.name.clone(),
            type_id: plugin.type_id.clone(),
            version: notwig_core::SchemaVersion::V0,
            kind: plugin.kind,
            category: BrowserCategory::Plugin,
        })
        .collect::<Vec<_>>();
    let theme = Theme::default();
    let screen = state.ctx.screen_rect();
    let mut rect =
        *state
            .ui
            .window_rects
            .get("device-browser")
            .unwrap_or(&egui::Rect::from_min_size(
                egui::pos2(screen.center().x - 190.0, screen.top() + 100.0),
                vec2(380.0, 440.0),
            ));
    let mut chosen: Option<BrowserChoice> = None;
    let mut close = false;
    notwig_ui::widgets::window(ui, "window.device-browser", &mut rect, "Add Device", |ui| {
        let response = notwig_ui::widgets::text_edit_hint(
            ui,
            "device.browser.search",
            &mut browser.search,
            "Search devices",
        );
        if browser.focus_search {
            ui.request_focus("device.browser.search");
            browser.focus_search = false;
        }
        if response.pressed() {
            browser.selected = 0;
            browser.scroll = 0.0;
        }
        ui.separator();
        let needle = browser.search.to_lowercase();
        let matches = |choice: &BrowserChoice| {
            needle.is_empty()
                || choice.name.to_lowercase().contains(&needle)
                || choice.type_id.to_lowercase().contains(&needle)
        };
        let sections = [
            (
                "STOCK",
                stock
                    .iter()
                    .filter(|choice| matches(choice))
                    .collect::<Vec<_>>(),
            ),
            (
                "EXTENSIONS",
                extensions
                    .iter()
                    .filter(|choice| matches(choice))
                    .collect::<Vec<_>>(),
            ),
            (
                "PLUGINS",
                plugins
                    .iter()
                    .filter(|choice| matches(choice))
                    .collect::<Vec<_>>(),
            ),
        ];
        let all = sections
            .iter()
            .flat_map(|(_, entries)| entries.iter().copied())
            .collect::<Vec<_>>();
        if all.is_empty() {
            browser.selected = 0;
        } else {
            browser.selected = browser.selected.min(all.len() - 1);
        }
        if let Some(choice) = state.ctx.input(|input| {
            if input.key_pressed(egui::Key::ArrowDown) && !all.is_empty() {
                browser.selected = (browser.selected + 1).min(all.len() - 1);
                browser.scroll = (browser.selected as f32 * 22.0 - 88.0).max(0.0);
            }
            if input.key_pressed(egui::Key::ArrowUp) && !all.is_empty() {
                browser.selected = browser.selected.saturating_sub(1);
                browser.scroll = (browser.selected as f32 * 22.0 - 88.0).max(0.0);
            }
            if input.key_pressed(egui::Key::Enter) {
                all.get(browser.selected).map(|choice| (*choice).clone())
            } else {
                None
            }
        }) {
            chosen = Some(choice);
        }
        if state
            .ctx
            .input(|input| input.key_pressed(egui::Key::Escape))
        {
            close = true;
        }
        let mut scroll = vec2(0.0, browser.scroll);
        notwig_ui::widgets::scroll_area(ui, "device.browser.scroll", &mut scroll, 280.0, |area| {
            let mut rows = area.column(2.0, Padding::ZERO);
            let mut index = 0usize;
            for (label, entries) in &sections {
                if entries.is_empty() {
                    continue;
                }
                rows.label_with_style(
                    *label,
                    UiTextStyle {
                        font: UiFont::proportional(10.0),
                        color: theme.text_muted,
                    },
                );
                for choice in entries {
                    let selected = index == browser.selected;
                    index += 1;
                    let tag = match choice.category {
                        BrowserCategory::Stock => "",
                        BrowserCategory::Extension => "EXT",
                        BrowserCategory::Plugin => "PLUGIN",
                    };
                    let prefix = if selected { "> " } else { "  " };
                    let label = if tag.is_empty() {
                        format!("{prefix}{}", choice.name)
                    } else {
                        format!("{prefix}{}  ·  {tag}", choice.name)
                    };
                    if browser_row(
                        &mut rows,
                        format!("device.browser.{}", choice.type_id),
                        &label,
                        selected,
                        theme,
                    )
                    .pressed()
                    {
                        chosen = Some((*choice).clone());
                    }
                }
            }
            rows.label_with_style(
                if all.is_empty() {
                    "No devices match the search."
                } else {
                    ""
                },
                UiTextStyle {
                    font: UiFont::proportional(10.0),
                    color: theme.text_muted,
                },
            );
            area.add(rows);
        });
        browser.scroll = scroll.y;
        if ui
            .button_with_id("device.browser.cancel", "Close")
            .pressed()
        {
            close = true;
        }
    });
    state.ui.window_rects.insert("device-browser".into(), rect);
    if let Some(choice) = chosen {
        match choice.category {
            BrowserCategory::Stock => state.ui.emit(UiIntent::InsertStockDevice {
                track_id: browser.track_id,
                chain_id: browser.chain_id,
                type_id: choice.type_id,
                kind: choice.kind,
                index: Some(browser.index),
            }),
            BrowserCategory::Extension => state.ui.emit(UiIntent::InsertDevice {
                track_id: browser.track_id,
                chain_id: browser.chain_id,
                type_id: choice.type_id,
                version: choice.version,
                kind: choice.kind,
                index: Some(browser.index),
            }),
            BrowserCategory::Plugin => state.ui.emit(UiIntent::InsertPlugin {
                track_id: browser.track_id,
                chain_id: browser.chain_id,
                type_id: choice.type_id,
                kind: choice.kind,
                index: Some(browser.index),
            }),
        }
        state.ui.device_browser = None;
    } else if close {
        state.ui.device_browser = None;
    } else {
        state.ui.device_browser = Some(browser);
    }
}
