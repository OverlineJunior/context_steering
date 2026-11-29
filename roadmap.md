Here is a macro-level roadmap to take your Macroquad starter from a single circle to a full Context Steering RTS prototype:

---

### Step 1: Upgrade `Unit` & Frame-Rate Independence
* Add `velocity: Vec2` and `max_speed: f32` to `Unit`.
* Switch your loop to use `let dt = get_frame_time();` so movement scales by time instead of frame rate.
* Spawn a `Vec<Unit>` (a mix of moving units and static obstacles, or a separate `Obstacle` struct) and add a target position (e.g., updated on `is_mouse_button_down(MouseButton::Left)`).

### Step 2: Precompute the Compass
* Define `const NUM_SLOTS: usize = 16;`.
* Once at startup (before `loop`), precompute `[Vec2; 16]` evenly spaced unit vectors around $2\pi$.

### Step 3: Add a Simple Spatial Grid
* Create a uniform 2D grid (e.g., cell size = `avoid_radius`) that clears and inserts unit indices each frame.
* Expose a `query_neighbors(pos, radius)` helper so each unit only checks nearby units/obstacles instead of looping over the whole world.

### Step 4: Build the Context Maps (`[f32; 16]` on the Stack)
For each moving unit, write a `compute_steering(...) -> Vec2` function with two stack arrays: `interest` and `danger`:
* **Fill `interest`:** Score each slot with `dot(DIRS[i], to_target).max(0.0)` (or `1.0 - (dot - desired_dot).abs()` for kiting/orbiting), plus a small momentum bias toward `unit.velocity.normalize_or_zero()`.
* **Fill `danger`:** Query the spatial grid. For each neighbor, use the ray-vs-circle footprint check (`proj` and `perp_sq`) scaled by proximity and obstacle weight (e.g., `1.0` for walls, `0.4` for allies), taking `.max()` into `danger[i]`.

### Step 5: Resolve, Smooth & Separate
* Find `min_danger`, mask out slots above `min_danger + epsilon`, and pick the surviving slot with the highest `interest` (optionally blending with its left/right safe neighbors for smooth angles).
* Smoothly steer `unit.velocity` toward `chosen_dir * max_speed` using `dt`, then integrate `unit.position += unit.velocity * dt`.
* Run a fast post-movement circle-overlap pass so dense crowds physically brush past each other instead of snagging.

### Step 6: Draw Debug Rays (Essential for Tuning)
* For one selected (or hovered) unit, use `draw_line(...)` to render its 16 rays:
  * **Green** scaled by `interest[i]`
  * **Red** scaled by `danger[i]`
  * **Blue/White** for the final `chosen_dir`
* This lets you visually spot immediately if your `avoid_radius`, ally weights, or momentum bias need tweaking.
to_target
### Step 7: RTS Scaling & Polish
* **Time-slicing:** Cache `desired_dir` on each `Unit` and only recompute steering every 3–4 frames (`if (unit_id + frame_count) % 4 == 0`).
* **Idle yielding:** Give idle units a small "step aside" interest when moving allies approach.
* **Pathfinding hookup:** Swap the raw mouse target for the next waypoint from A* or a flow field.
