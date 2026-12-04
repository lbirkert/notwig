//! Small interleaved-sample helpers shared by import and export.

/// Duplicate every mono sample into an interleaved stereo frame.
pub(crate) fn duplicate_mono(samples: &[f32]) -> Vec<f32> {
    let mut out = Vec::with_capacity(samples.len() * 2);
    for sample in samples {
        out.push(*sample);
        out.push(*sample);
    }
    out
}
