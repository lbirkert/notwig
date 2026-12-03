use egui::{Color32, RichText};

use crate::form;
use crate::intent::UiIntent;
use crate::runtime::RuntimeView;
use crate::theme;

use super::NotwigUi;

impl NotwigUi {
    pub(super) fn audio_settings_page(&mut self, ui: &mut egui::Ui, runtime: &RuntimeView) {
        let view = &runtime.audio_settings;
        ui.label(theme::page_heading(ui.ctx(), "Audio"));
        ui.add_space(4.0);
        form::section_heading(ui, "Audio System");
        ui.add_space(4.0);

        let current = &view.current;
        if self.audio_draft.driver.is_empty() {
            self.audio_draft.driver.clone_from(&current.driver);
            self.audio_draft.device.clone_from(&current.device);
            self.audio_draft
                .sample_rate
                .clone_from(&current.sample_rate);
            self.audio_draft.channels.clone_from(&current.channels);
            self.audio_draft
                .master_output
                .clone_from(&current.master_output);
            self.audio_draft.low_latency_block_size = current.low_latency_block_size;
            self.audio_draft.low_latency_monitoring = current.low_latency_monitoring;
            if self.audio_draft.block_size == 0 {
                self.audio_draft.block_size = current.block_size.max(256);
            }
        }

        let driver_label = self.driver_label(view);
        let drivers = view
            .drivers
            .iter()
            .map(|driver| (driver.id.clone(), driver.label.clone()))
            .collect();
        if form::select_row(
            ui,
            "Driver",
            "audio-driver",
            &mut self.audio_draft.driver,
            driver_label,
            drivers,
        ) {
            self.audio_draft.device = view
                .drivers
                .iter()
                .find(|driver| driver.id == self.audio_draft.driver)
                .and_then(|driver| driver.devices.first())
                .map(|device| device.id.clone())
                .unwrap_or_default();
            self.audio_draft.sample_rate = "auto".into();
        }

        let device_label = self.device_label(view);
        let devices = self
            .devices_for(view)
            .iter()
            .map(|device| {
                (
                    device.id.clone(),
                    format!(
                        "{} · {}-in, {}-out",
                        device.label, device.input_channels, device.output_channels
                    ),
                )
            })
            .collect();
        if form::select_row(
            ui,
            "Device",
            "audio-device",
            &mut self.audio_draft.device,
            device_label,
            devices,
        ) {
            self.audio_draft.sample_rate = "auto".into();
        }

        let rate_label = self.sample_rate_label(view);
        let mut rates = vec![("auto".to_string(), "Automatic".to_string())];
        rates.extend(
            self.sample_rates_for(view)
                .into_iter()
                .map(|rate| (rate.to_string(), format!("{rate} Hz"))),
        );
        form::select_row(
            ui,
            "Sample rate",
            "audio-rate",
            &mut self.audio_draft.sample_rate,
            rate_label,
            rates,
        );

        if self.audio_draft.block_size == 0 {
            self.audio_draft.block_size = 512;
        }
        if self.audio_draft.low_latency_block_size == 0 {
            self.audio_draft.low_latency_block_size = 512;
        }
        self.audio_draft.low_latency_block_size = self
            .audio_draft
            .low_latency_block_size
            .clamp(16, crate::MAX_AUDIO_BLOCK_SIZE_WITHOUT_LOW_LATENCY);
        self.audio_draft.block_size = self
            .audio_draft
            .block_size
            .clamp(16, crate::MAX_AUDIO_BLOCK_SIZE)
            .max(self.audio_draft.low_latency_block_size);
        let rate = self
            .audio_draft
            .sample_rate
            .parse::<u32>()
            .ok()
            .or_else(|| current.sample_rate.parse::<u32>().ok())
            .unwrap_or(48_000);
        let latency_ms = |samples: u32| f64::from(samples) / f64::from(rate) * 1000.0;
        let full_width = ui.max_rect().width().max(ui.available_width());
        let higher_latency_enabled = cfg!(not(target_arch = "wasm32"));
        if !higher_latency_enabled {
            self.audio_draft.low_latency_monitoring = false;
        }
        ui.add_enabled(
            higher_latency_enabled,
            egui::Checkbox::new(
                &mut self.audio_draft.low_latency_monitoring,
                "Render the project in a higher block size than monitoring",
            ),
        );

        // The device buffer is bounded independently of the project buffer;
        // raising it above the high-latency buffer must raise the latter, never
        // lower the device buffer.
        ui.label(RichText::new("Device Block Size").size(13.0));
        styled_buffer_slider(
            ui,
            &mut self.audio_draft.low_latency_block_size,
            16,
            crate::MAX_AUDIO_BLOCK_SIZE_WITHOUT_LOW_LATENCY,
            full_width,
        );
        ui.label(
            RichText::new(format!(
                "{} samples / {:.2} ms",
                self.audio_draft.low_latency_block_size,
                latency_ms(self.audio_draft.low_latency_block_size)
            ))
            .monospace()
            .color(theme::ACCENT),
        );
        ui.add_space(8.0);
        self.audio_draft.block_size = self
            .audio_draft
            .block_size
            .max(self.audio_draft.low_latency_block_size);
        ui.add_enabled_ui(self.audio_draft.low_latency_monitoring, |ui| {
            let buffer_min = self.audio_draft.low_latency_block_size.max(16);
            ui.label(RichText::new("High latency buffer").size(13.0));
            styled_buffer_slider(
                ui,
                &mut self.audio_draft.block_size,
                buffer_min,
                crate::MAX_AUDIO_BLOCK_SIZE,
                full_width,
            );
            ui.label(
                RichText::new(format!(
                    "{} samples / {:.2} ms",
                    self.audio_draft.block_size,
                    latency_ms(self.audio_draft.block_size)
                ))
                .monospace()
                .color(theme::ACCENT),
            );
        });
        self.audio_draft.block_size = self
            .audio_draft
            .block_size
            .max(self.audio_draft.low_latency_block_size);
        ui.add_space(14.0);
        self.audio_io_settings(ui, runtime);
        ui.add_space(14.0);

        ui.horizontal(|ui| {
            if ui.button("Apply").clicked() {
                let sample_rate = self.audio_draft.sample_rate.parse::<u32>().ok();
                let driver = if self.audio_draft.driver.is_empty() {
                    current.driver.clone()
                } else {
                    self.audio_draft.driver.clone()
                };
                let device = if self.audio_draft.device.is_empty() {
                    current.device.clone()
                } else {
                    self.audio_draft.device.clone()
                };
                self.emit(UiIntent::ApplyAudioSettings {
                    driver,
                    device,
                    sample_rate,
                    block_size: self.audio_draft.block_size,
                    low_latency_block_size: self.audio_draft.low_latency_block_size,
                    low_latency_monitoring: self.audio_draft.low_latency_monitoring,
                    channels: self.audio_draft.channels.clone(),
                    master_output: self.audio_draft.master_output.clone(),
                });
            }
            if ui.button("Revert").clicked() {
                self.audio_draft = current.clone();
            }
        });

        if let Some(error) = &view.error {
            ui.add_space(10.0);
            ui.label(RichText::new(error).color(Color32::from_rgb(240, 120, 110)));
        }
        if let Some(warning) = &view.warning {
            ui.add_space(10.0);
            ui.label(RichText::new(warning).color(theme::ACCENT));
        }
    }
    fn driver_label(&self, view: &crate::runtime::AudioSettingsView) -> String {
        view.drivers
            .iter()
            .find(|driver| driver.id == self.audio_draft.driver)
            .map_or_else(
                || {
                    if self.audio_draft.driver.is_empty() {
                        "Select a driver".into()
                    } else {
                        self.audio_draft.driver.clone()
                    }
                },
                |driver| driver.label.clone(),
            )
    }

