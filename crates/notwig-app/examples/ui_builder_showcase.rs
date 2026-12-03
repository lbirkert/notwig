//! Side-by-side egui and `UiBuilder` showcase.
//!
//! Run with:
//!
//! ```sh
//! cargo run -p notwig-app --example ui_builder_showcase
//! ```

use eframe::egui;
use notwig_app::ui_host::UiHost;
use notwig_app::ui_renderer::Renderer;
use notwig_ext_core::UiBuilder;
use notwig_ext_core::ui_layout::{Padding, UiFont, UiTextStyle};
use notwig_ui::widgets;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("UiBuilder / egui showcase")
            .with_inner_size([1280.0, 760.0])
            .with_min_inner_size([900.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "UiBuilder / egui showcase",
        options,
        Box::new(|cc| {
            notwig_ext_core::configure(&cc.egui_ctx);
            Ok(Box::new(Showcase::new(cc.egui_ctx.clone())))
        }),
    )
}

const LONG_TEXT: &str = "This is a longer paragraph used to verify wrapping. It should remain inside its column, break across multiple lines when the pane is narrow, and not overlap the controls that follow it. Resize the window to watch both implementations reflow.";

struct EguiState {
    clicks: u32,
    slider: f32,
    text: String,
    checked: bool,
    radio: u8,
    selected_label: bool,
    section_open: bool,
    combo: usize,
    settings_open: bool,
    hovered: Option<String>,
}

impl Default for EguiState {
    fn default() -> Self {
        Self {
            clicks: 0,
            slider: 0.35,
            text: "type here".into(),
            checked: true,
            radio: 0,
            selected_label: false,
            section_open: false,
            combo: 0,
            settings_open: false,
            hovered: None,
        }
    }
}

struct BuilderState {
    clicks: u32,
    slider: f32,
    text: String,
    checked: bool,
    radio: u8,
    selected_label: bool,
    section_open: bool,
    combo: usize,
    combo_open: bool,
    settings_open: bool,
    settings_rect: egui::Rect,
    hovered: Option<String>,
    active_id: Option<String>,
    focus_id: Option<String>,
}

impl Default for BuilderState {
    fn default() -> Self {
        Self {
            clicks: 0,
            slider: 0.35,
            text: "type here".into(),
            checked: true,
            radio: 0,
            selected_label: false,
            section_open: false,
            combo: 0,
            combo_open: false,
            settings_open: false,
            settings_rect: egui::Rect::from_min_size(
                egui::pos2(120.0, 120.0),
                egui::vec2(340.0, 240.0),
            ),
            hovered: None,
            active_id: None,
            focus_id: None,
        }
    }
}

struct Showcase {
    renderer: Renderer,
    egui_state: EguiState,
    builder_state: BuilderState,
}

impl Showcase {
    fn new(ctx: egui::Context) -> Self {
        Self {
            renderer: Renderer::new(ctx),
            egui_state: EguiState::default(),
            builder_state: BuilderState::default(),
        }
    }
}

impl eframe::App for Showcase {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("showcase_header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Same controls, two UI models");
                ui.separator();
                ui.label("Left: egui widgets. Right: notwig UiBuilder widgets.");
            });
        });

        let available = ctx.screen_rect();
        let half = available.width() * 0.5;
        egui::SidePanel::left("showcase_egui")
            .exact_width(half)
            .resizable(false)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    show_egui(ui, &mut self.egui_state);
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            let rect = ui.max_rect();
            show_builder(
                ctx,
                ui.painter(),
                rect,
                &self.renderer,
                &mut self.builder_state,
            );
        });
    }
}

fn show_egui(ui: &mut egui::Ui, state: &mut EguiState) {
    state.hovered = None;
    ui.heading("egui");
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
    let response = ui.add(egui::Slider::new(&mut state.slider, 0.0..=1.0).text("Slider"));
    if response.hovered() {
        state.hovered = Some("Slider".into());
    }
    ui.horizontal(|ui| {
        ui.label("Text");
        let response = ui.text_edit_singleline(&mut state.text);
        if response.hovered() {
            state.hovered = Some("Text".into());
        }
    });
    let response = ui.checkbox(&mut state.checked, "Checkbox");
    if response.hovered() {
        state.hovered = Some("Checkbox".into());
    }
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

    egui::Window::new("Settings (egui)")
        .open(&mut state.settings_open)
        .default_size([320.0, 180.0])
        .show(ui.ctx(), |ui| {
            ui.label("This is a regular egui Window.");
            ui.add(egui::Slider::new(&mut state.slider, 0.0..=1.0).text("Slider"));
            ui.text_edit_singleline(&mut state.text);
            ui.checkbox(&mut state.checked, "Checkbox");
        });
}

