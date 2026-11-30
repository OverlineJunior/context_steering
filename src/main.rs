use crate::{physics::*, world::prelude::*};
use macroquad::prelude::*;
use std::f32::consts::TAU;

mod physics;
mod world;

const COMPASS_SLOTS: usize = 8;
const MOMENTUM_BIAS: f32 = 0.15;
const LOOKAHEAD: f32 = 200.0;
const AVOID_MARGIN: f32 = 5.0;

/**
 * Builds an array of normalized 2D vectors evenly spaced around a circle.
 *
 * In Macroquad's coordinate system (`+X` right, `+Y` down), slot `0` starts at
 * East `(1, 0)` and advances clockwise:
 *
 * ```rs
 *         N [6]
 *   NW [5]     NE [7]
 * W [4]     +     E [0]
 *   SW [3]     SE [1]
 *         S [2]
 * ```
 */
fn build_compass() -> [Vec2; COMPASS_SLOTS] {
    std::array::from_fn(|i| {
        let angle = (i as f32) * TAU / (COMPASS_SLOTS as f32);
        Vec2::new(angle.cos(), angle.sin())
    })
}

/**
 * Scores each compass slot by how desirable it is to move in that direction,
 * combining target alignment (`desired_dot`) with a small bias toward the
 * current heading to smooth turns and break ties.
 *
 * `desired_dot` shifts where the `1.0` peak lands relative to `to_target_dir`:
 * - `1.0`  -> seek (toward target)
 * - `0.0`  -> orbit (perpendicular to target)
 * - `-1.0` -> flee (away from target)
 *
 * Example (`heading_dir = N`, `to_target_dir = E`, `desired_dot = 1.0`):
 *
 * ```rs
 *         N:0.15
 *   NW:0.11   NE:0.81
 * W:0.00    +    E:1.00
 *   SW:0.00   SE:0.71
 *         S:0.00
 * ```
 */
fn fill_interest(
    heading_dir: Vec2,
    to_target_dir: Vec2,
    desired_dot: f32,
    compass: &[Vec2; COMPASS_SLOTS],
) -> [f32; COMPASS_SLOTS] {
    let mut interest = [0.0; COMPASS_SLOTS];

    for (i, &dir) in compass.iter().enumerate() {
        let dot = dir.dot(to_target_dir);
        let seek = (1.0 - (dot - desired_dot).abs()).max(0.0);
        let momentum = dir.dot(heading_dir).max(0.0) * MOMENTUM_BIAS;
        interest[i] = seek + momentum;
    }

    interest
}

/**
 * Stamps danger scores onto `danger` for each compass slot whose ray hits a
 * hazard within `lookahead`, keeping the maximum threat per slot.
 *
 * Each hazard is inflated to `unit.radius + hazard.radius() + AVOID_MARGIN`
 * and scored by `proximity * hazard.danger_weight()`, where `proximity` ramps
 * from `0.0` at the edge of `lookahead` to `1.0` when touching.
 *
 * Example (obstacle directly East at `dist = 100`, `combined_r = 65`,
 * `lookahead = 200`, `danger_weight = 1.0`):
 *
 * ```rs
 *         N:0.00
 *   NW:0.00   NE:0.00
 * W:0.00    +    E:0.83
 *   SW:0.00   SE:0.00
 *         S:0.00
 * ```
 */
fn fill_danger<H: Body + Hazard>(
    danger: &mut [f32; COMPASS_SLOTS],
    unit: &Unit,
    hazards: &[H],
    lookahead: f32,
    compass: &[Vec2; COMPASS_SLOTS],
) {
    for hazard in hazards {
        let combined_r = unit.radius + hazard.radius() + AVOID_MARGIN;
        let max_range = lookahead + combined_r;
        let dist = unit.position.distance(hazard.position());
        if dist > max_range {
            continue;
        }

        let clearance = (dist - combined_r).max(0.0);
        let proximity = (1.0 - clearance / lookahead).clamp(0.0, 1.0);
        let threat = proximity * hazard.danger_weight();

        for (i, &dir) in compass.iter().enumerate() {
            if ray_hits_circle(unit.position, dir, hazard.position(), combined_r) {
                danger[i] = danger[i].max(threat);
            }
        }
    }
}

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

        let interest = fill_interest(heading_dir, to_target_dir, 0.0, compass);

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