    fn device_label(&self, view: &crate::runtime::AudioSettingsView) -> String {
        self.devices_for(view)
            .iter()
            .find(|device| device.id == self.audio_draft.device)
            .map_or_else(
                || {
                    if self.audio_draft.device.is_empty() {
                        "Select a device".into()
                    } else {
                        self.audio_draft.device.clone()
                    }
                },
                |device| device.label.clone(),
            )
    }

    fn sample_rate_label(&self, _view: &crate::runtime::AudioSettingsView) -> String {
        if self.audio_draft.sample_rate == "auto" || self.audio_draft.sample_rate.is_empty() {
            "Automatic".into()
        } else {
            format!("{} Hz", self.audio_draft.sample_rate)
        }
    }

    fn devices_for<'a>(
        &self,
        view: &'a crate::runtime::AudioSettingsView,
    ) -> &'a [crate::runtime::AudioDeviceView] {
        view.drivers
            .iter()
            .find(|driver| driver.id == self.audio_draft.driver)
            .map_or(&[], |driver| driver.devices.as_slice())
    }

    fn sample_rates_for(&self, view: &crate::runtime::AudioSettingsView) -> Vec<u32> {
        self.devices_for(view)
            .iter()
            .find(|device| device.id == self.audio_draft.device)
            .map_or_else(Vec::new, |device| device.sample_rates.clone())
    }
}

