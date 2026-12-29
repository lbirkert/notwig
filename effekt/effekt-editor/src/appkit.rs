use std::ffi::CString;

use effekt_core::{Error, Result};
use objc2::msg_send;
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSPoint, NSRect, NSSize};

pub fn prepare_appkit(background: bool) {
    let Some(app_class) = AnyClass::get(c"NSApplication") else {
        return;
    };
    unsafe {
        let app: *mut AnyObject = msg_send![app_class, sharedApplication];
        if app.is_null() {
            return;
        }
        // The activation policy must be chosen before finishLaunching. Switching
        // from accessory to regular afterwards leaves window controls visible
        // but non-interactive on unbundled helper processes.
        let policy = if background { 1isize } else { 0isize };
        let _: bool = msg_send![app, setActivationPolicy: policy];
        let _: () = msg_send![app, finishLaunching];
    }
}

pub fn pump_appkit() {
    let Some(app_class) = AnyClass::get(c"NSApplication") else {
        return;
    };
    let Some(date_class) = AnyClass::get(c"NSDate") else {
        return;
    };
    let Some(string_class) = AnyClass::get(c"NSString") else {
        return;
    };
    unsafe {
        let app: *mut AnyObject = msg_send![app_class, sharedApplication];
        if app.is_null() {
            return;
        }
        let mode: *mut AnyObject =
            msg_send![string_class, stringWithUTF8String: c"NSDefaultRunLoopMode".as_ptr()];
        let past: *mut AnyObject = msg_send![date_class, distantPast];
        if !mode.is_null() && !past.is_null() {
            // NSRunLoop alone never drains NSApplication's event queue. Send
            // queued events through NSApplication so window controls and plugin
            // views receive mouse and keyboard input.
            for _ in 0..256 {
                let event: *mut AnyObject = msg_send![
                    app,
                    nextEventMatchingMask: usize::MAX,
                    untilDate: past,
                    inMode: mode,
                    dequeue: true
                ];
                if event.is_null() {
                    break;
                }
                let _: () = msg_send![app, sendEvent: event];
            }
            let _: () = msg_send![app, updateWindows];
        }
    }
    if let Some(run_loop_class) = AnyClass::get(c"NSRunLoop") {
        unsafe {
            let run_loop: *mut AnyObject = msg_send![run_loop_class, currentRunLoop];
            let date: *mut AnyObject =
                msg_send![date_class, dateWithTimeIntervalSinceNow: 0.004_f64];
            if !run_loop.is_null() && !date.is_null() {
                let _: () = msg_send![run_loop, runUntilDate: date];
            }
        }
    }
}

pub(super) fn activate_app() {
    if let Some(running_class) = AnyClass::get(c"NSRunningApplication") {
        unsafe {
            let current: *mut AnyObject = msg_send![running_class, currentApplication];
            if !current.is_null() {
                // NSApplicationActivateAllWindows | NSApplicationActivateIgnoringOtherApps
                let _: bool = msg_send![current, activateWithOptions: 3usize];
            }
        }
    }
    let Some(app_class) = AnyClass::get(c"NSApplication") else {
        return;
    };
    unsafe {
        let app: *mut AnyObject = msg_send![app_class, sharedApplication];
        if !app.is_null() {
            let _: () = msg_send![app, activateIgnoringOtherApps: true];
        }
    }
}

pub(super) unsafe fn enable_window_controls(window: *mut AnyObject) {
    if window.is_null() {
        return;
    }
    for button in [0isize, 1, 2] {
        let control: *mut AnyObject = unsafe { msg_send![window, standardWindowButton: button] };
        if !control.is_null() {
            unsafe {
                let _: () = msg_send![control, setHidden: false];
                let _: () = msg_send![control, setEnabled: true];
            }
        }
    }
}

pub(super) fn key_window() -> *mut AnyObject {
    let Some(app_class) = AnyClass::get(c"NSApplication") else {
        return std::ptr::null_mut();
    };
    let app: *mut AnyObject = unsafe { msg_send![app_class, sharedApplication] };
    if app.is_null() {
        return std::ptr::null_mut();
    }
    unsafe { msg_send![app, keyWindow] }
}

