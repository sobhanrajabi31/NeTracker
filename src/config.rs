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
    pub window_width: Option<u32>,
    pub window_height: Option<u32>,
    pub window_maximized: bool,
    pub focus_apps: Vec<String>,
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
            window_width: None,
            window_height: None,
            window_maximized: false,
            focus_apps: Vec::new(),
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

        self.window_width = self.window_width.map(|w| w.clamp(420, 3840));
        self.window_height = self.window_height.map(|h| h.clamp(640, 2160));
    }
}
