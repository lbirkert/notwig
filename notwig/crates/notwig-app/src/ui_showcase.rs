//! Side-by-side egui and `UiBuilder` showcase.

use eframe::egui;
use notwig_ext_core::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use notwig_ui as teilbar_ui;
use notwig_ui::Renderer;
use notwig_ui::UiBuilder;
use notwig_ui::UiHost;
use notwig_ui::widgets;

const LONG_TEXT: &str = "This is a longer paragraph used to verify wrapping. It should remain inside its column, break across multiple lines when the pane is narrow, and not overlap the controls that follow it. Resize the window to watch both implementations reflow.";

pub struct EguiState {
    clicks: u32,
    slider: f32,
    vertical: f32,
    text: String,
    hint: String,
    password: String,
    checked: bool,
    radio: u8,
    selected_label: bool,
    section_open: bool,
    combo: usize,
    color: egui::Color32,
    settings_open: bool,
    hovered: Option<String>,
}

impl Default for EguiState {
    fn default() -> Self {
        Self {
            clicks: 0,
            slider: 0.35,
            vertical: 0.35,
            text: "type here".into(),
            hint: String::new(),
            password: String::new(),
            checked: true,
            radio: 0,
            selected_label: false,
            section_open: false,
            combo: 0,
            color: egui::Color32::from_rgb(200, 120, 40),
            settings_open: false,
            hovered: None,
        }
    }
}

pub struct BuilderState {
    clicks: u32,
    slider: f32,
    vertical: f32,
    text: String,
    hint: String,
    password: String,
    checked: bool,
    radio: u8,
    selected_label: bool,
    section_open: bool,
    combo: usize,
    combo_open: bool,
    menu_open: bool,
    color: UiColor,
    color_open: bool,
    scroll: egui::Vec2,
    settings_open: bool,
    settings_rect: egui::Rect,
    hovered: Option<String>,
    active_id: Option<String>,
    focus_id: Option<String>,
    text_states: std::collections::BTreeMap<String, teilbar_ui::TextState>,
    scroll_metrics: std::collections::BTreeMap<String, f32>,
    window_states: std::collections::BTreeMap<String, teilbar_ui::WindowState>,
}

impl BuilderState {
    /// Current outer page scroll offset, for integration tests and hosts.
    #[must_use]
    pub fn scroll_offset(&self) -> egui::Vec2 {
        self.scroll
    }
}

impl Default for BuilderState {
    fn default() -> Self {
        Self {
            clicks: 0,
            slider: 0.35,
            vertical: 0.35,
            text: "type here".into(),
            hint: String::new(),
            password: String::new(),
            checked: true,
            radio: 0,
            selected_label: false,
            section_open: false,
            combo: 0,
            combo_open: false,
            menu_open: false,
            color: UiColor::rgb(200, 120, 40),
            color_open: false,
            scroll: egui::Vec2::ZERO,
            settings_open: false,
            settings_rect: egui::Rect::from_min_size(
                egui::pos2(700.0, 80.0),
                egui::vec2(340.0, 240.0),
            ),
            hovered: None,
            active_id: None,
            focus_id: None,
            text_states: std::collections::BTreeMap::new(),
            scroll_metrics: std::collections::BTreeMap::new(),
            window_states: std::collections::BTreeMap::new(),
        }
    }
}

pub struct Showcase {
    renderer: Renderer,
    egui_state: EguiState,
    builder_state: BuilderState,
}

impl Showcase {
    /// Creates a showcase using `ctx` for both painters.
    #[must_use]
    pub fn new(ctx: egui::Context) -> Self {
        Self {
            renderer: Renderer::new(ctx),
            egui_state: EguiState::default(),
            builder_state: BuilderState::default(),
        }
    }

