//! Legacy EQ card body: response curve, draggable bands, and band controls.

use std::collections::BTreeMap;

use egui::emath::{Pos2, Rect, vec2};
use egui::pos2;
use notwig_core::dsp::DeviceSpec;
use notwig_core::{DeviceId, DeviceInstance, ParamId, ParamValue};
use notwig_ui::Theme;
use notwig_ui::shell_widgets::icons::Icon;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use notwig_ui::ui_scope;
use teilbar_ui::UiBuilder;

use crate::shell::AppUiState;
use crate::shell::intent::UiIntent;

#[derive(Debug)]
pub(crate) struct EqView {
    band: usize,
    range: f32,
    drag: Option<EqDrag>,
    combo_open: BTreeMap<String, bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EqDragMode {
    GainFrequency,
    Q,
}

#[derive(Debug, Clone, Copy)]
struct EqDrag {
    band: usize,
    mode: EqDragMode,
    start_freq: f64,
    start_gain: f64,
    start_q: f64,
    start_pointer: Pos2,
}

impl Default for EqView {
    fn default() -> Self {
        Self {
            band: 0,
            range: 30.0,
            drag: None,
            combo_open: BTreeMap::new(),
        }
    }
}

pub(crate) fn eq_body(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    device: &DeviceInstance,
    spec: &DeviceSpec,
    sample_rate: f64,
    view: &mut EqView,
) {
    let theme = Theme::default();
    let values = device_values(device, spec);
    eq_header(ui, state, device, &values, &mut view.range);
    let height = (ui.available_size().y - 58.0).max(60.0);
    eq_curve(ui, state, device, sample_rate, height, &values, view);
    eq_band_controls(ui, state, device, &values, view);
    let _ = theme;
}

fn device_values(device: &DeviceInstance, spec: &DeviceSpec) -> BTreeMap<ParamId, ParamValue> {
    let mut values = BTreeMap::new();
    for param in &spec.params {
        values.insert(param.id, param.default.clone());
    }
    for (id, value) in &device.param_values {
        values.insert(*id, value.clone());
    }
    values
}

fn eq_header(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    device: &DeviceInstance,
    values: &BTreeMap<ParamId, ParamValue>,
    range: &mut f32,
) {
    let theme = Theme::default();
    let small = UiTextStyle {
        font: UiFont::proportional(10.0),
        color: theme.text_muted,
    };
    ui_scope!(ui.row(6.0, Padding::ZERO), {
        let shift_id = notwig_core::dsp::stock::p_eq_shift();
        let shift = values
            .get(&shift_id)
            .and_then(ParamValue::as_f64)
            .unwrap_or(0.0);
        ui.label_with_style("Shift", small.clone());
        if let Some(value) = number_drag(
            ui,
            format!("device.eq.shift.{}", device.id),
            shift,
            -12.0,
            12.0,
            0.0,
            0.01,
            format_semitones,
        ) {
            state.emit(UiIntent::SetParam {
                device_id: device.id,
                param_id: shift_id,
                value: ParamValue::F64(value),
            });
        }
        ui.spacer(vec2(6.0, 0.0));
        let gain_id = notwig_core::dsp::stock::p_eq_output_gain();
        let gain = values
            .get(&gain_id)
            .and_then(ParamValue::as_f64)
            .unwrap_or(0.0);
        ui.label_with_style("Gain", small.clone());
        if let Some(value) = number_drag(
            ui,
            format!("device.eq.gain.{}", device.id),
            gain,
            -24.0,
            24.0,
            0.0,
            0.1,
            format_db,
        ) {
            state.emit(UiIntent::SetParam {
                device_id: device.id,
                param_id: gain_id,
                value: ParamValue::F64(value),
            });
        }
        ui.spacer(vec2(12.0, 0.0));
        for option in [10.0_f32, 20.0, 30.0] {
            let label = format!("±{option:.0}");
            if notwig_ui::widgets::selectable_label(
                ui,
                format!("device.eq.range.{}", option as u32),
                &label,
                (*range - option).abs() < 0.1,
            )
            .pressed()
            {
                *range = option;
            }
        }
        ui.label_with_style("Range", small.clone());
    });
}

#[allow(clippy::too_many_arguments)]
fn eq_curve(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    device: &DeviceInstance,
    sample_rate: f64,
    height: f32,
    values: &BTreeMap<ParamId, ParamValue>,
    view: &mut EqView,
) {
    let theme = Theme::default();
    let width = ui.available_size().x.max(220.0);
    let size = vec2(width, height);
    let mut eq = ui.stack(Padding::ZERO);
    eq.set_min_size(size);
    eq.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, size),
        UiColor::rgb(16, 18, 22),
        4.0,
    );

    let min_f = 20.0_f64;
    let max_f = 20_000.0_f64;
    let log_min = min_f.log10();
    let log_max = max_f.log10();
    let range = view.range.max(10.0);
    let x_for_freq = |freq: f64| {
        ((freq.max(min_f).min(max_f).log10() - log_min) / (log_max - log_min)) as f32 * width
    };
    let y_for_db = |db: f64| {
        height * 0.5
            - (db.clamp(-f64::from(range), f64::from(range)) / f64::from(range)) as f32
                * height
                * 0.44
    };
    let freq_for_x = |x: f32| {
        let t = (x / width.max(1.0)).clamp(0.0, 1.0);
        min_f * (max_f / min_f).powf(f64::from(t))
    };
    let db_for_y = |y: f32| {
        f64::from(((height * 0.5 - y) / (height * 0.44)).clamp(-1.0, 1.0)) * f64::from(range)
    };

    for (freq, label) in [
        (20.0, "20"),
        (50.0, ""),
        (100.0, "100"),
        (200.0, ""),
        (500.0, ""),
        (1_000.0, "1k"),
        (2_000.0, ""),
        (5_000.0, ""),
        (10_000.0, "10k"),
        (20_000.0, ""),
    ] {
        let x = x_for_freq(freq);
        eq.paint_line(vec![pos2(x, 0.0), pos2(x, height)], theme.grid, 1.0, size);
        if !label.is_empty() {
            eq.text(
                pos2(x + 3.0, height - 2.0),
                egui::Align2::LEFT_BOTTOM,
                label,
                UiTextStyle {
                    font: UiFont::monospace(8.0),
                    color: theme.text_muted,
                },
            );
        }
    }
    for db in [-30.0_f64, -20.0, -10.0, 0.0, 10.0, 20.0, 30.0] {
        if db.abs() > f64::from(range) {
            continue;
        }
        let y = y_for_db(db);
        eq.paint_line(
            vec![pos2(0.0, y), pos2(width, y)],
            if db == 0.0 {
                theme.grid_strong
            } else {
                theme.grid
            },
            1.0,
            size,
        );
        if db == f64::from(range) || db == -f64::from(range) {
            eq.text(
                pos2(width - 3.0, y + 1.0),
                egui::Align2::RIGHT_TOP,
                format!("{db:+.0}"),
                UiTextStyle {
                    font: UiFont::monospace(8.0),
                    color: theme.text_muted,
                },
            );
        }
    }

    let mut points: Vec<Option<Pos2>> = Vec::with_capacity(241);
    for index in 0..=240u32 {
        let t = f64::from(index) / 240.0;
        let freq = 10.0_f64.powf(log_min + t * (log_max - log_min));
        let magnitude = notwig_core::dsp::stock::eq_magnitude_response(values, sample_rate, freq);
        let db = 20.0 * magnitude.max(1e-12).log10();
        points.push(
            (db.is_finite() && db >= -f64::from(range) && db <= f64::from(range))
                .then(|| pos2(x_for_freq(freq), y_for_db(db))),
        );
    }
    for pair in points.windows(2) {
        let (Some(start), Some(end)) = (pair[0], pair[1]) else {
            continue;
        };
        let color = curve_color((start.x / width).clamp(0.0, 1.0));
        eq.paint_line(vec![start, end], color, 2.2, size);
    }

    let band = view.band.min(3);
    let selected_freq = values
        .get(&notwig_core::dsp::stock::band_param(band, 2))
        .and_then(ParamValue::as_f64)
        .unwrap_or(1_000.0);
    let selected_enabled = matches!(
        values.get(&notwig_core::dsp::stock::band_param(band, 0)),
        Some(ParamValue::Bool(true))
    );
    if selected_enabled {
        let line_x = x_for_freq(selected_freq);
        eq.paint_line(
            vec![pos2(line_x, 0.0), pos2(line_x, height)],
            UiColor::rgba(255, 255, 255, 210),
            1.0,
            size,
        );
    }

    let mut point_positions = Vec::new();
    for band_index in 0..4 {
        let enabled = matches!(
            values.get(&notwig_core::dsp::stock::band_param(band_index, 0)),
            Some(ParamValue::Bool(true))
        );
        let freq = values
            .get(&notwig_core::dsp::stock::band_param(band_index, 2))
            .and_then(ParamValue::as_f64)
            .unwrap_or(1_000.0);
        let gain = values
            .get(&notwig_core::dsp::stock::band_param(band_index, 3))
            .and_then(ParamValue::as_f64)
            .unwrap_or(0.0);
        point_positions.push((band_index, pos2(x_for_freq(freq), y_for_db(gain)), enabled));
    }
    let response = ui.add_with_response(eq, format!("device.eq.curve.{}", device.id));
    let rect = response.rect;
    let local = |pos: Pos2| pos2(pos.x - rect.left(), pos.y - rect.top());
    let hover = response.hover_pos().map(local);
    let hovered_band = hover.and_then(|pos| {
        point_positions
            .iter()
            .find(|(_, point, enabled)| *enabled && pos.distance(*point) <= 14.0)
            .map(|(band_index, _, _)| *band_index)
    });
    let mut handles = Vec::new();
    let mut marks = ui.child_at(rect);
    for (band_index, pos, enabled) in &point_positions {
        if !enabled {
            continue;
        }
        let active = *band_index == band;
        let show_handle = active || Some(*band_index) == hovered_band;
        let fill = if active {
            UiColor::WHITE
        } else {
            UiColor::rgb(220, 220, 220)
        };
        marks.paint_circle(
            *pos,
            9.0,
            Some(fill),
            Some((
                if active {
                    theme.accent
                } else {
                    UiColor::rgba(0, 0, 0, 160)
                },
                if active { 2.0 } else { 1.0 },
            )),
            size,
        );
        marks.text(
            *pos,
            egui::Align2::CENTER_CENTER,
            format!("{}", band_index + 1),
            UiTextStyle {
                font: UiFont::monospace(10.0),
                color: UiColor::rgba(0, 0, 0, 220),
            },
        );
        if show_handle {
            let handle =
                Rect::from_center_size(pos2(pos.x, (pos.y - 22.0).max(8.0)), vec2(22.0, 13.0));
            marks.paint_rect_filled(
                handle,
                if active {
                    UiColor::WHITE
                } else {
                    UiColor::rgb(225, 225, 225)
                },
                6.0,
            );
            marks.text(
                handle.center(),
                egui::Align2::CENTER_CENTER,
                "↔",
                UiTextStyle {
                    font: UiFont::proportional(10.0),
                    color: UiColor::rgba(0, 0, 0, 190),
                },
            );
            handles.push((*band_index, handle));
        }
    }
    ui.overlay(marks, rect);

    let press_origin = ui
        .input()
        .pointer_press_origin
        .map(local)
        .or_else(|| response.interact_pointer_pos().map(local));
    let mut drag_started = None;
    if response.drag_started()
        && let Some(pos) = press_origin
    {
        if let Some((band_index, _)) = handles.iter().find(|(_, handle)| handle.contains(pos)) {
            drag_started = Some((*band_index, EqDragMode::Q, false));
        } else if let Some((band_index, _, _)) = point_positions
            .iter()
            .find(|(_, point, enabled)| *enabled && pos.distance(*point) <= 13.0)
        {
            drag_started = Some((*band_index, EqDragMode::GainFrequency, false));
        } else if let Some((band_index, _, _)) =
            point_positions.iter().find(|(_, _, enabled)| !*enabled)
        {
            drag_started = Some((*band_index, EqDragMode::GainFrequency, true));
        }
    }
    if let Some((band_index, mode, enable)) = drag_started {
        view.band = band_index;
        let (freq, gain, q) = if enable {
            emit_param(
                state,
                device.id,
                notwig_core::dsp::stock::band_param(band_index, 0),
                ParamValue::Bool(true),
            );
            let pos = press_origin.unwrap_or_default();
            let freq = freq_for_x(pos.x);
            let gain = db_for_y(pos.y);
            emit_eq_param(state, device.id, band_index, 2, freq);
            emit_eq_param(state, device.id, band_index, 3, gain);
            (freq, gain, 0.707)
        } else {
            (
                values
                    .get(&notwig_core::dsp::stock::band_param(band_index, 2))
                    .and_then(ParamValue::as_f64)
                    .unwrap_or(1_000.0),
                values
                    .get(&notwig_core::dsp::stock::band_param(band_index, 3))
                    .and_then(ParamValue::as_f64)
                    .unwrap_or(0.0),
                values
                    .get(&notwig_core::dsp::stock::band_param(band_index, 4))
                    .and_then(ParamValue::as_f64)
                    .unwrap_or(0.707),
            )
        };
        view.drag = Some(EqDrag {
            band: band_index,
            mode,
            start_freq: freq,
            start_gain: gain,
            start_q: q,
            start_pointer: press_origin.unwrap_or_default(),
        });
    }

    if response.clicked()
        && let Some(pos) = response.interact_pointer_pos().map(local)
    {
        let enabled_hit = point_positions
            .iter()
            .find(|(_, point, enabled)| *enabled && pos.distance(*point) <= 13.0);
        if let Some((band_index, _, _)) = enabled_hit {
            view.band = *band_index;
        } else if let Some((band_index, _, _)) =
            point_positions.iter().find(|(_, _, enabled)| !*enabled)
        {
            view.band = *band_index;
            emit_param(
                state,
                device.id,
                notwig_core::dsp::stock::band_param(*band_index, 0),
                ParamValue::Bool(true),
            );
            emit_eq_param(state, device.id, *band_index, 2, freq_for_x(pos.x));
            emit_eq_param(state, device.id, *band_index, 3, db_for_y(pos.y));
        }
    }
    if response.double_clicked()
        && let Some(pos) = response.interact_pointer_pos().map(local)
        && let Some((band_index, _, _)) = point_positions
            .iter()
            .find(|(_, point, enabled)| *enabled && pos.distance(*point) <= 13.0)
    {
        view.band = *band_index;
        emit_param(
            state,
            device.id,
            notwig_core::dsp::stock::band_param(*band_index, 0),
            ParamValue::Bool(false),
        );
    }
    if response.dragged()
        && let Some(drag) = view.drag
        && let Some(current) = response.interact_pointer_pos().map(local)
    {
        let delta = current - drag.start_pointer;
        let frequency_factor =
            (f64::from(delta.x) / f64::from(width.max(1.0))) * (max_f / min_f).ln();
        let freq = (drag.start_freq * frequency_factor.exp()).clamp(min_f, max_f);
        let gain = (drag.start_gain
            - f64::from(delta.y) / f64::from(height) * 2.0 * f64::from(range))
        .clamp(-24.0, 24.0);
        match drag.mode {
            EqDragMode::GainFrequency => {
                emit_eq_param(state, device.id, drag.band, 2, freq);
                emit_eq_param(state, device.id, drag.band, 3, gain);
            }
            EqDragMode::Q => {
                let q = (drag.start_q * (-f64::from(delta.y) * 0.02).exp()).clamp(0.1, 18.0);
                emit_eq_param(state, device.id, drag.band, 2, freq);
                emit_eq_param(state, device.id, drag.band, 4, q);
            }
        }
    }
    if response.drag_stopped() {
        view.drag = None;
    }
}

