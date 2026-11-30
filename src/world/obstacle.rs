use crate::world::traits::{Body, Hazard};
use macroquad::prelude::*;

pub struct Obstacle {
    pub id: usize,
    pub position: Vec2,
    pub radius: f32,
    pub color: Color,
    danger_weight: f32,
}

impl Obstacle {
    pub fn new(id: usize, position: Vec2, radius: f32, color: Color) -> Self {
        Self {
            id,
            position,
            radius,
            color,
            danger_weight: 1.0,
        }
    }

    pub fn draw(&self) {
        draw_circle(self.position.x, self.position.y, self.radius, self.color);
    }
}

impl Body for Obstacle {
    fn position(&self) -> Vec2 {
        self.position
    }

    fn radius(&self) -> f32 {
        self.radius
    }
}

impl Hazard for Obstacle {
    fn danger_weight(&self) -> f32 {
        self.danger_weight
    }
}
