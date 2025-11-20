use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{window, HtmlCanvasElement};

pub fn prepare_canvas(id: &str) -> Result<HtmlCanvasElement, JsValue> {
    let document = window()
        .ok_or_else(|| JsValue::from_str("missing window"))?
        .document()
        .ok_or_else(|| JsValue::from_str("missing document"))?;

    if let Some(existing) = document.get_element_by_id(id) {
        return existing
            .dyn_into::<HtmlCanvasElement>()
            .map_err(|_| JsValue::from_str("element with id exists but is not a canvas"));
    }

    let canvas: HtmlCanvasElement = document
        .create_element("canvas")?
        .dyn_into()
        .map_err(|_| JsValue::from_str("failed to convert element into canvas"))?;

    canvas.set_id(id);
    // Full-viewport canvas; resize will be handled by JS when integrating swapchain.
    if let Some(win) = window() {
        let dpr = win.device_pixel_ratio();
        let width = (win.inner_width()?.as_f64().unwrap_or(1280.0) * dpr) as u32;
        let height = (win.inner_height()?.as_f64().unwrap_or(720.0) * dpr) as u32;
        canvas.set_width(width);
        canvas.set_height(height);
    }

    canvas
        .style()
        .set_css_text(
            "position: fixed; inset: 0; width: 100vw; height: 100vh; border: none; margin: 0; padding: 0; outline: none; background: #0b1020;",
        );

    document
        .body()
        .ok_or_else(|| JsValue::from_str("missing document body"))?
        .append_child(&canvas)?;

    Ok(canvas)
}
