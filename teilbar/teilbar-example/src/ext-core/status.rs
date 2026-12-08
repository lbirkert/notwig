use teilbar_ext::ExtensionError;

use crate::ext_core::contract::Status;

/// One footer contribution.
pub struct VersionStatus;

impl Status for VersionStatus {
    async fn text(&self) -> Result<String, ExtensionError> {
        Ok("Teilbar 1.0".into())
    }
}

/// A reusable footer contribution. Registering this type twice creates two
/// distinct implementations through the runtime's id counter.
pub struct CountStatus {
    text: String,
}

impl CountStatus {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

impl Status for CountStatus {
    async fn text(&self) -> Result<String, ExtensionError> {
        Ok(self.text.clone())
    }
}
