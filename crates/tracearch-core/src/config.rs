//! tracearch-core - application configuration.

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub db_path: PathBuf,
    pub data_dir: PathBuf,
    pub copilot: CopilotConfig,
}

#[derive(Debug, Clone)]
pub struct CopilotConfig {
    pub provider: String,
    pub model: String,
    pub base_url: String,
    pub timeout_secs: u64,
}

impl Default for CopilotConfig {
    fn default() -> Self {
        Self {
            provider: "ollama".to_string(),
            model: "llama3.2".to_string(),
            base_url: "http://localhost:11434".to_string(),
            timeout_secs: 30,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        let data_dir = PathBuf::from("/tmp/tracearch");

        Self {
            db_path: data_dir.join("tracearch.db"),
            data_dir,
            copilot: CopilotConfig::default(),
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let mut config = Self::default();

        if let Ok(val) = std::env::var("TRACEARCH_DB") {
            config.db_path = PathBuf::from(val);
        }
        if let Ok(val) = std::env::var("TRACEARCH_DATA_DIR") {
            config.data_dir = PathBuf::from(val);
            config.db_path = config.data_dir.join("tracearch.db");
        }

        config
    }

    pub fn ensure_dirs(&self) -> Result<(), std::io::Error> {
        std::fs::create_dir_all(&self.data_dir)?;
        std::fs::create_dir_all(self.db_path.parent().unwrap_or(&self.data_dir))?;
        Ok(())
    }
}
