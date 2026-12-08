use std::sync::{Arc, Mutex};

use teilbar_ext::ExtensionError;
use tracing::{debug, info};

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
        let page = *self
            .page
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        debug!("navigation page read: {page:?}");
        Ok(page)
    }

    async fn select(&self, page: Page) -> Result<(), ExtensionError> {
        info!("navigation select: {page:?}");
        eprintln!("NAVIGATION: select {page:?}");
        *self
            .page
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = page;
        Ok(())
    }
}
