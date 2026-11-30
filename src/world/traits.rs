use macroquad::prelude::*;

pub trait Body {
    fn position(&self) -> Vec2;
    fn radius(&self) -> f32;
}

pub trait Hazard {
    fn danger_weight(&self) -> f32;
}
