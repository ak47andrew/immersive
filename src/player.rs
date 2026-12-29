use crate::{
    rec_from_vectors,
    traits::{Collider, ColliderShape, LiquidBareType, LiquidMix},
};
use raylib::prelude::*;

use crate::{
    manager::GameobjectManager,
    traits::{Event, Gameobject},
};

const SIZE: Vector2 = Vector2 { x: 60.0, y: 30.0 };
const SPEED: f32 = 700.0;
const TURN_SPEED: f32 = 720.0;

pub struct Player {
    pub position: Vector2,
    pub rotation: f32,
    pub collider: Collider,

    wet: LiquidMix,
}

impl Player {
    pub fn new(position: Vector2) -> Self {
        Player {
            position,
            rotation: 0.0,
            collider: Collider::new(position, ColliderShape::Rectangle { size: SIZE }),
            wet: LiquidMix::new(),
        }
    }
}

impl Gameobject for Player {
    fn draw(&self, d: &mut RaylibDrawHandle) {
        let half_size: Vector2 = SIZE / Vector2 { x: 2.0, y: 2.0 };
        d.draw_rectangle_pro(
            rec_from_vectors(self.position, SIZE),
            half_size,
            self.rotation,
            Color::RED,
        );
        self.collider.debug_wireframe(d);
    }

    fn event(&mut self, rl: &mut RaylibHandle, event: Event, _: &mut GameobjectManager) {
        match event {
            Event::Tick { dt } => {
                let mut dir = Vector2::zero();

                if rl.is_key_down(KeyboardKey::KEY_W) {
                    dir.y -= 1.0;
                }
                if rl.is_key_down(KeyboardKey::KEY_S) {
                    dir.y += 1.0;
                }

                if rl.is_key_down(KeyboardKey::KEY_A) {
                    dir.x -= 1.0;
                }
                if rl.is_key_down(KeyboardKey::KEY_D) {
                    dir.x += 1.0;
                }

                if dir.length_sqr() > 0.0 {
                    dir = dir.normalize();
                    self.position += dir * SPEED * dt;

                    let target_rotation = 90.0 + dir.y.atan2(dir.x).to_degrees();

                    let diff = (target_rotation - self.rotation + 180.0).rem_euclid(360.0) - 180.0;

                    let max_step = TURN_SPEED * dt; // Maximum degrees we can turn this frame

                    if diff.abs() <= max_step {
                        self.rotation = target_rotation;
                    } else {
                        self.rotation += diff.signum() * max_step;
                    }
                }

                self.collider.position = self.position - SIZE / Vector2 { x: 2.0, y: 2.0 };
            }
            Event::Liquid { liquid, max_amount } => {
                self.wet += liquid;
                if let Some(amount) = max_amount {
                    self.wet.limit(amount);
                }
                println!("{:?}", self.wet);
            }
        }
    }

    fn is_gone(&self) -> bool {
        false
    }

    fn get_collider(&self) -> Option<Collider> {
        Some(self.collider)
    }
}
