//! Canonical editor selection state.
//!
//! Selection is session state: it is not serialized with the project, but it
//! is owned by the workspace so undo/redo can restore it with the document.

use std::collections::BTreeSet;

use crate::domain::ProjectDoc;
use crate::ids::{AutomationLaneId, ClipId, DeviceId, NoteId, SliceId, TrackId};
use crate::sequencer::ClipPayload;
use crate::time::RangeMus;

/// An ordered selection group with a primary item.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SelectionGroup<T: Ord> {
    items: BTreeSet<T>,
    primary: Option<T>,
}

impl<T: Ord + Copy> Default for SelectionGroup<T> {
    fn default() -> Self {
        Self {
            items: BTreeSet::new(),
            primary: None,
        }
    }
}

impl<T: Ord + Copy> SelectionGroup<T> {
    pub fn clear(&mut self) {
        self.items.clear();
        self.primary = None;
    }

    pub fn select_only(&mut self, item: T) {
        self.items.clear();
        self.items.insert(item);
        self.primary = Some(item);
    }

    pub fn toggle(&mut self, item: T) {
        if !self.items.remove(&item) {
            self.items.insert(item);
            self.primary = Some(item);
        } else if self.primary == Some(item) {
            self.primary = self.items.iter().next().copied();
        }
    }

    pub fn insert(&mut self, item: T) {
        self.items.insert(item);
        self.primary = Some(item);
    }

    pub fn contains(&self, item: &T) -> bool {
        self.items.contains(item)
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn primary(&self) -> Option<T> {
        self.primary
    }

    pub fn set_primary(&mut self, item: T) {
        if self.items.contains(&item) {
            self.primary = Some(item);
        }
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) {
        self.items.retain(|item| keep(item));
        if self
            .primary
            .is_some_and(|primary| !self.items.contains(&primary))
        {
            self.primary = self.items.iter().next().copied();
        }
    }
}

/// A time range and the tracks it applies to.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TimeSelection {
    pub range: RangeMus,
    pub tracks: SelectionGroup<TrackId>,
}

impl TimeSelection {
    pub fn contains_track(&self, track: TrackId) -> bool {
        self.tracks.contains(&track)
    }
}

/// Arranger and device selection.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ArrangerSelection {
    pub tracks: SelectionGroup<TrackId>,
    pub clips: SelectionGroup<ClipId>,
    pub devices: SelectionGroup<DeviceId>,
    pub time: Option<TimeSelection>,
}

impl ArrangerSelection {
    pub fn clear(&mut self) {
        self.tracks.clear();
        self.clips.clear();
        self.devices.clear();
        self.time = None;
    }

    pub fn select_time(&mut self, range: RangeMus, tracks: &[TrackId]) {
        self.clear();
        let mut group = SelectionGroup::default();
        for track in tracks {
            group.insert(*track);
            self.tracks.insert(*track);
        }
        self.time = Some(TimeSelection {
            range,
            tracks: group,
        });
    }

    pub fn select_track(&mut self, id: TrackId, additive: bool) {
        if additive {
            self.tracks.toggle(id);
        } else {
            self.clear();
            self.tracks.select_only(id);
        }
    }

    pub fn add_track(&mut self, id: TrackId) {
        self.clips.clear();
        self.devices.clear();
        self.time = None;
        self.tracks.insert(id);
    }

    pub fn select_track_range(&mut self, anchor: TrackId, target: TrackId, order: &[TrackId]) {
        let anchor_index = order.iter().position(|track| *track == anchor);
        let target_index = order.iter().position(|track| *track == target);
        let (Some(anchor_index), Some(target_index)) = (anchor_index, target_index) else {
            self.clear();
            self.tracks.select_only(target);
            return;
        };
        let (first, last) = if anchor_index <= target_index {
            (anchor_index, target_index)
        } else {
            (target_index, anchor_index)
        };
        self.clear();
        for track in &order[first..=last] {
            self.tracks.insert(*track);
        }
        self.tracks.set_primary(target);
    }

