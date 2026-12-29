use effekt_core::error::{Error, Result};
use effekt_core::info::{ParameterInfo, PresetInfo};

use objc2_audio_toolbox::{
    AUPreset, AudioComponentInstance, AudioUnitGetProperty, AudioUnitGetPropertyInfo,
    AudioUnitParameterID, AudioUnitParameterInfo, kAudioUnitProperty_FactoryPresets,
    kAudioUnitProperty_ParameterInfo, kAudioUnitProperty_ParameterList, kAudioUnitScope_Global,
    kAudioUnitScope_Input, kAudioUnitScope_Output,
};

use std::ptr;

/// A parameter together with the scope/element where the AU exposes it.
/// Global parameters live on element 0; some plugins expose parameters only
/// on an input or output bus element, and addressing them through Global
/// silently reads back the default value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AuParameter {
    pub(crate) id: AudioUnitParameterID,
    pub(crate) scope: u32,
    pub(crate) element: u32,
}

/// Query `kAudioUnitProperty_ParameterInfo` for one parameter.
pub(crate) unsafe fn fetch_parameter_info(
    unit: AudioComponentInstance,
    id: AudioUnitParameterID,
) -> Result<AudioUnitParameterInfo> {
    let mut info = AudioUnitParameterInfo {
        name: [0; 52],
        unitName: ptr::null(),
        clumpID: 0,
        cfNameString: ptr::null(),
        unit: objc2_audio_toolbox::AudioUnitParameterUnit::Generic,
        minValue: 0.0,
        maxValue: 0.0,
        defaultValue: 0.0,
        flags: objc2_audio_toolbox::AudioUnitParameterOptions::empty(),
    };
    #[allow(clippy::cast_possible_truncation)]
    let mut size = std::mem::size_of::<AudioUnitParameterInfo>() as u32;
    let status = unsafe {
        AudioUnitGetProperty(
            unit,
            kAudioUnitProperty_ParameterInfo,
            kAudioUnitScope_Global,
            id,
            ptr::NonNull::new_unchecked((&raw mut info).cast()),
            ptr::NonNull::new_unchecked(&raw mut size),
        )
    };
    if status != 0 {
        return Err(Error::Other(format!(
            "kAudioUnitProperty_ParameterInfo failed: OSStatus {status}"
        )));
    }
    Ok(info)
}

#[allow(clippy::cast_sign_loss)]
pub(crate) fn au_parameter_to_rack(
    id: AudioUnitParameterID,
    info: &AudioUnitParameterInfo,
) -> ParameterInfo {
    // CFNameString takes precedence over the 52-byte ASCII name
    // field — AU plugins set the latter to empty more often than
    // not since the introduction of CFString-based names.
    let name = if info.cfNameString.is_null() {
        // SAFETY: `info.name` is a NUL-terminated 52-byte ASCII
        // buffer per AU spec.
        let bytes: Vec<u8> = info
            .name
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as u8)
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    } else {
        // SAFETY: `info.cfNameString` is a +0 reference per AU
        // spec — we don't release it.
        let s = unsafe { &*info.cfNameString };
        s.to_string()
    };
    let unit_name = if info.unitName.is_null() {
        au_unit_name(info.unit).to_string()
    } else {
        let s = unsafe { &*info.unitName };
        s.to_string()
    };
    let raw_span = f64::from(info.maxValue) - f64::from(info.minValue);
    let rounded_span = raw_span.round();
    let has_value_strings = info
        .flags
        .contains(objc2_audio_toolbox::AudioUnitParameterOptions::Flag_ValuesHaveStrings);
    let integer_span = (raw_span - rounded_span).abs() <= 1.0e-4
        && rounded_span >= 1.0
        && rounded_span <= f64::from(u32::MAX);
    #[allow(clippy::cast_possible_truncation)]
    let span_steps = rounded_span.max(0.0).min(f64::from(u32::MAX)) as u32;
    let (step_count, enumerated) = match info.unit {
        objc2_audio_toolbox::AudioUnitParameterUnit::Boolean => (1, false),
        objc2_audio_toolbox::AudioUnitParameterUnit::Indexed => (span_steps, true),
        // Some AUs expose discrete/enumerated parameters through the generic
        // unit but flag their values as having strings. Treat those as
        // stepped enumerations so hosts do not interpolate between indices.
        _ if has_value_strings && integer_span => (span_steps, true),
        _ => (0, false),
    };
    let mut flags = au_param_flags_to_rack(info);
    if enumerated {
        flags |= effekt_core::info::ParameterFlags::ENUMERATED;
    }
    let logarithmic = info
        .flags
        .contains(objc2_audio_toolbox::AudioUnitParameterOptions::Flag_DisplayLogarithmic)
        || matches!(
            info.unit,
            objc2_audio_toolbox::AudioUnitParameterUnit::Hertz
                | objc2_audio_toolbox::AudioUnitParameterUnit::Seconds
                | objc2_audio_toolbox::AudioUnitParameterUnit::Milliseconds
                | objc2_audio_toolbox::AudioUnitParameterUnit::Rate
        );
    ParameterInfo {
        id,
        name: name.clone(),
        short_name: name,
        unit: unit_name,
        min: f64::from(info.minValue),
        max: f64::from(info.maxValue),
        default: f64::from(info.defaultValue),
        step_count,
        logarithmic,
        flags,
    }
}

