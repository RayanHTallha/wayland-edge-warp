use crate::backends::Compositor;

pub const DEFAULT_MARGIN: f64 = 4.0;
pub const DEFAULT_TRIGGER_WIDTH: i32 = 2;
pub const MAX_TRIGGER_WIDTH: i32 = 64;

pub const HELP: &str = "\
wayland-edge-warp — fix multi-monitor edge walls on Wayland

USAGE:
    wayland-edge-warp [OPTIONS]

OPTIONS:
    --compositor <NAME>     Compositor backend: auto, niri, sway, hyprland [default: auto]
    --margin <PX>           Distance from the target edge to land the pointer [default: 4]
    --trigger-width <PX>    Thickness of the invisible edge trigger surface [default: 2]
    --dry-run               Print detected warp triggers and exit without connecting to Wayland
    --verbose               Log pointer warps and detailed diagnostics
    -h, --help              Print this help
    -V, --version           Print version
";

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub compositor: Compositor,
    pub margin: f64,
    pub trigger_width: i32,
    pub dry_run: bool,
    pub verbose: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            compositor: Compositor::Auto,
            margin: DEFAULT_MARGIN,
            trigger_width: DEFAULT_TRIGGER_WIDTH,
            dry_run: false,
            verbose: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Run(Config),
    Help,
    Version,
}

pub fn parse_args<I>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = String>,
{
    let mut iter = args.into_iter();
    let mut config = Config::default();

    while let Some(arg) = iter.next() {
        let (name, inline_value) = match arg.split_once('=') {
            Some((name, value)) => (name, Some(value.to_string())),
            None => (arg.as_str(), None),
        };

        match name {
            "-h" | "--help" if inline_value.is_none() => return Ok(Command::Help),
            "-V" | "--version" if inline_value.is_none() => return Ok(Command::Version),
            "--dry-run" if inline_value.is_none() => config.dry_run = true,
            "--verbose" | "-v" if inline_value.is_none() => config.verbose = true,
            "--compositor" => {
                let value = take_value(name, inline_value, &mut iter)?;
                config.compositor = parse_compositor(&value)?;
            }
            "--margin" => {
                let value = take_value(name, inline_value, &mut iter)?;
                config.margin = parse_margin(&value)?;
            }
            "--trigger-width" => {
                let value = take_value(name, inline_value, &mut iter)?;
                config.trigger_width = parse_trigger_width(&value)?;
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }

    Ok(Command::Run(config))
}

fn take_value<I>(name: &str, inline: Option<String>, iter: &mut I) -> Result<String, String>
where
    I: Iterator<Item = String>,
{
    match inline {
        Some(value) => Ok(value),
        None => iter
            .next()
            .ok_or_else(|| format!("{name} requires a value")),
    }
}

fn parse_compositor(value: &str) -> Result<Compositor, String> {
    Compositor::parse(value).ok_or_else(|| {
        format!("invalid compositor '{value}' (expected auto, niri, sway, or hyprland)")
    })
}

fn parse_margin(value: &str) -> Result<f64, String> {
    let margin: f64 = value
        .parse()
        .map_err(|_| format!("invalid margin '{value}' (expected a number)"))?;
    if !margin.is_finite() || margin < 0.0 {
        return Err("--margin must be a finite, non-negative number".to_string());
    }
    Ok(margin)
}

fn parse_trigger_width(value: &str) -> Result<i32, String> {
    let width: i32 = value
        .parse()
        .map_err(|_| format!("invalid trigger width '{value}' (expected an integer)"))?;
    if !(1..=MAX_TRIGGER_WIDTH).contains(&width) {
        return Err(format!(
            "--trigger-width must be between 1 and {MAX_TRIGGER_WIDTH}"
        ));
    }
    Ok(width)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn defaults() {
        assert_eq!(
            parse_args(args(&[])).unwrap(),
            Command::Run(Config::default())
        );
        assert_eq!(Config::default().margin, 4.0);
        assert_eq!(Config::default().trigger_width, 2);
    }

    #[test]
    fn parses_help_and_version() {
        assert_eq!(parse_args(args(&["--help"])).unwrap(), Command::Help);
        assert_eq!(parse_args(args(&["-h"])).unwrap(), Command::Help);
        assert_eq!(parse_args(args(&["--version"])).unwrap(), Command::Version);
        assert_eq!(parse_args(args(&["-V"])).unwrap(), Command::Version);
    }

    #[test]
    fn parses_all_options() {
        let parsed = parse_args(args(&[
            "--compositor=sway",
            "--margin",
            "6.5",
            "--trigger-width=3",
            "--dry-run",
            "--verbose",
        ]))
        .unwrap();
        assert_eq!(
            parsed,
            Command::Run(Config {
                compositor: Compositor::Sway,
                margin: 6.5,
                trigger_width: 3,
                dry_run: true,
                verbose: true,
            })
        );
    }

    #[test]
    fn accepts_compositor_aliases_case_insensitively() {
        for (value, expected) in [
            ("auto", Compositor::Auto),
            ("NIRI", Compositor::Niri),
            ("sway", Compositor::Sway),
            ("hypr", Compositor::Hyprland),
            ("Hyprland", Compositor::Hyprland),
        ] {
            let Command::Run(config) = parse_args(args(&["--compositor", value])).unwrap() else {
                panic!("expected run command");
            };
            assert_eq!(config.compositor, expected);
        }
    }

    #[test]
    fn rejects_invalid_arguments() {
        assert!(parse_args(args(&["--bogus"])).is_err());
        assert!(parse_args(args(&["--compositor"])).is_err());
        assert!(parse_args(args(&["--compositor", "gnome"])).is_err());
        assert!(parse_args(args(&["--margin", "-1"])).is_err());
        assert!(parse_args(args(&["--margin", "NaN"])).is_err());
        assert!(parse_args(args(&["--margin", "inf"])).is_err());
        assert!(parse_args(args(&["--margin", "wide"])).is_err());
        assert!(parse_args(args(&["--trigger-width", "0"])).is_err());
        assert!(parse_args(args(&["--trigger-width", "65"])).is_err());
        assert!(parse_args(args(&["--dry-run=yes"])).is_err());
        assert!(parse_args(args(&["positional"])).is_err());
    }
}
