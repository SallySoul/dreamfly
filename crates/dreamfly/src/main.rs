//! dreamfly: a fly-through of a ray-marched procedural landscape.
//!
//! Start-up and command-line arguments. The design is
//! `design_docs/proposals/app-mvp.md`; what exists today is described in
//! `design_docs/architecture.md`.

mod app;
mod camera;
mod gpu;
mod scene;
mod screenshot;
mod terrain;
mod ui;

use std::path::PathBuf;
use std::process::ExitCode;

/// Where `--screenshot` writes when no path is given (repo-root `build/`,
/// the project's place for generated output).
const DEFAULT_SCREENSHOT: &str = "build/shots/screenshot.png";

const USAGE: &str = "\
usage: dreamfly [--screenshot [PATH] [--pose X,Z,HEADING]]

  (no arguments)        open the window and fly
  --screenshot [PATH]   render a pose offscreen at 1280x720, without the
                        panel, and write it as a PNG
                        (default build/shots/screenshot.png)
  --pose X,Z,HEADING    the pose: position on the ground plane in meters,
                        heading in degrees (0 looks along +z, 90 along +x);
                        the height is the one the flight model aims for
                        there. Default: the start pose, 0,0,0
  -h, --help            print this message";

/// A screenshot's pose: `(x, z, heading in degrees)`.
type Pose = (f32, f32, f32);

#[derive(Debug, PartialEq)]
enum Command {
    Run,
    Screenshot(PathBuf, Pose),
    Help,
}

fn parse_pose(text: &str) -> Result<Pose, String> {
    let parts: Vec<f32> = text
        .split(',')
        .map(|p| p.trim().parse::<f32>())
        .collect::<Result<_, _>>()
        .map_err(|e| format!("--pose {text}: {e}"))?;
    match parts[..] {
        [x, z, heading] if parts.iter().all(|v| v.is_finite()) => Ok((x, z, heading)),
        _ => Err(format!("--pose takes X,Z,HEADING, got {text}")),
    }
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    let unrecognized = || Err(format!("unrecognized arguments: {}", args.join(" ")));
    match args {
        [] => Ok(Command::Run),
        [flag] if flag == "-h" || flag == "--help" => Ok(Command::Help),
        [flag, rest @ ..] if flag == "--screenshot" => {
            let (path, rest) = match rest {
                [path, rest @ ..] if !path.starts_with('-') => (PathBuf::from(path), rest),
                _ => (PathBuf::from(DEFAULT_SCREENSHOT), rest),
            };
            match rest {
                [] => Ok(Command::Screenshot(path, (0.0, 0.0, 0.0))),
                [flag, pose] if flag == "--pose" => {
                    Ok(Command::Screenshot(path, parse_pose(pose)?))
                }
                _ => unrecognized(),
            }
        }
        _ => unrecognized(),
    }
}

fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match parse_args(&args) {
        Ok(Command::Help) => {
            println!("{USAGE}");
            Ok(())
        }
        Ok(Command::Run) => app::run(),
        Ok(Command::Screenshot(path, (x, z, heading))) => {
            let camera = camera::Camera::at(x, z, heading.to_radians());
            screenshot::capture(&path, &camera).map(|()| {
                let [cx, cy, cz] = camera.pos;
                println!(
                    "wrote {} (camera at {cx:.0}, {cy:.0}, {cz:.0} m, heading {heading}°)",
                    path.display()
                );
            })
        }
        Err(message) => Err(format!("{message}\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("dreamfly: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_arguments() {
        assert_eq!(parse_args(&args(&[])), Ok(Command::Run));
        assert_eq!(parse_args(&args(&["--help"])), Ok(Command::Help));
        let start = (0.0, 0.0, 0.0);
        assert_eq!(
            parse_args(&args(&["--screenshot"])),
            Ok(Command::Screenshot(DEFAULT_SCREENSHOT.into(), start))
        );
        assert_eq!(
            parse_args(&args(&["--screenshot", "build/shots/a.png"])),
            Ok(Command::Screenshot("build/shots/a.png".into(), start))
        );
        assert_eq!(
            parse_args(&args(&["--screenshot", "a.png", "--pose", "100,-2.5e3,90"])),
            Ok(Command::Screenshot("a.png".into(), (100.0, -2500.0, 90.0)))
        );
        assert_eq!(
            parse_args(&args(&["--screenshot", "--pose", "1,2,3"])),
            Ok(Command::Screenshot(
                DEFAULT_SCREENSHOT.into(),
                (1.0, 2.0, 3.0)
            ))
        );
        assert!(parse_args(&args(&["--bench"])).is_err());
        assert!(parse_args(&args(&["--screenshot", "--help"])).is_err());
        assert!(parse_args(&args(&["--screenshot", "a.png", "--pose", "1,2"])).is_err());
        assert!(parse_args(&args(&["--screenshot", "a.png", "--pose", "1,x,2"])).is_err());
        assert!(parse_args(&args(&["--screenshot", "a.png", "--pose", "1,inf,2"])).is_err());
        assert!(parse_args(&args(&["--screenshot", "a.png", "--pose"])).is_err());
    }
}