fn au_unit_name(unit: objc2_audio_toolbox::AudioUnitParameterUnit) -> &'static str {
    use objc2_audio_toolbox::AudioUnitParameterUnit as Unit;
    match unit {
        Unit::Hertz | Unit::Rate => "Hz",
        Unit::Seconds => "s",
        Unit::Milliseconds => "ms",
        Unit::Decibels => "dB",
        Unit::Percent | Unit::Pan => "%",
        Unit::RelativeSemiTones | Unit::AbsoluteCents => "st",
        _ => "",
    }
}

fn au_param_flags_to_rack(info: &AudioUnitParameterInfo) -> effekt_core::info::ParameterFlags {
    use objc2_audio_toolbox::AudioUnitParameterOptions as Opt;
    let mut flags = effekt_core::info::ParameterFlags::empty();
    // AU treats most parameters as automatable by default; only
    // explicit MeterReadOnly takes that away.
    if info.flags.contains(Opt::Flag_MeterReadOnly) {
        flags |= effekt_core::info::ParameterFlags::READ_ONLY;
    } else {
        flags |= effekt_core::info::ParameterFlags::AUTOMATABLE;
    }
    if info.flags.contains(Opt::Flag_OmitFromPresets) {
        flags |= effekt_core::info::ParameterFlags::HIDDEN;
    }
    flags
}

/// Query `kAudioUnitProperty_FactoryPresets` and return one
/// [`PresetInfo`] per preset. The property hands us a `CFArrayRef`
/// of `AUPreset` structs — we copy the fields out and release the
/// array.
pub(crate) unsafe fn fetch_factory_presets(
    unit: AudioComponentInstance,
) -> Option<Vec<PresetInfo>> {
    use objc2_core_foundation::{CFArray, CFRetained};
    let mut presets: *const CFArray = ptr::null();
    let mut size = u32::try_from(std::mem::size_of::<*const CFArray>()).unwrap_or(0);
    let status = unsafe {
        AudioUnitGetProperty(
            unit,
            kAudioUnitProperty_FactoryPresets,
            kAudioUnitScope_Global,
            0,
            ptr::NonNull::new_unchecked((&raw mut presets).cast()),
            ptr::NonNull::new_unchecked(&raw mut size),
        )
    };
    if status != 0 || presets.is_null() {
        return None;
    }
    // CFArrayRef from FactoryPresets is owned per Apple docs —
    // we wrap in CFRetained so it's released on drop.
    let array = unsafe { CFRetained::from_raw(ptr::NonNull::new_unchecked(presets.cast_mut())) };
    let count = array.count();
    if count <= 0 {
        return Some(Vec::new());
    }
    #[allow(clippy::cast_sign_loss)]
    let count_usize = count as usize;
    let mut out = Vec::with_capacity(count_usize);
    for i in 0..count {
        // CFArrayGetValueAtIndex returns *const c_void — points
        // at an `AUPreset` struct living inside the CFArray.
        let value = unsafe { array.value_at_index(i) };
        if value.is_null() {
            continue;
        }
        let preset = unsafe { &*value.cast::<AUPreset>() };
        let name = if preset.presetName.is_null() {
            format!("Preset {}", preset.presetNumber)
        } else {
            unsafe { &*preset.presetName }.to_string()
        };
        #[allow(clippy::cast_sign_loss)]
        out.push(PresetInfo {
            index: i as usize,
            name,
            preset_number: preset.presetNumber,
        });
    }
    Some(out)
}

