use std::path::PathBuf;

use notwig_core::dsp::DeviceProcessor;
use serde::{Deserialize, Serialize};

/// Supported plugin formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PluginFormat {
    /// Steinberg VST 3.
    Vst3,
    /// Apple Audio Unit v2.
    Au,
    /// Steinberg VST 2.4.
    Vst2,
    /// CLAP.
    Clap,
    /// LV2.
    Lv2,
    /// Apple Audio Unit v3.
    Au3,
}

impl PluginFormat {
    /// Stable lowercase prefix used in descriptor type ids and file metadata.
    #[must_use]
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Vst3 => "vst3",
            Self::Au => "au",
            Self::Vst2 => "vst2",
            Self::Clap => "clap",
            Self::Lv2 => "lv2",
            Self::Au3 => "au3",
        }
    }

    /// Whether this format is compiled into the current build.
    ///
    /// Builds with no format features report every format as enabled so tests
    /// and fallback adapters can exercise the host layer without plugin SDKs.
    #[must_use]
    pub fn enabled(self) -> bool {
        let any_enabled = cfg!(any(
            feature = "vst3",
            feature = "au",
            feature = "au3",
            feature = "vst2",
            feature = "clap",
            feature = "lv2"
        ));
        if !any_enabled {
            return true;
        }
        match self {
            Self::Vst3 => cfg!(feature = "vst3"),
            Self::Au => cfg!(feature = "au"),
            Self::Vst2 => cfg!(feature = "vst2"),
            Self::Clap => cfg!(feature = "clap"),
            Self::Lv2 => cfg!(feature = "lv2"),
            Self::Au3 => cfg!(feature = "au3"),
        }
    }
}

/// Format-agnostic description of a discovered plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginDescriptor {
    /// Stable, format-prefixed identifier.
    pub type_id: String,
    /// Hosting format.
    pub format: PluginFormat,
    /// Bundle or binary path.
    pub path: PathBuf,
    /// Display name.
    pub name: String,
    /// Vendor / manufacturer.
    pub vendor: String,
    /// Plugin version as reported by the format.
    pub version: String,
    /// Format-specific stable unique id.
    pub uid: String,
    /// Whether the plugin is an instrument.
    pub is_instrument: bool,
    /// Binary size in bytes, when available.
    pub binary_size: u64,
    /// Binary modification time in Unix seconds, when available.
    pub modified_utc: i64,
    /// Whether the scanner found ARA capability for this plugin.
    #[serde(default)]
    pub supports_ara: bool,
}

impl PluginDescriptor {
    /// Build the canonical `format.uid` type id for a plugin.
    #[must_use]
    pub fn type_id_for(format: PluginFormat, uid: &str) -> String {
        format!("{}.{}", format.prefix(), uid)
    }
}

/// Capabilities reported by a loaded plugin instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginCapabilities {
    /// Main audio input channel count.
    pub audio_inputs: u16,
    /// Main audio output channel count.
    pub audio_outputs: u16,
    /// Whether the plugin accepts note events.
    pub accepts_notes: bool,
    /// Whether the plugin emits note events.
    pub produces_notes: bool,
    /// Whether the plugin exposes a native editor.
    pub has_editor: bool,
    /// Whether the adapter can save and restore plugin state.
    pub supports_state: bool,
    /// Whether the host adapter can query latency for this instance.
    pub reports_latency: bool,
    /// Reported processing latency in samples; only meaningful when
    /// `reports_latency` is true.
    #[serde(default)]
    pub latency_samples: u32,
    /// Whether the plugin advertises ARA support through its companion format.
    #[serde(default)]
    pub supports_ara: bool,
}

impl Default for PluginCapabilities {
    fn default() -> Self {
        Self {
            audio_inputs: 2,
            audio_outputs: 2,
            accepts_notes: false,
            produces_notes: false,
            has_editor: false,
            supports_state: true,
            reports_latency: false,
            latency_samples: 0,
            supports_ara: false,
        }
    }
}

/// Persisted plugin state and the format identity needed to restore it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginState {
    /// Format that produced the state blob.
    pub format: PluginFormat,
    /// Plugin unique id the blob belongs to.
    pub plugin_uid: String,
    /// Plugin version that produced the blob.
    pub plugin_version: String,
    /// Opaque plugin state bytes.
    pub blob: Vec<u8>,
}

/// Prefix for the JSON metadata line printed by the `load-plugin` probe
/// command.
pub const PLUGIN_METADATA_PREFIX: &str = "NOTWIG_PLUGIN_METADATA:";

/// Loaded plugin metadata used by the host process before an instance is
/// created.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginMetadata {
    pub capabilities: PluginCapabilities,
    pub params: Vec<notwig_core::dsp::ParamSpec>,
}

/// Loaded plugin instance exposed to the engine as a device processor.
pub trait PluginInstance: DeviceProcessor {
    /// Report the instance's capabilities.
    fn capabilities(&self) -> PluginCapabilities;
    /// Capture the plugin's current state.
    fn save_state(&mut self) -> Result<PluginState, PluginError>;
    /// Restore plugin state previously returned by [`Self::save_state`].
    fn load_state(&mut self, state: &PluginState) -> Result<(), PluginError>;
    /// Describe the plugin's parameters for the host parameter model.
    fn describe_parameters(&self) -> Vec<notwig_core::dsp::ParamSpec> {
        Vec::new()
    }
    /// Read a parameter in its native format units, if the adapter supports it.
    ///
    /// Used by diagnostics to verify that parameter writes reached the plugin.
    fn parameter_value(&self, _param_id: notwig_core::ParamId) -> Option<f64> {
        None
    }
}

/// Errors returned by discovery, loading, state, and editor operations.
#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum PluginError {
    #[error("plugin format {0:?} is not enabled")]
    FormatDisabled(PluginFormat),
    #[error("plugin backend is not available for {0:?}")]
    BackendUnavailable(PluginFormat),
    #[error("plugin not found: {0}")]
    NotFound(String),
    #[error("plugin is blacklisted: {0}")]
    Blacklisted(String),
    #[error("failed to load plugin: {0}")]
    Load(String),
    #[error("plugin state is incompatible: {0}")]
    StateIncompatible(String),
    #[error("plugin scan failed: {0}")]
    Scan(String),
    #[error("io error: {0}")]
    Io(String),
}
