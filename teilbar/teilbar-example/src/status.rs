use teilbar_ext::{ExtensionError, teilbar_ext_impl};

/// One footer contribution.
pub struct VersionStatus;

#[teilbar_ext_impl(crate::contract::Status)]
impl VersionStatus {
    async fn text(&self) -> Result<String, ExtensionError> {
        Ok("Teilbar 1.0".into())
    }
}

/// A second footer contribution.
pub struct CountStatus;

#[teilbar_ext_impl(crate::contract::Status)]
impl CountStatus {
    async fn text(&self) -> Result<String, ExtensionError> {
        Ok("5 regions · 6 points".into())
    }
}
