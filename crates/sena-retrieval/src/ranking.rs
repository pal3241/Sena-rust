//! Retrieval ranking system.

use sena_core::state::KnowledgeEntry;
use sena_core::identity::AgentId;

/// Retrieval ranker.
pub struct RetrievalRanker {
    weights: RankingWeights,
}

/// Ranking weights.
#[derive(Debug, Clone)]
pub struct RankingWeights {
    pub relevance: f32,
    pub context_compatibility: f32,
    pub evidence_quality: f32,
    pub recency: f32,
    pub confidence: f32,
    pub risk_penalty: f32,
    pub contradiction_penalty: f32,
}

impl Default for RankingWeights {
    fn default() -> Self {
        Self {
            relevance: 1.0,
            context_compatibility: 1.5,
            evidence_quality: 1.0,
            recency: 0.5,
            confidence: 1.0,
            risk_penalty: -1.0,
            contradiction_penalty: -2.0,
        }
    }
}

/// Ranked knowledge entry.
#[derive(Debug, Clone)]
pub struct RankedEntry {
    pub entry: sena_core::state::KnowledgeEntry,
    pub score: f32,
    pub rank: usize,
    pub factors: RankingFactors,
}

/// Ranking factors breakdown.
#[derive(Debug, Clone)]
pub struct RankingFactors {
    pub relevance: f32,
    pub context_compatibility: f32,
    pub evidence_quality: f32,
    pub recency: f32,
    pub confidence: f32,
    pub risk_penalty: f32,
    pub contradiction_penalty: f32,
}

impl RetrievalRanker {
    pub fn new(weights: RankingWeights) -> Self {
        Self { weights }
    }

    pub fn rank(&self, entries: Vec<sena_core::state::KnowledgeEntry>, context: Option<&RankingContext>) -> Vec<RankedEntry> {
        let mut ranked: Vec<RankedEntry> = entries.into_iter()
            .map(|entry| {
                let factors = self.calculate_factors(&entry, context);
                let score = self.calculate_score(&factors);
                RankedEntry {
                    entry,
                    score,
                    rank: 0,
                    factors,
                }
            })
            .collect();

        // Sort by score descending
        ranked.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());

        // Assign ranks
        for (i, entry) in ranked.iter_mut().enumerate() {
            entry.rank = i + 1;
        }

        ranked
    }

    fn calculate_factors(&self, entry: &sena_core::state::KnowledgeEntry, context: Option<&RankingContext>) -> RankingFactors {
        let relevance = self.calculate_relevance(entry, context);
        let context_compatibility = self.calculate_context_compatibility(entry, context);
        let evidence_quality = entry.confidence; // Using confidence as proxy
        let recency = self.calculate_recency(entry);
        let confidence = entry.confidence;
        let risk_penalty = self.calculate_risk_penalty(entry);
        let contradiction_penalty = self.calculate_contradiction_penalty(entry);

        RankingFactors {
            relevance,
            context_compatibility,
            evidence_quality,
            recency,
            confidence,
            risk_penalty,
            contradiction_penalty,
        }
    }

    fn calculate_score(&self, factors: &RankingFactors) -> f32 {
        let w = &self.weights;
        factors.relevance * w.relevance +
        factors.context_compatibility * w.context_compatibility +
        factors.evidence_quality * w.evidence_quality +
        factors.recency * w.recency +
        factors.confidence * w.confidence +
        factors.risk_penalty * w.risk_penalty +
        factors.contradiction_penalty * w.contradiction_penalty
    }

    fn calculate_relevance(&self, entry: &sena_core::state::KnowledgeEntry, context: Option<&RankingContext>) -> f32 {
        // Would use query text matching
        if let Some(ctx) = context {
            // Simple keyword matching
            let query_words: Vec<&str> = ctx.query_text.split_whitespace().collect();
            let desc_words: Vec<&str> = entry.description.split_whitespace().collect();
            
            let matches = query_words.iter()
                .filter(|qw| desc_words.iter().any(|dw| dw.to_lowercase().contains(&qw.to_lowercase())))
                .count();
            
            if query_words.is_empty() {
                0.5
            } else {
                (matches as f32 / query_words.len() as f32).min(1.0)
            }
        } else {
            0.5
        }
    }

    fn calculate_context_compatibility(&self, entry: &sena_core::state::KnowledgeEntry, context: Option<&RankingContext>) -> f32 {
        if let Some(ctx) = context {
            if let Some(agent_state) = &ctx.agent_state {
                // Check if conditions match agent state
                let mut matches = 0;
                let mut total = entry.applicable_conditions.len();

                for condition in &entry.applicable_conditions {
                    if self.condition_matches(condition, agent_state) {
                        matches += 1;
                    }
                }

                if total > 0 {
                    matches as f32 / total as f32
                } else {
                    1.0
                }
            } else {
                0.5
            }
        } else {
            0.5
        }
    }

    fn condition_matches(&self, condition: &str, state: &sena_core::state::AgentLocalState) -> bool {
        if condition.contains("health") {
            if condition.contains("low") {
                return state.health_ratio() < 0.5;
            } else if condition.contains("critical") {
                return state.health_ratio() < 0.3;
            }
        }
        if condition.contains("hunger") {
            if condition.contains("low") {
                return state.hunger_ratio() < 0.5;
            }
        }
        if condition.contains("threat") || condition.contains("hostile") {
            return state.active_threats.len() > 0;
        }
        if condition.contains("inventory") {
            if condition.contains("full") {
                return state.inventory.is_full();
            }
        }
        true
    }

    fn calculate_recency(&self, entry: &sena_core::state::KnowledgeEntry) -> f32 {
        let age = chrono::Utc::now() - entry.created_at;
        let age_hours = age.num_hours() as f32;
        // Exponential decay with half-life of 30 days
        (-age_hours / (30.0 * 24.0)).exp()
    }

    fn calculate_risk_penalty(&self, entry: &sena_core::state::KnowledgeEntry) -> f32 {
        // Penalize knowledge with high risk
        if entry.known_limitations.iter().any(|l| l.contains("risk") || l.contains("danger")) {
            -0.5
        } else {
            0.0
        }
    }

    fn calculate_contradiction_penalty(&self, entry: &sena_core::state::KnowledgeEntry) -> f32 {
        // Would check for contradictions with other knowledge
        0.0
    }
}

/// Ranking context.
#[derive(Debug, Clone)]
pub struct RankingContext {
    pub query_text: String,
    pub agent_state: Option<sena_core::state::AgentLocalState>,
    pub current_task: Option<String>,
}

impl Default for RetrievalRanker {
    fn default() -> Self {
        Self::new(RankingWeights::default())
    }
}