//! Native editor windows for Linux (X11) and Windows using winit.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use effekt_core::buffer::BusRange;
use effekt_core::{
    AudioBuffer, BusLayout, Error, EventList, Plugin, ProcessContext, ProcessStatus, Result,
    WindowHandle,
};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::platform::pump_events::EventLoopExtPumpEvents;
use winit::raw_window_handle::{
    HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle,
};
use winit::window::{Window, WindowId};

use crate::host::{WindowBackend, WindowBackendPreference};

static PLAYBACK_TOGGLE_PENDING: AtomicBool = AtomicBool::new(false);

struct PumpHandler {
    closed: Arc<Mutex<BTreeSet<WindowId>>>,
}

impl ApplicationHandler<()> for PumpHandler {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                if let Ok(mut closed) = self.closed.lock() {
                    closed.insert(window_id);
                }
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed
                    && event.logical_key == Key::Named(NamedKey::Space) =>
            {
                PLAYBACK_TOGGLE_PENDING.store(true, Ordering::Release);
            }
            _ => {}
        }
    }
}

/// Owns the process-wide winit event loop and selected Linux backend.
pub(crate) struct WinitHost {
    event_loop: Option<EventLoop<()>>,
    backend: WindowBackend,
    closed: Arc<Mutex<BTreeSet<WindowId>>>,
}

impl WinitHost {
    pub(crate) fn new(preference: WindowBackendPreference) -> Result<Self> {
        let preference =
            std::env::var("EFFEKT_PLUGIN_EDITOR_BACKEND").map_or(preference, |value| {
                match value.to_ascii_lowercase().as_str() {
                    "x11" => WindowBackendPreference::X11,
                    "wayland" => WindowBackendPreference::Wayland,
                    _ => preference,
                }
            });
        #[cfg(target_os = "linux")]
        let backend = match preference {
            WindowBackendPreference::X11 => WindowBackend::X11,
            WindowBackendPreference::Wayland => WindowBackend::Wayland,
            WindowBackendPreference::Auto => {
                if std::env::var_os("WAYLAND_DISPLAY").is_some() {
                    WindowBackend::Wayland
                } else {
                    WindowBackend::X11
                }
            }
        };
        #[cfg(target_os = "windows")]
        let backend = {
            let _ = preference;
            WindowBackend::Win32
        };

        #[cfg(target_os = "linux")]
        match backend {
            WindowBackend::X11 if std::env::var_os("DISPLAY").is_none() => {
                return Err(Error::Other(
                    "X11 editor backend requested but DISPLAY is not set".into(),
                ));
            }
            WindowBackend::Wayland if std::env::var_os("WAYLAND_DISPLAY").is_none() => {
                return Err(Error::Other(
                    "Wayland editor backend requested but WAYLAND_DISPLAY is not set".into(),
                ));
            }
            _ => {}
        }

        let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut builder = EventLoop::builder();
            #[cfg(target_os = "linux")]
            match backend {
                WindowBackend::X11 => {
                    use winit::platform::x11::EventLoopBuilderExtX11;
                    builder.with_x11();
                }
                WindowBackend::Wayland => {
                    use winit::platform::wayland::EventLoopBuilderExtWayland;
                    builder.with_wayland();
                }
                _ => {}
            }
            builder.build()
        }));
        let event_loop = match built {
            Ok(Ok(event_loop)) => event_loop,
            Ok(Err(error)) => {
                return Err(Error::Other(format!(
                    "initialize {} editor event loop: {error}",
                    backend_label(backend)
                )));
            }
            Err(_) => {
                return Err(Error::Other(format!(
                    "initialize {} editor event loop panicked",
                    backend_label(backend)
                )));
            }
        };
        Ok(Self {
            event_loop: Some(event_loop),
            backend,
            closed: Arc::new(Mutex::new(BTreeSet::new())),
        })
    }

    pub(crate) fn backend(&self) -> WindowBackend {
        self.backend
    }

    pub(crate) fn pump(&mut self) {
        let mut handler = PumpHandler {
            closed: Arc::clone(&self.closed),
        };
        if let Some(event_loop) = self.event_loop.as_mut() {
            let _ = event_loop.pump_app_events(Some(Duration::ZERO), &mut handler);
        }
    }

    pub(crate) fn create_window(&self, title: &str) -> Result<Window> {
        let event_loop = self
            .event_loop
            .as_ref()
            .ok_or_else(|| Error::Other("native window host is unavailable".into()))?;
        let attributes = Window::default_attributes()
            .with_title(title.to_owned())
            .with_inner_size(LogicalSize::new(760.0, 560.0))
            .with_resizable(true)
            .with_visible(false);
        #[allow(deprecated)]
        event_loop
            .create_window(attributes)
            .map_err(|error| Error::Other(format!("create plugin window: {error}")))
    }

    pub(crate) fn closed_handle(&self) -> Arc<Mutex<BTreeSet<WindowId>>> {
        Arc::clone(&self.closed)
    }
}

fn backend_label(backend: WindowBackend) -> &'static str {
    match backend {
        WindowBackend::AppKit => "AppKit",
        WindowBackend::X11 => "X11",
        WindowBackend::Wayland => "Wayland",
        WindowBackend::Win32 => "Win32",
    }
}

