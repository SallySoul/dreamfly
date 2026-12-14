//! dreamfly: a fly-through of a ray-marched procedural landscape.
//!
//! Start-up and command-line arguments. The design is
//! `design_docs/proposals/app-mvp.md`; what exists today is described in
//! `design_docs/architecture.md`.

mod app;
mod bench;
mod camera;
mod compute;
mod figures;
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
       dreamfly --bench SECONDS [--headless] [--no-vsync] [--disable LIST] [--csv PATH]
       dreamfly --figures [NAME...] [--out DIR] [--check DIR]

  (no arguments)        open the window and fly
  --bench SECONDS       fly a scripted path for SECONDS (after a 1 s
                        warm-up) with the scene shaded at 1280x720 in a
                        1280x720 window, print frame-interval and GPU-time
                        percentiles, PASS when 99% of intervals take at
                        most 33.3 ms of refreshes (two at 60 Hz), and
                        write every frame to a CSV
                        (default build/bench/frametimes.csv)
    --headless          render offscreen instead, no window or display:
                        it then prints a cost per frame (encode, submit,
                        wait; no pass or fail), and
                        the flight runs in simulated time (1/30 s a
                        frame), so every run renders the same frames
    --no-vsync          present without vsync (windowed)
    --disable LIST      compile features out of the scene shader, to
                        measure their cost: comma-separated, from
                        terrain, shading, fog, cone (the pre-pass),
                        trees, shadows, sky
    --csv PATH          where to write the CSV
  --screenshot [PATH]   render a pose offscreen at 1280x720, without the
                        panel, and write it as a PNG
                        (default build/shots/screenshot.png)
  --pose X,Z,HEADING    the pose: position on the ground plane in meters,
                        heading in degrees (0 looks along +z, 90 along +x);
                        the height is the one the flight model aims for
                        there. Default: the start pose, 0,0,0
  --figures [NAME...]   write the report's figure data, computed by the
                        application's own code, as pgfplots tables with
                        a manifest.json, to DIR/procedural-landscape/
                        (design_docs/proposals/report-figures.md). NAME:
                        octaves, heightfield-march, forest, teaser
                        (frametime comes in a later step); with none,
                        every derived figure. teaser renders the valley
                        pose as --screenshot does, from a clean tree
                        only, and records its commit; --check keeps it
                        and warns when it is stale
    --out DIR           where to write (default build/figures; the
                        committed copies are in tex/figures)
    --check DIR         then compare what was written with DIR (e.g.
                        tex/figures, not the --out directory) and fail
                        when a file differs
  -h, --help            print this message";

/// A screenshot's pose: `(x, z, heading in degrees)`.
type Pose = (f32, f32, f32);

#[derive(Debug, PartialEq)]
enum Command {
    Run,
    Screenshot(PathBuf, Pose),
    Bench(bench::Options),
    Figures(figures::Options),
    Help,
}

/// `--bench SECONDS` and its options.
fn parse_bench(seconds: &str, rest: &[String]) -> Result<bench::Options, String> {
    let seconds: f32 = seconds
        .parse()
        .ok()
        .filter(|s: &f32| s.is_finite() && *s > 0.0)
        .ok_or_else(|| format!("--bench takes a positive number of seconds, got {seconds}"))?;
    let mut options = bench::Options::new(seconds);
    let mut rest = rest.iter();
    while let Some(flag) = rest.next() {
        match flag.as_str() {
            "--headless" => options.headless = true,
            "--no-vsync" => options.vsync = false,
            "--disable" => {
                let list = rest.next().ok_or("--disable takes a list of features")?;
                for name in list.split(',').map(str::trim) {
                    options.features.disable(name)?;
                }
            }
            "--csv" => {
                options.csv = rest.next().ok_or("--csv takes a path")?.into();
            }
            _ => return Err(format!("unrecognized --bench option: {flag}")),
        }
    }
    Ok(options)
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
        [flag, seconds, rest @ ..] if flag == "--bench" => {
            parse_bench(seconds, rest).map(Command::Bench)
        }
        [flag, rest @ ..] if flag == "--figures" => {
            figures::Options::parse(rest).map(Command::Figures)
        }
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
        Ok(Command::Run) => app::run(None),
        Ok(Command::Bench(options)) if options.headless => bench::run_headless(options),
        Ok(Command::Bench(options)) => app::run(Some(options)),
        Ok(Command::Figures(options)) => figures::run(options),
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
        assert!(parse_args(&args(&["--bench", "0"])).is_err());
        assert!(parse_args(&args(&["--bench", "60", "--disable", "clouds"])).is_err());
        assert!(parse_args(&args(&["--bench", "60", "--fast"])).is_err());
        assert_eq!(
            parse_args(&args(&["--bench", "60"])),
            Ok(Command::Bench(bench::Options::new(60.0)))
        );
        let mut expected = bench::Options::new(5.0);
        expected.headless = true;
        expected.vsync = false;
        expected.features.disable("fog").unwrap();
        expected.features.disable("shading").unwrap();
        expected.csv = "a.csv".into();
        assert_eq!(
            parse_args(&args(&[
                "--bench",
                "5",
                "--headless",
                "--no-vsync",
                "--disable",
                "fog,shading",
                "--csv",
                "a.csv"
            ])),
            Ok(Command::Bench(expected))
        );
        assert_eq!(
            parse_args(&args(&["--figures"])),
            Ok(Command::Figures(figures::Options::new()))
        );
        assert!(parse_args(&args(&["--figures", "clouds"])).is_err());
        assert!(parse_args(&args(&["--screenshot", "--help"])).is_err());
        assert!(parse_args(&args(&["--screenshot", "a.png", "--pose", "1,2"])).is_err());
        assert!(parse_args(&args(&["--screenshot", "a.png", "--pose", "1,x,2"])).is_err());
        assert!(parse_args(&args(&["--screenshot", "a.png", "--pose", "1,inf,2"])).is_err());
        assert!(parse_args(&args(&["--screenshot", "a.png", "--pose"])).is_err());
    }
}