fn styled_buffer_slider(ui: &mut egui::Ui, value: &mut u32, min: u32, max: u32, full_width: f32) {
    let max = max.max(min);
    ui.scope(|ui| {
        ui.spacing_mut().slider_width = full_width;
        ui.visuals_mut().selection.bg_fill = theme::ACCENT;
        ui.visuals_mut().widgets.inactive.bg_fill = theme::GRID_STRONG;
        ui.add_sized(
            [full_width, ui.spacing().interact_size.y.max(20.0)],
            egui::Slider::new(value, min..=max)
                .step_by(16.0)
                .show_value(false)
                .trailing_fill(true),
        );
    });
}

impl NotwigUi {
    /// Builder rendition of the audio settings page.
    pub(crate) fn audio_settings_page_builder(
        &mut self,
        ui: &mut notwig_ext_api::UiBuilder,
        runtime: &RuntimeView,
    ) {
        use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};

        let view = &runtime.audio_settings;
        let current = &view.current;
        if self.audio_draft.driver.is_empty() {
            self.audio_draft.driver.clone_from(&current.driver);
            self.audio_draft.device.clone_from(&current.device);
            self.audio_draft
                .sample_rate
                .clone_from(&current.sample_rate);
            self.audio_draft.channels.clone_from(&current.channels);
            self.audio_draft
                .master_output
                .clone_from(&current.master_output);
            self.audio_draft.low_latency_block_size = current.low_latency_block_size;
            self.audio_draft.low_latency_monitoring = current.low_latency_monitoring;
            if self.audio_draft.block_size == 0 {
                self.audio_draft.block_size = current.block_size.max(256);
            }
        }
        let theme = notwig_ui::Theme::default();
        let heading = UiTextStyle {
            font: UiFont::proportional(16.0),
            color: theme.text,
        };
        let section = || UiTextStyle {
            font: UiFont::proportional(12.0),
            color: theme.text_muted,
        };
        ui.label_with_style("Audio", heading);
        ui.label_with_style("Audio system", section());

        let mut drivers = ui.column(2.0, Padding::ZERO);
        for driver in &view.drivers {
            let selected = driver.id == self.audio_draft.driver;
            let label = if selected {
                format!("> {}", driver.label)
            } else {
                driver.label.clone()
            };
            if drivers
                .button_with_id(format!("settings.audio.driver.{}", driver.id), label)
                .pressed()
            {
                self.audio_draft.driver.clone_from(&driver.id);
                self.audio_draft.device = driver
                    .devices
                    .first()
                    .map_or_else(String::new, |device| device.id.clone());
                self.audio_draft.sample_rate = "auto".into();
            }
        }
        ui.add(drivers);

        let devices = self.devices_for(view).to_vec();
        if !devices.is_empty() {
            let mut rows = ui.column(2.0, Padding::ZERO);
            for device in &devices {
                let selected = device.id == self.audio_draft.device;
                let label = if selected {
                    format!(
                        "> {} · {}-in, {}-out",
                        device.label, device.input_channels, device.output_channels
                    )
                } else {
                    format!(
                        "{} · {}-in, {}-out",
                        device.label, device.input_channels, device.output_channels
                    )
                };
                if rows
                    .button_with_id(format!("settings.audio.device.{}", device.id), label)
                    .pressed()
                {
                    self.audio_draft.device.clone_from(&device.id);
                }
            }
            ui.add(rows);
        }

