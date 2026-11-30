use crate::world::prelude::*;
use macroquad::prelude::*;

pub mod traits;
pub mod obstacle;
pub mod prelude;
pub mod unit;

#[derive(Default)]
pub struct World {
    units: Vec<Unit>,
    obstacles: Vec<Obstacle>,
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

    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    pub fn units_mut(&mut self) -> &mut [Unit] {
        &mut self.units
    }

    pub fn obstacles(&self) -> &[Obstacle] {
        &self.obstacles
    }

    pub fn draw(&self) {
        self.units.iter().for_each(Unit::draw);
        self.obstacles.iter().for_each(Obstacle::draw);
    }
}
