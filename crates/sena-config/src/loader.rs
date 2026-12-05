//! Layered configuration loading: defaults → TOML file → environment.

use std::path::Path;

use figment::providers::{Env, Format, Serialized, Toml};
use figment::Figment;
use sena_core::CoreError;

use crate::settings::SenaConfig;
use crate::validation::validate_config;

pub fn load_config(path: Option<&Path>) -> Result<SenaConfig, CoreError> {
    let mut figment = Figment::new().merge(Serialized::defaults(SenaConfig::default()));

    if let Some(path) = path {
        figment = figment.merge(Toml::file(path));
    }

    figment = figment.merge(Env::prefixed("SENA_").split("__"));

    let config: SenaConfig = figment
        .extract()
        .map_err(|error| CoreError::invalid("config", error.to_string()))?;

    validate_config(&config)?;
    Ok(config)
}