fn eq_band_controls(
    ui: &mut UiBuilder,
    state: &mut AppUiState,
    device: &DeviceInstance,
    values: &BTreeMap<ParamId, ParamValue>,
    view: &mut EqView,
) {
    let theme = Theme::default();
    let band = view.band.min(3);
    let enabled_id = notwig_core::dsp::stock::band_param(band, 0);
    let type_id = notwig_core::dsp::stock::band_param(band, 1);
    let freq_id = notwig_core::dsp::stock::band_param(band, 2);
    let gain_id = notwig_core::dsp::stock::band_param(band, 3);
    let q_id = notwig_core::dsp::stock::band_param(band, 4);
    ui_scope!(ui.row(6.0, Padding::ZERO), {
        let open = view
            .combo_open
            .entry(format!("device.eq.band.{}", device.id))
            .or_default();
        let mut selected = view.band.min(3);
        notwig_ui::widgets::combo_box(
            ui,
            format!("device.eq.band.combo.{}", device.id),
            &mut selected,
            open,
            &["1", "2", "3", "4"],
        );
        view.band = selected.min(3);
        let enabled = !matches!(values.get(&enabled_id), Some(ParamValue::Bool(false)));
        let response = crate::draw_helpers::icon_button_sized(
            ui,
            &format!("device.eq.band.power.{}", device.id),
            Icon::Power,
            enabled,
            vec2(24.0, 20.0),
            false,
        );
        notwig_ui::widgets::tooltip(
            ui,
            &response,
            if enabled {
                "Disable band"
            } else {
                "Enable band"
            },
        );
        if response.pressed() {
            emit_param(state, device.id, enabled_id, ParamValue::Bool(!enabled));
        }
        let open = view
            .combo_open
            .entry(format!("device.eq.type.{}", device.id))
            .or_default();
        let selected_type = values
            .get(&type_id)
            .and_then(ParamValue::as_f64)
            .unwrap_or(0.0) as usize;
        let mut selected = selected_type.min(4);
        notwig_ui::widgets::combo_box(
            ui,
            format!("device.eq.type.combo.{}", device.id),
            &mut selected,
            open,
            &["Bell", "Low Shelf", "High Shelf", "High Pass", "Low Pass"],
        );
        if selected != selected_type {
            emit_param(
                state,
                device.id,
                type_id,
                ParamValue::EnumIndex(selected as u32),
            );
        }
        let freq = values
            .get(&freq_id)
            .and_then(ParamValue::as_f64)
            .unwrap_or(1_000.0);
        if let Some(value) = number_drag(
            ui,
            format!("device.eq.freq.{}.{}", device.id, band),
            freq,
            20.0,
            20_000.0,
            1_000.0,
            1.0,
            format_freq,
        ) {
            emit_eq_param(state, device.id, band, 2, value);
        }
        let gain = values
            .get(&gain_id)
            .and_then(ParamValue::as_f64)
            .unwrap_or(0.0);
        if let Some(value) = number_drag(
            ui,
            format!("device.eq.gain.{}.{}", device.id, band),
            gain,
            -24.0,
            24.0,
            0.0,
            0.1,
            format_db,
        ) {
            emit_eq_param(state, device.id, band, 3, value);
        }
        let q = values
            .get(&q_id)
            .and_then(ParamValue::as_f64)
            .unwrap_or(0.707);
        if let Some(value) = number_drag(
            ui,
            format!("device.eq.q.{}.{}", device.id, band),
            q,
            0.1,
            18.0,
            0.707,
            0.01,
            |value| format!("Q {value:.2}"),
        ) {
            emit_eq_param(state, device.id, band, 4, value);
        }
    });
    let _ = theme;
}