fn show_builder(
    ctx: &egui::Context,
    painter: &egui::Painter,
    rect: egui::Rect,
    renderer: &Renderer,
    state: &mut BuilderState,
) {
    notwig_ext_core::update_ui_assets(ctx.pixels_per_point());
    // The builder lives in local coordinates; translate screen pointer input
    // before hit-testing so the right-hand pane behaves like the left one.
    let mut input = UiHost::input(ctx);
    if let Some(pointer) = input.pointer_pos {
        input.pointer_pos = Some(pointer - rect.min.to_vec2());
    }
    input.active_id.clone_from(&state.active_id);
    input.focus_id.clone_from(&state.focus_id);
    let mut builder = UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, rect.size()),
        input,
    );
    let theme = notwig_ext_core::Theme::default();
    let body = UiTextStyle {
        font: UiFont::proportional(13.0),
        color: theme.text,
    };
    let muted = UiTextStyle {
        font: UiFont::proportional(11.0),
        color: theme.text_muted,
    };
    state.hovered = None;
    let mut column = builder.column(8.0, Padding::same(16.0));
    column.label_with_style(
        "UiBuilder",
        UiTextStyle {
            font: UiFont::proportional(20.0),
            color: theme.text,
        },
    );
    column.label_with_style(
        "These controls use UiBuilder interaction responses.",
        muted.clone(),
    );
    column.spacer(egui::vec2(0.0, 8.0));
    let response = column.button_with_id("builder.click", "Click me");
    if response.hovered() {
        state.hovered = Some("Click me".into());
    }
    if response.pressed() {
        state.clicks += 1;
    }
    let response = widgets::slider(
        &mut column,
        "builder.slider",
        &mut state.slider,
        0.0,
        1.0,
        220.0,
    );
    if response.hovered() {
        state.hovered = Some("Slider".into());
    }
    let response = widgets::text_edit(&mut column, "builder.text", &mut state.text);
    if response.hovered() {
        state.hovered = Some("Text".into());
    }
    let response = widgets::checkbox(
        &mut column,
        "builder.checked",
        "Checkbox",
        &mut state.checked,
    );
    if response.hovered() {
        state.hovered = Some("Checkbox".into());
    }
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
    let response = widgets::selectable_label(
        &mut column,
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
    let response = widgets::progress_bar(&mut column, "builder.progress", 0.6, 220.0);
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
        &mut column,
        "builder.section",
        "Section",
        &mut state.section_open,
        |content| content.label("Section content"),
    );
    if response.hovered() {
        state.hovered = Some("Section".into());
    }
    let _ = widgets::combo_box(
        &mut column,
        "builder.combo",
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
    column.label_with_style(
        format!(
            "clicks: {}  slider: {:.2}  checked: {}",
            state.clicks, state.slider, state.checked
        ),
        body,
    );
    column.label_with_style(
        format!("active: {:?}  focus: {:?}", state.active_id, state.focus_id),
        muted,
    );

    if state.settings_open {
        widgets::window(
            &mut column,
            "builder.settings.window",
            &mut state.settings_rect,
            "Settings (UiBuilder)",
            |ui| {
                ui.label("This is a UiBuilder popout window.");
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
    builder.add(column);

    let actions = builder.take_actions();
    let focus_request = builder.take_focus_request();
    let _ = builder.take_cursor();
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

    let painter = painter.with_clip_rect(rect);
    renderer.paint_translated(&scene, &painter, rect.min.to_vec2());
    // A subtle divider makes the two halves easy to compare.
    painter.line_segment(
        [
            egui::pos2(rect.left(), rect.top()),
            egui::pos2(rect.left(), rect.bottom()),
        ],
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(66, 70, 82)),
    );
}
