use crate::{ctx_steering::COMPASS_SLOTS, world::prelude::*};
use macroquad::prelude::*;

const RAY_SCALE: f32 = 80.0;
const CHOSEN_RAY_SCALE: f32 = 110.0;

struct SteeringSnapshot {
    unit_id: usize,
    interest: [f32; COMPASS_SLOTS],
    danger: [f32; COMPASS_SLOTS],
    chosen_dir: Vec2,
}

pub struct SteeringDebug {
    enabled: bool,
    snapshot: Option<SteeringSnapshot>,
}

impl SteeringDebug {
    pub fn new() -> Self {
        Self {
            enabled: true,
            snapshot: None,
        }
    }

    pub fn update(&mut self) {
        if is_key_pressed(KeyCode::D) {
            self.enabled = !self.enabled;
        }
        self.snapshot = None;
    }

    pub fn record(
        &mut self,
        unit: &Unit,
        interest: [f32; COMPASS_SLOTS],
        danger: [f32; COMPASS_SLOTS],
        chosen_dir: Vec2,
    ) {
        if self.enabled && self.snapshot.is_none() {
            self.snapshot = Some(SteeringSnapshot {
                unit_id: unit.id,
                interest,
                danger,
                chosen_dir,
            });
        }
    }

    pub fn draw(&self, world: &World, compass: &[Vec2; COMPASS_SLOTS]) {
        if !self.enabled {
            return;
        }

        let Some(snap) = &self.snapshot else {
            return;
        };
        let Some(unit) = world.units.first().filter(|u| u.id == snap.unit_id) else {
            return;
        };

        for (i, &dir) in compass.iter().enumerate() {
            let start = unit.position + dir * unit.radius;

            if snap.interest[i] > f32::EPSILON {
                let end = start + dir * (snap.interest[i] * RAY_SCALE);
                draw_line(start.x, start.y, end.x, end.y, 2.0, GREEN);
            }

            if snap.danger[i] > f32::EPSILON {
                let end = start + dir * (snap.danger[i] * RAY_SCALE);
                draw_line(start.x, start.y, end.x, end.y, 2.0, RED);
            }
        }

        if snap.chosen_dir.length_squared() > f32::EPSILON {
            let start = unit.position + snap.chosen_dir * unit.radius;
            let end = start + snap.chosen_dir * CHOSEN_RAY_SCALE;
            draw_line(start.x, start.y, end.x, end.y, 3.0, SKYBLUE);
        }
    }
}
