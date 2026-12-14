//! The camera: the flight model, mouse steering, height above the terrain
//! and the basis the scene shader casts rays from (app-mvp.md, Design,
//! "Camera").
//!
//! Units are meters, seconds and radians; `y` is up; the world is
//! right-handed. At heading `θ` the camera flies along
//! `(sin θ, 0, cos θ)`, so increasing `θ` turns it left (towards `-right`).
//!
//! The flight model is ours: the owner asked that the camera fly forward,
//! the mouse steer it left or right, and that we choose its height
//! (app-mvp.md, Decisions, 2026-12-12). Its parts are textbook (first-order
//! exponential smoothing, a look-ahead), not a published technique to cite.

use crate::terrain;

/// A vector, `[x, y, z]`.
pub type Vec3 = [f32; 3];

/// The highest yaw rate, in rad/s, with the mouse at the window's edge: a
/// full circle in 12.6 s, a turn radius of 160 m at top speed.
pub const MAX_YAW_RATE: f32 = 0.5;

/// Time constant of the yaw rate's approach to the mouse's, in seconds: the
/// turn eases in and out instead of jerking with the mouse.
const TURN_TAU: f32 = 0.35;

/// Roll per unit of yaw rate (s): the camera banks into the turn, 17° at
/// the highest yaw rate.
const ROLL_PER_YAW_RATE: f32 = 0.6;

/// Pitch below the horizon, in radians (7°), so the terrain ahead fills
/// more of the view than the sky.
const PITCH: f32 = -0.12;

/// Seconds of flight ahead whose terrain sets the target height.
const LOOKAHEAD_S: f32 = 2.0;

/// The shortest look-ahead, in meters, for slow flight (and speed 0).
const MIN_LOOKAHEAD_M: f32 = 60.0;

/// Terrain samples along the path ahead (the camera's own point included).
const LOOKAHEAD_SAMPLES: usize = 12;

/// Height of the target above the highest sample ahead, in meters, beyond
/// `ground` (the fine bound and, where trees may stand, the canopy).
pub const CLEARANCE: f32 = 30.0;

/// Time constants of the height's approach to its target, in seconds: it
/// rises fast, to clear what is ahead, and sinks slowly, so it does not dip
/// into every valley.
const RISE_TAU: f32 = 0.6;
const SINK_TAU: f32 = 2.5;

/// The lowest the camera may ever be above the ground under it, in meters,
/// beyond `ground` (terrain, fine bound and canopy): a backstop the look-ahead should never
/// need (the clearance test checks that it does not).
pub const MIN_CLEARANCE: f32 = 3.0;

/// The tallest tree, in meters (scene.wgsl, `TREE_MAX_HEIGHT`), and the
/// terrain height above which no tree grows (`FOREST_TOP`): the camera's
/// clearance is taken above the canopy wherever trees may stand
/// (`canopy`). `the_canopy_constants_match_the_shader` checks both against
/// the shader.
pub const TREE_MAX_HEIGHT: f32 = 24.0;
pub const FOREST_TOP: f32 = 920.0;

/// The ground the camera keeps its clearance above at `(x, z)`: `terrain::h`
/// plus `terrain::fine_bound()`, plus `TREE_MAX_HEIGHT` wherever the
/// shader's terrain (within the fine bound of `h`) may be below
/// `FOREST_TOP`, so trees may stand there (the shader's forest line, which
/// thins and wanders below it, is not modeled: the tallest tree is
/// assumed wherever one is possible).
pub fn ground(x: f32, z: f32) -> f32 {
    let h = terrain::h(x, z);
    let canopy = if h - terrain::fine_bound() < FOREST_TOP {
        TREE_MAX_HEIGHT
    } else {
        0.0
    };
    h + terrain::fine_bound() + canopy
}

/// The camera's orthonormal basis in world space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Basis {
    pub right: Vec3,
    pub up: Vec3,
    pub fwd: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// World position in meters.
    pub pos: Vec3,
    /// Heading `θ` in radians on the `xz` plane; 0 looks along `+z`.
    pub heading: f32,
    /// `dθ/dt` in rad/s; positive turns left.
    pub yaw_rate: f32,
    /// Vertical field of view in radians.
    pub fov_y: f32,
    /// Steps in which the backstop (`MIN_CLEARANCE`) lifted the camera.
    pub backstop_steps: u32,
}