    /// Draws one showcase frame.
    pub fn update(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("showcase_header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Same controls, two UI models");
                ui.separator();
                ui.label("Left: egui widgets. Right: notwig UiBuilder widgets.");
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let rect = ui.max_rect();
            let half = rect.width() * 0.5;
            let left = egui::Rect::from_min_size(rect.min, egui::vec2(half, rect.height()));
            ui.scope_builder(egui::UiBuilder::new().max_rect(left), |ui| {
                egui::Grid::new("showcase_grid")
                    .num_columns(2)
                    .spacing(egui::vec2(6.0, 4.0))
                    .show(ui, |ui| {
                        ui.label("A");
                        ui.label("B");
                        ui.end_row();
                        ui.label("C");
                        ui.label("D");
                        ui.end_row();
                    });
                egui::ScrollArea::vertical().show(ui, |ui| {
                    show_egui(ui, &mut self.egui_state);
                });
            });
            show_builder(
                ctx,
                ui.painter(),
                rect,
                half,
                &self.renderer,
                &mut self.builder_state,
            );
        });
    }
}

/// Draws the egui reference pane.
pub fn show_egui(ui: &mut egui::Ui, state: &mut EguiState) {
    state.hovered = None;
    let body_rect = ui.max_rect().shrink(16.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
        ui.heading("Controls");
        ui.add_space(8.0);
        ui.label("Buttons, sliders, text, checkbox, and a popout window.");
        ui.add_space(8.0);
        let response = ui.button("Click me");
        if response.hovered() {
            state.hovered = Some("Click me".into());
        }
        if response.clicked() {
            state.clicks += 1;
        }
        ui.spacing_mut().slider_width = 220.0;
        let response = ui.add(egui::Slider::new(&mut state.slider, 0.0..=1.0).show_value(false));
        if response.hovered() {
            state.hovered = Some("Slider".into());
        }
        let response = ui.add(egui::Slider::new(&mut state.vertical, 0.0..=1.0).vertical());
        if response.hovered() {
            state.hovered = Some("Vertical slider".into());
        }
        let response = ui.add(egui::TextEdit::singleline(&mut state.text).desired_width(180.0));
        if response.hovered() {
            state.hovered = Some("Text".into());
        }
        let response = ui.checkbox(&mut state.checked, "Checkbox");
        if response.hovered() {
            state.hovered = Some("Checkbox".into());
        }
        ui.add(
            egui::TextEdit::singleline(&mut state.hint)
                .desired_width(180.0)
                .hint_text("Search"),
        );
        ui.add(
            egui::TextEdit::singleline(&mut state.password)
                .desired_width(180.0)
                .password(true)
                .char_limit(8),
        );
        ui.horizontal(|ui| {
            let response = ui.radio_value(&mut state.radio, 0, "Radio A");
            if response.hovered() {
                state.hovered = Some("Radio A".into());
            }
            let response = ui.radio_value(&mut state.radio, 1, "Radio B");
            if response.hovered() {
                state.hovered = Some("Radio B".into());
            }
        });
        ui.menu_button("Menu", |ui| {
            ui.label("Item");
        });
        ui.color_edit_button_srgba(&mut state.color);
        ui.hyperlink("Link");
        let response = ui.selectable_label(state.selected_label, "Selectable label");
        if response.hovered() {
            state.hovered = Some("Selectable label".into());
        }
        if response.clicked() {
            state.selected_label = !state.selected_label;
        }
        let response = ui.add(egui::ProgressBar::new(0.6).desired_width(220.0));
        if response.hovered() {
            state.hovered = Some("Progress".into());
        }
        ui.horizontal(|ui| {
            if ui.spinner().hovered() {
                state.hovered = Some("Spinner".into());
            }
            ui.label("Spinner");
        });
        egui::CollapsingHeader::new("Section")
            .open(Some(state.section_open))
            .show(ui, |ui| {
                ui.label("Section content");
            });
        if ui
            .button(if state.section_open {
                "Close section"
            } else {
                "Open section"
            })
            .clicked()
        {
            state.section_open = !state.section_open;
        }
        egui::ComboBox::from_label("Combo")
            .selected_text(["One", "Two"][state.combo])
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.combo, 0, "One");
                ui.selectable_value(&mut state.combo, 1, "Two");
            });
        let response = ui.button("Open settings");
        if response.hovered() {
            state.hovered = Some("Open settings".into());
        }
        if response.clicked() {
            state.settings_open = true;
        }
        ui.separator();
        ui.label(LONG_TEXT);
        ui.separator();
        ui.monospace(format!(
            "clicks: {}  slider: {:.2}  checked: {}",
            state.clicks, state.slider, state.checked
        ));
        ui.monospace(format!("hovered: {:?}", state.hovered));
        ui.button("Hover for tip").on_hover_text("Tip");

        egui::Window::new("Settings (egui)")
            .open(&mut state.settings_open)
            .default_size([320.0, 180.0])
            .show(ui.ctx(), |ui| {
                ui.label("This is a regular egui Window.");
                ui.add(egui::Slider::new(&mut state.slider, 0.0..=1.0).text("Slider"));
                ui.text_edit_singleline(&mut state.text);
                ui.checkbox(&mut state.checked, "Checkbox");
            });
    });
}

