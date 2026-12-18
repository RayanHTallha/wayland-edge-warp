use std::collections::BTreeMap;

use serde::Deserialize;

use crate::layout::{
    parse_json, run_json_command, BackendError, LogicalRect, Output, OutputBackend,
};

const BACKEND: &str = "niri";

#[derive(Debug, Deserialize)]
struct NiriOutput {
    logical: Option<LogicalRect>,
}

pub fn parse_outputs(json: &str) -> Result<Vec<Output>, BackendError> {
    let parsed: BTreeMap<String, NiriOutput> = parse_json(BACKEND, json)?;
    Ok(parsed
        .into_iter()
        .filter_map(|(name, output)| output.logical.map(|rect| Output { name, rect }))
        .collect())
}

pub struct NiriBackend;

impl OutputBackend for NiriBackend {
    fn name(&self) -> &'static str {
        BACKEND
    }

    fn query_outputs(&self) -> Result<Vec<Output>, BackendError> {
        let json = run_json_command(BACKEND, "niri", &["msg", "-j", "outputs"])?;
        parse_outputs(&json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_logical_rects_and_skips_outputs_without_layout() {
        let json = r#"{
            "DP-2": { "logical": { "x": 1920, "y": 0, "width": 1280, "height": 720 } },
            "DP-1": { "logical": { "x": 0, "y": 0, "width": 1920, "height": 1080 } },
            "HDMI-A-1": { "logical": null }
        }"#;
        let outputs = parse_outputs(json).unwrap();
        assert_eq!(
            outputs,
            vec![
                Output {
                    name: "DP-1".to_string(),
                    rect: LogicalRect {
                        x: 0,
                        y: 0,
                        width: 1920,
                        height: 1080
                    }
                },
                Output {
                    name: "DP-2".to_string(),
                    rect: LogicalRect {
                        x: 1920,
                        y: 0,
                        width: 1280,
                        height: 720
                    }
                },
            ]
        );
    }

    #[test]
    fn reports_invalid_json() {
        let err = parse_outputs("not json").unwrap_err();
        assert!(matches!(err, BackendError::Parse { .. }));
    }
}
