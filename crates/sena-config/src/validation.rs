//! Configuration validation. Unsafe settings are refused, not clamped.

use sena_core::CoreError;

use crate::settings::SenaConfig;

pub fn validate_config(config: &SenaConfig) -> Result<(), CoreError> {
    if !config.safety.enabled {
        return Err(CoreError::policy(
            "safety.enabled must remain true; the gate cannot be disabled by config",
        ));
    }

    if config.minecraft.view_distance <= 0 || config.minecraft.view_distance > 32 {
        return Err(CoreError::invalid(
            "minecraft.view_distance",
            "must be between 1 and 32",
        ));
    }

    if config.minecraft.simulation_distance <= 0 {
        return Err(CoreError::invalid(
            "minecraft.simulation_distance",
            "must be positive",
        ));
    }

    if config.minecraft.connection_timeout_ms == 0 {
        return Err(CoreError::invalid(
            "minecraft.connection_timeout_ms",
            "must be positive",
        ));
    }

    if config.agent.max_agents == 0 {
        return Err(CoreError::invalid(
            "agent.max_agents",
            "must be at least one",
        ));
    }

    if config.agent.tick_interval_ms == 0 {
        return Err(CoreError::invalid(
            "agent.tick_interval_ms",
            "must be positive",
        ));
    }

    Ok(())
}
