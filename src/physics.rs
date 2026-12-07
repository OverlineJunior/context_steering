use crate::world::prelude::*;
use macroquad::prelude::*;

const ARRIVAL_RADIUS: f32 = 4.0;

/** Returns the hit distance if there's a hit, else returns `None`. */
pub fn ray_hits_circle(
    ray_origin: Vec2,
    ray_dir: Vec2,
    circle_pos: Vec2,
    radius: f32,
) -> Option<f32> {
    let to_center = circle_pos - ray_origin;
    let proj = to_center.dot(ray_dir);
    if proj <= 0.0 {
        return None;
    }

    let r_sq = radius * radius;
    let perp_sq = to_center.length_squared() - proj * proj;
    if perp_sq >= r_sq {
        return None;
    }

    let half_chord = (r_sq - perp_sq).sqrt();
    Some((proj - half_chord).max(0.0))
}

/** Returns the acceleration needed to achieve `desired_vel` based on `current_vel`. */
pub fn steering(current_vel: Vec2, desired_vel: Vec2, max_accel: f32, time_to_target: f32) -> Vec2 {
    if time_to_target <= f32::EPSILON {
        return Vec2::ZERO;
    }

    let accel = (desired_vel - current_vel) / time_to_target;
    accel.clamp_length_max(max_accel)
}

/** Max speed to reach `target_pos` and brake to a stop without overshooting. */
pub fn arrival_speed(distance: f32, max_speed: f32, max_accel: f32) -> f32 {
    if distance <= ARRIVAL_RADIUS {
        return 0.0;
    }

    (2.0 * max_accel * (distance - ARRIVAL_RADIUS))
        .sqrt()
        .min(max_speed)
}

pub fn has_arrived(distance: f32) -> bool {
    distance <= ARRIVAL_RADIUS
}

pub fn update_unit_physics(world: &mut World) {
    let dt = get_frame_time();

    for unit in &mut world.units {
        unit.velocity += unit.acceleration * dt;
        unit.position += unit.velocity * dt;
        unit.acceleration = Vec2::ZERO;
    }
}
