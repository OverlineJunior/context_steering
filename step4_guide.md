# Step 4 Guide: Building Context Maps (`interest` & `danger`)

Step 4 of [`roadmap.md`](roadmap.md) is the heart of **Context Steering**. You aren't moving the unit yet—you are building its **"radar"**: two tiny arrays on the stack that answer two independent questions for every compass direction.

This guide uses the `COMPASS_SLOTS = 8` compass from `src/main.rs` and the initial scene (`Unit` radius `15`, `Obstacle` radius `45`). Everything scales unchanged when you bump `COMPASS_SLOTS` to `16`.

> **Note on Step 3:** If `src/world.rs` doesn't have the spatial grid yet, you can loop over `world.obstacles()` (and other `world.units()`) directly first, then swap in the grid query later without changing any of the math below.

---

## 1. The Big Idea: Why Two Separate Maps?

In classic steering, you add forces together (`seek + avoid`). When an obstacle sits directly between you and your target, those forces cancel out and the unit freezes or jitters:

```text
Classic force summing:
   avoid <---- (Unit) ----> seek   ==>   Net force = 0 (stuck!)
                 O  [Obstacle]  X (Target)
```

Context Steering avoids this by **not** collapsing everything into one vector upfront. Instead, it scores every fixed direction in your `compass` into two separate stack arrays (`[f32; COMPASS_SLOTS]`, zero heap allocations):

* `interest[i]` — *"How much do I **want** to go in direction `i`?"*
* `danger[i]` — *"How **blocked/risky** is direction `i`?"*

Keeping them separate lets Step 5 say: *"East has the highest interest, **but** it's blocked—so I'll take North-East, which still has good interest and zero danger."*

### Your 8-Slot Compass (Macroquad Screen Space)
Macroquad has **`+Y` pointing down**, so `build_compass()` maps indices clockwise starting from East:

```text
             6: N (0, -1)
      5: NW       |       7: NE (0.71, -0.71)
           \      |      /
            \     |     /
 4: W ------- (Unit) ------- 0: E (1, 0)
            /     |     \
           /      |      \
      3: SW       |       1: SE (0.71, 0.71)
             2: S (0, 1)
```

---

## 2. Part A: Filling `interest` (Desire + Momentum)

### Step A1: Dot product as an "alignment meter"
Given two **unit** (length `1`) vectors, `dir.dot(to_target_dir)` returns:
* `+1.0` if they point the **exact same way**
* ` 0.0` if they are **90° apart**
* `-1.0` if they point **opposite ways**

Clamping with `.max(0.0)` zeros out backward directions. Suppose the target is directly **East** (`to_target_dir = (1, 0)`):

```text
                  0.00 (N)
          0.00       |       0.71 (NE)
              \      |      /
   0.00 (W) --- (Unit) ====> 1.00 (E)  --->  [Target]
              /      |      \
          0.00       |       0.71 (SE)
                  0.00 (S)
```

> **Optional shaping (orbiting / kiting):** Instead of `dot.max(0.0)`, you can use `1.0 - (dot - desired_dot).abs()`. That shifts the `1.0` peak to any angle you choose—for example, `desired_dot = 0.0` peaks at **90°** (North and South), making a ranged unit strafe/orbit its target.

### Step A2: Momentum bias (symmetry breaker)
If an obstacle blocks East completely, **NE (`0.71`)** and **SE (`0.71`)** are tied. Without a tie-breaker, tiny float jitter can make the unit twitch NE → SE → NE every frame.

Adding a small bonus in the unit's current travel direction (`vel_dir = unit.velocity.normalize_or_zero()`) gently favors continuing its current arc:

```rust
const MOMENTUM_BIAS: f32 = 0.15;

fn fill_interest(
    compass: &[Vec2; COMPASS_SLOTS],
    to_target_dir: Vec2, // MUST be normalized!
    vel_dir: Vec2,       // unit.velocity.normalize_or_zero()
) -> [f32; COMPASS_SLOTS] {
    let mut interest = [0.0; COMPASS_SLOTS];

    for (i, &dir) in compass.iter().enumerate() {
        let seek = dir.dot(to_target_dir).max(0.0);
        let momentum = dir.dot(vel_dir).max(0.0) * MOMENTUM_BIAS;
        interest[i] = seek + momentum;
    }

    interest
}
```

