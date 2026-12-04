pub(crate) mod storage;

use js_sys::{Array, Function, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::HtmlCanvasElement;

use crate::gui::NotwigApp;

/// JavaScript-facing handle that owns one browser application runner.
#[wasm_bindgen]
pub struct WebApp {
    runner: eframe::WebRunner,
}

impl Default for WebApp {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl WebApp {
    /// Creates a new runner and initializes browser logging.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        eframe::WebLogger::init(log::LevelFilter::Info).ok();
        Self {
            runner: eframe::WebRunner::new(),
        }
    }

    /// Starts the application on `canvas`.
    #[wasm_bindgen]
    pub async fn start(&self, canvas: HtmlCanvasElement) -> Result<(), JsValue> {
        self.runner
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(create_app(cc)))),
            )
            .await
    }

    /// Enables audio from a user-gesture handler.
    #[wasm_bindgen]
    pub fn enable_audio(&self) {
        if let Some(mut app) = self.runner.app_mut::<NotwigApp>() {
            app.enable_audio();
        }
    }

    /// Returns whether the application runner has panicked.
    #[wasm_bindgen]
    pub fn has_panicked(&self) -> bool {
        self.runner.has_panicked()
    }

    /// Returns the panic message when the application runner has panicked.
    #[wasm_bindgen]
    pub fn panic_message(&self) -> Option<String> {
        self.runner.panic_summary().map(|summary| summary.message())
    }
}

pub fn create_app(cc: &eframe::CreationContext<'_>) -> NotwigApp {
    crate::logging::init();
    let mut app = NotwigApp::new_web();
    app.configure(&cc.egui_ctx);
    app
}

pub(crate) fn take_drag_pointer() -> Option<egui::Pos2> {
    let window = web_sys::window()?;
    let function = Reflect::get(&window, &JsValue::from_str("__notwigTakeDragPos")).ok()?;
    let function: Function = function.dyn_into().ok()?;
    let value = function.call0(&window).ok()?;
    let array: Array = value.dyn_into().ok()?;
    let x = array.get(0).as_f64()? as f32;
    let y = array.get(1).as_f64()? as f32;
    Some(egui::pos2(x, y))
}
