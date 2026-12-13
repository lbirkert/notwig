use teilbar_ui::ui_scope;

use crate::shell::AppUiState;

impl AppUiState {
    fn devices_for<'a>(
        &self,
        view: &'a crate::state::AudioSettingsView,
    ) -> &'a [crate::state::AudioDeviceView] {
        view.drivers
            .iter()
            .find(|driver| driver.id == self.settings.audio_draft.driver)
            .map_or(&[], |driver| driver.devices.as_slice())
    }

    fn sample_rates_for(&self, view: &crate::state::AudioSettingsView) -> Vec<u32> {
        self.devices_for(view)
            .iter()
            .find(|device| device.id == self.settings.audio_draft.device)
            .map_or_else(Vec::new, |device| device.sample_rates.clone())
    }
}
impl AppUiState {
    /// Builder rendition of the audio settings page.
    pub(crate) fn audio_settings_page_builder(
        &mut self,
        ui: &mut teilbar_ui::UiBuilder,
        view: &crate::state::AudioSettingsView,
    ) {
        use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};

        let current = &view.current;
        if self.settings.audio_draft.driver.is_empty() {
            self.settings.audio_draft.driver.clone_from(&current.driver);
            self.settings.audio_draft.device.clone_from(&current.device);
            self.settings
                .audio_draft
                .sample_rate
                .clone_from(&current.sample_rate);
            self.settings
                .audio_draft
                .channels
                .clone_from(&current.channels);
            self.settings
                .audio_draft
                .master_output
                .clone_from(&current.master_output);
            self.settings.audio_draft.low_latency_block_size = current.low_latency_block_size;
            self.settings.audio_draft.low_latency_monitoring = current.low_latency_monitoring;
            if self.settings.audio_draft.block_size == 0 {
                self.settings.audio_draft.block_size = current.block_size.max(256);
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
            let selected = driver.id == self.settings.audio_draft.driver;
            let label = if selected {
                format!("> {}", driver.label)
            } else {
                driver.label.clone()
            };
            if drivers
                .button_with_id(format!("settings.audio.driver.{}", driver.id), label)
                .pressed()
            {
                self.settings.audio_draft.driver.clone_from(&driver.id);
                self.settings.audio_draft.device = driver
                    .devices
                    .first()
                    .map_or_else(String::new, |device| device.id.clone());
                self.settings.audio_draft.sample_rate = "auto".into();
            }
        }
        ui.add(drivers);

        let devices = self.devices_for(view).to_vec();
        if !devices.is_empty() {
            ui_scope!(ui.column(2.0, Padding::ZERO), {
                for device in &devices {
                    let selected = device.id == self.settings.audio_draft.device;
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
                    if ui
                        .button_with_id(format!("settings.audio.device.{}", device.id), label)
                        .pressed()
                    {
                        self.settings.audio_draft.device.clone_from(&device.id);
                    }
                }
            });
        }

        let rates = self.sample_rates_for(view);
        if !rates.is_empty() {
            ui.label_with_style("Sample rate", section());
            ui_scope!(ui.row(4.0, Padding::ZERO), {
                if ui
                    .button_with_id("settings.audio.rate.auto", "Automatic")
                    .pressed()
                {
                    self.settings.audio_draft.sample_rate = "auto".into();
                }
                for rate in rates {
                    if ui
                        .button_with_id(format!("settings.audio.rate.{rate}"), format!("{rate}"))
                        .pressed()
                    {
                        self.settings.audio_draft.sample_rate = rate.to_string();
                    }
                }
            });
        }

        let mut low_latency = self.settings.audio_draft.low_latency_monitoring;
        notwig_ui::widgets::checkbox(
            ui,
            "settings.audio.low-latency",
            "Higher project block size than monitoring",
            &mut low_latency,
        );
        self.settings.audio_draft.low_latency_monitoring = low_latency;

        let mut device_block = self.settings.audio_draft.low_latency_block_size as f32;
        let response = notwig_ui::widgets::slider(
            ui,
            "settings.audio.device-block",
            &mut device_block,
            16.0,
            crate::shell::MAX_AUDIO_BLOCK_SIZE_WITHOUT_LOW_LATENCY as f32,
            260.0,
        );
        if response.dragged() || response.pressed() {
            self.settings.audio_draft.low_latency_block_size =
                (device_block.round() as u32).max(16);
        }
        let rate = self
            .settings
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
                self.settings.audio_draft.low_latency_block_size,
                latency_ms(self.settings.audio_draft.low_latency_block_size)
            ),
            section(),
        );
        if self.settings.audio_draft.low_latency_monitoring {
            let mut project_block =
                self.settings
                    .audio_draft
                    .block_size
                    .max(self.settings.audio_draft.low_latency_block_size) as f32;
            let response = notwig_ui::widgets::slider(
                ui,
                "settings.audio.project-block",
                &mut project_block,
                16.0,
                crate::shell::MAX_AUDIO_BLOCK_SIZE as f32,
                260.0,
            );
            if response.dragged() || response.pressed() {
                self.settings.audio_draft.block_size = (project_block.round() as u32)
                    .max(self.settings.audio_draft.low_latency_block_size);
            }
            ui.label_with_style(
                format!(
                    "Project block: {} samples / {:.2} ms",
                    self.settings.audio_draft.block_size,
                    latency_ms(self.settings.audio_draft.block_size)
                ),
                section(),
            );
        }

        ui.separator();
        ui.label_with_style("Inputs & outputs", section());
        let mut channels = self.settings.audio_draft.channels.clone();
        let mut remove_channel = None;
        for (index, channel) in channels.iter_mut().enumerate() {
            ui_scope!(ui.row(6.0, Padding::ZERO), {
                ui.label_with_style(
                    format!(
                        "{} · {} · {}",
                        channel.direction.label(),
                        channel.format.label(),
                        channel.driver
                    ),
                    section(),
                );
                let mut name = channel.name.clone();
                notwig_ui::widgets::text_edit_sized(
                    ui,
                    format!("settings.audio.channel.{index}.name"),
                    &mut name,
                    120.0,
                    false,
                );
                channel.name = name;
                let formats = [
                    crate::state::AudioChannelFormat::Mono,
                    crate::state::AudioChannelFormat::Stereo,
                ];
                let format_labels = ["Mono", "Stereo"];
                let format_labels_ref: Vec<&str> = format_labels.to_vec();
                let format_initial = formats
                    .iter()
                    .position(|format| *format == channel.format)
                    .unwrap_or(0);
                let (mut format_index, mut format_open) = self
                    .shell
                    .combo_states
                    .get(&format!("settings.audio.channel.{index}.format"))
                    .copied()
                    .unwrap_or((format_initial, false));
                teilbar_ui::widgets::combo_box_sized(
                    ui,
                    format!("settings.audio.channel.{index}.format"),
                    &mut format_index,
                    &mut format_open,
                    &format_labels_ref,
                    72.0,
                );
                if format_index != format_initial {
                    channel.format = formats[format_index.min(1)];
                }
                self.shell.combo_states.insert(
                    format!("settings.audio.channel.{index}.format"),
                    (format_index, format_open),
                );
                if ui
                    .button_with_id(format!("settings.audio.channel.{index}.remove"), "×")
                    .pressed()
                {
                    remove_channel = Some(index);
                }
            });
        }
        if let Some(index) = remove_channel {
            channels.remove(index);
        }
        let mut add = ui.row(6.0, Padding::ZERO);
        for direction in [
            crate::state::AudioChannelDirection::Input,
            crate::state::AudioChannelDirection::Output,
        ] {
            let label = format!("Add {}", direction.label().to_lowercase());
            if add
                .button_with_id(
                    format!(
                        "settings.audio.channel.add.{}",
                        direction.label().to_lowercase()
                    ),
                    label,
                )
                .pressed()
            {
                let count = channels.len();
                let format = crate::state::AudioChannelFormat::Mono;
                channels.push(crate::state::AudioChannelConfig {
                    id: uuid::Uuid::new_v4().to_string(),
                    name: format!("{} {}", direction.label(), count + 1),
                    direction,
                    format,
                    driver: self.settings.audio_draft.driver.clone(),
                    device: self.settings.audio_draft.device.clone(),
                    left_channel: u16::try_from(count).unwrap_or(0),
                    right_channel: (format == crate::state::AudioChannelFormat::Stereo)
                        .then(|| u16::try_from(count + 1).unwrap_or(0)),
                });
            }
        }
        self.settings.audio_draft.channels = channels;
        ui.add(add);
        if !devices.is_empty() {
            let mut master = ui.row(4.0, Padding::ZERO);
            let mut master_options = vec!["System default output".to_owned()];
            master_options.extend(
                devices
                    .iter()
                    .map(|device| format!("Master: {}", device.label)),
            );
            let master_refs: Vec<&str> = master_options.iter().map(String::as_str).collect();
            let master_initial = self
                .settings
                .audio_draft
                .master_output
                .as_ref()
                .and_then(|id| devices.iter().position(|device| device.id == *id))
                .map_or(0, |index| index + 1);
            let (mut master_index, mut master_open) = self
                .shell
                .combo_states
                .get("settings.audio.master")
                .copied()
                .unwrap_or((master_initial, false));
            teilbar_ui::widgets::combo_box_sized(
                &mut master,
                "settings.audio.master",
                &mut master_index,
                &mut master_open,
                &master_refs,
                220.0,
            );
            if master_index != master_initial {
                self.settings.audio_draft.master_output = if master_index == 0 {
                    None
                } else {
                    devices
                        .get(master_index - 1)
                        .map(|device| device.id.clone())
                };
            }
            self.shell.combo_states.insert(
                "settings.audio.master".to_owned(),
                (master_index, master_open),
            );
            ui.add(master);
        }

        ui_scope!(ui.row(8.0, Padding::ZERO), {
            if ui.button_with_id("settings.audio.apply", "Apply").pressed() {
                let sample_rate = self.settings.audio_draft.sample_rate.parse::<u32>().ok();
                let driver = if self.settings.audio_draft.driver.is_empty() {
                    current.driver.clone()
                } else {
                    self.settings.audio_draft.driver.clone()
                };
                let device = if self.settings.audio_draft.device.is_empty() {
                    current.device.clone()
                } else {
                    self.settings.audio_draft.device.clone()
                };
                self.emit(crate::shell::intent::UiIntent::ApplyAudioSettings {
                    driver,
                    device,
                    sample_rate,
                    block_size: self.settings.audio_draft.block_size,
                    low_latency_block_size: self.settings.audio_draft.low_latency_block_size,
                    low_latency_monitoring: self.settings.audio_draft.low_latency_monitoring,
                    channels: self.settings.audio_draft.channels.clone(),
                    master_output: self.settings.audio_draft.master_output.clone(),
                });
            }
            if ui
                .button_with_id("settings.audio.revert", "Revert")
                .pressed()
            {
                self.settings.audio_draft = current.clone();
            }
        });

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
