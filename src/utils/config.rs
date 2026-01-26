use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Configuration for ImgClean application
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub general: GeneralConfig,
    pub ingestion: IngestionConfig,
    pub algorithms: AlgorithmsConfig,
    pub thresholds: ThresholdsConfig,
    pub orchestration: OrchestrationConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    #[serde(default = "default_dry_run")]
    pub dry_run_default: bool,
    #[serde(default = "default_backup_enabled")]
    pub backup_enabled: bool,
    #[serde(default = "default_backup_path")]
    pub backup_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestionConfig {
    #[serde(default = "default_use_sampling_hash")]
    pub use_sampling_hash: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlgorithmsConfig {
    #[serde(default = "default_perceptual")]
    pub perceptual: Vec<String>,
    #[serde(default)]
    pub ml_models: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThresholdsConfig {
    #[serde(default = "default_similarity")]
    pub similarity: f32,
    pub small_file_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrchestrationConfig {
    #[serde(default = "default_strategy")]
    pub strategy: String,
}

// Default values
fn default_dry_run() -> bool {
    true
}
fn default_backup_enabled() -> bool {
    true
}
fn default_backup_path() -> String {
    "./imgclean_backups".to_string()
}
fn default_use_sampling_hash() -> bool {
    true
}
fn default_perceptual() -> Vec<String> {
    vec!["phash".to_string()]
}
fn default_similarity() -> f32 {
    0.95
}
fn default_strategy() -> String {
    "intersection".to_string()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig {
                dry_run_default: default_dry_run(),
                backup_enabled: default_backup_enabled(),
                backup_path: default_backup_path(),
            },
            ingestion: IngestionConfig {
                use_sampling_hash: default_use_sampling_hash(),
            },
            algorithms: AlgorithmsConfig {
                perceptual: default_perceptual(),
                ml_models: vec![],
            },
            thresholds: ThresholdsConfig {
                similarity: default_similarity(),
                small_file_bytes: None,
            },
            orchestration: OrchestrationConfig {
                strategy: default_strategy(),
            },
        }
    }
}

impl Config {
    /// Load config from file, falling back to defaults if not found
    pub fn load(path: Option<&Path>) -> Result<Self> {
        if let Some(path) = path {
            if path.exists() {
                let content = fs::read_to_string(path).context("Failed to read config file")?;
                let config: Config =
                    toml::from_str(&content).context("Failed to parse TOML config")?;
                return Ok(config);
            }
        }

        // Try default location
        if let Some(config_path) = Self::default_config_path() {
            if config_path.exists() {
                let content = fs::read_to_string(&config_path)
                    .context("Failed to read default config file")?;
                let config: Config =
                    toml::from_str(&content).context("Failed to parse TOML config")?;
                return Ok(config);
            }
        }

        // Fall back to defaults
        Ok(Config::default())
    }

    /// Save config to file
    pub fn save(&self, path: &Path) -> Result<()> {
        let toml_string =
            toml::to_string_pretty(self).context("Failed to serialize config to TOML")?;

        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).context("Failed to create config directory")?;
        }

        fs::write(path, toml_string).context("Failed to write config file")?;

        Ok(())
    }

    /// Get the default config file path
    pub fn default_config_path() -> Option<PathBuf> {
        ProjectDirs::from("com", "imgclean", "imgclean")
            .map(|dirs| dirs.config_dir().join("config.toml"))
    }

    /// Initialize a new config file with default values
    pub fn init_default_config(path: Option<&Path>) -> Result<PathBuf> {
        let config = Config::default();
        let target_path = if let Some(p) = path {
            p.to_path_buf()
        } else {
            Self::default_config_path().context("Could not determine default config directory")?
        };

        config.save(&target_path)?;
        Ok(target_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.general.dry_run_default);
        assert!(config.general.backup_enabled);
        assert_eq!(config.thresholds.similarity, 0.95);
        assert_eq!(config.orchestration.strategy, "intersection");
    }

    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let toml_str = toml::to_string(&config).unwrap();
        assert!(toml_str.contains("dry_run_default"));

        let parsed: Config = toml::from_str(&toml_str).unwrap();
        assert_eq!(
            parsed.general.dry_run_default,
            config.general.dry_run_default
        );
    }
}
