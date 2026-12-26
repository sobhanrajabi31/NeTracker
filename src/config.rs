use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FocusProfile {
    pub id: String,
    pub name: String,
    pub apps: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub theme: String,
    pub start_with_system: bool,
    pub start_minimized: bool,
    pub close_to_tray: bool,
    pub refresh_ms: u64,
    pub window_width: Option<u32>,
    pub window_height: Option<u32>,
    pub window_maximized: bool,
    /// Legacy single-list Focus Mode apps (migrated into `focus_profiles` on load).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub focus_apps: Vec<String>,
    #[serde(default)]
    pub focus_profiles: Vec<FocusProfile>,
    #[serde(default)]
    pub active_focus_profile: String,
    /// Shared "Always Allowed" apps active across every profile at lower priority.
    #[serde(default)]
    pub focus_shared_apps: Vec<String>,
    #[serde(default = "default_true")]
    pub prefer_x11: bool,
    #[serde(default)]
    pub include_prereleases: bool,
    #[serde(default)]
    pub dismissed_update_id: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            start_with_system: false,
            start_minimized: false,
            close_to_tray: false,
            refresh_ms: 1000,
            window_width: None,
            window_height: None,
            window_maximized: false,
            focus_apps: Vec::new(),
            focus_profiles: vec![FocusProfile {
                id: "default".into(),
                name: "Default".into(),
                apps: Vec::new(),
            }],
            active_focus_profile: "default".into(),
            focus_shared_apps: Vec::new(),
            prefer_x11: true,
            include_prereleases: false,
            dismissed_update_id: String::new(),
        }
    }
}

impl Config {
    pub fn validate(&mut self) {
        self.refresh_ms = self.refresh_ms.clamp(500, 5000);

        if !matches!(self.theme.as_str(), "system" | "dark" | "light") {
            self.theme = "system".into();
        }

        self.window_width = self.window_width.map(|w| w.clamp(420, 3840));
        self.window_height = self.window_height.map(|h| h.clamp(640, 2160));

        // Migrate legacy focus_apps into the default profile once.
        if self.focus_profiles.is_empty() {
            let legacy = std::mem::take(&mut self.focus_apps);
            self.focus_profiles.push(FocusProfile {
                id: "default".into(),
                name: "Default".into(),
                apps: legacy,
            });
            self.active_focus_profile = "default".into();
        } else if !self.focus_apps.is_empty() {
            let legacy = std::mem::take(&mut self.focus_apps);
            if let Some(first) = self.focus_profiles.first_mut() {
                if first.apps.is_empty() {
                    first.apps = legacy;
                }
            }
        }

        for (i, prof) in self.focus_profiles.iter_mut().enumerate() {
            if prof.id.trim().is_empty() {
                prof.id = format!("profile-{}", i + 1);
            }
            if prof.name.trim().is_empty() {
                prof.name = format!("Profile {}", i + 1);
            }
        }

        if !self
            .focus_profiles
            .iter()
            .any(|p| p.id == self.active_focus_profile)
        {
            self.active_focus_profile = self.focus_profiles[0].id.clone();
        }
    }

    pub fn active_profile(&self) -> Option<&FocusProfile> {
        self.focus_profiles
            .iter()
            .find(|p| p.id == self.active_focus_profile)
            .or_else(|| self.focus_profiles.first())
    }

    pub fn active_profile_mut(&mut self) -> Option<&mut FocusProfile> {
        let id = self.active_focus_profile.clone();
        if let Some(idx) = self.focus_profiles.iter().position(|p| p.id == id) {
            Some(&mut self.focus_profiles[idx])
        } else {
            self.focus_profiles.first_mut()
        }
    }

    pub fn active_profile_apps(&self) -> &[String] {
        self.active_profile()
            .map(|p| p.apps.as_slice())
            .unwrap_or(&[])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_legacy_focus_apps_into_default_profile() {
        let mut cfg: Config = serde_json::from_str(
            r#"{"focus_apps":["C:\\Games\\cs2.exe"],"focus_profiles":[]}"#,
        )
        .unwrap();
        cfg.validate();
        assert!(cfg.focus_apps.is_empty());
        assert_eq!(cfg.focus_profiles.len(), 1);
        assert_eq!(cfg.focus_profiles[0].id, "default");
        assert_eq!(cfg.focus_profiles[0].apps, vec![r"C:\Games\cs2.exe"]);
        assert_eq!(cfg.active_focus_profile, "default");
    }

    #[test]
    fn invalid_active_profile_falls_back_to_first() {
        let mut cfg = Config {
            focus_profiles: vec![
                FocusProfile {
                    id: "cs2".into(),
                    name: "CS2".into(),
                    apps: vec![],
                },
                FocusProfile {
                    id: "fn".into(),
                    name: "Fortnite".into(),
                    apps: vec![],
                },
            ],
            active_focus_profile: "missing".into(),
            ..Default::default()
        };
        cfg.validate();
        assert_eq!(cfg.active_focus_profile, "cs2");
    }
}
