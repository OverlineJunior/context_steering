use crate::{
    ctx_steering::{COMPASS_SLOTS, build_compass, fill_danger, fill_interest, resolve_direction},
    debug::SteeringDebug,
    physics::*,
    world::prelude::*,
};
use macroquad::prelude::*;

mod ctx_steering;
mod debug;
mod physics;
mod world;

fn update_unit_targets(world: &mut World) {
    if is_mouse_button_down(MouseButton::Left) {
        let target = Vec2::from(mouse_position());

        for unit in &mut world.units {
            unit.target = Some(target);
        }
    }
}

fn move_units_to_target(
    world: &mut World,
    compass: &[Vec2; COMPASS_SLOTS],
    debug: &mut SteeringDebug,
) {
    for unit in &mut world.units {
        let Some(target) = unit.target else {
            unit.steer(Vec2::ZERO);
            continue;
        };

        let heading_dir = unit.velocity.normalize_or_zero();
        let to_target = target - unit.position;
        let to_target_dir = to_target.normalize_or_zero();
        let to_target_dist = to_target.length();

        let interest = fill_interest(heading_dir, to_target_dir, 1.0, compass);
        let mut danger = [0.0_f32; COMPASS_SLOTS];
        let lookahead = 120.0_f32.min(to_target_dist);
        fill_danger(&mut danger, unit, &world.obstacles, lookahead, compass);
        let steer_dir = resolve_direction(&interest, &danger, compass);
        debug.record(unit, interest, danger, steer_dir);

        let desired_vel =
            steer_dir * arrival_speed(to_target_dist, unit.max_speed, unit.max_acceleration);
        unit.steer(desired_vel);
    }
}

#[macroquad::main("Context Steering")]
async fn main() {
    let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
    let right = center + Vec2::X * 250.0;

    let mut world = World::new();
    world.spawn_unit(center, 300.0, 800.0, 15.0, WHITE);
    world.spawn_obstacle(right, 45.0, GRAY);

    let compass = build_compass();
    let mut debug = SteeringDebug::new();

    loop {
        clear_background(BLACK);

        debug.update();
        update_unit_targets(&mut world);
        move_units_to_target(&mut world, &compass, &mut debug);
        update_unit_physics(&mut world);

        world.draw();
        debug.draw(&world, &compass);

        next_frame().await
    }
}
