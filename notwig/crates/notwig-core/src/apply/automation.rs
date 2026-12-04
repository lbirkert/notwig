use crate::CoreError;
use crate::automation::AutomationLane;
use crate::curve::Curve;
use crate::domain::ProjectDoc;
use crate::ids::AutomationLaneId;

use super::dispatch::Changes;

pub(super) fn create_lane(
    doc: &mut ProjectDoc,
    lane: AutomationLane,
    changes: &mut Changes,
) -> Result<(), CoreError> {
    lane.validate()?;
    if !doc.tracks.contains_key(&lane.track_id) {
        return Err(CoreError::ValidationFailed {
            reason: "automation lane references a missing track".into(),
        });
    }
    if let crate::automation::AutomationTarget::Device { device_id, .. } = lane.target
        && !doc.devices.contains_key(&device_id)
    {
        return Err(CoreError::ValidationFailed {
            reason: "automation lane references a missing device".into(),
        });
    }
    if doc.automation.lanes.contains_key(&lane.id) {
        return Err(CoreError::DuplicateId {
            id: lane.id.to_string(),
        });
    }
    if doc.automation.find(lane.track_id, lane.target).is_some() {
        return Err(CoreError::ValidationFailed {
            reason: "an automation lane already exists for this parameter".into(),
        });
    }
    let track_id = lane.track_id;
    doc.automation.lanes.insert(lane.id, lane);
    changes.track(track_id);
    Ok(())
}

pub(super) fn set_curve(
    doc: &mut ProjectDoc,
    lane_id: AutomationLaneId,
    curve: Curve,
    changes: &mut Changes,
) -> Result<(), CoreError> {
    let Some(existing) = doc.automation.lanes.get(&lane_id).cloned() else {
        return Err(CoreError::ValidationFailed {
            reason: "automation lane does not exist".into(),
        });
    };
    let mut updated = existing;
    updated.curve = curve;
    updated.validate()?;
    let track_id = updated.track_id;
    doc.automation.lanes.insert(lane_id, updated);
    changes.track(track_id);
    Ok(())
}

pub(super) fn delete_lane(
    doc: &mut ProjectDoc,
    lane_id: AutomationLaneId,
    changes: &mut Changes,
) -> Result<(), CoreError> {
    let Some(lane) = doc.automation.lanes.remove(&lane_id) else {
        return Err(CoreError::ValidationFailed {
            reason: "automation lane does not exist".into(),
        });
    };
    changes.track(lane.track_id);
    Ok(())
}