/// Draws the `UiBuilder` pane into `rect`.
pub fn show_builder(
    ctx: &egui::Context,
    painter: &egui::Painter,
    rect: egui::Rect,
    left_width: f32,
    renderer: &Renderer,
    state: &mut BuilderState,
) {
    notwig_ext_core::update_ui_assets(ctx.pixels_per_point());
    // The builder lives in local coordinates; translate screen pointer input
    // before hit-testing so windows can span the full showcase window.
    let mut input = UiHost::input(ctx);
    if let Some(pointer) = input.pointer_pos {
        input.pointer_pos = Some(pointer - rect.min.to_vec2());
    }
    input.active_id.clone_from(&state.active_id);
    input.focus_id.clone_from(&state.focus_id);
    input.text_states.clone_from(&state.text_states);
    input.scroll_metrics.clone_from(&state.scroll_metrics);
    input.window_states.clone_from(&state.window_states);
    let mut builder = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, rect.size()),
        input,
    );
    let theme = notwig_ext_core::Theme::default();
    let body = UiTextStyle {
        font: UiFont::proportional(12.5),
        color: theme.text,
    };
    let mono = UiTextStyle {
        font: UiFont::monospace(12.5),
        color: theme.text,
    };
    state.hovered = None;
    let mut row = builder.row(0.0, Padding::ZERO);
    row.spacer(egui::vec2(left_width, 0.0));
    let mut page = row.column(0.0, Padding::ZERO);
    page.set_max_size(egui::vec2(rect.width() - left_width, rect.height()));
    widgets::scroll_area(
        &mut page,
        "builder.page",
        &mut state.scroll,
        rect.height().max(1.0),
        |column| {
            column.set_max_size(egui::vec2(rect.width() - left_width, rect.height()));
            column.label_with_style(
                "Controls",
                UiTextStyle {
                    font: UiFont::proportional(18.0),
                    color: theme.text,
                },
            );
            column.spacer(egui::vec2(0.0, 8.0));
            column.label_with_style(
                "Buttons, sliders, text, checkbox, and a popout window.",
                body.clone(),
            );
            column.spacer(egui::vec2(0.0, 8.0));
            let response = column.button_with_id("builder.click", "Click me");
            if response.hovered() {
                state.hovered = Some("Click me".into());
            }
            if response.pressed() {
                state.clicks += 1;
            }
            let response =
                widgets::slider(column, "builder.slider", &mut state.slider, 0.0, 1.0, 220.0);
            if response.hovered() {
                state.hovered = Some("Slider".into());
            }
            let response = widgets::vertical_slider(
                column,
                "builder.vertical-slider",
                &mut state.vertical,
                0.0,
                1.0,
                120.0,
            );
            if response.hovered() {
                state.hovered = Some("Vertical slider".into());
            }
            let response = widgets::text_edit(column, "builder.text", &mut state.text);
            if response.hovered() {
                state.hovered = Some("Text".into());
            }
            let response =
                widgets::checkbox(column, "builder.checked", "Checkbox", &mut state.checked);
            if response.hovered() {
                state.hovered = Some("Checkbox".into());
            }
            widgets::text_edit_hint(column, "builder.hint", &mut state.hint, "Search");
            widgets::text_edit_char_limit(column, "builder.password", &mut state.password, 8);
            let mut radios = column.row_centered(6.0, Padding::ZERO);
            let response =
                widgets::radio_button(&mut radios, "builder.radio.a", "Radio A", state.radio == 0);
            if response.hovered() {
                state.hovered = Some("Radio A".into());
            }
            if response.clicked() {
                state.radio = 0;
            }
            let response =
                widgets::radio_button(&mut radios, "builder.radio.b", "Radio B", state.radio == 1);
            if response.hovered() {
                state.hovered = Some("Radio B".into());
            }
            if response.clicked() {
                state.radio = 1;
            }
            column.add(radios);
            widgets::menu_button(column, "builder.menu", "Menu", &mut state.menu_open, |ui| {
                ui.label("Item");
            });
            widgets::color_edit_button(
                column,
                "builder.color",
                &mut state.color,
                &mut state.color_open,
            );
            let response = widgets::hyperlink(column, "builder.link", "Link");
            if response.hovered() {
                state.hovered = Some("Link".into());
            }
            let response = widgets::selectable_label(
                column,
                "builder.selectable",
                "Selectable label",
                state.selected_label,
            );
            if response.hovered() {
                state.hovered = Some("Selectable label".into());
            }
            if response.clicked() {
                state.selected_label = !state.selected_label;
            }
            let response = widgets::progress_bar(column, "builder.progress", 0.6, 220.0);
            if response.hovered() {
                state.hovered = Some("Progress".into());
            }
            let mut spinner_row = column.row_centered(6.0, Padding::ZERO);
            let response = widgets::spinner(&mut spinner_row, "builder.spinner", 24.0);
            if response.hovered() {
                state.hovered = Some("Spinner".into());
            }
            spinner_row.label_with_style("Spinner", body.clone());
            column.add(spinner_row);
            let response = widgets::collapsing_header(
                column,
                "builder.section",
                "Section",
                &mut state.section_open,
                |content| content.label("Section content"),
            );
            if response.hovered() {
                state.hovered = Some("Section".into());
            }
            if column
                .button_with_id(
                    "builder.section.toggle",
                    if state.section_open {
                        "Close section"
                    } else {
                        "Open section"
                    },
                )
                .pressed()
            {
                state.section_open = !state.section_open;
            }
            let _ = widgets::combo_box_labeled(
                column,
                "builder.combo",
                "Combo",
                &mut state.combo,
                &mut state.combo_open,
                &["One", "Two"],
            );
            let response = column.button_with_id("builder.settings", "Open settings");
            if response.hovered() {
                state.hovered = Some("Open settings".into());
            }
            if response.pressed() {
                state.settings_open = true;
            }
            column.separator();
            column.label_with_style(LONG_TEXT, body.clone());
            column.separator();
            column.label_with_style(
                format!(
                    "clicks: {}  slider: {:.2}  checked: {}",
                    state.clicks, state.slider, state.checked
                ),
                mono.clone(),
            );
            column.label_with_style(format!("hovered: {:?}", state.hovered), mono);
            let tip = column.button_with_id("builder.tip", "Hover for tip");
            widgets::tooltip(column, &tip, "Tip");

            if state.settings_open {
                widgets::window(
                    column,
                    "builder.settings.window",
                    &mut state.settings_rect,
                    "Settings (egui)",
                    |ui| {
                        ui.label("This is a regular egui Window.");
                        widgets::slider(
                            ui,
                            "builder.settings.slider",
                            &mut state.slider,
                            0.0,
                            1.0,
                            220.0,
                        );
                        widgets::text_edit(ui, "builder.settings.text", &mut state.text);
                        widgets::checkbox(
                            ui,
                            "builder.settings.checked",
                            "Checkbox",
                            &mut state.checked,
                        );
                        if ui
                            .button_with_id("builder.settings.close", "Close")
                            .pressed()
                        {
                            state.settings_open = false;
                        }
                    },
                );
            }
        },
    );
    row.add(page);
    builder.add(row);

    let actions = builder.take_actions();
    let focus_request = builder.take_focus_request();
    if let Some(clipboard) = builder.take_clipboard() {
        ctx.copy_text(clipboard);
    }
    if let Some(cursor) = builder.take_cursor() {
        ctx.set_cursor_icon(teilbar_ui::ui_cursor(cursor));
    }
    state.text_states.clone_from(&builder.input().text_states);
    state
        .scroll_metrics
        .clone_from(&builder.input().scroll_metrics);
    state
        .window_states
        .clone_from(&builder.input().window_states);
    let scene = renderer.layout(&builder.finish(), rect.size());

    let (pressed, released) =
        ctx.input(|input| (input.pointer.any_pressed(), input.pointer.any_released()));
    if pressed {
        state.active_id = actions.last().map(|action| action.id.clone());
    }
    if released {
        state.active_id = None;
    }
    if let Some(focus) = focus_request {
        state.focus_id = Some(focus);
    }

    renderer.paint_translated(&scene, painter, rect.min.to_vec2());
    // A subtle divider makes the two halves easy to compare.
    painter.line_segment(
        [
            egui::pos2(rect.left() + left_width, rect.top()),
            egui::pos2(rect.left() + left_width, rect.bottom()),
        ],
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(66, 70, 82)),
    );
}