    pub fn select_clip(&mut self, id: ClipId, track: TrackId, additive: bool) {
        if additive {
            self.clips.toggle(id);
            self.tracks.set_primary(track);
        } else {
            self.clear();
            self.clips.select_only(id);
            self.tracks.select_only(track);
        }
    }

    pub fn select_clips(&mut self, clips: &[(ClipId, TrackId)]) {
        self.clear();
        for (clip, track) in clips {
            self.clips.insert(*clip);
            self.tracks.insert(*track);
        }
    }

    pub fn select_device(&mut self, id: DeviceId, track: TrackId, additive: bool) {
        if additive {
            self.devices.toggle(id);
            self.tracks.set_primary(track);
        } else {
            self.clear();
            self.devices.select_only(id);
            self.tracks.select_only(track);
        }
    }

    pub fn select_only_track(&mut self, id: TrackId) {
        self.select_track(id, false);
    }

    pub fn toggle_track(&mut self, id: TrackId) {
        self.select_track(id, true);
    }

    pub fn primary_track(&self) -> Option<TrackId> {
        self.tracks.primary()
    }

    pub fn primary_device(&self) -> Option<DeviceId> {
        self.devices.primary()
    }

    pub fn primary_clip(&self) -> Option<ClipId> {
        self.clips.primary()
    }

    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
            && self.clips.is_empty()
            && self.devices.is_empty()
            && self.time.is_none()
    }

    #[must_use]
    pub fn to_edit_selection(&self) -> crate::edit::Selection<TrackId, ClipId> {
        crate::edit::Selection {
            objects: self.clips.iter().copied().collect(),
            time: self.time.as_ref().map(|time| crate::edit::TimeSelection {
                span: time.range,
                lanes: time.tracks.iter().copied().collect(),
            }),
        }
    }

    pub fn apply_info(&mut self, info: &crate::edit::SelectionInfo<TrackId, ClipId>) {
        if let Some(time) = &info.time {
            let lanes: Vec<TrackId> = time.lanes.iter().copied().collect();
            self.select_time(time.span, &lanes);
        } else if !info.objects.is_empty() {
            let clips: Vec<(ClipId, TrackId)> = info
                .objects
                .iter()
                .map(|entry| (entry.object, entry.lane))
                .collect();
            self.select_clips(&clips);
        } else {
            self.clips.clear();
            self.time = None;
        }
    }
}

/// A curve selection scoped to one curve state.
///
/// Curve points do not have stable IDs yet. The fingerprint makes the selection
/// valid only for the curve it was produced from; reconcile clears it if the
/// curve changed without an explicit selection update.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CurveSelection {
    pub points: SelectionGroup<usize>,
    pub time: Option<RangeMus>,
    pub fingerprint: u64,
}

impl CurveSelection {
    pub fn clear(&mut self) {
        self.points.clear();
        self.time = None;
        self.fingerprint = 0;
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty() && self.time.is_none()
    }

    pub fn select_only(&mut self, index: usize, curve: &crate::Curve) {
        self.points.select_only(index);
        self.time = None;
        self.fingerprint = curve.fingerprint();
    }

    pub fn retain(&mut self, keep: impl FnMut(&usize) -> bool) {
        self.points.retain(keep);
    }
}

/// MIDI note editor selection for one clip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MidiSelection {
    pub clip_id: ClipId,
    pub notes: SelectionGroup<NoteId>,
    pub time: Option<RangeMus>,
}

impl MidiSelection {
    pub fn new(clip_id: ClipId) -> Self {
        Self {
            clip_id,
            notes: SelectionGroup::default(),
            time: None,
        }
    }
}

/// Audio event editor selection for one clip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioSelection {
    pub clip_id: ClipId,
    pub slices: SelectionGroup<SliceId>,
    pub time: Option<RangeMus>,
    pub gain: CurveSelection,
    pub pan: CurveSelection,
}