---

## 3. Part B: Filling `danger` (The Ray-vs-Circle Footprint Check)

For each nearby hazard (an `Obstacle`, or another `Unit`), we want to know: **which compass rays will make us collide with it, and how soon?**

### Trick 1: Shrink the unit to a point
Your unit isn't a zero-width point—it has `unit.radius` (`15`). Checking a moving circle against another circle is identical to checking a **zero-width ray** against an **inflated circle**:

```text
   Real world:                         Simplified math (Minkowski sum):
   (Unit r=15) ---> (Obs r=45)         (.) ---------> (Inflated Obs R = 15 + 45 + margin)
```

With a `5px` safety margin, `combined_r = 15 + 45 + 5 = 65`.

### Trick 2: The right-triangle check (`proj` & `perp_sq`)
Pick one compass ray `dir` (length `1`) and let `to_obs = obs.position - unit.position`:

```text
                                 (Obstacle center)
                                      /|
                                     / |
                         to_obs     /  |  perp  <-- closest distance from
                      (hypotenuse) /   |            ray to obstacle center
                                  /    |
                                 /     | 90°
            (Unit) ------------*-------+----------> ray `dir`
                   <--- proj --->
```

Because `dir` is a unit vector, two cheap operations give you the whole triangle:

1. **`proj = to_obs.dot(dir)`** — how far **forward** along the ray the obstacle's closest point lies.
   * If `proj <= 0.0`: the obstacle is **behind** (or 90° beside) this ray. Moving along `dir` moves *away* from the obstacle → **safe (`0.0`)**.
2. **`perp_sq = to_obs.length_squared() - proj * proj`** — Pythagorean theorem ($a^2 + b^2 = c^2 \Rightarrow \text{perp}^2 = \|\text{to\_obs}\|^2 - \text{proj}^2$).
   * If `perp_sq < combined_r * combined_r`: the ray passes **inside** the inflated circle → **collision course!**
   * No `sqrt()` needed for the hit test!

### Proximity, Weights, and `.max()`
When a ray hits the footprint, how dangerous is it?

1. **Proximity (`0.0` to `1.0`):** Based on the gap between the two circles (`clearance = (dist - combined_r).max(0.0)`) relative to your detection range (`lookahead`):
   ```text
   clearance >= lookahead  ==>  proximity = 0.0  (far away, ignore)
   clearance == 0.0        ==>  proximity = 1.0  (touching!)
   ```
2. **Weight:** Multiply by how "hard" the obstacle is:
   * Static wall / `Obstacle`: `weight = 1.0` *(impassable)*
   * Ally `Unit`: `weight = 0.4` *(prefer going around, but allowed to brush past if trapped)*
3. **Accumulate with `.max()`, NOT `+=`:**
   * If 3 allies stand along Slot 0, summing `0.4 + 0.4 + 0.4 = 1.2` makes a friendly crowd look just as impassable as a solid wall (`1.0`).
   * Taking `.max()` keeps Slot 0 at `0.4`—meaning *"the worst thing in this direction is an ally, still safer than a wall."*

```rust
fn stamp_danger(
    danger: &mut [f32; COMPASS_SLOTS],
    compass: &[Vec2; COMPASS_SLOTS],
    to_obs: Vec2,      // obs.position - unit.position
    combined_r: f32,   // unit.radius + obs.radius + margin
    lookahead: f32,    // how far ahead the unit reacts (e.g. 200.0)
    weight: f32,       // 1.0 for obstacles, 0.4 for allies
) {
    let max_range = lookahead + combined_r;
    let dist_sq = to_obs.length_squared();
    if dist_sq > max_range * max_range {
        return; // Too far to matter
    }

    // One sqrt per neighbor (outside the slot loop)
    let clearance = (dist_sq.sqrt() - combined_r).max(0.0);
    let proximity = (1.0 - clearance / lookahead).clamp(0.0, 1.0);
    let threat = proximity * weight;

    let combined_r_sq = combined_r * combined_r;

    for (i, &dir) in compass.iter().enumerate() {
        let proj = to_obs.dot(dir);
        if proj <= 0.0 {
            continue; // Obstacle is behind or perpendicular to this ray
        }

        let perp_sq = dist_sq - proj * proj;
        if perp_sq < combined_r_sq {
            danger[i] = danger[i].max(threat);
        }
    }
}
```

