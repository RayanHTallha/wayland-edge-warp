use std::fmt;

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct LogicalRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl LogicalRect {
    pub fn right(&self) -> i32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.height
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub name: String,
    pub rect: LogicalRect,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendError {
    Unsupported(String),
    Command {
        backend: &'static str,
        command: String,
        message: String,
    },
    Parse {
        backend: &'static str,
        message: String,
    },
}

impl fmt::Display for BackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackendError::Unsupported(message) => write!(f, "{message}"),
            BackendError::Command {
                backend,
                command,
                message,
            } => write!(f, "{backend}: `{command}` failed: {message}"),
            BackendError::Parse { backend, message } => {
                write!(f, "{backend}: could not parse output layout: {message}")
            }
        }
    }
}

impl std::error::Error for BackendError {}

pub trait OutputBackend {
    fn name(&self) -> &'static str;
    fn query_outputs(&self) -> Result<Vec<Output>, BackendError>;
}

pub fn run_json_command(
    backend: &'static str,
    program: &str,
    args: &[&str],
) -> Result<String, BackendError> {
    let command_label = if args.is_empty() {
        program.to_string()
    } else {
        format!("{program} {}", args.join(" "))
    };
    let output = std::process::Command::new(program)
        .args(args)
        .output()
        .map_err(|err| BackendError::Command {
            backend,
            command: command_label.clone(),
            message: err.to_string(),
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let message = if stderr.is_empty() {
            format!("exited with status {}", output.status)
        } else {
            stderr
        };
        return Err(BackendError::Command {
            backend,
            command: command_label,
            message,
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn parse_json<T: serde::de::DeserializeOwned>(
    backend: &'static str,
    json: &str,
) -> Result<T, BackendError> {
    serde_json::from_str(json).map_err(|err| BackendError::Parse {
        backend,
        message: err.to_string(),
    })
}
