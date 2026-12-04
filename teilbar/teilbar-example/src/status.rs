use teilbar_ext::{ExtensionError, Task};

use crate::contract::Status;

/// One footer contribution.
pub struct VersionStatus;

impl Status for VersionStatus {
    fn text(&self) -> Task<Result<String, ExtensionError>> {
        Task::ready(Ok("Teilbar 1.0".into()))
    }
}

/// A second footer contribution.
pub struct CountStatus;

impl Status for CountStatus {
    fn text(&self) -> Task<Result<String, ExtensionError>> {
        Task::ready(Ok("5 regions · 6 points".into()))
    }
}
