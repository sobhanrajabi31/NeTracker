use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub theme: String,
    pub start_with_system: bool,
    pub start_minimized: bool,
    pub close_to_tray: bool,
    pub refresh_ms: u64,
    pub speed_unit: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            start_with_system: false,
            start_minimized: false,
            close_to_tray: false,
            refresh_ms: 1000,
            speed_unit: "bytes".into(),
        }
    }
}

impl Config {
    pub fn validate(&mut self) {
        self.refresh_ms = self.refresh_ms.clamp(500, 5000);

        if !matches!(
            self.theme.as_str(),
            "system" | "dark" | "light"
        ) {
            self.theme = "system".into();
        }

        if !matches!(
            self.speed_unit.as_str(),
            "bytes" | "bits"
        ) {
            self.speed_unit = "bytes".into();
        }
    }
}
