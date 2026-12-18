use serde::Deserialize;

use crate::layout::{
    parse_json, run_json_command, BackendError, LogicalRect, Output, OutputBackend,
};

const BACKEND: &str = "sway";

#[derive(Debug, Deserialize)]
struct SwayOutput {
    name: String,
    #[serde(default = "default_active")]
    active: bool,
    rect: LogicalRect,
}

fn default_active() -> bool {
    true
}

pub fn parse_outputs(json: &str) -> Result<Vec<Output>, BackendError> {
    let parsed: Vec<SwayOutput> = parse_json(BACKEND, json)?;
    let mut outputs: Vec<Output> = parsed
        .into_iter()
        .filter(|output| output.active && output.rect.width > 0 && output.rect.height > 0)
        .map(|output| Output {
            name: output.name,
            rect: output.rect,
        })
        .collect();
    outputs.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(outputs)
}

pub struct SwayBackend;

impl OutputBackend for SwayBackend {
    fn name(&self) -> &'static str {
        BACKEND
    }

    fn query_outputs(&self) -> Result<Vec<Output>, BackendError> {
        let json = run_json_command(BACKEND, "swaymsg", &["-t", "get_outputs", "-r"])?;
        parse_outputs(&json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_active_outputs_only() {
        let json = r#"[
            {
                "name": "DP-2",
                "active": true,
                "rect": { "x": 1920, "y": 0, "width": 1280, "height": 720 }
            },
            {
                "name": "DP-1",
                "active": true,
                "rect": { "x": 0, "y": 0, "width": 1920, "height": 1080 }
            },
            {
                "name": "HDMI-A-1",
                "active": false,
                "rect": { "x": 0, "y": 0, "width": 0, "height": 0 }
            }
        ]"#;
        let outputs = parse_outputs(json).unwrap();
        assert_eq!(outputs.len(), 2);
        assert_eq!(outputs[0].name, "DP-1");
        assert_eq!(outputs[1].name, "DP-2");
        assert_eq!(outputs[1].rect.x, 1920);
    }
}
