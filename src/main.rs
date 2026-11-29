use crate::{physics::*, world::prelude::*};
use macroquad::prelude::*;
use std::f32::consts::TAU;

mod physics;
mod world;

const COMPASS_SLOTS: usize = 8;

/** Builds an array of normalized 2D vectors evenly spaced around a circle. */
fn build_compass() -> [Vec2; COMPASS_SLOTS] {
    std::array::from_fn(|i| {
        let angle = (i as f32) * TAU / (COMPASS_SLOTS as f32);
        Vec2::new(angle.cos(), angle.sin())
    })
}

fn update_unit_targets(world: &mut World) {
    if is_mouse_button_down(MouseButton::Left) {
        let target = Vec2::from(mouse_position());

        for unit in world.units_mut() {
            unit.target = Some(target);
        }
    }
}

fn move_units_to_target(world: &mut World) {
    for unit in world.units_mut() {
        let Some(target) = unit.target else {
            unit.steer(Vec2::ZERO);
            continue;
        };

        let to_target = target - unit.position;
        let dir = to_target.normalize_or_zero();
        let dist = to_target.length();

        if has_arrived(dist) {
            unit.target = None;
            continue;
        }

        let desired_vel = dir * arrival_speed(dist, unit.max_speed, unit.max_acceleration);
        unit.steer(desired_vel);
    }
}

#[macroquad::main("Context Steering")]
async fn main() {
    let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
    let right = center + Vec2::X * 250.0;

    let mut world = World::new();
    world.spawn_unit(Unit::new(center, 300.0, 800.0, 15.0, WHITE));
    world.spawn_obstacle(Obstacle::new(right, 45.0, GRAY));

    let compass = build_compass();

    loop {
        clear_background(BLACK);

        update_unit_targets(&mut world);
        move_units_to_target(&mut world);
        update_unit_physics(&mut world);

        world.draw();

        next_frame().await
    }
}
