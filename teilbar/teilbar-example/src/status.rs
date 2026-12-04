use teilbar_ext::{ExtensionError, teilbar_ext_impl};

/// One footer contribution.
pub struct VersionStatus;

#[teilbar_ext_impl(crate::contract::Status)]
impl VersionStatus {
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

#[teilbar_ext_impl(crate::contract::Status)]
impl CountStatus {
    async fn text(&self) -> Result<String, ExtensionError> {
        Ok(self.text.clone())
    }
}