/// Draws a plain beat grid with egui (baseline primitive).
pub fn show_grid_egui(ui: &mut egui::Ui) {
    let rect = ui.available_rect_before_wrap();
    ui.allocate_rect(rect, egui::Sense::hover());
    let painter = ui.painter();
    let color = egui::Color32::from_rgb(66, 66, 70);
    let mut x = 0.0;
    while x <= rect.width() {
        painter.line_segment(
            [
                egui::pos2(rect.left() + x, rect.top()),
                egui::pos2(rect.left() + x, rect.bottom()),
            ],
            egui::Stroke::new(1.0_f32, color),
        );
        x += 64.0;
    }
    let mut y = 0.0;
    while y <= rect.height() {
        painter.line_segment(
            [
                egui::pos2(rect.left(), rect.top() + y),
                egui::pos2(rect.right(), rect.top() + y),
            ],
            egui::Stroke::new(1.0_f32, color),
        );
        y += 32.0;
    }
}

/// Draws the same beat grid with `UiBuilder`.
pub fn show_grid_builder(ui: &mut UiBuilder) {
    let size = egui::vec2(400.0, 200.0);
    let color = UiColor::rgb(66, 66, 70);
    let mut x = 64.0;
    while x < size.x {
        ui.paint_rect_filled(
            egui::Rect::from_min_size(egui::pos2(x, 0.0), egui::vec2(1.0, size.y)),
            color,
            0.0,
        );
        x += 64.0;
    }
    let mut y = 32.0;
    while y < size.y {
        ui.paint_rect_filled(
            egui::Rect::from_min_size(egui::pos2(0.0, y), egui::vec2(size.x, 1.0)),
            color,
            0.0,
        );
        y += 32.0;
    }
    ui.set_min_size(size);
}

