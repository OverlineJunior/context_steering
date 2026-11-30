use crate::{
    ctx_steering::{COMPASS_SLOTS, build_compass, fill_interest},
    physics::*,
    world::prelude::*,
};
use macroquad::prelude::*;

mod ctx_steering;
mod physics;
mod world;

fn update_unit_targets(world: &mut World) {
    if is_mouse_button_down(MouseButton::Left) {
        let target = Vec2::from(mouse_position());

        for unit in world.units_mut() {
            unit.target = Some(target);
        }
    }
}

fn move_units_to_target(world: &mut World, compass: &[Vec2; COMPASS_SLOTS]) {
    for unit in world.units_mut() {
        let Some(target) = unit.target else {
            unit.steer(Vec2::ZERO);
            continue;
        };

        let heading_dir = unit.velocity.normalize_or_zero();
        let to_target = target - unit.position;
        let to_target_dir = to_target.normalize_or_zero();
        let to_target_dist = to_target.length();

        let interest = fill_interest(heading_dir, to_target_dir, 1.0, compass);

        let mut steer_dir = Vec2::ZERO;
        for (dir, weight) in compass.iter().zip(interest.iter()) {
            steer_dir += *dir * *weight;
        }
        let steer_dir = steer_dir.normalize_or_zero();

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

    loop {
        clear_background(BLACK);

        update_unit_targets(&mut world);
        move_units_to_target(&mut world, &compass);
        update_unit_physics(&mut world);

        world.draw();

        next_frame().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn print_compass_8(v: &[f32; 8]) {
        println!("        N:{:.2}", v[6]);
        println!("  NW:{:.2}   NE:{:.2}", v[5], v[7]);
        println!("W:{:.2}    +    E:{:.2}", v[4], v[0]);
        println!("  SW:{:.2}   SE:{:.2}", v[3], v[1]);
        println!("        S:{:.2}", v[2]);
    }

    #[test]
    fn test() {
        let compass = build_compass();

        let heading_dir = Vec2::new(0.0, -1.0);
        let to_target_dir = Vec2::new(1.0, 0.0);

        let interest = fill_interest(heading_dir, to_target_dir, 0.0, &compass);
        print_compass_8(&interest);
    }
}
