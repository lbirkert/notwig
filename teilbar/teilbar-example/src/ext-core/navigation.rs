use std::sync::{Arc, Mutex};

use teilbar_ext::ExtensionError;

use crate::ext_core::contract::{Navigation, Page};

/// Single provider of the application's navigation state.
pub struct NavigationService {
    page: Arc<Mutex<Page>>,
}

impl NavigationService {
    #[must_use]
    pub fn new() -> Self {
        Self {
            page: Arc::new(Mutex::new(Page::Home)),
        }
    }
}

impl Default for NavigationService {
    fn default() -> Self {
        Self::new()
    }
}

impl Navigation for NavigationService {
    async fn page(&self) -> Result<Page, ExtensionError> {
        Ok(*self
            .page
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner))
    }

    async fn select(&self, page: Page) -> Result<(), ExtensionError> {
        *self
            .page
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = page;
        Ok(())
    }
}
