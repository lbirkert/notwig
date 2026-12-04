//! Shared audio-editor extension view data.

use serde::{Deserialize, Serialize};

use crate::TimeMus;

/// Canonical audio-clip curve a shared curve sub-editor edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CurveTarget {
    /// Clip gain offset in decibels.
    Gain,
    /// Clip stereo pan in `-1..=1`.
    Pan,
}

impl CurveTarget {
    /// Returns the stable manifest name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gain => "gain",
            Self::Pan => "pan",
        }
    }
}

/// One waveform column in an extension sub-editor underlay.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct AudioWaveformColumn {
    /// Lowest sample value in the column, normalized to `-1..=1`.
    pub min: f32,
    /// Highest sample value in the column, normalized to `-1..=1`.
    pub max: f32,
}

/// Host-rendered waveform preview supplied to an extension sub-editor.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AudioWaveformPreview {
    /// One column per panel point, left to right.
    pub columns: Vec<AudioWaveformColumn>,
}

/// Resolved selection gestures supplied to an extension-drawn sub-editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioSubEditorSelectionActions {
    /// Copy the current selection.
    pub copy: bool,
    /// Cut the current selection.
    pub cut: bool,
    /// Paste the shared curve clipboard.
    pub paste: bool,
    /// Duplicate the current selection.
    pub duplicate: bool,
    /// Delete the current selection.
    pub delete: bool,
    /// Select every point.
    pub select_all: bool,
    /// Clip-local paste position.
    pub paste_at: TimeMus,
}

impl Default for AudioSubEditorSelectionActions {
    fn default() -> Self {
        Self {
            copy: false,
            cut: false,
            paste: false,
            duplicate: false,
            delete: false,
            select_all: false,
            paste_at: TimeMus::zero(),
        }
    }
}
