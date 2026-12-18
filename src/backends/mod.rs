pub mod hyprland;
pub mod niri;
pub mod sway;

use std::env;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::layout::{BackendError, OutputBackend};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compositor {
    Auto,
    Niri,
    Sway,
    Hyprland,
}

impl Compositor {
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "auto" => Some(Self::Auto),
            "niri" => Some(Self::Niri),
            "sway" => Some(Self::Sway),
            "hyprland" | "hypr" => Some(Self::Hyprland),
            _ => None,
        }
    }
}

pub fn detect(compositor: Compositor) -> Result<Box<dyn OutputBackend>, BackendError> {
    match compositor {
        Compositor::Niri => Ok(Box::new(niri::NiriBackend)),
        Compositor::Sway => Ok(Box::new(sway::SwayBackend)),
        Compositor::Hyprland => Ok(Box::new(hyprland::HyprlandBackend)),
        Compositor::Auto => detect_auto(),
    }
}

fn detect_auto() -> Result<Box<dyn OutputBackend>, BackendError> {
    if env::var_os("NIRI_SOCKET").is_some() {
        return Ok(Box::new(niri::NiriBackend));
    }
    if env::var_os("SWAYSOCK").is_some() {
        return Ok(Box::new(sway::SwayBackend));
    }
    if env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        return Ok(Box::new(hyprland::HyprlandBackend));
    }
    if command_exists("niri") {
        return Ok(Box::new(niri::NiriBackend));
    }
    if command_exists("swaymsg") {
        return Ok(Box::new(sway::SwayBackend));
    }
    if command_exists("hyprctl") {
        return Ok(Box::new(hyprland::HyprlandBackend));
    }
    Err(BackendError::Unsupported(
        "could not detect a supported compositor (tried niri, sway, hyprland); \
         pass --compositor to choose one explicitly"
            .to_string(),
    ))
}

fn command_exists(name: &str) -> bool {
    let Some(path) = env::var_os("PATH") else {
        return false;
    };
    env::split_paths(&path).any(|dir| is_executable(&dir.join(name)))
}

fn is_executable(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}