/// A native plugin editor window and its host-side editor plugin instance.
pub struct EditorWindow {
    plugin: Box<dyn Plugin<f32>>,
    window: Window,
    open: bool,
    background: bool,
    params: BTreeMap<u32, usize>,
    last_values: BTreeMap<u32, f64>,
    last_poll: Instant,
    window_size: (u32, u32),
    closed: Arc<Mutex<BTreeSet<WindowId>>>,
    sample_rate: f64,
    max_block_size: usize,
    scratch_input: [Vec<f32>; 2],
    scratch_output: [Vec<f32>; 2],
}

impl EditorWindow {
    /// Open a native editor window for an already-loaded plugin.
    ///
    /// # Errors
    /// Returns an error when the window host is unavailable, the plugin has no
    /// editor, or the editor rejects the platform window handle.
    pub fn open(
        host: &crate::host::WindowHost,
        mut plugin: Box<dyn Plugin<f32>>,
        title: &str,
        sample_rate: f64,
        max_block_size: usize,
    ) -> Result<Self> {
        let background = host.background();
        let sample_rate = sample_rate.max(1.0);
        let max_block_size = max_block_size.max(1);
        let layout = editor_layout(plugin.as_ref());
        let _ = plugin.activate(layout, sample_rate, max_block_size);

        let mut params = BTreeMap::new();
        let mut last_values = BTreeMap::new();
        for index in 0..plugin.parameter_count() {
            if let Ok(info) = plugin.parameter_info(index) {
                params.insert(info.id, index);
                if let Ok(value) = plugin.parameter_value(index) {
                    last_values.insert(info.id, value);
                }
            }
        }

        let window = host.winit().create_window(title)?;
        let closed = host.winit().closed_handle();
        let parent = parent_handle(&window)?;
        let Some(editor) = plugin.editor() else {
            return Err(Error::Other("plugin has no editor".into()));
        };
        if let Err(error) = editor.open(parent, window.scale_factor()) {
            editor.close();
            return Err(error);
        }
        let (plugin_size, resizable) = (
            editor.size().filter(|(w, h)| *w > 0 && *h > 0),
            editor.is_resizable(),
        );
        editor.show();
        let window_size = plugin_size.unwrap_or((760, 560));
        apply_window_size(&window, window_size, resizable);
        window.set_visible(true);
        if !background {
            window.focus_window();
            window.set_ime_allowed(true);
        }
        Ok(Self {
            plugin,
            window,
            open: true,
            background,
            params,
            last_values,
            last_poll: Instant::now(),
            window_size,
            closed,
            sample_rate,
            max_block_size,
            scratch_input: std::array::from_fn(|_| vec![0.0; max_block_size]),
            scratch_output: std::array::from_fn(|_| vec![0.0; max_block_size]),
        })
    }

    /// Bring the window to the front.
    pub fn focus(&self) {
        if self.open {
            self.window.set_visible(true);
            if !self.background {
                self.window.focus_window();
            }
        }
    }

    /// Drive one UI frame.
    pub fn pump(&mut self) {
        if !self.open {
            return;
        }
        let closed = self
            .closed
            .lock()
            .is_ok_and(|closed| closed.contains(&self.window.id()));
        if closed {
            self.close();
            return;
        }
        let (plugin_size, resizable) = if let Some(editor) = self.plugin.editor() {
            editor.on_idle();
            (
                editor.size().filter(|(w, h)| *w > 0 && *h > 0),
                editor.is_resizable(),
            )
        } else {
            (None, false)
        };
        if let Some(size) = plugin_size
            && size != self.window_size
        {
            apply_window_size(&self.window, size, resizable);
            self.window_size = size;
        }
    }

    /// `true` while the native window is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Current logical content size of the hosted editor window.
    #[must_use]
    pub fn size(&self) -> (u32, u32) {
        self.window_size
    }

    /// Returns and clears a playback-toggle request from the Space key.
    pub fn take_playback_toggle(&mut self) -> bool {
        PLAYBACK_TOGGLE_PENDING.swap(false, Ordering::AcqRel)
    }

    /// Set a plugin parameter by its raw plugin id.
    pub fn set_parameter(&mut self, id: u32, value: f64) {
        if let Some(index) = self.params.get(&id).copied() {
            let _ = self.plugin.set_parameter(index, value);
            self.last_values.insert(id, value);
        }
    }

    /// Snapshot the editor plugin's state.
    ///
    /// # Errors
    /// Returns the format wrapper's state-save error.
    pub fn save_state(&self) -> Result<Vec<u8>> {
        self.plugin.save_state()
    }

    /// Restore a state blob into the editor plugin.
    ///
    /// # Errors
    /// Returns the format wrapper's state-load error.
    pub fn load_state(&mut self, bytes: &[u8]) -> Result<()> {
        self.plugin.load_state(bytes)
    }