/// Baseline-style horizontal scrollbar drawn with egui.
pub fn show_scrollbar_egui(ui: &mut egui::Ui) {
    let rect =
        egui::Rect::from_min_size(ui.available_rect_before_wrap().min, egui::vec2(400.0, 14.0));
    let track = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 4.0, rect.top() + 4.0),
        egui::pos2(rect.right() - 4.0, rect.bottom() - 4.0),
    );
    ui.allocate_rect(rect, egui::Sense::click_and_drag());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        egui::CornerRadius::ZERO,
        egui::Color32::from_rgb(38, 38, 41),
    );
    painter.rect_filled(
        track,
        egui::CornerRadius::same(3),
        egui::Color32::from_rgb(66, 66, 70),
    );
    let thumb = egui::Rect::from_min_size(
        egui::pos2(track.left() + track.width() * 0.25, track.top()),
        egui::vec2(track.width() * 0.5, track.height()),
    );
    painter.rect_filled(
        thumb,
        egui::CornerRadius::same(3),
        egui::Color32::from_rgb(150, 150, 158),
    );
}

/// Same scrollbar drawn through the generic `UiBuilder` widget.
pub fn show_scrollbar_builder(ui: &mut UiBuilder) {
    let size = egui::vec2(400.0, 14.0);
    let bar = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    let track = egui::Rect::from_min_max(egui::pos2(4.0, 4.0), egui::pos2(396.0, 10.0));
    teilbar_ui::widgets::horizontal_scrollbar(
        ui,
        egui::Pos2::ZERO,
        bar,
        track,
        16.0,
        8.0,
        4.0,
        "scrollbar.showcase",
        UiColor::rgb(38, 38, 41),
        UiColor::rgb(66, 66, 70),
        UiColor::rgb(150, 150, 158),
    );
    ui.set_min_size(size);
}

