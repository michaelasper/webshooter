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
    projectiles: Vec<Projectile>,
}

struct Projectile {
    position: Vec3,
    velocity: Vec3,
    ttl: f32,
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
            projectiles: Vec::new(),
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
            let outcome = self.game.step(&input);
            self.last_outcome = Some(outcome);
            if input.fire {
                self.spawn_projectile();
            }
            self.update_projectiles(fixed_dt);
            self.accumulator -= fixed_dt;
            steps -= 1;
        }

        let camera = self.game.camera_matrices(self.renderer.aspect());
        let projectile_mats = self.projectile_matrices();
        self.renderer
            .update_and_render(time_s, &camera, &projectile_mats)?;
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
        let origin = player.position + Vec3::Y * 0.8 + forward * 0.6;
        let speed = 18.0;
        self.projectiles.push(Projectile {
            position: origin,
            velocity: forward * speed,
            ttl: 3.0,
        });
    }

    fn update_projectiles(&mut self, dt: f32) {
        self.projectiles.iter_mut().for_each(|p| {
            p.position += p.velocity * dt;
            p.ttl -= dt;
        });
        self.projectiles.retain(|p| p.ttl > 0.0);
    }

    fn projectile_matrices(&self) -> Vec<Mat4> {
        let scale = Mat4::from_scale(Vec3::splat(0.2));
        self.projectiles
            .iter()
            .map(|p| Mat4::from_translation(p.position) * scale)
            .collect()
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