impl Default for Camera {
    /// The start pose: the origin, looking along `+z`, at its target height.
    fn default() -> Self {
        Self::at(0.0, 0.0, 0.0)
    }
}

impl Camera {
    /// A camera at `(x, z)` with heading `heading` (radians), not turning,
    /// at the height the flight model aims for there at the default speed.
    /// `--screenshot`'s poses are made with this.
    pub fn at(x: f32, z: f32, heading: f32) -> Self {
        let mut camera = Self {
            pos: [x, 0.0, z],
            heading,
            yaw_rate: 0.0,
            fov_y: 60f32.to_radians(),
            backstop_steps: 0,
        };
        camera.pos[1] = camera.target_height(crate::ui::DEFAULT_SPEED);
        camera
    }

    /// One step of `dt` seconds at `speed` m/s, steered by `steer`: the
    /// mouse's horizontal position, -1 at the window's left edge, 0 at its
    /// center (or when the mouse is not steering), 1 at its right edge.
    ///
    /// ```text
    /// target_yaw_rate = -MAX_YAW_RATE * steer   // left of center turns left
    /// yaw_rate       += (target_yaw_rate - yaw_rate) * (1 - exp(-dt / TURN_TAU))
    /// θ              += yaw_rate * dt
    /// pos.xz         += speed * dt * (sin θ, cos θ)
    /// pos.y          → target height (RISE_TAU up, SINK_TAU down)
    /// ```
    ///
    /// The sign: increasing `θ` turns left, and the mouse left of center is
    /// `steer < 0`, so the target yaw rate is `-MAX_YAW_RATE * steer`
    /// (pinned by `mouse_left_of_center_turns_left`).
    pub fn advance(&mut self, speed: f32, dt: f32, steer: f32) {
        let target_yaw_rate = -MAX_YAW_RATE * steer.clamp(-1.0, 1.0);
        self.yaw_rate += (target_yaw_rate - self.yaw_rate) * smoothing(dt, TURN_TAU);
        self.heading += self.yaw_rate * dt;
        // Keep θ in (-π, π] so it never loses precision.
        self.heading = (self.heading + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        self.pos[0] += speed * dt * self.heading.sin();
        self.pos[2] += speed * dt * self.heading.cos();

        let target = self.target_height(speed);
        let tau = if target > self.pos[1] {
            RISE_TAU
        } else {
            SINK_TAU
        };
        self.pos[1] += (target - self.pos[1]) * smoothing(dt, tau);

        let floor = ground(self.pos[0], self.pos[2]) + MIN_CLEARANCE;
        if self.pos[1] < floor {
            self.pos[1] = floor;
            self.backstop_steps += 1;
        }
    }

    /// The height the camera aims for: the highest terrain along the next
    /// `LOOKAHEAD_S` seconds of its path (an arc, at the current yaw rate),
    /// with the canopy where trees may stand (`ground`), plus `CLEARANCE`.
    fn target_height(&self, speed: f32) -> f32 {
        let length = (speed * LOOKAHEAD_S).max(MIN_LOOKAHEAD_M);
        let mut highest = f32::MIN;
        for i in 0..LOOKAHEAD_SAMPLES {
            let s = length * i as f32 / (LOOKAHEAD_SAMPLES - 1) as f32;
            let [x, z] = self.along_path(s, speed);
            highest = highest.max(ground(x, z));
        }
        highest + CLEARANCE
    }

    /// The point `s` meters along the path the camera would fly at its
    /// current yaw rate: a circular arc, or a line when it is not turning.
    fn along_path(&self, s: f32, speed: f32) -> [f32; 2] {
        let (x, z, h0) = (self.pos[0], self.pos[2], self.heading);
        // The turn's angle over `s`; the arc's radius is speed / yaw_rate.
        let turn = if speed > 0.0 {
            self.yaw_rate * s / speed
        } else {
            0.0
        };
        if turn.abs() < 1e-4 {
            return [x + s * h0.sin(), z + s * h0.cos()];
        }
        // ∫ (sin θ, cos θ) ds with θ = h0 + turn·u/s, u ∈ [0, s].
        let k = s / turn;
        [
            x + k * (h0.cos() - (h0 + turn).cos()),
            z + k * ((h0 + turn).sin() - h0.sin()),
        ]
    }

    /// Roll in radians, banking into the turn: positive (turning left)
    /// tilts the camera's up towards its left.
    pub fn roll(&self) -> f32 {
        ROLL_PER_YAW_RATE * self.yaw_rate
    }

    /// The camera's basis: heading, then `PITCH`, then roll about the
    /// forward axis. `right = fwd × up`, so at heading 0, level, right is
    /// `-x`.
    pub fn basis(&self) -> Basis {
        let (sh, ch) = self.heading.sin_cos();
        let (sp, cp) = PITCH.sin_cos();
        let fwd = [sh * cp, sp, ch * cp];
        let right0 = [-ch, 0.0, sh];
        // up = right × fwd, for a right-handed (right, up, fwd).
        let up0 = [
            right0[1] * fwd[2] - right0[2] * fwd[1],
            right0[2] * fwd[0] - right0[0] * fwd[2],
            right0[0] * fwd[1] - right0[1] * fwd[0],
        ];
        let (sr, cr) = self.roll().sin_cos();
        let mut right = [0.0; 3];
        let mut up = [0.0; 3];
        for i in 0..3 {
            right[i] = right0[i] * cr + up0[i] * sr;
            up[i] = up0[i] * cr - right0[i] * sr;
        }
        Basis { right, up, fwd }
    }
}

/// The fraction of the way to a target that first-order exponential
/// smoothing with time constant `tau` covers in `dt`: `1 - exp(-dt/τ)`,
/// the same whatever the frame rate.
fn smoothing(dt: f32, tau: f32) -> f32 {
    1.0 - (-dt / tau).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(a: Vec3, b: Vec3) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn cross(a: Vec3, b: Vec3) -> Vec3 {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    #[test]
    fn basis_is_orthonormal_and_right_handed() {
        for heading in [0.0f32, 0.7, -2.0, 3.1] {
            for yaw_rate in [0.0, 0.4, -0.5] {
                let b = Camera {
                    heading,
                    yaw_rate,
                    ..Camera::default()
                }
                .basis();
                for v in [b.right, b.up, b.fwd] {
                    assert!((dot(v, v) - 1.0).abs() < 1e-5);
                }
                assert!(dot(b.right, b.up).abs() < 1e-5);
                assert!(dot(b.right, b.fwd).abs() < 1e-5);
                assert!(dot(b.up, b.fwd).abs() < 1e-5);
                let r = cross(b.fwd, b.up);
                for i in 0..3 {
                    assert!((r[i] - b.right[i]).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn level_flight_looks_slightly_down_and_right_is_minus_x() {
        let b = Camera::default().basis();
        assert!(b.fwd[1] < 0.0 && b.fwd[1] > -0.2);
        assert!(b.fwd[2] > 0.99);
        assert!((b.right[0] + 1.0).abs() < 1e-6);
    }

    #[test]
    fn advance_moves_along_the_heading() {
        let mut cam = Camera::default();
        cam.advance(10.0, 2.0, 0.0);
        assert!((cam.pos[2] - 20.0).abs() < 1e-4);
        assert!(cam.pos[0].abs() < 1e-4);

        let mut cam = Camera::at(0.0, 0.0, std::f32::consts::FRAC_PI_2);
        cam.advance(5.0, 1.0, 0.0);
        assert!((cam.pos[0] - 5.0).abs() < 1e-4);
        assert!(cam.pos[2].abs() < 1e-4);
    }

    /// The steering sign (app-mvp.md, Step notes, "For step 2"): with the
    /// mouse left of the window's center, the camera ends up to the left of
    /// where it was heading, and banks left (up tilts towards `-right`).
    #[test]
    fn mouse_left_of_center_turns_left() {
        let start = Camera::default();
        let left = start.basis().right.map(|c| -c);
        let mut cam = start;
        for _ in 0..120 {
            cam.advance(40.0, 1.0 / 60.0, -0.8); // mouse left of center
        }
        let moved = [cam.pos[0] - start.pos[0], 0.0, cam.pos[2] - start.pos[2]];
        assert!(dot(moved, left) > 1.0, "moved {moved:?}, left {left:?}");
        assert!(cam.yaw_rate > 0.0 && cam.heading > 0.0);
        assert!(dot(cam.basis().up, start.basis().right) < 0.0, "banks left");

        // And right of center turns right.
        let mut cam = start;
        for _ in 0..120 {
            cam.advance(40.0, 1.0 / 60.0, 0.8);
        }
        let moved = [cam.pos[0] - start.pos[0], 0.0, cam.pos[2] - start.pos[2]];
        assert!(dot(moved, left) < -1.0);
    }

    #[test]
    fn the_turn_eases_in() {
        let mut cam = Camera::default();
        cam.advance(40.0, 0.05, -1.0);
        assert!(cam.yaw_rate > 0.0 && cam.yaw_rate < 0.25 * MAX_YAW_RATE);
        for _ in 0..200 {
            cam.advance(40.0, 0.05, -1.0);
        }
        assert!((cam.yaw_rate - MAX_YAW_RATE).abs() < 1e-3);
    }

    #[test]
    fn the_arc_ahead_follows_the_turn() {
        // Integrating the flight in small steps at a fixed yaw rate lands
        // where `along_path` says.
        let mut cam = Camera::at(100.0, -50.0, 0.3);
        cam.yaw_rate = 0.4;
        let predicted = cam.along_path(80.0, 40.0);
        let (mut x, mut z, mut h) = (cam.pos[0], cam.pos[2], cam.heading);
        let dt = 1e-4f32;
        for _ in 0..20_000 {
            h += cam.yaw_rate * dt;
            x += 40.0 * dt * h.sin();
            z += 40.0 * dt * h.cos();
        }
        assert!((predicted[0] - x).abs() < 0.05 && (predicted[1] - z).abs() < 0.05);
    }

    /// Camera clearance (app-mvp.md, Validation): 10 min at top speed with a
    /// scripted mouse, at 60 Hz, stays above `ground`: `terrain::h` plus
    /// the bound on the octaves it leaves out (so above the shader's
    /// terrain), plus the tallest tree wherever trees may stand (so above
    /// the canopy), at every step, without the backstop.
    #[test]
    fn ten_minutes_at_top_speed_stay_above_the_terrain() {
        let speed = *crate::ui::SPEED_RANGE.end();
        let dt = 1.0f32 / 60.0;
        let steps = (600.0 / dt) as usize;
        let mut cam = Camera::default();
        let mut lowest = f32::MAX;
        let mut lowest_terrain = f32::MAX;
        let mut farthest = 0.0f32;
        // A deterministic pseudo-random walk of the mouse: a new target
        // every 1.5 s, eased towards, so the flight weaves and circles.
        let mut seed = 0x2545_f491u32;
        let mut mouse = 0.0f32;
        let mut target = 0.0f32;
        for step in 0..steps {
            if step % 90 == 0 {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                target = (seed >> 8) as f32 / 8_388_608.0 - 1.0;
            }
            mouse += (target - mouse) * 0.05;
            cam.advance(speed, dt, mouse);
            lowest = lowest.min(cam.pos[1] - ground(cam.pos[0], cam.pos[2]));
            lowest_terrain = lowest_terrain
                .min(cam.pos[1] - terrain::h(cam.pos[0], cam.pos[2]) - terrain::fine_bound());
            farthest = farthest.max(cam.pos[0].hypot(cam.pos[2]));
        }
        println!(
            "clearance: 10 min at {speed} m/s, lowest {lowest:.1} m above the ground \
             (canopy included), {lowest_terrain:.1} m above h + fine bound, farthest {farthest:.0} m from the origin, backstop {} steps",
            cam.backstop_steps
        );
        assert!(lowest >= MIN_CLEARANCE, "lowest clearance {lowest} m");
        assert_eq!(cam.backstop_steps, 0, "the look-ahead alone must hold");
    }

    #[test]
    fn a_stalled_frame_does_not_drop_the_camera_into_the_terrain() {
        // The largest step app.rs takes is 0.1 s.
        let mut cam = Camera::default();
        for _ in 0..6000 {
            cam.advance(80.0, 0.1, 0.3);
            assert!(cam.pos[1] - ground(cam.pos[0], cam.pos[2]) >= MIN_CLEARANCE - 1e-3);
        }
    }

    #[test]
    fn the_canopy_constants_match_the_shader() {
        let wgsl = crate::scene::SCENE_WGSL;
        assert!(wgsl.contains(&format!(
            "const TREE_MAX_HEIGHT: f32 = {TREE_MAX_HEIGHT:.1};"
        )));
        assert!(wgsl.contains("const FOREST_LINE: f32 = 820.0;"));
        assert!(wgsl.contains("const FOREST_WANDER: f32 = 100.0;"));
        assert_eq!(FOREST_TOP, 820.0 + 100.0);
    }
}
