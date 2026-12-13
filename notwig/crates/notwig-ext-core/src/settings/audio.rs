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
        ui.label_with_style("Audio System", section());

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
        let higher_latency_enabled = !cfg!(target_arch = "wasm32");
        if !higher_latency_enabled {
            low_latency = false;
        }
        let previous = ui.is_enabled();
        ui.set_enabled(higher_latency_enabled);
        notwig_ui::widgets::checkbox(
            ui,
            "settings.audio.low-latency",
            "Render the project in a higher block size than monitoring",
            &mut low_latency,
        );
        ui.set_enabled(previous);
        self.settings.audio_draft.low_latency_monitoring = low_latency;

        ui.label_with_style(
            "Device Block Size",
            UiTextStyle {
                font: UiFont::proportional(13.0),
                color: theme.text,
            },
        );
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
                "{} samples / {:.2} ms",
                self.settings.audio_draft.low_latency_block_size,
                latency_ms(self.settings.audio_draft.low_latency_block_size)
            ),
            UiTextStyle {
                font: UiFont::monospace(11.0),
                color: theme.accent,
            },
        );
        self.settings.audio_draft.block_size = self
            .settings
            .audio_draft
            .block_size
            .max(self.settings.audio_draft.low_latency_block_size);
        if self.settings.audio_draft.low_latency_monitoring {
            self.settings.audio_draft.block_size = self
                .settings
                .audio_draft
                .block_size
                .max(self.settings.audio_draft.low_latency_block_size);
            ui.label_with_style(
                "High latency buffer",
                UiTextStyle {
                    font: UiFont::proportional(13.0),
                    color: theme.text,
                },
            );
            let mut project_block = self.settings.audio_draft.block_size as f32;
            let response = notwig_ui::widgets::slider(
                ui,
                "settings.audio.project-block",
                &mut project_block,
                self.settings.audio_draft.low_latency_block_size.max(16) as f32,
                crate::shell::MAX_AUDIO_BLOCK_SIZE as f32,
                260.0,
            );
            if response.dragged() || response.pressed() {
                self.settings.audio_draft.block_size = (project_block.round() as u32)
                    .max(self.settings.audio_draft.low_latency_block_size);
            }
            ui.label_with_style(
                format!(
                    "{} samples / {:.2} ms",
                    self.settings.audio_draft.block_size,
                    latency_ms(self.settings.audio_draft.block_size)
                ),
                UiTextStyle {
                    font: UiFont::monospace(11.0),
                    color: theme.accent,
                },
            );
        }
        self.settings.audio_draft.block_size = self
            .settings
            .audio_draft
            .block_size
            .max(self.settings.audio_draft.low_latency_block_size);

        ui.separator();
        ui.label_with_style("Inputs & Outputs", section());
        let selected_device = self
            .devices_for(view)
            .iter()
            .find(|device| device.id == self.settings.audio_draft.device);
        let input_channels = selected_device.map_or(0, |device| device.input_channels);
        let output_channels = selected_device.map_or(0, |device| device.output_channels);
        let device_label = selected_device.map_or_else(
            || "the selected audio device".to_string(),
            |device| device.label.clone(),
        );
        ui.label_with_style(
            format!(
                "Name channels on {device_label}. Named inputs appear in the track input picker for recording."
            ),
            section(),
        );
        ui_scope!(ui.row(6.0, Padding::ZERO), {
            for (direction, format, available) in [
                (
                    crate::state::AudioChannelDirection::Input,
                    crate::state::AudioChannelFormat::Mono,
                    input_channels,
                ),
                (
                    crate::state::AudioChannelDirection::Input,
                    crate::state::AudioChannelFormat::Stereo,
                    input_channels,
                ),
                (
                    crate::state::AudioChannelDirection::Output,
                    crate::state::AudioChannelFormat::Mono,
                    output_channels,
                ),
                (
                    crate::state::AudioChannelDirection::Output,
                    crate::state::AudioChannelFormat::Stereo,
                    output_channels,
                ),
            ] {
                let label = format!(
                    "Add {} {}",
                    format.label().to_lowercase(),
                    direction.label().to_lowercase()
                );
                let enabled = available >= format.channel_count();
                let previous = ui.is_enabled();
                ui.set_enabled(enabled);
                let pressed = ui
                    .button_with_id(
                        format!(
                            "settings.audio.channel.add.{}.{}",
                            direction.label().to_lowercase(),
                            format.label().to_lowercase()
                        ),
                        label,
                    )
                    .pressed();
                ui.set_enabled(previous);
                if pressed {
                    add_audio_channel(&mut self.settings.audio_draft, direction, format, available);
                }
            }
        });

        let mut channels = self.settings.audio_draft.channels.clone();
        for channel in &mut channels {
            channel.driver.clone_from(&self.settings.audio_draft.driver);
            channel.device.clone_from(&self.settings.audio_draft.device);
            let available = if channel.direction == crate::state::AudioChannelDirection::Input {
                input_channels
            } else {
                output_channels
            };
            normalize_channel_channels(channel, available);
        }
        if channels.is_empty() {
            ui.label_with_style("No named channels yet.", section());
        } else {
            let mut remove = None;
            for channel in &mut channels {
                let available = if channel.direction == crate::state::AudioChannelDirection::Input {
                    input_channels
                } else {
                    output_channels
                };
                normalize_channel_channels(channel, available);
                let width = ui.available_size().x.min(720.0);
                let rect =
                    egui::Rect::from_min_size(ui.next_widget_position(), egui::vec2(width, 34.0));
                let mut card = ui.child_at(rect);
                card.paint_rect(
                    egui::Rect::from_min_size(egui::Pos2::ZERO, rect.size()),
                    Some(theme.panel_light),
                    Some((theme.grid, 1.0)),
                    7.0,
                );
                let mut content = card.row(6.0, Padding::symmetric(8.0, 6.0));
                notwig_ui::widgets::text_edit_hint(
                    &mut content,
                    format!("settings.audio.channel.{}.name", channel.id),
                    &mut channel.name,
                    "Channel name",
                );
                content.label_with_style(channel.kind_label(), section());
                if channel.channel_count() >= 2 {
                    content.label_with_style("L", section());
                    channel_channel_combo(
                        &mut content,
                        format!("audio-channel-left.{}", channel.id),
                        &mut channel.left_channel,
                        available,
                        None,
                        &mut self.shell.combo_states,
                    );
                    content.label_with_style("R", section());
                    let mut right = channel
                        .right_channel
                        .unwrap_or_else(|| channel.left_channel.saturating_add(1));
                    channel_channel_combo(
                        &mut content,
                        format!("audio-channel-right.{}", channel.id),
                        &mut right,
                        available,
                        Some(channel.left_channel),
                        &mut self.shell.combo_states,
                    );
                    channel.right_channel = Some(right);
                } else {
                    channel_channel_combo(
                        &mut content,
                        format!("audio-channel-left.{}", channel.id),
                        &mut channel.left_channel,
                        available,
                        None,
                        &mut self.shell.combo_states,
                    );
                    channel.right_channel = None;
                }
                if content
                    .button_with_id(
                        format!("settings.audio.channel.{}.remove", channel.id),
                        "Remove",
                    )
                    .pressed()
                {
                    remove = Some(channel.id.clone());
                }
                card.add(content);
                card.set_min_size(rect.size());
                ui.advance_cursor_after_rect(rect);
                ui.allocate_space(egui::vec2(0.0, 4.0));
            }
            if let Some(id) = remove {
                channels.retain(|channel| channel.id != id);
                if self.settings.audio_draft.master_output.as_deref() == Some(id.as_str()) {
                    self.settings.audio_draft.master_output = None;
                }
            }
        }
        self.settings.audio_draft.channels = channels;

        let output_channels: Vec<(String, String)> = self
            .settings
            .audio_draft
            .channels
            .iter()
            .filter(|channel| channel.direction == crate::state::AudioChannelDirection::Output)
            .map(|channel| (channel.id.clone(), channel.name.clone()))
            .collect();
        if !output_channels.is_empty() {
            ui_scope!(ui.row(6.0, Padding::ZERO), {
                ui.label_with_style(
                    "Master output",
                    UiTextStyle {
                        font: UiFont::proportional(13.0),
                        color: theme.text,
                    },
                );
                let id = "audio-master-output";
                let options: Vec<&str> = std::iter::once("Default output")
                    .chain(output_channels.iter().map(|(_, name)| name.as_str()))
                    .collect();
                let initial = self
                    .settings
                    .audio_draft
                    .master_output
                    .as_ref()
                    .and_then(|id| {
                        output_channels
                            .iter()
                            .position(|(channel_id, _)| channel_id == id)
                    })
                    .map_or(0, |index| index + 1);
                let (mut index, mut open) = self
                    .shell
                    .combo_states
                    .get(id)
                    .copied()
                    .unwrap_or((initial, false));
                teilbar_ui::widgets::combo_box_sized(
                    ui, id, &mut index, &mut open, &options, 220.0,
                );
                if index != initial {
                    self.settings.audio_draft.master_output = if index == 0 {
                        None
                    } else {
                        output_channels.get(index - 1).map(|(id, _)| id.clone())
                    };
                }
                self.shell.combo_states.insert(id.to_owned(), (index, open));
            });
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

fn normalize_channel_channels(channel: &mut crate::state::AudioChannelConfig, available: u16) {
    if available == 0 {
        return;
    }
    channel.left_channel = channel.left_channel.min(available - 1);
    if channel.channel_count() >= 2 {
        if available < 2 {
            channel.format = crate::state::AudioChannelFormat::Mono;
            channel.right_channel = None;
            return;
        }
        let mut right = channel
            .right_channel
            .unwrap_or_else(|| channel.left_channel.saturating_add(1))
            .min(available - 1);
        if right == channel.left_channel {
            right = (channel.left_channel + 1) % available;
        }
        channel.right_channel = Some(right);
    } else {
        channel.right_channel = None;
    }
}

fn channel_channel_combo(
    ui: &mut teilbar_ui::UiBuilder,
    id: String,
    channel: &mut u16,
    available: u16,
    exclude: Option<u16>,
    combo_states: &mut std::collections::BTreeMap<String, (usize, bool)>,
) {
    let available = available.max(1);
    if *channel >= available {
        *channel = 0;
    }
    if exclude == Some(*channel) {
        *channel = (0..available)
            .find(|candidate| Some(*candidate) != exclude)
            .unwrap_or(*channel);
    }
    let options: Vec<String> = (0..available).map(|n| format!("Ch {}", n + 1)).collect();
    let options: Vec<&str> = options.iter().map(String::as_str).collect();
    let (mut index, mut open) = combo_states
        .get(&id)
        .copied()
        .unwrap_or((usize::from(*channel), false));
    teilbar_ui::widgets::combo_box_sized(ui, &id, &mut index, &mut open, &options, 72.0);
    if let Some(selected) = u16::try_from(index)
        .ok()
        .filter(|selected| Some(*selected) != exclude)
    {
        *channel = selected;
    }
    combo_states.insert(id, (index, open));
}

fn add_audio_channel(
    draft: &mut crate::state::AudioSettingsValue,
    direction: crate::state::AudioChannelDirection,
    format: crate::state::AudioChannelFormat,
    available: u16,
) {
    if available < format.channel_count() {
        return;
    }
    let used = draft
        .channels
        .iter()
        .filter(|channel| channel.direction == direction)
        .map(|channel| {
            let right = channel.right_channel.unwrap_or(channel.left_channel);
            channel.left_channel.max(right).saturating_add(1)
        })
        .max()
        .unwrap_or(0);
    let left_channel = used.min(available.saturating_sub(format.channel_count()));
    let right_channel = (format.channel_count() >= 2).then(|| left_channel + 1);
    let count = draft
        .channels
        .iter()
        .filter(|channel| channel.direction == direction && channel.format == format)
        .count()
        + 1;
    draft.channels.push(crate::state::AudioChannelConfig {
        id: format!("channel-{}", uuid::Uuid::new_v4()),
        name: format!("{} {} {count}", format.label(), direction.label()),
        direction,
        format,
        driver: draft.driver.clone(),
        device: draft.device.clone(),
        left_channel,
        right_channel,
    });
}