    /// Poll parameters changed by the plugin editor.
    pub fn poll_changes(&mut self) -> Vec<(u32, f64)> {
        if self.last_poll.elapsed() < Duration::from_millis(50) {
            return Vec::new();
        }
        self.last_poll = Instant::now();
        let mut changes = Vec::new();
        for (id, index) in &self.params {
            let Ok(value) = self.plugin.parameter_value(*index) else {
                continue;
            };
            let differs = self
                .last_values
                .get(id)
                .is_none_or(|previous| (previous - value).abs() > 1.0e-4);
            if differs {
                changes.push((*id, value));
                self.last_values.insert(*id, value);
            }
        }
        changes
    }

    /// Process one interleaved stereo block through the editor plugin.
    ///
    /// # Errors
    /// Returns an error when the block exceeds the activated maximum block size
    /// or when the plugin reports a process error.
    pub fn process_interleaved(&mut self, input: &[f32]) -> Result<()> {
        let frames = input.len() / 2;
        if frames == 0 {
            return Ok(());
        }
        if frames > self.max_block_size {
            return Err(Error::Other(format!(
                "editor monitor block of {frames} frames exceeds max block size {}",
                self.max_block_size
            )));
        }
        for channel in 0..2 {
            let scratch = &mut self.scratch_input[channel];
            scratch.fill(0.0);
            for frame in 0..frames {
                scratch[frame] = input[frame * 2 + channel];
            }
            self.scratch_output[channel][..frames].fill(0.0);
        }

        let input_refs: [&[f32]; 2] = [
            &self.scratch_input[0][..frames],
            &self.scratch_input[1][..frames],
        ];
        let (left, right) = self.scratch_output.split_at_mut(1);
        let mut output_refs: [&mut [f32]; 2] = [&mut left[0][..frames], &mut right[0][..frames]];
        let buses = [BusRange::new(0, 2)];
        let mut buffer = AudioBuffer::new(&input_refs, &mut output_refs, frames, &buses, &buses);
        let events = EventList::new();
        let mut output_events = EventList::new();
        let mut context = ProcessContext {
            sample_rate: self.sample_rate,
            max_block_size: self.max_block_size,
            transport: None,
            output_events: &mut output_events,
        };
        match self.plugin.process(&mut buffer, &events, &mut context)? {
            ProcessStatus::Error => Err(Error::Other("editor plugin process failed".into())),
            ProcessStatus::Continue | ProcessStatus::Sleep | ProcessStatus::Tail { .. } => Ok(()),
        }
    }

    /// Capture the plugin content area as PNG bytes.
    ///
    /// # Errors
    /// Returns an error when the window is closed or the platform capture API
    /// cannot produce an image.
    pub fn capture_png(&self) -> Result<Vec<u8>> {
        if !self.open {
            return Err(Error::Other("plugin editor window is closed".into()));
        }
        crate::capture::capture_png(&self.window)
    }

    fn close(&mut self) {
        if !self.open {
            return;
        }
        if let Some(editor) = self.plugin.editor() {
            editor.close();
        }
        if let Ok(mut closed) = self.closed.lock() {
            closed.remove(&self.window.id());
        }
        self.window.set_visible(false);
        self.open = false;
    }
}

impl Drop for EditorWindow {
    fn drop(&mut self) {
        self.close();
    }
}

pub(crate) fn parent_handle(window: &Window) -> Result<WindowHandle> {
    let handle = window
        .window_handle()
        .map_err(|error| Error::Other(format!("plugin window handle unavailable: {error}")))?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(WindowHandle::HWND(handle.hwnd.get() as *mut c_void)),
        RawWindowHandle::Xlib(handle) => Ok(WindowHandle::X11(
            u32::try_from(handle.window).map_or(0, u64::from),
        )),
        RawWindowHandle::Xcb(handle) => Ok(WindowHandle::X11(u64::from(handle.window.get()))),
        RawWindowHandle::Wayland(handle) => {
            let display = window.display_handle().map_err(|error| {
                Error::Other(format!("plugin display handle unavailable: {error}"))
            })?;
            let RawDisplayHandle::Wayland(display) = display.as_raw() else {
                return Err(Error::Other(
                    "Wayland window did not provide a Wayland display".into(),
                ));
            };
            Ok(WindowHandle::Wayland {
                display: display.display.as_ptr(),
                surface: handle.surface.as_ptr(),
            })
        }
        _ => Err(Error::Other(
            "plugin editor requires X11/Wayland on Linux or Win32 on Windows".into(),
        )),
    }
}

fn apply_window_size(window: &Window, (width, height): (u32, u32), resizable: bool) {
    let size = PhysicalSize::new(width, height);
    let _ = window.request_inner_size(size);
    window.set_resizable(resizable);
    if resizable {
        window.set_min_inner_size(None::<PhysicalSize<u32>>);
        window.set_max_inner_size(None::<PhysicalSize<u32>>);
    } else {
        window.set_min_inner_size(Some(size));
        window.set_max_inner_size(Some(size));
    }
}

fn editor_layout(plugin: &dyn Plugin<f32>) -> BusLayout {
    plugin
        .supported_layouts()
        .iter()
        .find(|layout| layout.total_input_channels() == 2 && layout.total_output_channels() == 2)
        .cloned()
        .unwrap_or_else(BusLayout::stereo)
}