#[allow(clippy::too_many_arguments)]
fn number_drag(
    ui: &mut UiBuilder,
    id: String,
    value: f64,
    min: f64,
    max: f64,
    default: f64,
    speed: f64,
    format: impl Fn(f64) -> String,
) -> Option<f64> {
    let theme = Theme::default();
    let mut child = ui.child();
    child.label_with_style(
        format(value),
        UiTextStyle {
            font: UiFont::monospace(9.5),
            color: theme.accent,
        },
    );
    let response = ui.add_with_response(child, id);
    if response.double_clicked() {
        return Some(default.clamp(min, max));
    }
    response
        .dragged()
        .then(|| (value + f64::from(ui.input().pointer_delta.x) * speed).clamp(min, max))
}

fn emit_eq_param(
    state: &mut AppUiState,
    device_id: DeviceId,
    band: usize,
    offset: u128,
    value: f64,
) {
    emit_param(
        state,
        device_id,
        notwig_core::dsp::stock::band_param(band, offset),
        ParamValue::F64(value),
    );
}

fn emit_param(state: &mut AppUiState, device_id: DeviceId, param_id: ParamId, value: ParamValue) {
    state.emit(UiIntent::SetParam {
        device_id,
        param_id,
        value,
    });
}

fn curve_color(t: f32) -> UiColor {
    let t = t.clamp(0.0, 1.0);
    let red = (232.0, 72.0, 72.0);
    let green = (96.0, 210.0, 120.0);
    let blue = (96.0, 158.0, 240.0);
    let blend = |a: (f32, f32, f32), b: (f32, f32, f32), f: f32| {
        UiColor::rgb(
            (a.0 + (b.0 - a.0) * f) as u8,
            (a.1 + (b.1 - a.1) * f) as u8,
            (a.2 + (b.2 - a.2) * f) as u8,
        )
    };
    if t < 0.5 {
        blend(red, green, t * 2.0)
    } else {
        blend(green, blue, (t - 0.5) * 2.0)
    }
}

fn format_semitones(value: f64) -> String {
    format!("{value:+.2} st")
}

fn format_db(value: f64) -> String {
    format!("{value:+.1} dB")
}

fn format_freq(value: f64) -> String {
    if value >= 1000.0 {
        format!("{:.2} kHz", value / 1000.0)
    } else {
        format!("{value:.0} Hz")
    }
}
