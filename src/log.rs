#[derive(Debug, Clone, Copy)]
pub struct Logger {
    verbose: bool,
}

impl Logger {
    pub fn new(verbose: bool) -> Self {
        Self { verbose }
    }

    pub fn info(&self, message: impl AsRef<str>) {
        eprintln!("[wayland-edge-warp] {}", message.as_ref());
    }

    pub fn debug(&self, message: impl AsRef<str>) {
        if self.verbose {
            eprintln!("[wayland-edge-warp] {}", message.as_ref());
        }
    }
}
