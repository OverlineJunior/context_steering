use crate::{
    physics::steering,
    world::traits::{Body, Hazard},
};
use macroquad::prelude::*;

pub struct Unit {
    pub id: usize,
    pub position: Vec2,
    pub velocity: Vec2,
    pub acceleration: Vec2,
    pub max_speed: f32,
    pub max_acceleration: f32,
    pub target: Option<Vec2>,
    pub radius: f32,
    pub color: Color,
    danger_weight: f32,
}

impl Unit {
    pub fn new(
        id: usize,
        position: Vec2,
        max_speed: f32,
        max_acceleration: f32,
        radius: f32,
        color: Color,
    ) -> Self {
        Self {
            id,
            position,
            velocity: Vec2::ZERO,
            acceleration: Vec2::ZERO,
            max_speed,
            max_acceleration,
            target: None,
            radius,
            color,
            danger_weight: 0.4,
        }
    }

    pub fn steer(&mut self, desired_vel: Vec2) {
        self.acceleration += steering(
            self.velocity,
            desired_vel,
            self.max_acceleration,
            get_frame_time(),
        );
    }

    pub fn draw(&self) {
        draw_circle(self.position.x, self.position.y, self.radius, self.color);
    }
}

impl Body for Unit {
    fn position(&self) -> Vec2 {
        self.position
    }

    fn radius(&self) -> f32 {
        self.radius
    }
}

impl Hazard for Unit {
    fn danger_weight(&self) -> f32 {
        self.danger_weight
    }
}
