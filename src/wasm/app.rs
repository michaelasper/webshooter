use std::cell::RefCell;
use std::rc::Rc;

use glam::{Mat4, Vec2, Vec3};
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::JsCast;
use web_sys::window;

use crate::engine::{FrameOutcome, Game, PlayerState};

use super::input::InputController;
use super::log;
use super::renderer::Renderer;
use super::set_hud_text;

pub struct App {
    renderer: Renderer,
    game: Game,
    input: InputController,
    accumulator: f32,
    last_time: f32,
    last_outcome: Option<FrameOutcome>,
    projectile_mats: Vec<Mat4>,
}

impl App {
    pub fn new(renderer: Renderer, game: Game, input: InputController) -> Self {
        Self {
            renderer,
            game,
            input,
            accumulator: 0.0,
            last_time: 0.0,
            last_outcome: None,
            projectile_mats: Vec::new(),
        }
    }

    pub fn frame(&mut self, time_s: f32) -> Result<(), wgpu::SurfaceError> {
        let dt = (time_s - self.last_time).max(0.0).min(0.1);
        self.last_time = time_s;

        let fixed_dt = self.game.config().fixed_dt;
        self.accumulator = (self.accumulator + dt).min(0.25);

        let frame_input = self.input.next_frame_input();
        let mut steps = (self.accumulator / fixed_dt).floor() as u32;
        let look_step = if steps > 0 {
            frame_input.look_delta / steps as f32
        } else {
            Vec2::ZERO
        };

        while steps > 0 {
            let mut input = frame_input.clone();
            input.look_delta = look_step;
            if input.fire {
                self.spawn_projectile();
            }
            let outcome = self.game.step(&input);
            self.last_outcome = Some(outcome);
            self.accumulator -= fixed_dt;
            steps -= 1;
        }

        if let Some(outcome) = &self.last_outcome {
            self.projectile_mats = outcome
                .projectiles
                .iter()
                .map(|p| Mat4::from_translation(p.position) * Mat4::from_scale(Vec3::splat(0.14)))
                .collect();
        }

        let camera = self.game.camera_matrices(self.renderer.aspect());
        let gun_model = self.gun_model_matrix(camera.eye, camera.forward);
        self.renderer
            .update_and_render(time_s, &camera, &gun_model, &self.projectile_mats)?;
        self.update_hud();
        Ok(())
    }

    pub fn player_pose(&self) -> PlayerState {
        self.game.state().player.clone()
    }

    fn update_hud(&self) {
        if let Some(outcome) = &self.last_outcome {
            set_hud_text(&format!(
                "Tick {} | Pos ({:.2}, {:.2}, {:.2}) | Yaw {:.1} | Pitch {:.1} | Speed {:.2}",
                outcome.tick,
                outcome.position.x,
                outcome.position.y,
                outcome.position.z,
                outcome.forward.y.atan2(outcome.forward.x).to_degrees(),
                outcome.forward.y.asin().to_degrees(),
                outcome.speed
            ));
        }
    }

    fn spawn_projectile(&mut self) {
        let player = self.game.state().player.clone();
        let forward = self.game.forward_vector();
        let origin =
            player.position + Vec3::Y * self.game.config().camera.height_offset + forward * 0.6;
        self.game.spawn_projectile(origin, forward);
    }

    fn gun_model_matrix(&self, eye: Vec3, forward: Vec3) -> Mat4 {
        let f = forward.normalize_or_zero();
        let right = Vec3::new(f.z, 0.0, -f.x).normalize_or_zero();
        let up = right.cross(f).normalize_or_zero();
        let basis = Mat4::from_cols(
            right.extend(0.0),
            up.extend(0.0),
            f.extend(0.0),
            Vec3::ZERO.extend(1.0),
        );
        let translation = Mat4::from_translation(eye + right * 0.25 + up * -0.15 + f * 0.3);
        let scale = Mat4::from_scale(Vec3::splat(0.55));
        translation * basis * scale
    }
}

pub fn start_render_loop(app: Rc<RefCell<App>>) {
    let callback_handle: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let animation_cb = callback_handle.clone();

    *animation_cb.borrow_mut() = Some(Closure::wrap(Box::new(move |time_ms: f64| {
        {
            // Time comes in as milliseconds.
            let mut app = app.borrow_mut();
            if let Err(err) = app.frame((time_ms as f32) / 1000.0) {
                log(&format!("render error: {err:?}"));
            }
        }

        if let Some(cb) = callback_handle.borrow().as_ref() {
            request_animation_frame(cb);
        }
    }) as Box<dyn FnMut(f64)>));

    request_animation_frame(animation_cb.borrow().as_ref().unwrap());
}

fn request_animation_frame(f: &Closure<dyn FnMut(f64)>) {
    window()
        .and_then(|w| w.request_animation_frame(f.as_ref().unchecked_ref()).ok())
        .expect("should register animation frame callback");
}