/// Baseline-style black panel fill drawn with egui.
pub fn show_panel_egui(ui: &mut egui::Ui) {
    let rect = ui.available_rect_before_wrap();
    ui.allocate_rect(rect, egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::ZERO, egui::Color32::BLACK);
}

/// Same panel fill drawn with `UiBuilder`.
pub fn show_panel_builder(ui: &mut UiBuilder) {
    let size = egui::vec2(400.0, 200.0);
    ui.paint_rect_filled(
        egui::Rect::from_min_size(egui::Pos2::ZERO, size),
        UiColor::rgb(0, 0, 0),
        0.0,
    );
    ui.set_min_size(size);
}

/// Baseline-style beat ruler drawn with egui.
pub fn show_ruler_egui(ui: &mut egui::Ui) {
    let rect =
        egui::Rect::from_min_size(ui.available_rect_before_wrap().min, egui::vec2(400.0, 38.0));
    ui.allocate_rect(rect, egui::Sense::hover());
    let painter = ui.painter();
    let color = egui::Color32::from_rgb(86, 86, 92);
    painter.rect_filled(
        rect,
        egui::CornerRadius::ZERO,
        egui::Color32::from_rgb(38, 38, 41),
    );
    for index in 1..=6 {
        let x = rect.left() + (index - 1) as f32 * 64.0;
        painter.line_segment(
            [
                egui::pos2(x, rect.bottom() - 8.0),
                egui::pos2(x, rect.bottom()),
            ],
            egui::Stroke::new(1.0_f32, color),
        );
        painter.text(
            egui::pos2(x + 3.0, rect.top() + 3.0),
            egui::Align2::LEFT_TOP,
            format!("1.{index}"),
            egui::FontId::monospace(9.0),
            color,
        );
    }
}

/// Same beat ruler drawn with generic `UiBuilder` primitives.
pub fn show_ruler_builder(ui: &mut UiBuilder) {
    let size = egui::vec2(400.0, 38.0);
    let color = UiColor::rgb(86, 86, 92);
    ui.paint_rect_filled(
        egui::Rect::from_min_size(egui::Pos2::ZERO, size),
        UiColor::rgb(38, 38, 41),
        0.0,
    );
    for index in 1..=6 {
        let x = (index - 1) as f32 * 64.0;
        if x > 0.0 {
            ui.paint_rect_filled(
                egui::Rect::from_min_size(egui::pos2(x, size.y - 8.0), egui::vec2(1.0, 8.0)),
                color,
                0.0,
            );
        }
        let label_rect =
            egui::Rect::from_min_size(egui::pos2(x + 3.0, 3.0), egui::vec2(40.0, 14.0));
        let mut label = ui.child_at(label_rect);
        label.label_with_style(
            format!("1.{index}"),
            UiTextStyle {
                font: UiFont::monospace(9.0),
                color,
            },
        );
        ui.overlay(label, label_rect);
    }
    ui.set_min_size(size);
}

/// egui combo box (closed) used as baseline for parity checks.
pub fn show_combo_egui(ui: &mut egui::Ui) {
    let mut selected = 3usize;
    egui::ComboBox::from_id_salt("showcase.combo")
        .selected_text("Four")
        .width(120.0)
        .show_ui(ui, |ui| {
            for (index, option) in ["One", "Two", "Three", "Four"].iter().enumerate() {
                ui.selectable_value(&mut selected, index, *option);
            }
        });
}

/// `UiBuilder` combo box (closed) using the same options.
pub fn show_combo_builder(ui: &mut UiBuilder) {
    let mut selected = 3usize;
    let mut open = false;
    teilbar_ui::widgets::combo_box_sized(
        ui,
        "showcase.combo",
        &mut selected,
        &mut open,
        &["One", "Two", "Three", "Four"],
        120.0,
    );
    ui.set_min_size(egui::vec2(120.0, 24.0));
}
