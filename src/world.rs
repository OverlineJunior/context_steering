use crate::world::prelude::*;

pub mod obstacle;
pub mod prelude;
pub mod unit;

#[derive(Default)]
pub struct World {
    units: Vec<Unit>,
    obstacles: Vec<Obstacle>,
}

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn spawn_unit(&mut self, u: Unit) {
        self.units.push(u);
    }

    pub fn spawn_obstacle(&mut self, o: Obstacle) {
        self.obstacles.push(o);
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
