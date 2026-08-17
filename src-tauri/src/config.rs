use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

fn default_unload_delay() -> u64 {
    300
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Config {
    pub shortcut: String,
    #[serde(default = "default_unload_delay")]
    pub unload_delay_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self { shortcut: "Ctrl+Alt+Q".into(), unload_delay_secs: 300 }
    }
}

impl Config {
    pub fn load(dir: &Path) -> Self {
        let file = dir.join("config.json");
        fs::read_to_string(&file)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) {
        let _ = fs::create_dir_all(dir);
        let file = dir.join("config.json");
        let _ = fs::write(file, serde_json::to_string_pretty(self).unwrap());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_shortcut_is_ctrl_alt_q() {
        assert_eq!(Config::default().shortcut, "Ctrl+Alt+Q");
    }

    #[test]
    fn default_unload_delay_is_300_secs() {
        assert_eq!(Config::default().unload_delay_secs, 300);
    }

    #[test]
    fn load_missing_file_returns_default() {
        let tmp = std::env::temp_dir().join("easyask_test_missing");
        let _ = fs::remove_dir_all(&tmp);
        let cfg = Config::load(&tmp);
        assert_eq!(cfg.shortcut, "Ctrl+Alt+Q");
        assert_eq!(cfg.unload_delay_secs, 300);
    }

    #[test]
    fn save_then_load_roundtrip() {
        let tmp = std::env::temp_dir().join("easyask_test_roundtrip");
        let _ = fs::remove_dir_all(&tmp);
        let cfg = Config { shortcut: "Ctrl+Alt+Space".into(), unload_delay_secs: 60 };
        cfg.save(&tmp);
        let loaded = Config::load(&tmp);
        assert_eq!(loaded.shortcut, "Ctrl+Alt+Space");
        assert_eq!(loaded.unload_delay_secs, 60);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn load_old_config_without_delay_field_keeps_shortcut() {
        let tmp = std::env::temp_dir().join("easyask_test_old");
        let _ = fs::remove_dir_all(&tmp);
        let _ = fs::create_dir_all(&tmp);
        fs::write(tmp.join("config.json"), r#"{"shortcut": "Ctrl+Alt+K"}"#).unwrap();
        let cfg = Config::load(&tmp);
        assert_eq!(cfg.shortcut, "Ctrl+Alt+K");
        assert_eq!(cfg.unload_delay_secs, 300);
        let _ = fs::remove_dir_all(&tmp);
    }
}