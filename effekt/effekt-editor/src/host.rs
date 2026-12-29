//! Process-wide native window backend.

use effekt_core::Result;

/// Native window backend selected for plugin editor hosting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowBackend {
    /// macOS `AppKit`.
    AppKit,
    /// Linux `X11`.
    X11,
    /// Linux `Wayland`.
    Wayland,
    /// Windows `Win32`.
    Win32,
}

/// Backend preference when creating a [`WindowHost`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WindowBackendPreference {
    /// Prefer Wayland when available on Linux, otherwise use the platform default.
    #[default]
    Auto,
    /// Force X11 on Linux.
    X11,
    /// Force Wayland on Linux.
    Wayland,
}

/// Options for [`WindowHost::with_options`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WindowHostOptions {
    /// Linux backend preference. Ignored on macOS and Windows.
    pub backend: WindowBackendPreference,
    /// Open editors without activating the host app or taking keyboard/mouse focus.
    ///
    /// On macOS this uses non-activating `NSPanel` windows that ignore mouse events
    /// and are shown without making the application or window key.
    pub background: bool,
}

#[cfg(target_os = "macos")]
pub struct WindowHost {
    background: bool,
}

#[cfg(target_os = "macos")]
impl WindowHost {
    /// Create the AppKit window host. Must be called on the process main thread.
    ///
    /// # Errors
    /// Currently infallible on macOS.
    pub fn new() -> Result<Self> {
        Self::with_options(WindowHostOptions::default())
    }

    /// Create the AppKit window host with options.
    ///
    /// # Errors
    /// Currently infallible on macOS.
    pub fn with_options(options: WindowHostOptions) -> Result<Self> {
        crate::appkit::prepare_appkit(options.background);
        Ok(Self {
            background: options.background,
        })
    }

    pub(crate) fn background(&self) -> bool {
        self.background
    }

    /// Selected backend.
    #[must_use]
    pub fn backend(&self) -> WindowBackend {
        WindowBackend::AppKit
    }

    /// Pump pending AppKit events.
    pub fn pump(&mut self) {
        crate::appkit::pump_appkit();
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub struct WindowHost {
    inner: crate::winit_window::WinitHost,
    background: bool,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl WindowHost {
    /// Create the platform window host. Must be called on the process main thread.
    ///
    /// # Errors
    /// Returns an error when the display connection/window system cannot be
    /// initialized. Only one window host can exist per process.
    pub fn new() -> Result<Self> {
        Self::with_options(WindowHostOptions::default())
    }

    /// Create the platform window host with an explicit backend preference.
    ///
    /// # Errors
    /// Returns an error when the requested backend or the default display
    /// connection is unavailable. Only one window host can exist per process.
    pub fn with_options(options: WindowHostOptions) -> Result<Self> {
        Ok(Self {
            inner: crate::winit_window::WinitHost::new(options.backend)?,
            background: options.background,
        })
    }

    pub(crate) fn background(&self) -> bool {
        self.background
    }

    /// Selected backend.
    #[must_use]
    pub fn backend(&self) -> WindowBackend {
        self.inner.backend()
    }

    /// Pump pending window-system events without blocking.
    pub fn pump(&mut self) {
        self.inner.pump();
    }

    pub(crate) fn winit(&self) -> &crate::winit_window::WinitHost {
        &self.inner
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub struct WindowHost {
    _private: (),
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
impl WindowHost {
    /// Native editor windows are unsupported on this target.
    ///
    /// # Errors
    /// Always returns an error.
    pub fn new() -> Result<Self> {
        Err(effekt_core::Error::Other(
            "native plugin editor windows are unavailable on this platform".into(),
        ))
    }

    /// Native editor windows are unsupported on this target.
    ///
    /// # Errors
    /// Always returns an error.
    pub fn with_options(_options: WindowHostOptions) -> Result<Self> {
        Self::new()
    }

    /// Selected backend.
    #[must_use]
    pub fn backend(&self) -> WindowBackend {
        WindowBackend::X11
    }

    /// No-op.
    pub fn pump(&mut self) {}
}