pub(super) unsafe fn release_window(window: *mut AnyObject) {
    if !window.is_null() {
        unsafe {
            let _: () = msg_send![window, release];
        }
    }
}

pub(super) unsafe fn lock_window_size(
    window: *mut AnyObject,
    (width, height): (u32, u32),
    resizable: bool,
) {
    let size = NSSize::new(f64::from(width), f64::from(height));
    unsafe {
        let _: () = msg_send![window, setContentSize: size];
        if !resizable {
            let _: () = msg_send![window, setContentMinSize: size];
            let _: () = msg_send![window, setContentMaxSize: size];
        }
    }
}

pub(super) unsafe fn create_window(
    title: &str,
    width: f64,
    height: f64,
    background: bool,
) -> Result<*mut AnyObject> {
    // Titled windows keep the standard close, miniaturize, and zoom controls
    // functional. NSWindowStyleMaskBorderless is zero, so never set it.
    const TITLED: usize = 1 << 0;
    const CLOSABLE: usize = 1 << 1;
    const MINIATURIZABLE: usize = 1 << 2;
    const RESIZABLE: usize = 1 << 3;
    const NONACTIVATING_PANEL: usize = 1 << 7;
    if !background {
        activate_app();
    }
    let class_name = if background { c"NSPanel" } else { c"NSWindow" };
    let window_class = AnyClass::get(class_name)
        .ok_or_else(|| Error::Other(format!("{class_name:?} is unavailable")))?;
    let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, height));
    let style = TITLED
        | CLOSABLE
        | MINIATURIZABLE
        | RESIZABLE
        | if background { NONACTIVATING_PANEL } else { 0 };
    let allocated: *mut AnyObject = unsafe { msg_send![window_class, alloc] };
    if allocated.is_null() {
        return Err(Error::Other("could not allocate NSWindow".into()));
    }
    let window: *mut AnyObject = unsafe {
        msg_send![
            allocated,
            initWithContentRect: rect,
            styleMask: style,
            backing: 2usize,
            defer: false
        ]
    };
    if window.is_null() {
        unsafe {
            let _: () = msg_send![allocated, release];
        }
        return Err(Error::Other("could not create NSWindow".into()));
    }
    if !background {
        activate_app();
    }
    unsafe {
        let _: () = msg_send![window, setReleasedWhenClosed: false];
        // Plugin editors float above the host application's normal windows.
        let _: () = msg_send![window, setLevel: 3isize];
        let _: () = msg_send![window, setHidesOnDeactivate: false];
        let _: () = msg_send![window, setIgnoresMouseEvents: background];
        let _: () = msg_send![window, setAcceptsMouseMovedEvents: !background];
        if background {
            let _: () = msg_send![window, setFloatingPanel: true];
            let _: () = msg_send![window, setBecomesKeyOnlyIfNeeded: true];
        }
    }
    if let Ok(title) = CString::new(title)
        && let Some(string_class) = AnyClass::get(c"NSString")
    {
        let ns_title: *mut AnyObject =
            unsafe { msg_send![string_class, stringWithUTF8String: title.as_ptr()] };
        if !ns_title.is_null() {
            unsafe {
                let _: () = msg_send![window, setTitle: ns_title];
            }
        }
    }
    // Standard traffic-light buttons can render as disabled when an accessory
    // process creates a window before it is active. Explicitly enable them.
    unsafe {
        enable_window_controls(window);
    }
    Ok(window)
}

