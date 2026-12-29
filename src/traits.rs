use std::any::Any;
use std::collections::HashMap;
use std::ops::{Add, AddAssign, Mul};

use raylib::prelude::*;

use crate::manager::GameobjectManager;
use crate::rec_from_vectors;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LiquidBareType {
    Water,
}

#[derive(Debug, Clone)]
pub struct LiquidMix {
    pub liquids: HashMap<LiquidBareType, f32>,
}

impl LiquidMix {
    pub fn new() -> Self {
        Self {
            liquids: HashMap::new(),
        }
    }

    pub fn get_amount(&self, liquid: LiquidBareType) -> f32 {
        *self.liquids.get(&liquid).unwrap_or(&0.0)
    }

    pub fn set_amount(&mut self, liquid: LiquidBareType, amount: f32) {
        self.liquids.insert(liquid, amount);
    }

    pub fn get_fraction(&self, liquid: LiquidBareType) -> f32 {
        self.get_amount(liquid) / self.liquids.values().sum::<f32>()
    }

    pub fn limit(&mut self, max_amount: f32) {
        for (k, v) in self.liquids.clone() {
            if v > max_amount {
                self.liquids.insert(k, max_amount);
            }
        }
    }

    pub fn with(mut self, liquid: LiquidBareType, amount: f32) -> Self {
        self.add_liquid(liquid, amount);
        self
    }

    pub fn add_liquid(&mut self, liquid: LiquidBareType, amount: f32) {
        self.liquids
            .insert(liquid, self.get_amount(liquid) + amount);
    }
}

impl Mul<f32> for LiquidMix {
    type Output = LiquidMix;

    fn mul(self, rhs: f32) -> Self::Output {
        let mut out = LiquidMix::new();
        for (k, v) in self.liquids {
            out.set_amount(k, v * rhs);
        }
        out
    }
}

impl Add for LiquidMix {
    type Output = LiquidMix;

    fn add(self, rhs: Self) -> Self::Output {
        let mut liquids_out = self.clone();
        for (k, v) in rhs.liquids {
            liquids_out.add_liquid(k, v);
        }

        liquids_out
    }
}

impl AddAssign for LiquidMix {
    fn add_assign(&mut self, rhs: Self) {
        *self = self.clone() + rhs;
    }
}

#[derive(Debug, Clone)]
pub enum Event {
    /// Called each frame
    Tick { dt: f32 },
    /// If target stepped on a liquid or liquid was poured onto him, etc. Amount is given in ml
    Liquid {
        liquid: LiquidMix,
        max_amount: Option<f32>,
    }, // Reborn [18/12/2026 9:11PM]: Max amount so we're not drown our guy if he steps on a puddle
}

// --- Gameobject trait ---

pub trait Gameobject: Any {
    fn draw(&self, d: &mut RaylibDrawHandle);
    fn event(&mut self, rl: &mut RaylibHandle, event: Event, manager: &mut GameobjectManager);
    fn is_gone(&self) -> bool;
    fn get_collider(&self) -> Option<Collider> {
        None
    }
}

// --- Collider types ---

#[derive(Debug, Clone, Copy)]
pub enum ColliderShape {
    Circle { radius: f32 },
    Rectangle { size: Vector2 },
}

#[derive(Debug, Clone, Copy)]
pub struct Collider {
    pub position: Vector2,
    shape: ColliderShape,
}

impl Collider {
    pub fn new(position: Vector2, shape: ColliderShape) -> Self {
        Self { position, shape }
    }

    pub fn is_colliding(&self, other: Collider) -> bool {
        match (self.shape, other.shape) {
            (ColliderShape::Circle { radius: r1 }, ColliderShape::Circle { radius: r2 }) => {
                self.position.distance(other.position) <= r1 + r2
            }
            (ColliderShape::Rectangle { size: s }, ColliderShape::Circle { radius: r }) => {
                let rec = rec_from_vectors(self.position, s);
                rec.check_collision_circle_rec(other.position, r)
            }
            (ColliderShape::Circle { radius: r }, ColliderShape::Rectangle { size: s }) => {
                let rec = rec_from_vectors(other.position, s);
                rec.check_collision_circle_rec(self.position, r)
            }
            (ColliderShape::Rectangle { size: s1 }, ColliderShape::Rectangle { size: s2 }) => {
                let rec1 = rec_from_vectors(self.position, s1);
                let rec2 = rec_from_vectors(other.position, s2);
                rec1.check_collision_recs(rec2)
            }
        }
    }

    pub fn debug_wireframe(&self, d: &mut RaylibDrawHandle) {
        match self.shape {
            ColliderShape::Circle { radius } => {
                d.draw_circle_lines_v(self.position, radius, Color::RED);
                d.draw_line_v(
                    self.position + Vector2::new(-radius, 0.0),
                    self.position + Vector2::new(radius, 0.0),
                    Color::RED,
                );
                d.draw_line_v(
                    self.position + Vector2::new(0.0, -radius),
                    self.position + Vector2::new(0.0, radius),
                    Color::RED,
                );
            }
            ColliderShape::Rectangle { size } => {
                d.draw_rectangle_lines(
                    self.position.x as i32,
                    self.position.y as i32,
                    size.x as i32,
                    size.y as i32,
                    Color::YELLOW,
                );
                d.draw_line_v(self.position, self.position + size, Color::YELLOW);
                d.draw_line_v(
                    self.position + Vector2::new(0.0, size.y),
                    self.position + Vector2::new(size.x, 0.0),
                    Color::YELLOW,
                );
            }
        }
    }
}
