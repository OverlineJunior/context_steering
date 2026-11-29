use macroquad::prelude::*;

pub struct Obstacle {
    pub position: Vec2,
    pub radius: f32,
    pub color: Color,
}

impl Obstacle {
    pub fn new(position: Vec2, radius: f32, color: Color) -> Self {
        Self {
            position,
            radius,
            color,
        }
    }

    pub fn draw(&self) {
        draw_circle(self.position.x, self.position.y, self.radius, self.color);
    }
}
