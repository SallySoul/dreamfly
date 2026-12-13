//! The camera: position, heading and the basis the scene shader casts rays
//! from.
//!
//! Step 1 of `app-mvp.md` only flies straight ahead at the slider's speed;
//! steering, height and banking (Design, "Camera") arrive in step 2.
//! Units are meters; `y` is up; the world is right-handed.

/// A unit vector, `[x, y, z]`.
pub type Vec3 = [f32; 3];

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
    /// Vertical field of view in radians.
    pub fov_y: f32,
}

impl Default for Camera {
    /// The start pose, also the pose `--screenshot` renders.
    fn default() -> Self {
        Self {
            pos: [0.0, 100.0, 0.0],
            heading: 0.0,
            fov_y: 60f32.to_radians(),
        }
    }
}

impl Camera {
    /// Flies forward on the `xz` plane: `pos.xz += s · dt · (sin θ, cos θ)`
    /// (app-mvp.md, Design, "Camera").
    pub fn advance(&mut self, speed: f32, dt: f32) {
        self.pos[0] += speed * dt * self.heading.sin();
        self.pos[2] += speed * dt * self.heading.cos();
    }

    /// Level basis (no pitch or roll yet). `right = fwd × up`, so with `y`
    /// up and the camera looking along `+z`, right is `-x`.
    pub fn basis(&self) -> Basis {
        let (s, c) = self.heading.sin_cos();
        Basis {
            right: [-c, 0.0, s],
            up: [0.0, 1.0, 0.0],
            fwd: [s, 0.0, c],
        }
    }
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
            let b = Camera {
                heading,
                ..Camera::default()
            }
            .basis();
            for v in [b.right, b.up, b.fwd] {
                assert!((dot(v, v) - 1.0).abs() < 1e-6);
            }
            assert!(dot(b.right, b.up).abs() < 1e-6);
            assert!(dot(b.right, b.fwd).abs() < 1e-6);
            assert!(dot(b.up, b.fwd).abs() < 1e-6);
            let r = cross(b.fwd, b.up);
            for i in 0..3 {
                assert!((r[i] - b.right[i]).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn advance_moves_along_the_heading() {
        let mut cam = Camera::default();
        cam.advance(10.0, 2.0);
        assert!((cam.pos[2] - 20.0).abs() < 1e-5);
        assert!(cam.pos[0].abs() < 1e-5);
        assert_eq!(cam.pos[1], 100.0);

        let mut cam = Camera {
            heading: std::f32::consts::FRAC_PI_2,
            ..Camera::default()
        };
        cam.advance(5.0, 1.0);
        assert!((cam.pos[0] - 5.0).abs() < 1e-5);
        assert!(cam.pos[2].abs() < 1e-5);
    }
}
