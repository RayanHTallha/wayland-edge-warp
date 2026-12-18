use serde::Deserialize;

use crate::layout::{
    parse_json, run_json_command, BackendError, LogicalRect, Output, OutputBackend,
};

const BACKEND: &str = "hyprland";

#[derive(Debug, Deserialize)]
struct HyprMonitor {
    name: String,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    #[serde(default = "default_scale")]
    scale: f64,
    #[serde(default)]
    transform: i32,
    #[serde(default)]
    disabled: bool,
}

fn default_scale() -> f64 {
    1.0
}

pub fn parse_outputs(json: &str) -> Result<Vec<Output>, BackendError> {
    let parsed: Vec<HyprMonitor> = parse_json(BACKEND, json)?;
    let mut outputs: Vec<Output> = parsed
        .into_iter()
        .filter(|monitor| !monitor.disabled && monitor.width > 0 && monitor.height > 0)
        .map(|monitor| {
            // Hyprland reports width/height in physical pixels while x/y are in
            // layout (logical) coordinates. Odd transforms swap the axes.
            let (raw_width, raw_height) = if monitor.transform.rem_euclid(2) == 1 {
                (monitor.height, monitor.width)
            } else {
                (monitor.width, monitor.height)
            };
            let scale = if monitor.scale.is_finite() && monitor.scale > 0.0 {
                monitor.scale
            } else {
                1.0
            };
            Output {
                name: monitor.name,
                rect: LogicalRect {
                    x: monitor.x,
                    y: monitor.y,
                    width: (raw_width as f64 / scale).round() as i32,
                    height: (raw_height as f64 / scale).round() as i32,
                },
            }
        })
        .collect();
    outputs.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(outputs)
}

pub struct HyprlandBackend;

impl OutputBackend for HyprlandBackend {
    fn name(&self) -> &'static str {
        BACKEND
    }

    fn query_outputs(&self) -> Result<Vec<Output>, BackendError> {
        let json = run_json_command(BACKEND, "hyprctl", &["monitors", "-j"])?;
        parse_outputs(&json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_physical_size_to_logical_rect() {
        let json = r#"[
            {
                "name": "DP-2",
                "x": 1920,
                "y": 0,
                "width": 2560,
                "height": 1440,
                "scale": 2.0,
                "transform": 0
            },
            {
                "name": "DP-1",
                "x": 0,
                "y": 0,
                "width": 1920,
                "height": 1080,
                "scale": 1.0,
                "transform": 0
            },
            {
                "name": "DP-3",
                "x": 3200,
                "y": 0,
                "width": 1920,
                "height": 1080,
                "scale": 1.0,
                "transform": 1
            },
            {
                "name": "DP-4",
                "x": 0,
                "y": 0,
                "width": 0,
                "height": 0,
                "disabled": true
            }
        ]"#;
        let outputs = parse_outputs(json).unwrap();
        assert_eq!(outputs.len(), 3);
        assert_eq!(
            outputs[0],
            Output {
                name: "DP-1".to_string(),
                rect: LogicalRect {
                    x: 0,
                    y: 0,
                    width: 1920,
                    height: 1080
                }
            }
        );
        assert_eq!(
            outputs[1],
            Output {
                name: "DP-2".to_string(),
                rect: LogicalRect {
                    x: 1920,
                    y: 0,
                    width: 1280,
                    height: 720
                }
            }
        );
        // 90-degree rotation swaps the width/height axes.
        assert_eq!(
            outputs[2],
            Output {
                name: "DP-3".to_string(),
                rect: LogicalRect {
                    x: 3200,
                    y: 0,
                    width: 1080,
                    height: 1920
                }
            }
        );
    }
}
