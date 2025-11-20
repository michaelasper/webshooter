use std::cell::RefCell;
use std::rc::Rc;

use glam::Vec2;
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::{window, HtmlCanvasElement, KeyboardEvent, MouseEvent};

use crate::engine::InputFrame;

const LOOK_SENSITIVITY: f32 = 0.002;

#[derive(Default)]
struct InputState {
    forward: bool,
    back: bool,
    left: bool,
    right: bool,
    jump: bool,
    sprint: bool,
    crouch: bool,
    pointer_locked: bool,
    look_delta: Vec2,
    fire_once: bool,
}

pub struct InputController {
    state: Rc<RefCell<InputState>>,
    _listeners: Vec<Closure<dyn FnMut(web_sys::Event)>>,
}

impl InputController {
    pub fn new(canvas: &HtmlCanvasElement) -> Result<Self, JsValue> {
        let state = Rc::new(RefCell::new(InputState::default()));
        let mut listeners: Vec<Closure<dyn FnMut(web_sys::Event)>> = Vec::new();

        let window = window().ok_or_else(|| JsValue::from_str("missing window"))?;
        let document = window
            .document()
            .ok_or_else(|| JsValue::from_str("missing document"))?;

        // Key down.
        {
            let state = state.clone();
            let closure = Closure::wrap(Box::new(move |event: web_sys::Event| {
                let event: KeyboardEvent = event.unchecked_into();
                if event.repeat() {
                    return;
                }
                apply_key(&mut state.borrow_mut(), &event.code(), true);
            }) as Box<dyn FnMut(_)>);
            window
                .add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref())
                .map_err(|e| JsValue::from(e))?;
            listeners.push(closure);
        }

        // Key up.
        {
            let state = state.clone();
            let closure = Closure::wrap(Box::new(move |event: web_sys::Event| {
                let event: KeyboardEvent = event.unchecked_into();
                apply_key(&mut state.borrow_mut(), &event.code(), false);
            }) as Box<dyn FnMut(_)>);
            window
                .add_event_listener_with_callback("keyup", closure.as_ref().unchecked_ref())
                .map_err(|e| JsValue::from(e))?;
            listeners.push(closure);
        }

        // Mouse move (used for look when pointer locked).
        {
            let state = state.clone();
            let closure = Closure::wrap(Box::new(move |event: web_sys::Event| {
                let event: MouseEvent = event.unchecked_into();
                let mut state = state.borrow_mut();
                if !state.pointer_locked {
                    return;
                }
                state.look_delta.x += event.movement_x() as f32 * LOOK_SENSITIVITY;
                state.look_delta.y += event.movement_y() as f32 * LOOK_SENSITIVITY;
            }) as Box<dyn FnMut(_)>);
            window
                .add_event_listener_with_callback("mousemove", closure.as_ref().unchecked_ref())
                .map_err(|e| JsValue::from(e))?;
            listeners.push(closure);
        }

        // Pointer lock change.
        {
            let state = state.clone();
            let document_for_cb = document.clone();
            let closure = Closure::wrap(Box::new(move |_event: web_sys::Event| {
                let locked = document_for_cb.pointer_lock_element().is_some();
                state.borrow_mut().pointer_locked = locked;
            }) as Box<dyn FnMut(_)>);
            document
                .add_event_listener_with_callback(
                    "pointerlockchange",
                    closure.as_ref().unchecked_ref(),
                )
                .map_err(|e| JsValue::from(e))?;
            listeners.push(closure);
        }

        // Request pointer lock on click.
        {
            let canvas_for_lock = canvas.clone();
            attach_fire_listener(&canvas_for_lock, state.clone(), &mut listeners)?;
        }

        Ok(Self {
            state,
            _listeners: listeners,
        })
    }

    pub fn next_frame_input(&self) -> InputFrame {
        let mut state = self.state.borrow_mut();
        let forward = axis(state.forward, state.back);
        let strafe = axis(state.right, state.left);
        let look_delta = state.look_delta;
        state.look_delta = Vec2::ZERO;
        let fire = state.fire_once;
        state.fire_once = false;

        InputFrame {
            forward,
            strafe,
            look_delta,
            jump: state.jump,
            sprint: state.sprint,
            crouch: state.crouch,
            fire,
            use_action: false,
        }
    }
}

fn axis(positive: bool, negative: bool) -> f32 {
    let pos = if positive { 1.0 } else { 0.0 };
    let neg = if negative { 1.0 } else { 0.0 };
    pos - neg
}

fn apply_key(state: &mut InputState, code: &str, pressed: bool) {
    match code {
        "KeyW" => state.forward = pressed,
        "KeyS" => state.back = pressed,
        "KeyA" => state.left = pressed,
        "KeyD" => state.right = pressed,
        "Space" => state.jump = pressed,
        "ShiftLeft" | "ShiftRight" => state.sprint = pressed,
        "ControlLeft" | "ControlRight" => state.crouch = pressed,
        _ => {}
    }
}

fn attach_fire_listener(
    canvas: &HtmlCanvasElement,
    state: Rc<RefCell<InputState>>,
    listeners: &mut Vec<Closure<dyn FnMut(web_sys::Event)>>,
) -> Result<(), JsValue> {
    let canvas_for_lock = canvas.clone();
    let closure = Closure::wrap(Box::new(move |event: web_sys::Event| {
        let event: web_sys::MouseEvent = event.unchecked_into();
        if event.button() == 0 {
            state.borrow_mut().fire_once = true;
        }
        event.prevent_default();
        let _ = canvas_for_lock.request_pointer_lock();
    }) as Box<dyn FnMut(_)>);
    canvas
        .add_event_listener_with_callback("mousedown", closure.as_ref().unchecked_ref())
        .map_err(|e| JsValue::from(e))?;
    listeners.push(closure);
    Ok(())
}
