//! Risk factor configurations and utilities.

use sena_core::state::RiskLevel;

/// Risk factor configuration.
#[derive(Debug, Clone)]
pub struct RiskFactorConfig {
    pub name: String,
    pub weight: f32,
    pub enabled: bool,
    pub threshold: Option<f32>,
}

impl Default for RiskFactorConfig {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            weight: 1.0,
            enabled: true,
            threshold: None,
        }
    }
}

/// Risk level utilities.
impl RiskLevel {
    /// Convert to numeric score.
    pub fn score(&self) -> u8 {
        match self {
            RiskLevel::None => 0,
            RiskLevel::Low => 1,
            RiskLevel::Moderate => 3,
            RiskLevel::High => 6,
            RiskLevel::Critical => 10,
        }
    }

    /// Create from numeric score.
    pub fn from_score(score: u8) -> Self {
        match score {
            0 => RiskLevel::None,
            1..=2 => RiskLevel::Low,
            3..=5 => RiskLevel::Moderate,
            6..=9 => RiskLevel::High,
            _ => RiskLevel::Critical,
        }
    }

    /// Get color for UI display.
    pub fn color(&self) -> &'static str {
        match self {
            RiskLevel::None => "#00FF00",      // Green
            RiskLevel::Low => "#FFFF00",       // Yellow
            RiskLevel::Moderate => "#FFA500",  // Orange
            RiskLevel::High => "#FF0000",      // Red
            RiskLevel::Critical => "#8B0000",  // Dark Red
        }
    }

    /// Get description.
    pub fn description(&self) -> &'static str {
        match self {
            RiskLevel::None => "No risk",
            RiskLevel::Low => "Low risk",
            RiskLevel::Moderate => "Moderate risk",
            RiskLevel::High => "High risk",
            RiskLevel::Critical => "Critical risk",
        }
    }
}

/// Risk aggregation utilities.
pub struct RiskAggregator;

impl RiskAggregator {
    /// Aggregate multiple risk levels using maximum.
    pub fn max(levels: &[RiskLevel]) -> RiskLevel {
        levels.iter().max_by_key(|l| l.score()).cloned().unwrap_or(RiskLevel::None)
    }

    /// Aggregate using weighted average.
    pub fn weighted_average(levels: &[(RiskLevel, f32)]) -> RiskLevel {
        let total_weight: f32 = levels.iter().map(|(_, w)| *w).sum();
        if total_weight == 0.0 {
            return RiskLevel::None;
        }
        let weighted_sum: f32 = levels.iter()
            .map(|(l, w)| l.score() as f32 * w)
            .sum();
        RiskLevel::from_score((weighted_sum / total_weight).round() as u8)
    }

    /// Aggregate using sum (capped at Critical).
    pub fn sum_capped(levels: &[RiskLevel]) -> RiskLevel {
        let sum: u8 = levels.iter().map(|l| l.score()).sum();
        RiskLevel::from_score(sum.min(10))
    }
}

/// Risk trend analysis.
#[derive(Debug, Clone)]
pub struct RiskTrend {
    pub history: Vec<(chrono::DateTime<chrono::Utc>, RiskLevel)>,
    pub max_history: usize,
}

impl RiskTrend {
    pub fn new(max_history: usize) -> Self {
        Self {
            history: Vec::new(),
            max_history,
        }
    }

    pub fn record(&mut self, level: RiskLevel) {
        self.history.push((chrono::Utc::now(), level));
        if self.history.len() > self.max_history {
            self.history.remove(0);
        }
    }

    pub fn trend(&self) -> TrendDirection {
        if self.history.len() < 2 {
            return TrendDirection::Stable;
        }

        let recent: Vec<_> = self.history.iter().rev().take(5).collect();
        let mut increasing = 0;
        let mut decreasing = 0;

        for i in 1..recent.len() {
            if recent[i].1.score() > recent[i-1].1.score() {
                increasing += 1;
            } else if recent[i].1.score() < recent[i-1].1.score() {
                decreasing += 1;
            }
        }

        if increasing > decreasing {
            TrendDirection::Increasing
        } else if decreasing > increasing {
            TrendDirection::Decreasing
        } else {
            TrendDirection::Stable
        }
    }

    pub fn current(&self) -> Option<RiskLevel> {
        self.history.last().map(|(_, l)| *l)
    }

    pub fn average(&self) -> RiskLevel {
        if self.history.is_empty() {
            return RiskLevel::None;
        }
        let sum: u8 = self.history.iter().map(|(_, l)| l.score()).sum();
        RiskLevel::from_score((sum as f32 / self.history.len() as f32).round() as u8)
    }
}

/// Trend direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrendDirection {
    Increasing,
    Decreasing,
    Stable,
}