//! Configuration loader for Sena.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use figment::{Figment, providers::{Format, Toml, Env, Serialized}};
use serde::{Deserialize, de::DeserializeOwned};
use crate::settings::SenaConfig;
use crate::validation::ConfigValidator;
use crate::error::ConfigError;

/// Configuration loader.
pub struct ConfigLoader {
    figment: Figment,
    config_path: Option<PathBuf>,
}

impl ConfigLoader {
    /// Create a new configuration loader with defaults.
    pub fn new() -> Self {
        let figment = Figment::new()
            .merge(Serialized::defaults(SenaConfig::default()))
            .merge(Env::prefixed("SENA_").split("_"));

        Self {
            figment,
            config_path: None,
        }
    }

    /// Load configuration from a TOML file.
    pub fn with_file<P: AsRef<Path>>(mut self, path: P) -> Result<Self, ConfigError> {
        let path = path.as_ref().to_path_buf();
        if !path.exists() {
            return Err(ConfigError::FileNotFound(path.clone()));
        }
        self.figment = self.figment.merge(Toml::file(&path));
        self.config_path = Some(path);
        Ok(self)
    }

    /// Load configuration from a directory of TOML files.
    pub fn with_directory<P: AsRef<Path>>(mut self, path: P) -> Result<Self, ConfigError> {
        let path = path.as_ref();
        if !path.exists() || !path.is_dir() {
            return Err(ConfigError::DirectoryNotFound(path.to_path_buf()));
        }

        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("toml") {
                self.figment = self.figment.merge(Toml::file(&path));
            }
        }
        Ok(self)
    }

    /// Override with environment variables (already included by default).
    pub fn with_env(mut self, prefix: &str) -> Self {
        self.figment = self.figment.merge(Env::prefixed(prefix).split("_"));
        self
    }

    /// Add a custom provider.
    pub fn with_provider<P: Format>(mut self, provider: P) -> Self {
        self.figment = self.figment.merge(provider);
        self
    }

    /// Load and validate the configuration.
    pub fn load(self) -> Result<SenaConfig, ConfigError> {
        let config: SenaConfig = self.figment.extract()?;

        // Validate
        let validator = ConfigValidator::new();
        validator.validate(&config)?;

        Ok(config)
    }

    /// Load without validation (for testing).
    pub fn load_unvalidated(self) -> Result<SenaConfig, ConfigError> {
        Ok(self.figment.extract()?)
    }

    /// Get the config file path if set.
    pub fn config_path(&self) -> Option<&Path> {
        self.config_path.as_deref()
    }
}

impl Default for ConfigLoader {
    fn default() -> Self {
        Self::new()
    }
}

/// Load configuration from standard locations.
pub fn load_from_standard_locations() -> Result<SenaConfig, ConfigError> {
    let mut loader = ConfigLoader::new();

    // Check standard config locations
    let standard_paths = [
        "./config/sena.toml",
        "./sena.toml",
        "/etc/sena/sena.toml",
    ];

    for path in &standard_paths {
        if Path::new(path).exists() {
            loader = loader.with_file(path)?;
            break;
        }
    }

    // Also check config directory
    if let Ok(config_dir) = dirs::config_dir() {
        let sena_config = config_dir.join("sena").join("config.toml");
        if sena_config.exists() {
            loader = loader.with_file(sena_config)?;
        }
    }

    loader.load()
}

/// Load configuration for a specific profile.
pub fn load_profile(profile: &str) -> Result<SenaConfig, ConfigError> {
    let mut loader = ConfigLoader::new();

    // Load base config
    loader = loader.with_file(format!("./config/base.toml"))?;

    // Load profile config
    loader = loader.with_file(format!("./config/profiles/{}.toml", profile))?;

    loader.load()
}

/// Reloadable configuration wrapper.
pub struct ReloadableConfig {
    config: Arc<parking_lot::RwLock<SenaConfig>>,
    loader: ConfigLoader,
}

impl ReloadableConfig {
    pub fn new(config: SenaConfig, loader: ConfigLoader) -> Self {
        Self {
            config: Arc::new(parking_lot::RwLock::new(config)),
            loader,
        }
    }

    pub fn get(&self) -> Arc<parking_lot::RwLock<SenaConfig>> {
        self.config.clone()
    }

    pub fn reload(&self) -> Result<(), ConfigError> {
        let new_config = self.loader.clone().load()?;
        let validator = ConfigValidator::new();
        validator.validate(&new_config)?;

        *self.config.write() = new_config;
        Ok(())
    }

    pub fn update<F>(&self, f: F)
    where
        F: FnOnce(&mut SenaConfig),
    {
        f(&mut self.config.write());
    }
}

impl Clone for ConfigLoader {
    fn clone(&self) -> Self {
        Self {
            figment: self.figment.clone(),
            config_path: self.config_path.clone(),
        }
    }
}