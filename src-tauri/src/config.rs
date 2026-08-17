use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Config {
    pub shortcut: String,
}

impl Default for Config {
    fn default() -> Self {
        Self { shortcut: "Ctrl+Alt+Q".into() }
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
    fn load_missing_file_returns_default() {
        let tmp = std::env::temp_dir().join("easyask_test_missing");
        let _ = fs::remove_dir_all(&tmp);
        let cfg = Config::load(&tmp);
        assert_eq!(cfg.shortcut, "Ctrl+Alt+Q");
    }

    #[test]
    fn save_then_load_roundtrip() {
        let tmp = std::env::temp_dir().join("easyask_test_roundtrip");
        let _ = fs::remove_dir_all(&tmp);
        let cfg = Config { shortcut: "Ctrl+Alt+Space".into() };
        cfg.save(&tmp);
        let loaded = Config::load(&tmp);
        assert_eq!(loaded.shortcut, "Ctrl+Alt+Space");
        let _ = fs::remove_dir_all(&tmp);
    }
}