---

## 4. Worked Example (Concrete Numbers)

* **Unit** at `(0, 0)`, `radius = 15`, currently moving slightly **NE** (`vel_dir = (0.71, -0.71)`).
* **Target** directly East at `(300, 0)` → `to_target_dir = (1, 0)`.
* **Obstacle** directly East at `(100, 0)`, `radius = 45`, `margin = 5` → `combined_r = 65` (`combined_r_sq = 4225`), `lookahead = 200`, `weight = 1.0`.

Neighbor-level numbers:
* `dist = 100`, `dist_sq = 10_000`
* `clearance = 100 - 65 = 35`
* `threat = (1.0 - 35 / 200) * 1.0 = 0.83`

| Slot | Dir | `seek` | `momentum` | **`interest`** | `proj` | `perp_sq` vs `4225` | **`danger`** | Meaning |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| **0** | **E** | `1.00` | `+0.11` | **`1.11`** | `100.0` | `0 < 4225` (HIT) | **`0.83`** | Blocked! |
| **1** | **SE** | `0.71` | `+0.00` | **`0.71`** | `70.7` | `5000 ≥ 4225` (clear) | **`0.00`** | Safe, slower turn |
| **2** | **S** | `0.00` | `+0.00` | **`0.00`** | `0.0` | skipped (`proj ≤ 0`) | **`0.00`** | Safe, off-target |
| **3** | **SW** | `0.00` | `+0.00` | **`0.00`** | `-70.7` | skipped (`proj ≤ 0`) | **`0.00`** | Behind |
| **4** | **W** | `0.00` | `+0.00` | **`0.00`** | `-100.0` | skipped (`proj ≤ 0`) | **`0.00`** | Behind |
| **5** | **NW** | `0.00` | `+0.00` | **`0.00`** | `-70.7` | skipped (`proj ≤ 0`) | **`0.00`** | Behind |
| **6** | **N** | `0.00` | `+0.11` | **`0.11`** | `0.0` | skipped (`proj ≤ 0`) | **`0.00`** | Safe, slight drift |
| **7** | **NE** | `0.71` | `+0.15` | **`0.86`** | `70.7` | `5000 ≥ 4225` (clear) | **`0.00`** | **Best safe slot!** |

**Watch the geometry adapt automatically:** If the unit moves closer (`dist = 85`, `dist_sq = 7225`), then on NE/SE:
$$\text{perp\_sq} = 7225 - (85 \times 0.707)^2 = 3612 < 4225 \implies \textbf{HIT!}$$
Closer obstacles automatically block a wider cone of rays (East, NE, *and* SE), forcing the unit to steer wider (North) until it clears the edge—no special cases needed.

---

## 5. Four Common Pitfalls to Watch Out For

1. **Forgetting to check `proj <= 0.0`:** Without it, `perp_sq` tests distance to an *infinite line* (forward + backward), so an obstacle directly **behind** you would have `perp_sq = 0` and falsely mark the forward ray as blocked.
2. **Forgetting to normalize `to_target`:** If `to_target` has length `300`, `dot` returns `300.0` instead of `1.0`, completely drowning out `MOMENTUM_BIAS`.
3. **Comparing `perp_sq < combined_r` instead of `combined_r * combined_r`:** Easy typo when avoiding `sqrt`—makes obstacles feel tiny or invisible.
4. **Checking a unit against itself:** When looping over `world.units()` for ally avoidance, skip your own index (`if other_idx == self_idx { continue; }`).
