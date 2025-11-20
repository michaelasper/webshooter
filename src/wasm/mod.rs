use std::cell::RefCell;
use std::rc::Rc;

use glam::Vec3;
use wasm_bindgen::prelude::*;
use web_sys::{window, Storage};

use crate::engine::Game;
use crate::greeting;

mod app;
mod canvas;
mod input;
mod renderer;

pub const CANVAS_ID: &str = "webgpu-canvas";
const SAVE_KEY: &str = "webshooter.save";

thread_local! {
    static APP_INSTANCE: RefCell<Option<Rc<RefCell<app::App>>>> = RefCell::new(None);
}

#[wasm_bindgen(start)]
pub fn wasm_start() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub async fn run(new_game: bool) -> Result<(), JsValue> {
    let canvas = canvas::prepare_canvas(CANVAS_ID)?;
    log(&format!("{} - canvas ready", greeting()));

    let renderer = renderer::Renderer::new(canvas.clone()).await?;
    let input = input::InputController::new(&canvas)?;

    let mut game = Game::default();
    if new_game {
        clear_saved_position()?;
        let player = &mut game.state_mut().player;
        player.position = Vec3::new(0.0, 0.0, 5.0);
        player.yaw = std::f32::consts::PI;
        player.pitch = 0.0;
    } else if let Some(saved) = load_saved_state()? {
        let player = &mut game.state_mut().player;
        player.position = saved.position;
        player.yaw = saved.yaw;
        player.pitch = saved.pitch;
    } else {
        let player = &mut game.state_mut().player;
        player.position = Vec3::new(0.0, 0.0, 5.0);
        player.yaw = std::f32::consts::PI;
        player.pitch = 0.0;
    }

    let app = Rc::new(RefCell::new(app::App::new(renderer, game, input)));
    APP_INSTANCE.with(|slot| {
        *slot.borrow_mut() = Some(app.clone());
    });
    app::start_render_loop(app);

    Ok(())
}

#[wasm_bindgen]
pub fn save_game() -> Result<(), JsValue> {
    APP_INSTANCE.with(|slot| {
        if let Some(app) = slot.borrow().as_ref() {
            let pose = app.borrow().player_pose();
            save_state_to_storage(SaveState {
                position: pose.position,
                yaw: pose.yaw,
                pitch: pose.pitch,
            })
        } else {
            Err(JsValue::from_str("no active game to save"))
        }
    })
}

#[derive(Clone, Copy)]
struct SaveState {
    position: Vec3,
    yaw: f32,
    pitch: f32,
}

fn load_saved_state() -> Result<Option<SaveState>, JsValue> {
    let storage = local_storage()?;
    if let Some(value) = storage.get_item(SAVE_KEY)? {
        let parts: Vec<_> = value.split(',').collect();
        if parts.len() >= 3 {
            let x = parts[0].parse::<f32>().ok();
            let y = parts[1].parse::<f32>().ok();
            let z = parts[2].parse::<f32>().ok();
            let yaw = parts
                .get(3)
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(std::f32::consts::PI);
            let pitch = parts
                .get(4)
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.0);
            if let (Some(x), Some(y), Some(z)) = (x, y, z) {
                return Ok(Some(SaveState {
                    position: Vec3::new(x, y, z),
                    yaw,
                    pitch,
                }));
            }
        }
    }
    Ok(None)
}

fn save_state_to_storage(state: SaveState) -> Result<(), JsValue> {
    let storage = local_storage()?;
    let serialized = format!(
        "{},{},{},{},{}",
        state.position.x, state.position.y, state.position.z, state.yaw, state.pitch
    );
    storage.set_item(SAVE_KEY, &serialized)?;
    log(&format!(
        "Saved position to localStorage: ({:.2}, {:.2}, {:.2}) yaw {:.2} pitch {:.2}",
        state.position.x, state.position.y, state.position.z, state.yaw, state.pitch
    ));
    set_hud_text(&format!(
        "Saved at ({:.1}, {:.1}, {:.1}) yaw {:.1} pitch {:.1}",
        state.position.x, state.position.y, state.position.z, state.yaw, state.pitch
    ));
    Ok(())
}

fn clear_saved_position() -> Result<(), JsValue> {
    if let Ok(storage) = local_storage() {
        let _ = storage.remove_item(SAVE_KEY);
    }
    Ok(())
}

fn local_storage() -> Result<Storage, JsValue> {
    let win = window().ok_or_else(|| JsValue::from_str("missing window"))?;
    win.local_storage()?
        .ok_or_else(|| JsValue::from_str("no localStorage available"))
}

pub(crate) fn log(message: &str) {
    web_sys::console::log_1(&JsValue::from_str(message));
}

pub(crate) fn set_hud_text(text: &str) {
    if let Some(win) = window() {
        if let Some(doc) = win.document() {
            if let Some(elem) = doc.get_element_by_id("hud") {
                let _ = elem.set_text_content(Some(text));
            }
        }
    }
}

// The wasm tests run in a browser via `wasm-pack test --headless --chrome`.
#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::*;

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn canvas_id_constant() {
        assert_eq!(CANVAS_ID, "webgpu-canvas");
    }
}
