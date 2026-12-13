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
mod ui;

use std::path::PathBuf;
use std::process::ExitCode;

/// Where `--screenshot` writes when no path is given (repo-root `build/`,
/// the project's place for generated output).
const DEFAULT_SCREENSHOT: &str = "build/shots/screenshot.png";

const USAGE: &str = "\
usage: dreamfly [--screenshot [PATH]]

  (no arguments)        open the window and fly
  --screenshot [PATH]   render the fixed start pose offscreen at 1280x720
                        and write it as a PNG (default build/shots/screenshot.png)
  -h, --help            print this message";

#[derive(Debug, PartialEq)]
enum Command {
    Run,
    Screenshot(PathBuf),
    Help,
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    match args {
        [] => Ok(Command::Run),
        [flag] if flag == "-h" || flag == "--help" => Ok(Command::Help),
        [flag] if flag == "--screenshot" => Ok(Command::Screenshot(DEFAULT_SCREENSHOT.into())),
        [flag, path] if flag == "--screenshot" && !path.starts_with('-') => {
            Ok(Command::Screenshot(path.into()))
        }
        _ => Err(format!("unrecognized arguments: {}", args.join(" "))),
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
        Ok(Command::Screenshot(path)) => screenshot::capture(&path).map(|()| {
            println!("wrote {}", path.display());
        }),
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
        assert_eq!(
            parse_args(&args(&["--screenshot"])),
            Ok(Command::Screenshot(DEFAULT_SCREENSHOT.into()))
        );
        assert_eq!(
            parse_args(&args(&["--screenshot", "build/shots/a.png"])),
            Ok(Command::Screenshot("build/shots/a.png".into()))
        );
        assert!(parse_args(&args(&["--bench"])).is_err());
        assert!(parse_args(&args(&["--screenshot", "--help"])).is_err());
    }
}
