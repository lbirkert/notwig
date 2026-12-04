//! Track and device parameter automation.
//!
//! Automation is a whole-lane curve in musical time. Values are stored in the
//! target parameter's native units; the registry decides the display range and
//! whether a target is bipolar (for example pan with zero in the center).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::CoreError;
use crate::curve::Curve;
use crate::ids::{AutomationLaneId, DeviceId, ParamId, TrackId};

/// A mixer parameter owned by a track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrackParam {
    /// Track fader in dB.
    Volume,
    /// Stereo pan in `-1..=1`.
    Pan,
    /// Mute state, read as a boolean above `0.5`.
    Mute,
    /// Solo state, read as a boolean above `0.5`.
    Solo,
}

impl TrackParam {
    /// Human-readable name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Volume => "Volume",
            Self::Pan => "Pan",
            Self::Mute => "Mute",
            Self::Solo => "Solo",
        }
    }
}

/// Parameter addressed by an automation lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutomationTarget {
    /// Track mixer parameter.
    Track {
        /// Owning track.
        track_id: TrackId,
        /// Mixer parameter.
        param: TrackParam,
    },
    /// Device parameter.
    Device {
        /// Device instance.
        device_id: DeviceId,
        /// Parameter id within the device.
        param_id: ParamId,
    },
}

impl AutomationTarget {
    /// Track that owns this target, when known from the target itself.
    #[must_use]
    pub fn track_id(self, lane_track: TrackId) -> TrackId {
        match self {
            Self::Track { track_id, .. } => track_id,
            Self::Device { .. } => lane_track,
        }
    }
}

/// A whole-lane automation curve for one parameter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutomationLane {
    /// Stable lane id.
    pub id: AutomationLaneId,
    /// Track whose arranger lane owns this automation lane.
    pub track_id: TrackId,
    /// Automated parameter.
    pub target: AutomationTarget,
    /// Minimum native value used by the editor.
    pub value_min: f64,
    /// Maximum native value used by the editor.
    pub value_max: f64,
    /// Display the curve around a center line (for example pan).
    #[serde(default)]
    pub bipolar: bool,
    /// Whole-timeline automation curve.
    #[serde(default)]
    pub curve: Curve,
}

impl AutomationLane {
    /// Validates finite bounds and curve values.
    pub fn validate(&self) -> Result<(), CoreError> {
        if !self.value_min.is_finite() || !self.value_max.is_finite() {
            return Err(CoreError::ValidationFailed {
                reason: "automation bounds must be finite".into(),
            });
        }
        if self.value_min >= self.value_max {
            return Err(CoreError::ValidationFailed {
                reason: "automation minimum must be below maximum".into(),
            });
        }
        self.curve.validate()?;
        for point in self.curve.points() {
            if point.value < self.value_min || point.value > self.value_max {
                return Err(CoreError::ValidationFailed {
                    reason: format!(
                        "automation point value {} is outside {}..={}",
                        point.value, self.value_min, self.value_max
                    ),
                });
            }
        }
        Ok(())
    }

    /// Returns the native value at musical time, or `fallback` when empty.
    #[must_use]
    pub fn value_at(&self, time: crate::TimeMus, fallback: f64) -> f64 {
        self.curve.value_at(time, fallback)
    }
}

/// All automation lanes in a project.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AutomationState {
    /// Lanes in stable id order.
    #[serde(default)]
    pub lanes: BTreeMap<AutomationLaneId, AutomationLane>,
}

impl AutomationState {
    /// Finds the lane for a target on a track.
    #[must_use]
    pub fn find(&self, track_id: TrackId, target: AutomationTarget) -> Option<&AutomationLane> {
        self.lanes
            .values()
            .find(|lane| lane.track_id == track_id && lane.target == target)
    }

    /// Returns lanes on a track with at least one curve point.
    #[must_use]
    pub fn active_for_track(&self, track_id: TrackId) -> Vec<&AutomationLane> {
        self.lanes
            .values()
            .filter(|lane| lane.track_id == track_id && !lane.curve.is_empty())
            .collect()
    }

    /// Returns every lane on a track.
    #[must_use]
    pub fn for_track(&self, track_id: TrackId) -> Vec<&AutomationLane> {
        self.lanes
            .values()
            .filter(|lane| lane.track_id == track_id)
            .collect()
    }
}