unsafe fn fetch_parameter_list(
    unit: AudioComponentInstance,
    scope: u32,
    element: u32,
) -> Vec<AudioUnitParameterID> {
    let mut size: u32 = 0;
    let info_status = unsafe {
        AudioUnitGetPropertyInfo(
            unit,
            kAudioUnitProperty_ParameterList,
            scope,
            element,
            &raw mut size,
            ptr::null_mut(),
        )
    };
    if info_status != 0 || size == 0 {
        return Vec::new();
    }
    let count = (size as usize) / std::mem::size_of::<AudioUnitParameterID>();
    let mut ids: Vec<AudioUnitParameterID> = vec![0; count];
    let mut io_size = size;
    let get_status = unsafe {
        AudioUnitGetProperty(
            unit,
            kAudioUnitProperty_ParameterList,
            scope,
            element,
            ptr::NonNull::new_unchecked(ids.as_mut_ptr().cast()),
            ptr::NonNull::new_unchecked(&raw mut io_size),
        )
    };
    if get_status != 0 {
        return Vec::new();
    }
    ids.truncate(io_size as usize / std::mem::size_of::<AudioUnitParameterID>());
    ids
}

/// Query `kAudioUnitProperty_ParameterList` for the global scope and the
/// main input/output bus elements. Returns an empty vec when the plugin
/// exposes no parameters. `set_parameter` verifies and can relocate a
/// parameter to another scope/element when it was only listed globally.
pub(crate) unsafe fn fetch_parameters(unit: AudioComponentInstance) -> Vec<AuParameter> {
    let mut params: Vec<AuParameter> = Vec::new();
    let domains = [
        (kAudioUnitScope_Global, 0u32),
        (kAudioUnitScope_Input, 0u32),
        (kAudioUnitScope_Output, 0u32),
    ];
    for (scope, element) in domains {
        for id in unsafe { fetch_parameter_list(unit, scope, element) } {
            if !params.iter().any(|existing| existing.id == id) {
                params.push(AuParameter { id, scope, element });
            }
        }
    }
    params
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2_audio_toolbox::{AudioUnitParameterOptions, AudioUnitParameterUnit};

    fn info(unit: AudioUnitParameterUnit, min: f32, max: f32) -> AudioUnitParameterInfo {
        AudioUnitParameterInfo {
            name: [0; 52],
            unitName: ptr::null(),
            clumpID: 0,
            cfNameString: ptr::null(),
            unit,
            minValue: min,
            maxValue: max,
            defaultValue: min,
            flags: AudioUnitParameterOptions::empty(),
        }
    }

    #[test]
    fn boolean_units_become_single_step_parameters() {
        let rack = au_parameter_to_rack(1, &info(AudioUnitParameterUnit::Boolean, 0.0, 1.0));
        assert_eq!(rack.step_count, 1);
        assert!(
            !rack
                .flags
                .contains(effekt_core::info::ParameterFlags::ENUMERATED)
        );
    }

    #[test]
    fn indexed_units_become_enumerations() {
        let rack = au_parameter_to_rack(2, &info(AudioUnitParameterUnit::Indexed, 0.0, 2.0));
        assert_eq!(rack.step_count, 2);
        assert!(
            rack.flags
                .contains(effekt_core::info::ParameterFlags::ENUMERATED)
        );
    }

    #[test]
    fn frequency_units_get_logarithmic_normalization() {
        let rack = au_parameter_to_rack(3, &info(AudioUnitParameterUnit::Hertz, 20.0, 20_000.0));
        assert!(rack.logarithmic);
        assert_eq!(rack.unit, "Hz");
    }
}
