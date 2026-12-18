use std::process::ExitCode;

use wayland_edge_warp::backends;
use wayland_edge_warp::cli::{self, Command, Config};
use wayland_edge_warp::log::Logger;
use wayland_edge_warp::trigger::find_triggers;
use wayland_edge_warp::wayland;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match cli::parse_args(args) {
        Ok(command) => command,
        Err(err) => {
            eprintln!("error: {err}\n\nRun 'wayland-edge-warp --help' for usage.");
            return ExitCode::from(2);
        }
    };

    match command {
        Command::Help => {
            print!("{}", cli::HELP);
            ExitCode::SUCCESS
        }
        Command::Version => {
            println!("wayland-edge-warp {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Command::Run(config) => match run(config) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("[wayland-edge-warp] error: {err}");
                ExitCode::FAILURE
            }
        },
    }
}

fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    let logger = Logger::new(config.verbose);
    let backend = backends::detect(config.compositor)?;
    logger.info(format!("using {} backend", backend.name()));

    let outputs = backend.query_outputs()?;
    let triggers = find_triggers(&outputs, config.trigger_width);

    if triggers.is_empty() {
        logger.info("no blocked monitor edges found; nothing to do");
        return Ok(());
    }

    if config.dry_run {
        for trigger in &triggers {
            println!("{}", trigger.describe());
        }
        return Ok(());
    }

    for trigger in &triggers {
        logger.info(trigger.describe());
    }

    wayland::run(&triggers, config.margin, &logger)?;
    Ok(())
}