/// Move direct editor subviews that exactly match the reported editor size back
/// to the content origin.
///
/// VST2 and VST3 plugin views are often added with autolayout/autoresizing
/// masks. Resizing the host window after attaching them can leave the plugin
/// view at a stale origin, shifting the entire UI. Nested plugin subviews are
/// left untouched.
pub(super) unsafe fn normalize_editor_subviews(
    content: *mut AnyObject,
    (width, height): (u32, u32),
) {
    if content.is_null() {
        return;
    }
    let subviews: *mut AnyObject = unsafe { msg_send![content, subviews] };
    if subviews.is_null() {
        return;
    }
    let count: usize = unsafe { msg_send![subviews, count] };
    let bounds: NSRect = unsafe { msg_send![content, bounds] };
    let content_height = bounds.size.height;
    let flipped: bool = unsafe { msg_send![content, isFlipped] };
    let mut dominant: Option<(*mut AnyObject, NSRect, f64)> = None;
    for index in 0..count {
        let subview: *mut AnyObject = unsafe { msg_send![subviews, objectAtIndex: index] };
        if subview.is_null() {
            continue;
        }
        let frame: NSRect = unsafe { msg_send![subview, frame] };
        let width_covers = frame.size.width >= f64::from(width) * 0.5 - 2.0;
        let height_sane = frame.size.height >= f64::from(height) * 0.25;
        let area = frame.size.width * frame.size.height;
        if width_covers && height_sane && dominant.is_none_or(|(_, _, best)| area > best) {
            dominant = Some((subview, frame, area));
        }
    }
    if let Some((subview, mut frame, _)) = dominant {
        // AppKit's default coordinate system is bottom-left. Top-align the
        // dominant plugin view so a shorter view is not anchored to the bottom
        // (which looks shifted down relative to the window). Plugins whose
        // view is taller than the content keep their top edge aligned too.
        let y = if flipped {
            0.0
        } else {
            content_height - frame.size.height
        };
        if frame.origin.x != 0.0 || frame.origin.y != y {
            frame.origin = NSPoint::new(0.0, y);
            unsafe {
                let _: () = msg_send![subview, setFrame: frame];
            }
        }
    }
}

/// Render the window's content view to PNG bytes.
///
/// Uses `NSBitmapImageRep`'s caching-display path so the capture does not
/// require screen-recording permission. Some GPU/layer-backed plugin editors
/// may not draw into the offscreen bitmap; callers should treat a blank image
/// as a capture limitation rather than a plugin failure.
pub(super) unsafe fn capture_window_png(window: *mut AnyObject) -> Result<Vec<u8>> {
    // NSBitmapImageFileTypePNG is 4 on every supported macOS release.
    const NS_BITMAP_IMAGE_FILE_TYPE_PNG: usize = 4;
    if window.is_null() {
        return Err(Error::Other("cannot capture a null window".into()));
    }
    let content: *mut AnyObject = unsafe { msg_send![window, contentView] };
    if content.is_null() {
        return Err(Error::Other("window has no content view".into()));
    }
    let bounds: NSRect = unsafe { msg_send![content, bounds] };
    let rep: *mut AnyObject =
        unsafe { msg_send![content, bitmapImageRepForCachingDisplayInRect: bounds] };
    if rep.is_null() {
        return Err(Error::Other(
            "plugin view could not create a bitmap image representation".into(),
        ));
    }
    unsafe {
        let _: () = msg_send![content, cacheDisplayInRect: bounds, toBitmapImageRep: rep];
    }
    let Some(dictionary_class) = AnyClass::get(c"NSDictionary") else {
        return Err(Error::Other("NSDictionary is unavailable".into()));
    };
    let properties: *mut AnyObject = unsafe { msg_send![dictionary_class, dictionary] };
    if properties.is_null() {
        return Err(Error::Other(
            "could not allocate an empty image properties dictionary".into(),
        ));
    }
    let data: *mut AnyObject = unsafe {
        msg_send![
            rep,
            representationUsingType: NS_BITMAP_IMAGE_FILE_TYPE_PNG,
            properties: properties
        ]
    };
    if data.is_null() {
        return Err(Error::Other(
            "plugin view could not encode its bitmap as PNG".into(),
        ));
    }
    let length: usize = unsafe { msg_send![data, length] };
    // `-[NSData bytes]` is declared as `const void *`. Declaring the return as
    // `*const u8` makes objc2 check for `*` (char pointer) and panic because
    // the runtime method signature is `^v` (void pointer).
    let bytes: *const std::ffi::c_void = unsafe { msg_send![data, bytes] };
    if length == 0 || bytes.is_null() {
        return Err(Error::Other("plugin view produced an empty PNG".into()));
    }
    let png = unsafe { std::slice::from_raw_parts(bytes.cast::<u8>(), length) }.to_vec();
    Ok(png)
}