impl AudioSelection {
    pub fn new(clip_id: ClipId) -> Self {
        Self {
            clip_id,
            slices: SelectionGroup::default(),
            time: None,
            gain: CurveSelection::default(),
            pan: CurveSelection::default(),
        }
    }
}

/// Automation editor selection for one lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationSelection {
    pub lane_id: AutomationLaneId,
    pub curve: CurveSelection,
}

impl AutomationSelection {
    pub fn new(lane_id: AutomationLaneId) -> Self {
        Self {
            lane_id,
            curve: CurveSelection::default(),
        }
    }
}

/// The active bottom editor selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorSelection {
    Midi(MidiSelection),
    Audio(AudioSelection),
    Automation(AutomationSelection),
}

impl EditorSelection {
    pub fn clip_id(&self) -> Option<ClipId> {
        match self {
            Self::Midi(selection) => Some(selection.clip_id),
            Self::Audio(selection) => Some(selection.clip_id),
            Self::Automation(_) => None,
        }
    }

    pub fn lane_id(&self) -> Option<AutomationLaneId> {
        match self {
            Self::Automation(selection) => Some(selection.lane_id),
            Self::Midi(_) | Self::Audio(_) => None,
        }
    }
}

/// Canonical selection held by the workspace.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectSelection {
    pub arranger: ArrangerSelection,
    pub editor: Option<EditorSelection>,
}

impl ProjectSelection {
    pub fn clear(&mut self) {
        self.arranger.clear();
        self.editor = None;
    }

    pub fn clear_editor(&mut self) {
        self.editor = None;
    }

    pub fn is_empty(&self) -> bool {
        self.arranger.is_empty() && self.editor.is_none()
    }

    /// Removes references to objects that no longer exist.
    pub fn prune(&mut self, doc: &ProjectDoc) {
        self.arranger
            .tracks
            .retain(|track| doc.tracks.contains_key(track));
        self.arranger
            .clips
            .retain(|clip| doc.arranger.clips.contains_key(clip));
        self.arranger
            .devices
            .retain(|device| doc.devices.contains_key(device));
        if let Some(time) = &mut self.arranger.time {
            time.tracks.retain(|track| doc.tracks.contains_key(track));
            if time.tracks.is_empty() {
                self.arranger.time = None;
            }
        }

        self.editor = self.editor.take().and_then(|mut editor| {
            match &mut editor {
                EditorSelection::Midi(selection) => {
                    let clip = doc.arranger.clips.get(&selection.clip_id)?;
                    let ClipPayload::Midi(midi) = &clip.payload else {
                        return None;
                    };
                    selection
                        .notes
                        .retain(|note| midi.notes.iter().any(|item| item.id == *note));
                }
                EditorSelection::Audio(selection) => {
                    let clip = doc.arranger.clips.get(&selection.clip_id)?;
                    let ClipPayload::Audio(audio) = &clip.payload else {
                        return None;
                    };
                    selection
                        .slices
                        .retain(|slice| audio.slices.iter().any(|item| item.id == *slice));
                    prune_curve(&mut selection.gain, audio.gain_curve.as_ref());
                    prune_curve(&mut selection.pan, audio.pan_curve.as_ref());
                }
                EditorSelection::Automation(selection) => {
                    let lane = doc.automation.lanes.get(&selection.lane_id)?;
                    prune_curve(&mut selection.curve, Some(&lane.curve));
                }
            }
            Some(editor)
        });
    }
}

fn prune_curve(selection: &mut CurveSelection, curve: Option<&crate::Curve>) {
    let Some(curve) = curve else {
        selection.clear();
        return;
    };
    if selection.fingerprint != curve.fingerprint() {
        selection.clear();
        return;
    }
    selection.retain(|index| *index < curve.len());
}
