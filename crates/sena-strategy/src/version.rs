//! Strategy versioning.

use sena_core::identity::StrategyId;
use sena_core::state::StrategyEntry;
use sena_core::error::CoreError;

/// Strategy version manager.
pub struct StrategyVersionManager {
    versions: std::collections::HashMap<StrategyId, Vec<StrategyVersion>>,
}

/// Strategy version record.
#[derive(Debug, Clone)]
pub struct StrategyVersion {
    pub version: u32,
    pub strategy: StrategyEntry,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub created_by: sena_core::identity::AgentId,
    pub changelog: Vec<String>,
    pub is_active: bool,
}

impl StrategyVersionManager {
    pub fn new() -> Self {
        Self {
            versions: std::collections::HashMap::new(),
        }
    }

    /// Save strategy version.
    pub fn save_version(
        &mut self,
        strategy: &StrategyEntry,
        changed_by: sena_core::identity::AgentId,
        changes: Vec<String>,
    ) -> Result<(), sena_core::error::CoreError> {
        let version = StrategyVersion {
            version: strategy.version,
            strategy: strategy.clone(),
            created_at: chrono::Utc::now(),
            created_by: changed_by,
            changelog: changes,
            is_active: true,
        };

        // Deactivate previous version
        if let Some(versions) = self.versions.get_mut(&strategy.strategy_id) {
            for v in versions.iter_mut() {
                v.is_active = false;
            }
        }

        self.versions.entry(strategy.strategy_id).or_default().push(version);
        Ok(())
    }

    /// Get version history.
    pub fn get_history(&self, strategy_id: &StrategyId) -> Vec<&StrategyVersion> {
        self.versions.get(strategy_id)
            .map(|v| v.iter().collect())
            .unwrap_or_default()
    }

    /// Get specific version.
    pub fn get_version(&self, strategy_id: &StrategyId, version: u32) -> Option<&StrategyVersion> {
        self.versions.get(strategy_id)
            .and_then(|v| v.iter().find(|ver| ver.version == version))
    }

    /// Get active version.
    pub fn get_active(&self, strategy_id: &StrategyId) -> Option<&StrategyVersion> {
        self.versions.get(strategy_id)
            .and_then(|v| v.iter().find(|ver| ver.is_active))
    }

    /// Rollback to version.
    pub fn rollback(&mut self, strategy_id: &StrategyId, target_version: u32) -> Result<(), sena_core::error::CoreError> {
        let versions = self.versions.get_mut(strategy_id)
            .ok_or_else(|| sena_core::error::CoreError::InvalidInput {
                field: "strategy_id".to_string(),
                reason: "Strategy not found".to_string(),
            })?;

        let target = versions.iter().position(|v| v.version == target_version)
            .ok_or_else(|| sena_core::error::CoreError::InvalidInput {
                field: "target_version".to_string(),
                reason: "Version not found".to_string(),
            })?;

        // Deactivate current
        for v in versions.iter_mut() {
            v.is_active = false;
        }

        // Activate target
        versions[target].is_active = true;
        Ok(())
    }

    /// Compare two versions.
    pub fn compare(
        &self,
        strategy_id: &StrategyId,
        version_a: u32,
        version_b: u32,
    ) -> Option<VersionDiff> {
        let ver_a = self.get_version(strategy_id, version_a)?;
        let ver_b = self.get_version(strategy_id, version_b)?;

        let mut diff = VersionDiff {
            version_a: version_a,
            version_b: version_b,
            description_changes: Vec::new(),
            condition_changes: Vec::new(),
            capability_changes: Vec::new(),
            risk_level_change: None,
        };

        // Compare descriptions
        if ver_a.strategy.description != ver_b.strategy.description {
            diff.description_changes.push(format!(
                "Description: '{}' -> '{}'",
                ver_a.strategy.description, ver_b.strategy.description
            ));
        }

        // Compare conditions
        let conditions_a: std::collections::HashSet<_> = ver_a.strategy.conditions.iter().collect();
        let conditions_b: std::collections::HashSet<_> = ver_b.strategy.conditions.iter().collect();

        for removed in conditions_a.difference(&conditions_b) {
            diff.condition_changes.push(format!("Removed condition: {}", removed));
        }
        for added in conditions_b.difference(&conditions_a) {
            diff.condition_changes.push(format!("Added condition: {}", added));
        }

        // Compare capabilities
        let caps_a: std::collections::HashSet<_> = ver_a.strategy.required_capabilities.iter().collect();
        let caps_b: std::collections::HashSet<_> = ver_b.strategy.required_capabilities.iter().collect();

        for removed in caps_a.difference(&caps_b) {
            diff.capability_changes.push(format!("Removed capability: {:?}", removed));
        }
        for added in caps_b.difference(&caps_a) {
            diff.capability_changes.push(format!("Added capability: {:?}", added));
        }

        // Compare risk level
        if ver_a.strategy.risk_level != ver_b.strategy.risk_level {
            diff.risk_level_change = Some((ver_a.strategy.risk_level, ver_b.strategy.risk_level));
        }

        Some(diff)
    }
}

/// Version difference.
#[derive(Debug, Clone)]
pub struct VersionDiff {
    pub version_a: u32,
    pub version_b: u32,
    pub description_changes: Vec<String>,
    pub condition_changes: Vec<String>,
    pub capability_changes: Vec<String>,
    pub risk_level_change: Option<(sena_core::state::RiskLevel, sena_core::state::RiskLevel)>,
}

impl Default for StrategyVersionManager {
    fn default() -> Self {
        Self::new()
    }
}