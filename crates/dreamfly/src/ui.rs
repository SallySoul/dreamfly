//! The egui settings panel (app-mvp.md, Design, "Settings panel"): one
//! setting, camera speed, and a read-only frame-time line.

use std::ops::RangeInclusive;

/// Camera speed range in m/s. 0 holds the camera still (useful to judge a
/// view). The top speed is capped so that 10 min at top speed, the
/// clearance test's flight (app-mvp.md, Validation), is 48 km, inside the
/// 50 km precision bound (Performance; owner, 2026-12-13).
pub const SPEED_RANGE: RangeInclusive<f32> = 0.0..=80.0;

/// Default camera speed in m/s (owner, 2026-12-13).
pub const DEFAULT_SPEED: f32 = 40.0;

/// The user's settings, changed by the panel and read every frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Camera speed in m/s.
    pub camera_speed: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            camera_speed: DEFAULT_SPEED,
        }
    }
}

/// Draws the panel. `mean_frame_ms` is the mean frame interval over the
/// last second, if any frame has been timed.
pub fn panel(ctx: &egui::Context, settings: &mut Settings, mean_frame_ms: Option<f32>) {
    egui::Window::new("Settings")
        .default_pos([12.0, 12.0])
        .resizable(false)
        .show(ctx, |ui| {
            ui.add(
                egui::Slider::new(&mut settings.camera_speed, SPEED_RANGE)
                    .text("Camera speed")
                    .suffix(" m/s"),
            );
            ui.label(frame_time_line(mean_frame_ms));
        });
}

/// The frame-time line: milliseconds and frames per second; the goal is
/// 33.3 ms (30 fps) or less (app-mvp.md, Goals).
pub fn frame_time_line(mean_frame_ms: Option<f32>) -> String {
    match mean_frame_ms {
        Some(ms) if ms > 0.0 => format!(
            "Frame time: {ms:.1} ms ({:.0} fps), mean of the last second",
            1000.0 / ms
        ),
        _ => "Frame time: measuring…".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_speed_is_in_range() {
        assert!(SPEED_RANGE.contains(&Settings::default().camera_speed));
    }

    #[test]
    fn ten_minutes_at_top_speed_stay_inside_the_precision_bound() {
        // The farthest flight from the origin the MVP supports, in meters
        // (app-mvp.md, Performance, "Precision").
        const PRECISION_BOUND_M: f32 = 50_000.0;
        assert_eq!(*SPEED_RANGE.end(), 80.0);
        assert_eq!(DEFAULT_SPEED, 40.0);
        assert!(SPEED_RANGE.end() * 600.0 <= PRECISION_BOUND_M);
    }

    #[test]
    fn frame_time_line_shows_ms_and_fps() {
        assert_eq!(
            frame_time_line(Some(20.0)),
            "Frame time: 20.0 ms (50 fps), mean of the last second"
        );
        assert_eq!(frame_time_line(None), "Frame time: measuring…");
    }
}
