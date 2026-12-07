use crate::{physics::*, world::prelude::*};
use macroquad::prelude::*;
use std::f32::consts::TAU;

pub const COMPASS_SLOTS: usize = 16;
const MOMENTUM_BIAS: f32 = 0.15;
const AVOID_MARGIN: f32 = 5.0;
const DANGER_TOLERANCE: f32 = 0.05;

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
pub fn build_compass() -> [Vec2; COMPASS_SLOTS] {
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
pub fn fill_interest(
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
pub fn fill_danger<H: Body + Hazard>(
    danger: &mut [f32; COMPASS_SLOTS],
    unit: &Unit,
    hazards: &[H],
    lookahead: f32,
    compass: &[Vec2; COMPASS_SLOTS],
) {
    for hazard in hazards {
        let combined_r = unit.radius + hazard.radius() + AVOID_MARGIN;

        // Fast no-danger check before testing all compass rays.
        if unit.position.distance(hazard.position()) > lookahead + combined_r {
            continue;
        }

        for (i, &dir) in compass.iter().enumerate() {
            let Some(hit_dist) = ray_hits_circle(unit.position, dir, hazard.position(), combined_r)
            else {
                continue;
            };

            if hit_dist > lookahead {
                continue;
            }

            let proximity = (1.0 - hit_dist / lookahead).clamp(0.0, 1.0);
            let threat = proximity * hazard.danger_weight();
            danger[i] = danger[i].max(threat);
        }
    }
}

pub fn resolve_direction(
    interest: &[f32; COMPASS_SLOTS],
    danger: &[f32; COMPASS_SLOTS],
    compass: &[Vec2; COMPASS_SLOTS],
) -> Vec2 {
    let min_danger = danger.iter().copied().reduce(f32::min).unwrap_or(0.0);
    let cutoff = min_danger + DANGER_TOLERANCE;

    let masked_interest = std::array::from_fn::<_, COMPASS_SLOTS, _>(|i| {
        if danger[i] > cutoff { 0.0 } else { interest[i] }
    });

    let (max_interest_idx, max_interest) = masked_interest
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .unwrap();

    // From here on it's just smoothing. If we didn't mind snapping to the
    // compass' directions, we could return `compass[max_interest_idx]` directly.

    let left = (max_interest_idx + COMPASS_SLOTS - 1) % COMPASS_SLOTS;
    let right = (max_interest_idx + 1) % COMPASS_SLOTS;

    let dl = masked_interest[max_interest_idx] - masked_interest[left];
    let dr = masked_interest[max_interest_idx] - masked_interest[right];
    let denom = 2.0 * (dl + dr);

    let offset = if denom > f32::EPSILON {
        (dl - dr) / denom
    } else {
        0.0
    };

    let neighbor = if offset >= 0.0 {
        compass[right]
    } else {
        compass[left]
    };
    compass[max_interest_idx]
        .lerp(neighbor, offset.abs())
        .normalize_or_zero()
}