        let rates = self.sample_rates_for(view);
        if !rates.is_empty() {
            ui.label_with_style("Sample rate", section());
            let mut rows = ui.row(4.0, Padding::ZERO);
            if rows
                .button_with_id("settings.audio.rate.auto", "Automatic")
                .pressed()
            {
                self.audio_draft.sample_rate = "auto".into();
            }
            for rate in rates {
                if rows
                    .button_with_id(format!("settings.audio.rate.{rate}"), format!("{rate}"))
                    .pressed()
                {
                    self.audio_draft.sample_rate = rate.to_string();
                }
            }
            ui.add(rows);
        }

        let mut low_latency = self.audio_draft.low_latency_monitoring;
        notwig_ui::widgets::checkbox(
            ui,
            "settings.audio.low-latency",
            "Higher project block size than monitoring",
            &mut low_latency,
        );
        self.audio_draft.low_latency_monitoring = low_latency;

        let mut device_block = self.audio_draft.low_latency_block_size as f32;
        let response = notwig_ui::widgets::slider(
            ui,
            "settings.audio.device-block",
            &mut device_block,
            16.0,
            crate::MAX_AUDIO_BLOCK_SIZE_WITHOUT_LOW_LATENCY as f32,
            260.0,
        );
        if response.dragged() || response.pressed() {
            self.audio_draft.low_latency_block_size = (device_block.round() as u32).max(16);
        }
        let rate = self
            .audio_draft
            .sample_rate
            .parse::<u32>()
            .ok()
            .or_else(|| current.sample_rate.parse::<u32>().ok())
            .unwrap_or(48_000);
        let latency_ms = |samples: u32| f64::from(samples) / f64::from(rate) * 1000.0;
        ui.label_with_style(
            format!(
                "Device block: {} samples / {:.2} ms",
                self.audio_draft.low_latency_block_size,
                latency_ms(self.audio_draft.low_latency_block_size)
            ),
            section(),
        );
        if self.audio_draft.low_latency_monitoring {
            let mut project_block =
                self.audio_draft
                    .block_size
                    .max(self.audio_draft.low_latency_block_size) as f32;
            let response = notwig_ui::widgets::slider(
                ui,
                "settings.audio.project-block",
                &mut project_block,
                16.0,
                crate::MAX_AUDIO_BLOCK_SIZE as f32,
                260.0,
            );
            if response.dragged() || response.pressed() {
                self.audio_draft.block_size =
                    (project_block.round() as u32).max(self.audio_draft.low_latency_block_size);
            }
            ui.label_with_style(
                format!(
                    "Project block: {} samples / {:.2} ms",
                    self.audio_draft.block_size,
                    latency_ms(self.audio_draft.block_size)
                ),
                section(),
            );
        }

        let mut actions = ui.row(8.0, Padding::ZERO);
        if actions
            .button_with_id("settings.audio.apply", "Apply")
            .pressed()
        {
            let sample_rate = self.audio_draft.sample_rate.parse::<u32>().ok();
            let driver = if self.audio_draft.driver.is_empty() {
                current.driver.clone()
            } else {
                self.audio_draft.driver.clone()
            };
            let device = if self.audio_draft.device.is_empty() {
                current.device.clone()
            } else {
                self.audio_draft.device.clone()
            };
            self.emit(crate::intent::UiIntent::ApplyAudioSettings {
                driver,
                device,
                sample_rate,
                block_size: self.audio_draft.block_size,
                low_latency_block_size: self.audio_draft.low_latency_block_size,
                low_latency_monitoring: self.audio_draft.low_latency_monitoring,
                channels: self.audio_draft.channels.clone(),
                master_output: self.audio_draft.master_output.clone(),
            });
        }
        if actions
            .button_with_id("settings.audio.revert", "Revert")
            .pressed()
        {
            self.audio_draft = current.clone();
        }
        ui.add(actions);

        if let Some(error) = &view.error {
            ui.label_with_style(
                error.clone(),
                UiTextStyle {
                    font: UiFont::proportional(11.0),
                    color: notwig_ui::ui_layout::UiColor::rgb(240, 120, 110),
                },
            );
        }
        if let Some(warning) = &view.warning {
            ui.label_with_style(
                warning.clone(),
                UiTextStyle {
                    font: UiFont::proportional(11.0),
                    color: theme.accent,
                },
            );
        }
    }
}
