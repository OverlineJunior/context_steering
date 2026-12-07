use crate::world::prelude::*;
use macroquad::prelude::*;

pub mod obstacle;
pub mod prelude;
pub mod traits;
pub mod unit;

#[derive(Default)]
pub struct World {
    pub units: Vec<Unit>,
    pub obstacles: Vec<Obstacle>,
    next_entity_id: usize,
}

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn spawn_unit(&mut self, pos: Vec2, max_speed: f32, max_accel: f32, rad: f32, col: Color) {
        self.units.push(Unit::new(
            self.next_entity_id,
            pos,
            max_speed,
            max_accel,
            rad,
            col,
        ));
        self.next_entity_id += 1;
    }

    pub fn spawn_obstacle(&mut self, pos: Vec2, rad: f32, col: Color) {
        self.obstacles
            .push(Obstacle::new(self.next_entity_id, pos, rad, col));
        self.next_entity_id += 1;
    }

    pub fn draw(&self) {
        self.units.iter().for_each(Unit::draw);
        self.obstacles.iter().for_each(Obstacle::draw);
    }
}
